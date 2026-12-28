/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_mon */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_handle_tx_capture(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, qdf_nbuf_t __kf_p2) {
    (dp_handle_tx_capture)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_pf_tag_to_buf_headroom(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1) {
    (dp_rx_mon_update_pf_tag_to_buf_headroom)(__kf_p0, __kf_p1);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_alloc_no_recycler_fl(size_t __kf_p0, int __kf_p1, int __kf_p2, const char * __kf_p3, uint32_t __kf_p4) {
    return (qdf_nbuf_alloc_no_recycler_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

qdf_frag_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_frag_addr(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    return (qdf_nbuf_get_frag_addr)(__kf_p0, __kf_p1);
}

/* TU dp_rx_mon | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
