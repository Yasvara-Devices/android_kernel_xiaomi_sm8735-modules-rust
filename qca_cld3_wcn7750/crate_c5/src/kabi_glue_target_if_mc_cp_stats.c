/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::target_if_mc_cp_stats */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cp_stats/inc/target_if_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_host_get_peer_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, struct cdp_peer_stats * __kf_p3) {
    return (cdp_host_get_peer_stats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_pdev_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum cdp_pdev_param_type __kf_p2, cdp_config_param_type __kf_p3) {
    return (cdp_txrx_set_pdev_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct wlan_lmac_if_cp_stats_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c5_target_if_cp_stats_get_rx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_cp_stats_get_rx_ops)(__kf_p0);
}

/* TU target_if_mc_cp_stats | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
