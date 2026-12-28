#ifndef VLOC_H
#define VLOC_H

#include <stdint.h>

/// 启动 RPPairing 引擎（iOS 17.4~27+ LocalDevVPN 主通道）。
/// ports_csv 为 Bonjour 扫描得到的候选端口（逗号分隔）；host 为 NULL 时默认 "10.7.0.1"。
/// 返回 0 成功，-1 参数错误
int32_t vloc_start_rp(const char *pairing_path, const char *host, const char *ports_csv, const char *ddi_dir);

/// 启动经典 Lockdown 引擎（兼容回退）。返回 0 成功，-1 参数错误，-2 配对文件无效
int32_t vloc_start(const char *pairing_path, const char *host, const char *ddi_dir);

/// 设置模拟坐标；is_gcj != 0 表示 GCJ-02（中国区地图坐标），内部转为 WGS-84
int32_t vloc_set(double lat, double lon, int32_t is_gcj);

/// 停止模拟，恢复真实定位
int32_t vloc_clear(void);

/// 关闭引擎
void vloc_stop(void);

/// JSON 状态：{"phase":"idle|connecting|mounting|active|reconnecting|error","message":"...","lat":..,"lon":..,"reconnects":n}
/// 需用 vloc_free_string 释放
char *vloc_status_json(void);
void vloc_free_string(char *s);

/// 校验配对文件：1 = RPPairing 有效，0 = 旧 Lockdown 有效，-2 = 无效/不存在
int32_t vloc_check_pairing(const char *path);

#endif
