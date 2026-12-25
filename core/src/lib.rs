//! vloc_core：Rust 核心 + C ABI，供 iOS(Swift) 调用。
//!
//! 生命周期：vloc_start → vloc_set*/vloc_clear → vloc_stop

pub mod coord;
pub mod session;

use std::{
    ffi::{CStr, CString, c_char},
    net::IpAddr,
    path::PathBuf,
    str::FromStr,
    sync::{Arc, Mutex, OnceLock},
};

use idevice::{pairing_file::PairingFile, provider::TcpProvider};
use session::{Cmd, Config, SharedStatus, Status};
use tokio::sync::mpsc;

pub use session::{run_worker, spawn_worker};

struct Engine {
    tx: mpsc::UnboundedSender<Cmd>,
    status: SharedStatus,
}

fn engine() -> &'static Mutex<Option<Engine>> {
    static E: OnceLock<Mutex<Option<Engine>>> = OnceLock::new();
    E.get_or_init(|| Mutex::new(None))
}

unsafe fn cstr<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(p) }.to_str().ok().filter(|s| !s.is_empty())
}

/// 启动引擎。
/// - `pairing_path`：配对文件路径（必填）
/// - `host`：设备地址，LocalDevVPN 下为 "10.7.0.1"（可为 NULL 使用默认）
/// - `ddi_dir`：DDI 目录（可为 NULL，表示不自动挂载）
///
/// 返回 0 成功；-1 参数错误；-2 配对文件无效
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vloc_start(
    pairing_path: *const c_char,
    host: *const c_char,
    ddi_dir: *const c_char,
) -> i32 {
    let Some(pp) = (unsafe { cstr(pairing_path) }) else { return -1 };
    let host = unsafe { cstr(host) }.unwrap_or("10.7.0.1");
    let Ok(addr) = IpAddr::from_str(host) else { return -1 };
    let Ok(pairing_file) = PairingFile::read_from_file(pp) else { return -2 };
    let ddi_dir = unsafe { cstr(ddi_dir) }.map(PathBuf::from);

    vloc_stop();

    let provider = Box::new(TcpProvider {
        addr,
        scope_id: None,
        pairing_file,
        label: "vloc".into(),
    });
    let (tx, rx) = mpsc::unbounded_channel();
    let status: SharedStatus = Arc::new(Mutex::new(Status::default()));
    session::spawn_worker(provider, Config { ddi_dir }, rx, status.clone());
    *engine().lock().unwrap() = Some(Engine { tx, status });
    0
}

fn send(cmd: Cmd) -> i32 {
    match engine().lock().unwrap().as_ref() {
        Some(e) if e.tx.send(cmd).is_ok() => 0,
        _ => -3,
    }
}

/// 设置模拟坐标。`is_gcj != 0` 时输入视为 GCJ-02（中国区地图坐标），内部自动转 WGS-84。
#[unsafe(no_mangle)]
pub extern "C" fn vloc_set(lat: f64, lon: f64, is_gcj: i32) -> i32 {
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return -1;
    }
    let (lat, lon) = if is_gcj != 0 { coord::gcj_to_wgs(lat, lon) } else { (lat, lon) };
    send(Cmd::Set(lat, lon))
}

/// 停止模拟，恢复真实定位（引擎保持运行）
#[unsafe(no_mangle)]
pub extern "C" fn vloc_clear() -> i32 {
    send(Cmd::Clear)
}

/// 关闭引擎（会先清除模拟定位）
#[unsafe(no_mangle)]
pub extern "C" fn vloc_stop() {
    if let Some(e) = engine().lock().unwrap().take() {
        let _ = e.tx.send(Cmd::Shutdown);
    }
}

/// 返回 JSON 状态字符串，调用方需用 vloc_free_string 释放
#[unsafe(no_mangle)]
pub extern "C" fn vloc_status_json() -> *mut c_char {
    let st = engine()
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|e| e.status.lock().ok().map(|s| s.clone()))
        .unwrap_or_default();
    let json = serde_json::to_string(&st).unwrap_or_else(|_| "{}".into());
    CString::new(json).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vloc_free_string(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

/// 校验配对文件是否可解析：0 有效，-2 无效
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vloc_check_pairing(path: *const c_char) -> i32 {
    match unsafe { cstr(path) } {
        Some(p) if PairingFile::read_from_file(p).is_ok() => 0,
        _ => -2,
    }
}
