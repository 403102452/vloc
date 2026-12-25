//! 定位会话：负责 Heartbeat 保活 → (按需)挂载 DDI → CoreDeviceProxy 隧道 → RSD → DVT LocationSimulation，
//! 并持续保活、断线自动重连、重连后补发最后坐标。

use std::{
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
    rsd::RsdHandshake,
};
use serde::Serialize;
use tokio::sync::mpsc;

/// 保活间隔：DVT 连接断开系统即恢复真实定位，周期性重发坐标兼作心跳
const KEEPALIVE: Duration = Duration::from_secs(4);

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

/// DDI（开发者磁盘镜像）所在目录：需包含 Image.dmg / BuildManifest.plist / Image.dmg.trustcache
#[derive(Debug, Clone)]
pub struct Config {
    pub ddi_dir: Option<PathBuf>,
}

enum SessionEnd {
    Cleared,
    Shutdown,
}

/// 在独立线程（单线程 tokio runtime）中运行 worker。
/// idevice 的 RSD 连接 future 不满足多线程 spawn 的 Send/HRTB 约束，故用专属线程驱动。
pub fn spawn_worker(
    provider: Box<dyn IdeviceProvider>,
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
            rt.block_on(run_worker(provider, cfg, rx, status));
        })
        .expect("spawn worker thread")
}

pub async fn run_worker(
    provider: Box<dyn IdeviceProvider>,
    cfg: Config,
    mut rx: mpsc::UnboundedReceiver<Cmd>,
    status: SharedStatus,
) {
    let mut target: Option<(f64, f64)> = None;
    let mut backoff = Duration::from_millis(500);

    loop {
        // 没有目标坐标时，只等待指令，不占用连接
        if target.is_none() {
            match rx.recv().await {
                Some(Cmd::Set(a, b)) => target = Some((a, b)),
                Some(Cmd::Clear) => continue,
                Some(Cmd::Shutdown) | None => break,
            }
        }

        match session(&*provider, &cfg, &mut rx, &mut target, &status).await {
            Ok(SessionEnd::Cleared) => {
                backoff = Duration::from_millis(500);
                update(&status, |s| {
                    s.phase = Phase::Idle;
                    s.message = "已停止模拟，恢复真实定位".into();
                    s.lat = None;
                    s.lon = None;
                });
            }
            Ok(SessionEnd::Shutdown) => break,
            Err(e) => {
                let msg = describe(&e);
                update(&status, |s| {
                    s.phase = Phase::Reconnecting;
                    s.message = format!("{msg}，{:.1}s 后重连", backoff.as_secs_f32());
                    s.reconnects += 1;
                });
                // 退避期间仍响应指令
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

async fn run_heartbeat(mut hb: HeartbeatClient) -> Result<(), IdeviceError> {
    let mut interval = 15u64;
    loop {
        interval = hb.get_marco(interval).await? + 5;
        hb.send_polo().await?;
    }
}

async fn session(
    provider: &dyn IdeviceProvider,
    cfg: &Config,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<SessionEnd, IdeviceError> {
    update(status, |s| {
        s.phase = Phase::Connecting;
        s.message = "正在连接设备服务…".into();
    });

    // 通过无线/LocalDevVPN 连接时，必须持续回应 Marco-Polo 心跳，否则 iOS 会主动关闭服务通道
    let hb = HeartbeatClient::connect(provider).await?;
    let hb_fut = run_heartbeat(hb);
    let loc_fut = location_session(provider, cfg, rx, target, status);

    tokio::select! {
        res = loc_fut => res,
        hb_res = hb_fut => match hb_res {
            Err(e) => Err(e),
            Ok(()) => Err(IdeviceError::NoEstablishedConnection),
        }
    }
}

async fn location_session(
    provider: &dyn IdeviceProvider,
    cfg: &Config,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<SessionEnd, IdeviceError> {
    ensure_ddi(provider, cfg, status).await?;

    // iOS 17+：lockdown → CoreDeviceProxy → 软件 TCP 栈隧道 → RSD
    let proxy = CoreDeviceProxy::connect(provider).await?;
    let rsd_port = proxy.tunnel_info().server_rsd_port;
    let mut adapter = proxy.create_software_tunnel()?.to_async_handle();
    let stream = adapter.connect(rsd_port).await?;
    let mut handshake = RsdHandshake::new(stream).await?;

    let mut rs = RemoteServerClient::connect_rsd(&mut adapter, &mut handshake).await?;
    rs.read_message(0).await?;
    let mut loc = LocationSimulationClient::new(&mut rs).await?;

    let push = |loc_lat: f64, loc_lon: f64| {
        update(status, |s| {
            s.phase = Phase::Active;
            s.message = "模拟定位生效中".into();
            s.lat = Some(loc_lat);
            s.lon = Some(loc_lon);
        });
    };

    if let Some((a, b)) = *target {
        loc.set(a, b).await?;
        push(a, b);
    }

    let mut tick = tokio::time::interval(KEEPALIVE);
    tick.tick().await;
    loop {
        tokio::select! {
            c = rx.recv() => match c {
                Some(Cmd::Set(a, b)) => {
                    *target = Some((a, b));
                    loc.set(a, b).await?;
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
                    loc.set(a, b).await?;
                }
            }
        }
    }
}

/// 一次性连接并清除模拟定位（用于“上次异常退出残留”的场景）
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

/// 检查开发者磁盘镜像；未挂载且提供了 DDI 目录时自动个性化挂载
async fn ensure_ddi(
    provider: &dyn IdeviceProvider,
    cfg: &Config,
    status: &SharedStatus,
) -> Result<(), IdeviceError> {
    let mut mounter = ImageMounter::connect(provider).await?;
    if let Ok(list) = mounter.copy_devices().await
        && !list.is_empty()
    {
        return Ok(());
    }
    let Some(dir) = &cfg.ddi_dir else {
        // 交给后续连接去报错（可能已由其它工具挂载但查询失败）
        return Ok(());
    };
    update(status, |s| {
        s.phase = Phase::Mounting;
        s.message = "正在挂载开发者磁盘镜像（首次需联网向 Apple 签名）…".into();
    });

    let image = tokio::fs::read(dir.join("Image.dmg")).await?;
    let trust_cache = tokio::fs::read(dir.join("Image.dmg.trustcache")).await?;
    let manifest = tokio::fs::read(dir.join("BuildManifest.plist")).await?;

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
}

pub fn describe(e: &IdeviceError) -> String {
    let raw = format!("{e}");
    let lower = raw.to_lowercase();
    let hint = if lower.contains("refused") || lower.contains("unreachable") || lower.contains("timed out") {
        "连接不到设备服务：请确认 LocalDevVPN 已连接且已允许本地网络权限"
    } else if lower.contains("pair") || raw.contains("InvalidHostID") {
        "配对文件无效：请重新生成并导入"
    } else if raw.contains("DeveloperMode") {
        "请在 设置→隐私与安全性 中开启开发者模式"
    } else if lower.contains("sleepy") || lower.contains("heartbeat") {
        "设备心跳中断"
    } else if lower.contains("invalidservice") || lower.contains("service") {
        "开发者服务未就绪：请先在设置中下载开发者镜像 DDI"
    } else {
        "连接中断"
    };
    format!("{hint}（{raw}）")
}
