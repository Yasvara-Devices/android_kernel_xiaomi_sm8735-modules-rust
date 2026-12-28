/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_cp_stats_obj_mgr_handler */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_obj_mgr_handler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_ol_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cp_stats/inc/target_if_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

struct cp_stats_context * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_ctx_get_from_pdev(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_cp_stats_ctx_get_from_pdev)(__kf_p0);
}

struct cp_stats_context * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_ctx_get_from_peer(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_cp_stats_ctx_get_from_peer)(__kf_p0);
}

struct cp_stats_context * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_ctx_get_from_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_cp_stats_ctx_get_from_vdev)(__kf_p0);
}

WLAN_DEV_TYPE __kabi_wrap_qca_cld3_wcn7750_c5_wlan_objmgr_psoc_get_dev_type(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_objmgr_psoc_get_dev_type)(__kf_p0);
}

/* TU wlan_cp_stats_obj_mgr_handler | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
