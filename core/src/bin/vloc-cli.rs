//! vloc-cli：在 Mac 上测试核心链路 & 生成配对文件。
//!
//!   vloc-cli pair <out.plist>                    从 usbmuxd 导出已信任设备的配对文件（需 USB 连接并已点“信任”）
//!   vloc-cli set <lat> <lon> [--gcj] [--ddi DIR] [--host IP --pairing FILE]
//!                                                 默认走 USB；带 --host/--pairing 则走网络（模拟手机端行为）
//!   vloc-cli clear [--host IP --pairing FILE]

use std::{net::IpAddr, path::PathBuf, str::FromStr, sync::{Arc, Mutex}, time::Duration};

use idevice::{
    pairing_file::PairingFile,
    provider::{IdeviceProvider, TcpProvider},
    usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdConnection},
};
use tokio::sync::mpsc;
use vloc_core::{coord, spawn_worker, session::{Cmd, Config, Status}};

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

async fn provider(args: &[String]) -> Result<Box<dyn IdeviceProvider>, String> {
    if let (Some(host), Some(pf)) = (flag(args, "--host"), flag(args, "--pairing")) {
        let addr = IpAddr::from_str(&host).map_err(|e| e.to_string())?;
        let pairing_file = PairingFile::read_from_file(&pf).map_err(|e| e.to_string())?;
        return Ok(Box::new(TcpProvider { addr, scope_id: None, pairing_file, label: "vloc".into() }));
    }
    let mut mux = UsbmuxdConnection::default().await.map_err(|e| e.to_string())?;
    let devs = mux.get_devices().await.map_err(|e| e.to_string())?;
    let dev = devs
        .iter()
        .find(|d| d.connection_type == Connection::Usb)
        .or(devs.first())
        .ok_or("未发现设备：请用数据线连接 iPhone 并点击“信任”")?;
    println!("设备: {}", dev.udid);
    Ok(Box::new(dev.to_provider(UsbmuxdAddr::default(), "vloc")))
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("");
    let r = match cmd {
        "pair" => pair(&args).await,
        "set" | "clear" => run(&args, cmd == "set").await,
        _ => {
            eprintln!("用法:\n  vloc-cli pair <out.plist>\n  vloc-cli set <lat> <lon> [--gcj] [--ddi DIR] [--host IP --pairing FILE]\n  vloc-cli clear [--host IP --pairing FILE]");
            Ok(())
        }
    };
    if let Err(e) = r {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

async fn pair(args: &[String]) -> Result<(), String> {
    let out = args.get(2).ok_or("缺少输出路径")?;
    let mut mux = UsbmuxdConnection::default().await.map_err(|e| e.to_string())?;
    let devs = mux.get_devices().await.map_err(|e| e.to_string())?;
    let dev = devs.iter().find(|d| d.connection_type == Connection::Usb).ok_or("未发现 USB 设备")?;
    let mut pf = mux.get_pair_record(&dev.udid).await.map_err(|e| format!("读取配对记录失败（请先在手机上点“信任此电脑”）: {e}"))?;
    pf.udid = Some(dev.udid.clone());
    let bytes = pf.serialize().map_err(|e| e.to_string())?;
    std::fs::write(out, bytes).map_err(|e| e.to_string())?;
    println!("✅ 配对文件已保存: {out}\n   UDID: {}\n   通过 AirDrop / 文件 App 发送到手机，在 App 里导入即可。", dev.udid);
    Ok(())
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
    let worker = spawn_worker(p, Config { ddi_dir }, rx, status.clone());

    if set {
        let lat: f64 = args.get(2).and_then(|s| s.parse().ok()).ok_or("纬度无效")?;
        let lon: f64 = args.get(3).and_then(|s| s.parse().ok()).ok_or("经度无效")?;
        let (lat, lon) = if args.iter().any(|a| a == "--gcj") { coord::gcj_to_wgs(lat, lon) } else { (lat, lon) };
        tx.send(Cmd::Set(lat, lon)).unwrap();
        println!("目标 WGS-84: {lat:.6}, {lon:.6}  (Ctrl-C 停止并恢复)");
        let mut last = String::new();
        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => break,
                _ = tokio::time::sleep(Duration::from_millis(500)) => {
                    let s = status.lock().unwrap().clone();
                    let line = format!("[{:?}] {}", s.phase, s.message);
                    if line != last { println!("{line}"); last = line; }
                }
            }
        }
        tx.send(Cmd::Shutdown).ok();
    }
    let _ = tokio::task::spawn_blocking(move || worker.join()).await;
    Ok(())
}
