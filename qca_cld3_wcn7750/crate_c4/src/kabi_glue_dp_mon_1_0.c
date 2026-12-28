/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_mon_1.0 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon_filter.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_1.0.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_mon_1.0.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_mon_filter_1.0.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt_ppdu_stats.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4___qdf_bitmap_empty(unsigned long * __kf_p0, unsigned long __kf_p1) {
    return (__qdf_bitmap_empty)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4___qdf_clear_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4___qdf_set_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_set_bit)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_config_debug_sniffer(struct dp_pdev * __kf_p0, int __kf_p1) {
    return (dp_config_debug_sniffer)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_invalid_peer_update_pdev_stats(struct dp_pdev * __kf_p0) {
    (dp_mon_invalid_peer_update_pdev_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_mac_filter_set(uint32_t * __kf_p0, struct htt_rx_ring_tlv_filter * __kf_p1) {
    (dp_mon_mac_filter_set)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_pdev_params_rssi_dbm_conv(struct cdp_soc_t * __kf_p0, struct cdp_rssi_db2dbm_param_dp * __kf_p1) {
    return (dp_mon_pdev_params_rssi_dbm_conv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_attach(struct dp_peer * __kf_p0) {
    return (dp_mon_peer_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_get_stats(struct dp_peer * __kf_p0, void * __kf_p1, enum cdp_stat_update_type __kf_p2) {
    (dp_mon_peer_get_stats)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_get_stats_param(struct dp_peer * __kf_p0, enum cdp_peer_stats_type __kf_p1, cdp_peer_stats_param_t * __kf_p2) {
    return (dp_mon_peer_get_stats_param)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_reset_stats(struct dp_peer * __kf_p0) {
    (dp_mon_peer_reset_stats)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_set_advance_monitor_filter(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1, struct cdp_monitor_filter * __kf_p2) {
    return (dp_pdev_set_advance_monitor_filter)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_tid_queue_cleanup(struct dp_peer * __kf_p0) {
    (dp_peer_tid_queue_cleanup)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_tid_queue_init(struct dp_peer * __kf_p0) {
    (dp_peer_tid_queue_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_update_80211_hdr(struct dp_vdev * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_peer_update_80211_hdr)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_batch_threshold_irq_enabled(hal_ring_handle_t __kf_p0) {
    return (hal_srng_batch_threshold_irq_enabled)(__kf_p0);
}

/* TU dp_mon_1.0 | 16 static-inline wrappers | 0 asm helpers | tracepoints=false */
