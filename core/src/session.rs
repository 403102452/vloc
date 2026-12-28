//! 定位会话：支持两条底层通道
//! 1. RPPairing 无线/LocalDevVPN 通道（iOS 17.4~27+ 手机独立运行必需）：
//!    TCP(10.7.0.1:port) → RemotePairingClient → create_tcp_listener → TLS-PSK CDTunnel → RSD → DVT LocationSimulation
//! 2. 经典 Lockdown/USB 通道（Mac USB 调试或旧版 lockdown 配对文件）

use std::{
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use idevice::{
    IdeviceError, IdeviceService, RsdService,
    core_device_proxy::CoreDeviceProxy,
    dvt::{location_simulation::LocationSimulationClient, remote_server::RemoteServerClient},
    heartbeat::HeartbeatClient,
    lockdown::LockdownClient,
    mobile_image_mounter::ImageMounter,
    provider::IdeviceProvider,
    remote_pairing::{
        RemotePairingClient, RpPairingFile, RpPairingSocket, connect_tls_psk_tunnel_native,
    },
    rsd::RsdHandshake,
    tcp::{adapter::Adapter, handle::AdapterHandle},
};
use serde::Serialize;
use tokio::{net::TcpStream, sync::mpsc};

/// 保活间隔：DVT 连接断开系统即恢复真实定位，周期性重发坐标兼作心跳
const KEEPALIVE: Duration = Duration::from_secs(4);
/// 单步网络握手超时
const STEP_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Idle,
    Connecting,
    Mounting,
    Active,
    Reconnecting,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub phase: Phase,
    pub message: String,
    /// 当前注入的 WGS-84 坐标
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub reconnects: u32,
}

impl Default for Status {
    fn default() -> Self {
        Self { phase: Phase::Idle, message: "未启动".into(), lat: None, lon: None, reconnects: 0 }
    }
}

#[derive(Debug)]
pub enum Cmd {
    Set(f64, f64),
    Clear,
    Shutdown,
}

pub type SharedStatus = Arc<Mutex<Status>>;

fn update(st: &SharedStatus, f: impl FnOnce(&mut Status)) {
    if let Ok(mut s) = st.lock() {
        f(&mut s);
    }
}

fn step_msg(st: &SharedStatus, phase: Phase, msg: impl Into<String>) {
    let msg = msg.into();
    update(st, |s| {
        s.phase = phase;
        s.message = msg;
    });
}

#[derive(Debug, Clone)]
pub struct Config {
    pub ddi_dir: Option<PathBuf>,
}

/// 传输方式：手机端走 RPPairing（LocalDevVPN 10.7.0.1），Mac USB 走 Lockdown
pub enum Transport {
    RpPairing {
        addr: IpAddr,
        /// Bonjour 扫出的候选端口列表（依次尝试，只有本机端口会连通）
        ports: Vec<u16>,
        pairing_path: PathBuf,
        hostname: String,
    },
    Lockdown(Box<dyn IdeviceProvider>),
}

enum SessionEnd {
    Cleared,
    Shutdown,
}

enum StepErr {
    Cleared,
    Shutdown,
    Failed { step: &'static str, detail: String },
}

pub fn spawn_worker(
    transport: Transport,
    cfg: Config,
    rx: mpsc::UnboundedReceiver<Cmd>,
    status: SharedStatus,
) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("vloc-worker".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("tokio runtime");
            rt.block_on(run_worker(transport, cfg, rx, status));
        })
        .expect("spawn worker thread")
}

pub async fn run_worker(
    transport: Transport,
    cfg: Config,
    mut rx: mpsc::UnboundedReceiver<Cmd>,
    status: SharedStatus,
) {
    let mut target: Option<(f64, f64)> = None;
    let mut backoff = Duration::from_secs(1);

    loop {
        if target.is_none() {
            match rx.recv().await {
                Some(Cmd::Set(a, b)) => target = Some((a, b)),
                Some(Cmd::Clear) => continue,
                Some(Cmd::Shutdown) | None => break,
            }
        }

        let res = match &transport {
            Transport::RpPairing { addr, ports, pairing_path, hostname } => {
                session_rppairing(*addr, ports, pairing_path, hostname, &cfg, &mut rx, &mut target, &status).await
            }
            Transport::Lockdown(provider) => {
                session_lockdown(&**provider, &cfg, &mut rx, &mut target, &status).await
            }
        };

        match res {
            Ok(SessionEnd::Cleared) => {
                backoff = Duration::from_secs(1);
                update(&status, |s| {
                    s.phase = Phase::Idle;
                    s.message = "已停止模拟，恢复真实定位".into();
                    s.lat = None;
                    s.lon = None;
                });
            }
            Ok(SessionEnd::Shutdown) => break,
            Err(StepErr::Cleared) => {
                target = None;
                backoff = Duration::from_secs(1);
                update(&status, |s| {
                    s.phase = Phase::Idle;
                    s.message = "已停止".into();
                    s.lat = None;
                    s.lon = None;
                });
            }
            Err(StepErr::Shutdown) => break,
            Err(StepErr::Failed { step, detail }) => {
                update(&status, |s| {
                    s.phase = Phase::Reconnecting;
                    s.message = format!("[{step}] {detail}，{:.0}s 后重试", backoff.as_secs_f32());
                    s.reconnects += 1;
                });
                let sleep = tokio::time::sleep(backoff);
                tokio::pin!(sleep);
                loop {
                    tokio::select! {
                        _ = &mut sleep => break,
                        c = rx.recv() => match c {
                            Some(Cmd::Set(a, b)) => target = Some((a, b)),
                            Some(Cmd::Clear) => {
                                target = None;
                                update(&status, |s| {
                                    s.phase = Phase::Idle;
                                    s.message = "已停止".into();
                                    s.lat = None;
                                    s.lon = None;
                                });
                                break;
                            }
                            Some(Cmd::Shutdown) | None => return,
                        }
                    }
                }
                backoff = (backoff * 2).min(Duration::from_secs(8));
            }
        }
    }
    update(&status, |s| {
        s.phase = Phase::Idle;
        s.message = "已退出".into();
    });
}

async fn run_step<T, F>(
    step: &'static str,
    timeout: Duration,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    fut: F,
) -> Result<T, StepErr>
where
    F: std::future::Future<Output = Result<T, IdeviceError>>,
{
    tokio::pin!(fut);
    let timer = tokio::time::sleep(timeout);
    tokio::pin!(timer);
    loop {
        tokio::select! {
            res = &mut fut => return res.map_err(|e| StepErr::Failed { step, detail: describe(&e) }),
            _ = &mut timer => return Err(StepErr::Failed {
                step,
                detail: "连接超时：请确认 LocalDevVPN 已连接且开启了本 App 的“本地网络”权限".into(),
            }),
            c = rx.recv() => match c {
                Some(Cmd::Set(a, b)) => *target = Some((a, b)),
                Some(Cmd::Clear) => return Err(StepErr::Cleared),
                Some(Cmd::Shutdown) | None => return Err(StepErr::Shutdown),
            }
        }
    }
}

// ============================================================================
// 路径 1：RPPairing（iOS 17.4~27+ LocalDevVPN 独立模式核心通道）
// ============================================================================

async fn session_rppairing(
    addr: IpAddr,
    ports: &[u16],
    pairing_path: &PathBuf,
    hostname: &str,
    cfg: &Config,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<SessionEnd, StepErr> {
    if ports.is_empty() {
        return Err(StepErr::Failed {
            step: "1/5 端口发现",
            detail: "未发现本机 _remotepairing._tcp 服务：请确认 LocalDevVPN 已连接、开启 Wi-Fi 并允许本地网络权限".into(),
        });
    }

    // 1. 读取或新建 RPPairing 文件
    let mut rpf = match RpPairingFile::read_from_file(pairing_path).await {
        Ok(f) => f,
        Err(_) => RpPairingFile::generate(hostname),
    };

    // 2. 依次尝试 Bonjour 发现的候选端口，找到本机监听的 remotepairingd
    let mut connected: Option<(SocketAddr, TcpStream)> = None;
    let mut last_err = String::new();
    for &port in ports {
        let sa = SocketAddr::new(addr, port);
        step_msg(status, Phase::Connecting, format!("1/5 连接本机配对服务 ({sa})…"));
        match run_step("1/5 TCP连接", Duration::from_secs(5), rx, target, async {
            TcpStream::connect(sa).await.map_err(IdeviceError::from)
        })
        .await
        {
            Ok(s) => {
                connected = Some((sa, s));
                break;
            }
            Err(StepErr::Failed { detail, .. }) => last_err = format!("{sa}: {detail}"),
            Err(other) => return Err(other),
        }
    }
    let (rp_addr, rp_stream) = connected.ok_or_else(|| StepErr::Failed {
        step: "1/5 TCP连接",
        detail: if last_err.is_empty() { "无法连接任何候选端口".into() } else { last_err },
    })?;

    // 3. RPPairing 认证（若尚未配对会自动走配对流程并落盘保存）
    step_msg(status, Phase::Connecting, "2/5 校验 RPPairing 凭据…");
    let conn = RpPairingSocket::new(rp_stream);
    let mut rpc = RemotePairingClient::new(conn, hostname);
    run_step("2/5 RPPairing认证", Duration::from_secs(20), rx, target, async {
        rpc.connect(&mut rpf, async || "000000".to_string()).await
    })
    .await?;
    // 持久化配对文件（防止首次配对或密钥刷新未落盘）
    let _ = rpf.write_to_file(pairing_path).await;

    // 4. 请求打开加密隧道端口并完成 TLS-PSK + CDTunnel 握手
    step_msg(status, Phase::Connecting, "3/5 建立 TLS-PSK 安全隧道…");
    let tunnel_port = run_step("3/5 请求隧道端口", STEP_TIMEOUT, rx, target, rpc.create_tcp_listener()).await?;
    let tunnel_addr = SocketAddr::new(rp_addr.ip(), tunnel_port);
    let tunnel_stream = run_step("3/5 连接隧道端口", STEP_TIMEOUT, rx, target, async {
        TcpStream::connect(tunnel_addr).await.map_err(IdeviceError::from)
    })
    .await?;
    let tunnel = run_step(
        "3/5 TLS-PSK握手",
        STEP_TIMEOUT,
        rx,
        target,
        connect_tls_psk_tunnel_native(tunnel_stream, rpc.encryption_key()),
    )
    .await?;

    let client_ip: IpAddr = tunnel
        .info
        .client_address
        .parse()
        .map_err(|e| StepErr::Failed { step: "3/5 隧道IP", detail: format!("{e}") })?;
    let server_ip: IpAddr = tunnel
        .info
        .server_address
        .parse()
        .map_err(|e| StepErr::Failed { step: "3/5 隧道IP", detail: format!("{e}") })?;
    let mtu = tunnel.info.mtu as usize;
    let rsd_port = tunnel.info.server_rsd_port;

    let mut adapter = Adapter::new(Box::new(tunnel.into_inner()), client_ip, server_ip);
    adapter.set_mss(mtu.min(8192).saturating_sub(60).max(512));
    let mut adapter = adapter.to_async_handle();

    // 5. RSD 握手
    step_msg(status, Phase::Connecting, "4/5 握手 RSD 远程服务…");
    let rsd_stream = run_step("4/5 RSD连接", STEP_TIMEOUT, rx, target, async {
        adapter.connect(rsd_port).await.map_err(IdeviceError::from)
    })
    .await?;
    let mut handshake = run_step("4/5 RSD握手", STEP_TIMEOUT, rx, target, RsdHandshake::new(rsd_stream)).await?;

    // 按需通过 RSD 挂载开发者镜像 DDI
    ensure_ddi_rsd(&mut adapter, &mut handshake, cfg, rx, target, status).await?;

    // 6. 打开 DVT LocationSimulation 并进入保活循环（保持 rpc 不被 drop 以维持隧道存活）
    let res = run_dvt_location(&mut adapter, &mut handshake, rx, target, status).await;
    drop(rpc);
    res
}

async fn ensure_ddi_rsd(
    adapter: &mut AdapterHandle,
    handshake: &mut RsdHandshake,
    cfg: &Config,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<(), StepErr> {
    let Some(dir) = &cfg.ddi_dir else {
        return Ok(());
    };
    let Ok(mut mounter) = run_step(
        "4/5 镜像服务",
        STEP_TIMEOUT,
        rx,
        target,
        ImageMounter::connect_rsd(adapter, handshake),
    )
    .await
    else {
        return Ok(());
    };
    if let Ok(list) = run_step("4/5 查询镜像", STEP_TIMEOUT, rx, target, mounter.copy_devices()).await
        && !list.is_empty()
    {
        return Ok(());
    }
    step_msg(status, Phase::Mounting, "正在挂载开发者磁盘镜像（首次需联网向 Apple 签名）…");
    let image = tokio::fs::read(dir.join("Image.dmg"))
        .await
        .map_err(|e| StepErr::Failed { step: "挂载镜像", detail: e.to_string() })?;
    let trust_cache = tokio::fs::read(dir.join("Image.dmg.trustcache"))
        .await
        .map_err(|e| StepErr::Failed { step: "挂载镜像", detail: e.to_string() })?;
    let manifest = tokio::fs::read(dir.join("BuildManifest.plist"))
        .await
        .map_err(|e| StepErr::Failed { step: "挂载镜像", detail: e.to_string() })?;

    run_step("挂载镜像", Duration::from_secs(60), rx, target, async {
        let mut lockdown = LockdownClient::connect_rsd(adapter, handshake).await?;
        let chip_id = lockdown
            .get_value(Some("UniqueChipID"), None)
            .await?
            .as_unsigned_integer()
            .ok_or_else(|| IdeviceError::UnexpectedResponse("UniqueChipID".into()))?;
        mounter
            .mount_personalized_rsd(adapter, handshake, image, trust_cache, &manifest, None, chip_id)
            .await
    })
    .await
}

// ============================================================================
// 路径 2：经典 Lockdown/USB 通道（供 Mac CLI USB 测试用）
// ============================================================================

async fn run_heartbeat(mut hb: HeartbeatClient) -> Result<(), IdeviceError> {
    let mut interval = 15u64;
    loop {
        interval = hb.get_marco(interval).await? + 5;
        hb.send_polo().await?;
    }
}

async fn session_lockdown(
    provider: &dyn IdeviceProvider,
    cfg: &Config,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<SessionEnd, StepErr> {
    step_msg(status, Phase::Connecting, "1/5 正在连接设备心跳…");
    let hb = run_step("1/5 心跳", STEP_TIMEOUT, rx, target, HeartbeatClient::connect(provider)).await?;
    let hb_fut = run_heartbeat(hb);
    let loc_fut = async {
        step_msg(status, Phase::Connecting, "2/5 检查开发者镜像…");
        ensure_ddi_lockdown(provider, cfg, rx, target, status).await?;

        step_msg(status, Phase::Connecting, "3/5 建立 CoreDevice 隧道…");
        let proxy = run_step("3/5 隧道", STEP_TIMEOUT, rx, target, CoreDeviceProxy::connect(provider)).await?;
        let rsd_port = proxy.tunnel_info().server_rsd_port;
        let mut adapter = proxy
            .create_software_tunnel()
            .map_err(|e| StepErr::Failed { step: "3/5 软件隧道", detail: describe(&e) })?
            .to_async_handle();

        step_msg(status, Phase::Connecting, "4/5 握手 RSD 远程服务…");
        let stream = run_step("4/5 RSD连接", STEP_TIMEOUT, rx, target, async {
            adapter.connect(rsd_port).await.map_err(IdeviceError::from)
        })
        .await?;
        let mut handshake = run_step("4/5 RSD握手", STEP_TIMEOUT, rx, target, RsdHandshake::new(stream)).await?;

        run_dvt_location(&mut adapter, &mut handshake, rx, target, status).await
    };

    tokio::select! {
        res = loc_fut => res,
        hb_res = hb_fut => match hb_res {
            Err(e) => Err(StepErr::Failed { step: "心跳", detail: describe(&e) }),
            Ok(()) => Err(StepErr::Failed { step: "心跳", detail: "心跳通道关闭".into() }),
        }
    }
}

async fn ensure_ddi_lockdown(
    provider: &dyn IdeviceProvider,
    cfg: &Config,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<(), StepErr> {
    let mut mounter = run_step("2/5 镜像服务", STEP_TIMEOUT, rx, target, ImageMounter::connect(provider)).await?;
    if let Ok(list) = run_step("2/5 查询镜像", STEP_TIMEOUT, rx, target, mounter.copy_devices()).await
        && !list.is_empty()
    {
        return Ok(());
    }
    let Some(dir) = &cfg.ddi_dir else {
        return Ok(());
    };
    step_msg(status, Phase::Mounting, "正在挂载开发者磁盘镜像…");
    let image = tokio::fs::read(dir.join("Image.dmg"))
        .await
        .map_err(|e| StepErr::Failed { step: "2/5 读取镜像", detail: e.to_string() })?;
    let trust_cache = tokio::fs::read(dir.join("Image.dmg.trustcache"))
        .await
        .map_err(|e| StepErr::Failed { step: "2/5 读取trustcache", detail: e.to_string() })?;
    let manifest = tokio::fs::read(dir.join("BuildManifest.plist"))
        .await
        .map_err(|e| StepErr::Failed { step: "2/5 读取Manifest", detail: e.to_string() })?;

    run_step("2/5 挂载镜像", Duration::from_secs(60), rx, target, async {
        let mut lockdown = LockdownClient::connect(provider).await?;
        lockdown.start_session(&provider.get_pairing_file().await?).await?;
        let chip_id = lockdown
            .get_value(Some("UniqueChipID"), None)
            .await?
            .as_unsigned_integer()
            .ok_or_else(|| IdeviceError::UnexpectedResponse("UniqueChipID".into()))?;
        mounter
            .mount_personalized(provider, image, trust_cache, &manifest, None, chip_id)
            .await
    })
    .await
}

// ============================================================================
// 共享：DVT LocationSimulation 推送与保活循环
// ============================================================================

async fn run_dvt_location(
    adapter: &mut AdapterHandle,
    handshake: &mut RsdHandshake,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<SessionEnd, StepErr> {
    step_msg(status, Phase::Connecting, "5/5 打开定位模拟通道…");
    let mut rs = run_step(
        "5/5 DVT连接",
        STEP_TIMEOUT,
        rx,
        target,
        RemoteServerClient::connect_rsd(adapter, handshake),
    )
    .await?;
    run_step("5/5 DVT初始化", STEP_TIMEOUT, rx, target, rs.read_message(0)).await?;
    let mut loc = run_step("5/5 定位服务", STEP_TIMEOUT, rx, target, LocationSimulationClient::new(&mut rs)).await?;

    let push = |loc_lat: f64, loc_lon: f64| {
        update(status, |s| {
            s.phase = Phase::Active;
            s.message = "模拟定位生效中".into();
            s.lat = Some(loc_lat);
            s.lon = Some(loc_lon);
        });
    };

    if let Some((a, b)) = *target {
        loc.set(a, b)
            .await
            .map_err(|e| StepErr::Failed { step: "写入坐标", detail: describe(&e) })?;
        push(a, b);
    }

    let mut tick = tokio::time::interval(KEEPALIVE);
    tick.tick().await;
    loop {
        tokio::select! {
            c = rx.recv() => match c {
                Some(Cmd::Set(a, b)) => {
                    *target = Some((a, b));
                    loc.set(a, b)
                        .await
                        .map_err(|e| StepErr::Failed { step: "更新坐标", detail: describe(&e) })?;
                    push(a, b);
                }
                Some(Cmd::Clear) => {
                    *target = None;
                    let _ = loc.clear().await;
                    return Ok(SessionEnd::Cleared);
                }
                Some(Cmd::Shutdown) | None => {
                    let _ = loc.clear().await;
                    return Ok(SessionEnd::Shutdown);
                }
            },
            _ = tick.tick() => {
                if let Some((a, b)) = *target {
                    loc.set(a, b)
                        .await
                        .map_err(|e| StepErr::Failed { step: "保活", detail: describe(&e) })?;
                }
            }
        }
    }
}

/// 一次性连接并清除模拟定位（Mac CLI 用）
pub async fn clear_once(provider: &dyn IdeviceProvider) -> Result<(), IdeviceError> {
    let hb = HeartbeatClient::connect(provider).await?;
    let hb_fut = run_heartbeat(hb);
    let do_clear = async {
        let proxy = CoreDeviceProxy::connect(provider).await?;
        let rsd_port = proxy.tunnel_info().server_rsd_port;
        let mut adapter = proxy.create_software_tunnel()?.to_async_handle();
        let stream = adapter.connect(rsd_port).await?;
        let mut handshake = RsdHandshake::new(stream).await?;
        let mut rs = RemoteServerClient::connect_rsd(&mut adapter, &mut handshake).await?;
        rs.read_message(0).await?;
        let mut loc = LocationSimulationClient::new(&mut rs).await?;
        loc.clear().await
    };
    tokio::select! {
        res = do_clear => res,
        hb_res = hb_fut => match hb_res {
            Err(e) => Err(e),
            Ok(()) => Err(IdeviceError::NoEstablishedConnection),
        }
    }
}

pub fn describe(e: &IdeviceError) -> String {
    let raw = match e {
        IdeviceError::Socket(io) => format!("socket({:?}): {io}", io.kind()),
        other => format!("{other}"),
    };
    let lower = raw.to_lowercase();
    let hint = if lower.contains("refused") || lower.contains("unreachable") || lower.contains("timed out") || lower.contains("connectionreset") {
        "连不上 10.7.0.1：请确认 LocalDevVPN 已连接且开启“本地网络”权限"
    } else if lower.contains("pair") || raw.contains("InvalidHostID") {
        "配对凭据无效：请重新生成 RPPairing 配对文件"
    } else if raw.contains("DeveloperMode") {
        "请在 设置→隐私与安全性 中开启开发者模式"
    } else if lower.contains("servicenotfound") || lower.contains("invalidservice") {
        "开发者服务未就绪：请先在设置中下载开发者镜像 DDI"
    } else {
        "连接中断"
    };
    format!("{hint}（{raw}）")
}
