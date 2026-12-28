//! vloc-cli：在 Mac 上生成 RPPairing 配对文件、直接写入手机沙箱 & 测试核心链路。
//!
//!   vloc-cli rppair <out.plist>                   通过 USB 生成 iOS 17.4~27+ RPPairing 配对文件
//!   vloc-cli push-rppair [bundle_id]              通过 USB 生成 RPPairing 并直接写入手机“虚拟定位”App 沙箱
//!   vloc-cli pair <out.plist>                     导出旧版 Lockdown 配对文件
//!   vloc-cli set <lat> <lon> [--gcj] [--ddi DIR]  USB 实测模拟定位
//!   vloc-cli clear                                USB 清除模拟定位

use std::{
    net::IpAddr,
    path::PathBuf,
    str::FromStr,
    sync::{Arc, Mutex},
    time::Duration,
};

use idevice::{
    IdeviceService, RemoteXpcClient,
    afc::opcode::AfcFopenMode,
    core_device_proxy::CoreDeviceProxy,
    house_arrest::HouseArrestClient,
    installation_proxy::InstallationProxyClient,
    pairing_file::PairingFile,
    provider::{IdeviceProvider, TcpProvider},
    remote_pairing::{RemotePairingClient, RpPairingFile},
    rsd::RsdHandshake,
    usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdConnection, UsbmuxdDevice},
};
use tokio::sync::mpsc;
use vloc_core::{
    coord,
    session::{Cmd, Config, Status, Transport},
    spawn_worker,
};

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

async fn usb_device() -> Result<(UsbmuxdConnection, UsbmuxdDevice), String> {
    let mut mux = UsbmuxdConnection::default().await.map_err(|e| e.to_string())?;
    let devs = mux.get_devices().await.map_err(|e| e.to_string())?;
    let dev = devs
        .into_iter()
        .find(|d| d.connection_type == Connection::Usb)
        .ok_or("未发现 USB 设备：请用数据线连接 iPhone 并点击“信任”")?;
    Ok((mux, dev))
}

async fn generate_rppairing(provider: &dyn IdeviceProvider, hostname: &str) -> Result<RpPairingFile, String> {
    println!("1/3 连接 CoreDeviceProxy...");
    let proxy = CoreDeviceProxy::connect(provider).await.map_err(|e| format!("CoreDeviceProxy: {e}"))?;
    let rsd_port = proxy.tunnel_info().server_rsd_port;
    let mut adapter = proxy
        .create_software_tunnel()
        .map_err(|e| format!("software tunnel: {e}"))?
        .to_async_handle();

    println!("2/3 握手 RSD 并连接 untrusted.tunnelservice...");
    let rsd_stream = adapter.connect(rsd_port).await.map_err(|e| format!("RSD connect: {e}"))?;
    let handshake = RsdHandshake::new(rsd_stream).await.map_err(|e| format!("RSD handshake: {e}"))?;
    let ts = handshake
        .services
        .get("com.apple.internal.dt.coredevice.untrusted.tunnelservice")
        .ok_or("未找到 com.apple.internal.dt.coredevice.untrusted.tunnelservice")?;
    let ts_stream = adapter.connect(ts.port).await.map_err(|e| format!("tunnelservice connect: {e}"))?;
    let mut conn = RemoteXpcClient::new(ts_stream).await.map_err(|e| format!("RemoteXPC: {e}"))?;
    conn.do_handshake().await.map_err(|e| format!("XPC handshake: {e}"))?;
    let _ = conn.recv_root().await;

    println!("3/3 执行 RPPairing 配对（如手机弹出“信任”请点击允许）...");
    let mut rpf = RpPairingFile::generate(hostname);
    let mut rpc = RemotePairingClient::new(conn, hostname);
    rpc.connect(&mut rpf, async || "000000".to_string())
        .await
        .map_err(|e| format!("RPPairing 失败: {e:?}"))?;
    Ok(rpf)
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("");
    let r = match cmd {
        "rppair" => rppair(&args).await,
        "push-rppair" => push_rppair(&args).await,
        "pair" => pair(&args).await,
        "set" | "clear" => run(&args, cmd == "set").await,
        _ => {
            eprintln!(
                "用法:\n  vloc-cli rppair <out.plist>\n  vloc-cli push-rppair [bundle_id]\n  vloc-cli pair <out.plist>\n  vloc-cli set <lat> <lon> [--gcj] [--ddi DIR]\n  vloc-cli clear"
            );
            Ok(())
        }
    };
    if let Err(e) = r {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

async fn rppair(args: &[String]) -> Result<(), String> {
    let out = args.get(2).ok_or("缺少输出路径，例如 vloc-cli rppair rp_pairing.plist")?;
    let (_mux, dev) = usb_device().await?;
    println!("设备: {}", dev.udid);
    let p = dev.to_provider(UsbmuxdAddr::default(), "vloc");
    let rpf = generate_rppairing(&p, "VLoc").await?;
    rpf.write_to_file(out).await.map_err(|e| e.to_string())?;
    println!("✅ RPPairing 配对文件已保存: {out}");
    Ok(())
}

async fn push_rppair(args: &[String]) -> Result<(), String> {
    let (_mux, dev) = usb_device().await?;
    println!("设备: {}", dev.udid);
    let p = dev.to_provider(UsbmuxdAddr::default(), "vloc");

    // 复用已保存的 rp_pairing.plist（如传了 --file）或现场生成新的 RPPairing 文件
    let bytes = if let Some(file) = flag(args, "--file") {
        let b = std::fs::read(&file).map_err(|e| e.to_string())?;
        RpPairingFile::from_bytes(&b).map_err(|e| format!("无效的 RPPairing 文件: {e}"))?;
        b
    } else {
        let rpf = generate_rppairing(&p, "VLoc").await?;
        let b = rpf.to_bytes();
        let _ = std::fs::write("rp_pairing.plist", &b);
        b
    };

    let bundle_id = if let Some(b) = args.get(2).filter(|s| !s.starts_with("--")) {
        b.clone()
    } else {
        let mut ip = InstallationProxyClient::connect(&p).await.map_err(|e| e.to_string())?;
        let apps = ip.get_apps(Some("User"), None).await.map_err(|e| e.to_string())?;
        apps.iter()
            .find(|(k, v)| {
                k.to_lowercase().contains("vloc")
                    || v.as_dictionary()
                        .and_then(|d| d.get("CFBundleDisplayName").or_else(|| d.get("CFBundleName")))
                        .and_then(|s| s.as_string())
                        .map(|s| s.contains("虚拟定位") || s.eq_ignore_ascii_case("VLoc"))
                        .unwrap_or(false)
            })
            .map(|(k, _)| k.clone())
            .ok_or("手机上未找到 VLoc 应用，请先安装 VLoc.ipa")?
    };
    println!("目标应用: {bundle_id}");

    let ha = HouseArrestClient::connect(&p).await.map_err(|e| e.to_string())?;
    let mut afc = ha.vend_container(&bundle_id).await.map_err(|e| format!("vend_container: {e}"))?;
    let _ = afc.mk_dir("/Library").await;
    let _ = afc.mk_dir("/Library/Application Support").await;
    let mut f = afc
        .open("/Library/Application Support/rp_pairing.plist", AfcFopenMode::WrOnly)
        .await
        .map_err(|e| e.to_string())?;
    f.write_entire(&bytes).await.map_err(|e| e.to_string())?;
    f.close().await.map_err(|e| e.to_string())?;

    let _ = afc.mk_dir("/Documents").await;
    if let Ok(mut f2) = afc.open("/Documents/rp_pairing.plist", AfcFopenMode::WrOnly).await {
        let _ = f2.write_entire(&bytes).await;
        let _ = f2.close().await;
    }
    println!("✅ 已生成 RPPairing 并直接写入 App 沙箱 (/Library/Application Support/rp_pairing.plist)！");
    Ok(())
}

async fn pair(args: &[String]) -> Result<(), String> {
    let out = args.get(2).ok_or("缺少输出路径")?;
    let (mut mux, dev) = usb_device().await?;
    let mut pf = mux.get_pair_record(&dev.udid).await.map_err(|e| format!("读取配对记录失败: {e}"))?;
    pf.udid = Some(dev.udid.clone());
    let bytes = pf.serialize().map_err(|e| e.to_string())?;
    std::fs::write(out, bytes).map_err(|e| e.to_string())?;
    println!("✅ Lockdown 配对文件已保存: {out} (UDID: {})", dev.udid);
    Ok(())
}

async fn provider(args: &[String]) -> Result<Box<dyn IdeviceProvider>, String> {
    if let (Some(host), Some(pf)) = (flag(args, "--host"), flag(args, "--pairing")) {
        let addr = IpAddr::from_str(&host).map_err(|e| e.to_string())?;
        let pairing_file = PairingFile::read_from_file(&pf).map_err(|e| e.to_string())?;
        return Ok(Box::new(TcpProvider { addr, scope_id: None, pairing_file, label: "vloc".into() }));
    }
    let (_mux, dev) = usb_device().await?;
    println!("设备: {}", dev.udid);
    Ok(Box::new(dev.to_provider(UsbmuxdAddr::default(), "vloc")))
}

async fn run(args: &[String], set: bool) -> Result<(), String> {
    let p = provider(args).await?;
    if !set {
        vloc_core::session::clear_once(&*p).await.map_err(|e| vloc_core::session::describe(&e))?;
        println!("已清除模拟定位");
        return Ok(());
    }
    let ddi_dir = flag(args, "--ddi").map(PathBuf::from);
    let (tx, rx) = mpsc::unbounded_channel();
    let status = Arc::new(Mutex::new(Status::default()));
    let worker = spawn_worker(Transport::Lockdown(p), Config { ddi_dir }, rx, status.clone());

    let lat: f64 = args.get(2).and_then(|s| s.parse().ok()).ok_or("纬度无效")?;
    let lon: f64 = args.get(3).and_then(|s| s.parse().ok()).ok_or("经度无效")?;
    let (lat, lon) = if args.iter().any(|a| a == "--gcj") { coord::gcj_to_wgs(lat, lon) } else { (lat, lon) };
    tx.send(Cmd::Set(lat, lon)).unwrap();
    println!("目标 WGS-84: {lat:.6}, {lon:.6}  (Ctrl-C 停止并恢复)");
    let mut last = String::new();
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => break,
            _ = tokio::time::sleep(Duration::from_millis(400)) => {
                let s = status.lock().unwrap().clone();
                let line = format!("[{:?}] {}", s.phase, s.message);
                if line != last { println!("{line}"); last = line; }
            }
        }
    }
    tx.send(Cmd::Shutdown).ok();
    let _ = tokio::task::spawn_blocking(move || worker.join()).await;
    Ok(())
}
