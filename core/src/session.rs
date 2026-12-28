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
    run_step_with(step, timeout, rx, target, fut, describe).await
}

async fn run_step_with<T, F, D>(
    step: &'static str,
    timeout: Duration,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    fut: F,
    describe_fn: D,
) -> Result<T, StepErr>
where
    F: std::future::Future<Output = Result<T, IdeviceError>>,
    D: FnOnce(&IdeviceError) -> String,
{
    tokio::pin!(fut);
    let timer = tokio::time::sleep(timeout);
    tokio::pin!(timer);
    loop {
        tokio::select! {
            res = &mut fut => return res.map_err(|e| StepErr::Failed { step, detail: describe_fn(&e) }),
            _ = &mut timer => return Err(StepErr::Failed {
                step,
                detail: "连接超时：请确认回环 VPN（Clash Mi / LocalDevVPN）已连接且开启了本 App 的“本地网络”权限".into(),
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
            detail: "未发现本机 _remotepairing._tcp 服务：请确认回环 VPN 已连接、开启 Wi-Fi 并允许本地网络权限".into(),
        });
    }

    // 1. 读取已导入的 RPPairing 文件；若尚不存在则临时生成（供支持本机直连首次配对的系统尝试）
    let (mut rpf, has_saved_pairing) = match RpPairingFile::read_from_file(pairing_path).await {
        Ok(f) => (f, true),
        Err(_) => (RpPairingFile::generate(hostname), false),
    };

    // 2. 依次尝试候选端口，并在同一循环内完成 RPPairing 首帧握手（attempt_pair_verify）以锁定本机真实端口。
    //    Clash Mi (gvisor) 等用户态 TUN 栈会在本地先代答 TCP SYN-ACK（令 TcpStream::connect 假性成功），
    //    若未关闭 TUN 覆写或排在前面的是局域网其他 Apple 设备的端口，首帧读写会立即收到 ConnectionReset (os error 54)。
    //    将 attempt_pair_verify 放进循环可在假握手失败时自动继续尝试后续端口，避免提前 break。
    let mut verified_rpc: Option<(SocketAddr, RemotePairingClient<RpPairingSocket<TcpStream>>)> = None;
    let mut best_probe_err: Option<(u8, String)> = None;

    for &port in ports {
        let sa = SocketAddr::new(addr, port);
        step_msg(status, Phase::Connecting, format!("1/5 连接本机配对服务 ({sa})…"));
        let stream = match run_step("1/5 TCP连接", Duration::from_secs(4), rx, target, async {
            TcpStream::connect(sa).await.map_err(IdeviceError::from)
        })
        .await
        {
            Ok(s) => s,
            Err(StepErr::Failed { detail, .. }) => {
                if best_probe_err.as_ref().is_none_or(|(rank, _)| *rank <= 1) {
                    best_probe_err = Some((1, format!("{sa}: {detail}")));
                }
                continue;
            }
            Err(other) => return Err(other),
        };

        step_msg(status, Phase::Connecting, format!("1/5 校验本机回环握手 ({sa})…"));
        let mut candidate = RemotePairingClient::new(RpPairingSocket::new(stream), hostname);
        match run_step_with(
            "1/5 回环握手",
            Duration::from_secs(5),
            rx,
            target,
            candidate.attempt_pair_verify(),
            describe_loopback_probe,
        )
        .await
        {
            Ok(_) => {
                verified_rpc = Some((sa, candidate));
                break;
            }
            Err(StepErr::Failed { detail, .. }) => {
                best_probe_err = Some((2, format!("{sa}: {detail}")));
                continue;
            }
            Err(other) => return Err(other),
        }
    }

    let (rp_addr, mut rpc) = verified_rpc.ok_or_else(|| {
        let (rank, detail) = best_probe_err
            .unwrap_or_else(|| (1, "无法连接任何候选端口".into()));
        StepErr::Failed {
            step: if rank >= 2 { "1/5 回环握手" } else { "1/5 TCP连接" },
            detail,
        }
    })?;

    // 3. RPPairing 凭据认证（此时已确认回环连通本机 remotepairingd；校验失败时回退尝试本机配对）
    step_msg(status, Phase::Connecting, "2/5 校验 RPPairing 凭据…");
    run_step_with(
        "2/5 RPPairing认证",
        Duration::from_secs(20),
        rx,
        target,
        async {
            if rpc.validate_pairing(&mut rpf).await.is_err() {
                rpc.pair(&mut rpf, async || "000000".to_string()).await?;
            }
            Ok(())
        },
        |e| describe_pairing_auth(e, has_saved_pairing),
    )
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

fn raw_error_string(e: &IdeviceError) -> String {
    match e {
        IdeviceError::Socket(io) => format!("socket({:?}): {io}", io.kind()),
        other => format!("{other}"),
    }
}

/// 1/5 回环首帧握手（attempt_pair_verify）错误诊断：
/// 若 TCP 已连上但首包立刻收到 RST / EOF，典型原因是 Clash Mi 默认开启了 TUN 覆写抹掉了 loopback-address。
pub fn describe_loopback_probe(e: &IdeviceError) -> String {
    let raw = raw_error_string(e);
    let lower = raw.to_lowercase();
    if lower.contains("connectionreset") || lower.contains("unexpectedeof") || lower.contains("brokenpipe") {
        format!("10.7.0.1 回环连接被重置：若使用 Clash Mi，请在「核心覆写 → TUN」中关闭覆写并重连 VPN；若用 LocalDevVPN 请确认已 Connected（{raw}）")
    } else {
        describe(e)
    }
}

/// 2/5 RPPairing 凭据认证错误诊断（此时已通过首帧握手确认回环隧道连通本机 remotepairingd）：
/// 区分“尚未导入 rp_pairing.plist 且系统不支持免电脑首次自配对”与“已有配对凭据失效”。
pub fn describe_pairing_auth(e: &IdeviceError, has_saved_pairing: bool) -> String {
    let raw = raw_error_string(e);
    if raw.contains("DeveloperMode") {
        return format!("请在 设置→隐私与安全性 中开启开发者模式（{raw}）");
    }
    let hint = if !has_saved_pairing {
        "未导入 RPPairing 配对文件（当前系统不支持免电脑首次自配对）：请先用电脑生成并导入 rp_pairing.plist"
    } else {
        "RPPairing 配对凭据无效或已过期：请重新生成并导入 rp_pairing.plist（若仍失败请重启手机后重试）"
    };
    format!("{hint}（{raw}）")
}

pub fn describe(e: &IdeviceError) -> String {
    let raw = raw_error_string(e);
    let lower = raw.to_lowercase();
    let hint = if lower.contains("connectionreset") {
        "连接被重置：若使用 Clash Mi 请在「核心覆写 → TUN」关闭覆写并重连，同时确认已导入有效的 RPPairing 配对文件"
    } else if lower.contains("refused") || lower.contains("unreachable") || lower.contains("timed out") {
        "连不上 10.7.0.1：请确认回环 VPN（Clash Mi / LocalDevVPN）已连接且开启“本地网络”权限"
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn loopback_probe_reset_points_to_clash_mi_tun_overwrite() {
        let err = IdeviceError::Socket(io::Error::new(
            io::ErrorKind::ConnectionReset,
            "Connection reset by peer (os error 54)",
        ));
        let msg = describe_loopback_probe(&err);
        assert!(msg.contains("核心覆写 → TUN"));
        assert!(msg.contains("ConnectionReset"));
    }

    #[test]
    fn pairing_auth_distinguishes_missing_vs_expired_pairing_file() {
        let err = IdeviceError::Socket(io::Error::new(
            io::ErrorKind::ConnectionReset,
            "Connection reset by peer (os error 54)",
        ));
        let missing_msg = describe_pairing_auth(&err, false);
        assert!(missing_msg.contains("未导入 RPPairing 配对文件"));

        let expired_msg = describe_pairing_auth(&err, true);
        assert!(expired_msg.contains("配对凭据无效或已过期"));
    }
}
