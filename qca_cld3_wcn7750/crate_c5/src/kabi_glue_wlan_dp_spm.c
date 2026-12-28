/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_spm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_spm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_stc.h"

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_sched_clock(void) {
    return (qdf_sched_clock)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_indicate_rx_flow_add(struct wlan_dp_psoc_context * __kf_p0) {
    (wlan_dp_indicate_rx_flow_add)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_ip_proto_to_stc_proto(uint16_t __kf_p0) {
    return (wlan_dp_ip_proto_to_stc_proto)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_check_n_track_tx_flow_features(struct wlan_dp_psoc_context * __kf_p0, qdf_nbuf_t __kf_p1, uint32_t __kf_p2, uint16_t __kf_p3, uint8_t __kf_p4, uint16_t __kf_p5, uint32_t __kf_p6) {
    return (wlan_dp_stc_check_n_track_tx_flow_features)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_tx_flow_retire_ind(struct wlan_dp_psoc_context * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (wlan_dp_stc_tx_flow_retire_ind)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_dp_spm | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
