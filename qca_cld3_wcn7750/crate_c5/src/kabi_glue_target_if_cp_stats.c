/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::target_if_cp_stats */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cp_stats/inc/target_if_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_defs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_comp_handler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/sap/ll_sap/inc/target_if_ll_sap.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_peer_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, enum cdp_peer_param_type __kf_p3, cdp_config_param_type __kf_p4) {
    return (cdp_txrx_set_peer_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_dp_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_dp_handle)(__kf_p0);
}

/* TU target_if_cp_stats | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
