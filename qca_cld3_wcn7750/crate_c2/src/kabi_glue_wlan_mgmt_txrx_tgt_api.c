/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mgmt_txrx_tgt_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_param.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/core/src/wlan_mgmt_txrx_main_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_rx_reo_tgt_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2___qdf_trace_noop_ret(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    return (__qdf_trace_noop_ret)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_free_mgmt_rx_event_params(struct mgmt_rx_event_params * __kf_p0) {
    (free_mgmt_rx_event_params)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_do_div(uint64_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_do_div)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_tgt_mgmt_rx_reo_frame_handler(struct wlan_objmgr_pdev * __kf_p0, qdf_nbuf_t __kf_p1, struct mgmt_rx_event_params * __kf_p2) {
    return (tgt_mgmt_rx_reo_frame_handler)(__kf_p0, __kf_p1, __kf_p2);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_max_beacon_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_max_beacon_count)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_max_beacon_limit(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_max_beacon_limit)(__kf_p0);
}

struct wlan_lmac_if_mgmt_txrx_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_mgmt_txrx_txops(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_mgmt_txrx_txops)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_wlan_beacon_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_wlan_beacon_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_dropped_beacon_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_incr_dropped_beacon_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_wlan_beacon_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_incr_wlan_beacon_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_set_wlan_beacon_count(struct wlan_objmgr_pdev * __kf_p0, uint64_t __kf_p1) {
    (wlan_pdev_set_wlan_beacon_count)(__kf_p0, __kf_p1);
}

struct wlan_lmac_if_mgmt_txrx_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_mgmt_txrx_txops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_mgmt_txrx_txops)(__kf_p0);
}

/* TU wlan_mgmt_txrx_tgt_api | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
