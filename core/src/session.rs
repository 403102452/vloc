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
/// 单步网络握手超时（防止连不可达 IP 时内核挂起 75 秒）
const STEP_TIMEOUT: Duration = Duration::from_secs(10);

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

/// DDI（开发者磁盘镜像）所在目录：需包含 Image.dmg / BuildManifest.plist / Image.dmg.trustcache
#[derive(Debug, Clone)]
pub struct Config {
    pub ddi_dir: Option<PathBuf>,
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
    let mut backoff = Duration::from_secs(1);

    loop {
        if target.is_none() {
            match rx.recv().await {
                Some(Cmd::Set(a, b)) => target = Some((a, b)),
                Some(Cmd::Clear) => continue,
                Some(Cmd::Shutdown) | None => break,
            }
        }

        match session(&*provider, &cfg, &mut rx, &mut target, &status).await {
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

/// 带超时且可被 Clear/Shutdown 秒级取消的单步执行器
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
                detail: "连接超时：请确认 LocalDevVPN 已连接且已开启本 App 的“本地网络”权限".into(),
            }),
            c = rx.recv() => match c {
                Some(Cmd::Set(a, b)) => *target = Some((a, b)),
                Some(Cmd::Clear) => return Err(StepErr::Cleared),
                Some(Cmd::Shutdown) | None => return Err(StepErr::Shutdown),
            }
        }
    }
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
) -> Result<SessionEnd, StepErr> {
    step_msg(status, Phase::Connecting, "1/5 正在连接设备心跳（10.7.0.1）…");
    let hb = run_step("1/5 心跳", STEP_TIMEOUT, rx, target, HeartbeatClient::connect(provider)).await?;

    let hb_fut = run_heartbeat(hb);
    let loc_fut = location_session(provider, cfg, rx, target, status);

    tokio::select! {
        res = loc_fut => res,
        hb_res = hb_fut => match hb_res {
            Err(e) => Err(StepErr::Failed { step: "心跳", detail: describe(&e) }),
            Ok(()) => Err(StepErr::Failed { step: "心跳", detail: "心跳通道关闭".into() }),
        }
    }
}

async fn location_session(
    provider: &dyn IdeviceProvider,
    cfg: &Config,
    rx: &mut mpsc::UnboundedReceiver<Cmd>,
    target: &mut Option<(f64, f64)>,
    status: &SharedStatus,
) -> Result<SessionEnd, StepErr> {
    step_msg(status, Phase::Connecting, "2/5 检查开发者镜像…");
    ensure_ddi(provider, cfg, rx, target, status).await?;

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

    step_msg(status, Phase::Connecting, "5/5 打开定位模拟通道…");
    let mut rs = run_step(
        "5/5 DVT连接",
        STEP_TIMEOUT,
        rx,
        target,
        RemoteServerClient::connect_rsd(&mut adapter, &mut handshake),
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
    step_msg(status, Phase::Mounting, "正在挂载开发者磁盘镜像（首次需联网向 Apple 签名）…");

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

pub fn describe(e: &IdeviceError) -> String {
    let raw = format!("{e}");
    let lower = raw.to_lowercase();
    let hint = if lower.contains("refused") || lower.contains("unreachable") || lower.contains("timed out") {
        "连不上 10.7.0.1：请确认 LocalDevVPN 已连接且开启“本地网络”权限"
    } else if lower.contains("pair") || raw.contains("InvalidHostID") {
        "配对文件无效：请重新导入"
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
