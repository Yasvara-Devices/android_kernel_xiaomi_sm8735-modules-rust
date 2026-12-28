/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_stc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_stc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_prealloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_get_peer_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, enum cdp_peer_param_type __kf_p3, cdp_config_param_type * __kf_p4) {
    return (cdp_txrx_get_peer_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_fisa_rx_add_tcp_flow_to_fst(struct wlan_dp_psoc_context * __kf_p0) {
    (dp_fisa_rx_add_tcp_flow_to_fst)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_dp_stc_get_timestamp(void) {
    return (dp_stc_get_timestamp)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_sync_cancel(qdf_timer_t * __kf_p0) {
    return (qdf_timer_sync_cancel)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_cfg_is_stc_enabled(struct wlan_dp_psoc_cfg * __kf_p0) {
    return (wlan_dp_cfg_is_stc_enabled)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_fisa_get_flow_tuple_hash(struct dp_fisa_rx_sw_ft * __kf_p0) {
    return (wlan_dp_fisa_get_flow_tuple_hash)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_get_flow_hash(struct wlan_dp_psoc_context * __kf_p0, struct flow_info * __kf_p1) {
    return (wlan_dp_get_flow_hash)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_dec_traffic_type(struct wlan_dp_stc_peer_traffic_context * __kf_p0, enum qca_traffic_type __kf_p1) {
    (wlan_dp_stc_dec_traffic_type)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_inc_traffic_type(struct wlan_dp_stc_peer_traffic_context * __kf_p0, enum qca_traffic_type __kf_p1) {
    (wlan_dp_stc_inc_traffic_type)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_populate_flow_tuple(struct flow_info * __kf_p0, struct cdp_rx_flow_tuple_info * __kf_p1) {
    (wlan_dp_stc_populate_flow_tuple)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_stc | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
