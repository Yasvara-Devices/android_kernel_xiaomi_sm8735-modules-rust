/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_dfs_ucfg_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_init_deinit_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_zero_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_partial_offload_radar.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_process_radar_found_ind.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_override_cac_timeout(struct wlan_dfs * __kf_p0, int * __kf_p1) {
    return (dfs_get_override_cac_timeout)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_override_precac_timeout(struct wlan_dfs * __kf_p0, int * __kf_p1) {
    return (dfs_get_override_precac_timeout)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_agile_precac_enabled(struct wlan_dfs * __kf_p0) {
    return (dfs_is_agile_precac_enabled)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_override_cac_timeout(struct wlan_dfs * __kf_p0, int __kf_p1) {
    return (dfs_override_cac_timeout)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_override_precac_timeout(struct wlan_dfs * __kf_p0, int __kf_p1) {
    return (dfs_override_precac_timeout)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_set_precac_enable(struct wlan_dfs * __kf_p0, bool __kf_p1) {
    (dfs_set_precac_enable)(__kf_p0, __kf_p1);
}

/* TU wlan_dfs_ucfg_api | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
