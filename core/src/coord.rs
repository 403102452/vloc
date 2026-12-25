//! GCJ-02 (中国国测局坐标，高德/Apple 中国区地图) ⇄ WGS-84 (GPS 原始坐标) 转换。
//! 模拟定位注入的是 WGS-84；地图上点选得到的是 GCJ-02，必须转换，否则偏移数百米。

use std::f64::consts::PI;

const A: f64 = 6378245.0;
const EE: f64 = 0.006_693_421_622_965_943;

pub fn out_of_china(lat: f64, lon: f64) -> bool {
    !(73.66..=135.05).contains(&lon) || !(3.86..=53.55).contains(&lat)
}

fn transform_lat(x: f64, y: f64) -> f64 {
    let mut r = -100.0 + 2.0 * x + 3.0 * y + 0.2 * y * y + 0.1 * x * y + 0.2 * x.abs().sqrt();
    r += (20.0 * (6.0 * x * PI).sin() + 20.0 * (2.0 * x * PI).sin()) * 2.0 / 3.0;
    r += (20.0 * (y * PI).sin() + 40.0 * (y / 3.0 * PI).sin()) * 2.0 / 3.0;
    r += (160.0 * (y / 12.0 * PI).sin() + 320.0 * (y * PI / 30.0).sin()) * 2.0 / 3.0;
    r
}

fn transform_lon(x: f64, y: f64) -> f64 {
    let mut r = 300.0 + x + 2.0 * y + 0.1 * x * x + 0.1 * x * y + 0.1 * x.abs().sqrt();
    r += (20.0 * (6.0 * x * PI).sin() + 20.0 * (2.0 * x * PI).sin()) * 2.0 / 3.0;
    r += (20.0 * (x * PI).sin() + 40.0 * (x / 3.0 * PI).sin()) * 2.0 / 3.0;
    r += (150.0 * (x / 12.0 * PI).sin() + 300.0 * (x / 30.0 * PI).sin()) * 2.0 / 3.0;
    r
}

fn delta(lat: f64, lon: f64) -> (f64, f64) {
    let dlat = transform_lat(lon - 105.0, lat - 35.0);
    let dlon = transform_lon(lon - 105.0, lat - 35.0);
    let radlat = lat / 180.0 * PI;
    let magic = 1.0 - EE * radlat.sin().powi(2);
    let sqrt_magic = magic.sqrt();
    let dlat = (dlat * 180.0) / ((A * (1.0 - EE)) / (magic * sqrt_magic) * PI);
    let dlon = (dlon * 180.0) / (A / sqrt_magic * radlat.cos() * PI);
    (dlat, dlon)
}

pub fn wgs_to_gcj(lat: f64, lon: f64) -> (f64, f64) {
    if out_of_china(lat, lon) {
        return (lat, lon);
    }
    let (dlat, dlon) = delta(lat, lon);
    (lat + dlat, lon + dlon)
}

/// 迭代反解，精度 < 1e-7 度（约 1cm）
pub fn gcj_to_wgs(lat: f64, lon: f64) -> (f64, f64) {
    if out_of_china(lat, lon) {
        return (lat, lon);
    }
    let (mut wlat, mut wlon) = (lat, lon);
    for _ in 0..30 {
        let (glat, glon) = wgs_to_gcj(wlat, wlon);
        let (elat, elon) = (glat - lat, glon - lon);
        if elat.abs() < 1e-9 && elon.abs() < 1e-9 {
            break;
        }
        wlat -= elat;
        wlon -= elon;
    }
    (wlat, wlon)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let (lat, lon) = (39.908722, 116.397499);
        let (wl, wo) = gcj_to_wgs(lat, lon);
        let (gl, go) = wgs_to_gcj(wl, wo);
        assert!((gl - lat).abs() < 1e-7 && (go - lon).abs() < 1e-7);
        assert!((wl - lat).abs() > 1e-4); // 确实有偏移
    }
}
