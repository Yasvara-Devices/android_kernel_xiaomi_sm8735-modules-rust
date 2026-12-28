/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_stats */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_nbuf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt_ppdu_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_peer_hw_link_id(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1) {
    return (dp_get_peer_hw_link_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_print_pdev_tx_capture_stats(struct dp_pdev * __kf_p0) {
    (dp_monitor_print_pdev_tx_capture_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_print_tx_stats(struct dp_pdev * __kf_p0) {
    (dp_monitor_print_tx_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_iterate_peer_lock_safe(struct dp_pdev * __kf_p0, void (*__kf_p1)(struct dp_soc *, struct dp_peer *, void *), void * __kf_p2, enum dp_mod_id __kf_p3) {
    (dp_pdev_iterate_peer_lock_safe)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_print_txmon_ring_stat_from_hal(struct dp_pdev * __kf_p0) {
    (dp_print_txmon_ring_stat_from_hal)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_ring_usage(hal_ring_handle_t __kf_p0, enum hal_ring_type __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3) {
    return (hal_get_ring_usage)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU dp_stats | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
