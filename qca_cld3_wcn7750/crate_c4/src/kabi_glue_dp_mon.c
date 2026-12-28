/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_mon */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon_filter.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt_ppdu_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_cal_client_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_mon_1.0.h"

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_deliver_mgmt_frm(struct dp_pdev * __kf_p0, qdf_nbuf_t __kf_p1) {
    (dp_deliver_mgmt_frm)(__kf_p0, __kf_p1);
}

struct dp_mon_mac * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mon_mac(struct dp_pdev * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_mon_mac)(__kf_p0, __kf_p1);
}

struct cdp_mon_ops * __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_cdp_ops_get(struct dp_soc * __kf_p0) {
    return (dp_mon_cdp_ops_get)(__kf_p0);
}

struct dp_mon_ops * __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_ops_get(struct dp_soc * __kf_p0) {
    return (dp_mon_ops_get)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_ops_register_cmn_2_0(struct dp_mon_soc * __kf_p0) {
    (dp_mon_ops_register_cmn_2_0)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_ops_register_tx_2_0(struct dp_mon_soc * __kf_p0) {
    (dp_mon_ops_register_tx_2_0)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_pdev_filter_init(struct dp_mon_pdev * __kf_p0) {
    (dp_mon_pdev_filter_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_register_feature_ops(struct dp_soc * __kf_p0) {
    (dp_mon_register_feature_ops)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_print_advanced_stats(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1) {
    (dp_mon_rx_print_advanced_stats)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_set_local_pkt_capture_running(struct dp_mon_pdev * __kf_p0, bool __kf_p1) {
    return (dp_mon_set_local_pkt_capture_running)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_lite_mon_disable_rx(struct dp_pdev * __kf_p0) {
    (dp_monitor_lite_mon_disable_rx)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_lite_mon_is_rx_adv_filter_enable(struct dp_pdev * __kf_p0) {
    return (dp_monitor_lite_mon_is_rx_adv_filter_enable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_stop(struct dp_soc * __kf_p0, enum cdp_mon_reap_source __kf_p1) {
    return (dp_monitor_reap_timer_stop)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_attach(struct dp_soc * __kf_p0) {
    (dp_monitor_soc_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_detach(struct dp_soc * __kf_p0) {
    (dp_monitor_soc_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_ppdu_stats_attach(struct dp_pdev * __kf_p0) {
    (dp_monitor_tx_ppdu_stats_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_ppdu_stats_detach(struct dp_pdev * __kf_p0) {
    (dp_monitor_tx_ppdu_stats_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_timer_deinit(struct dp_soc * __kf_p0) {
    (dp_monitor_vdev_timer_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pkt_log_init(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1, void * __kf_p2) {
    (dp_pkt_log_init)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pktlogmod_exit(struct dp_pdev * __kf_p0) {
    (dp_pktlogmod_exit)(__kf_p0);
}

struct dp_rx_desc * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_va_mon_status(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_cookie_2_va_mon_status)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_phy_ppdu_id_size(hal_soc_handle_t __kf_p0) {
    return (hal_rx_get_phy_ppdu_id_size)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_hw_desc_get_ppduid_get(hal_soc_handle_t __kf_p0, void * __kf_p1, void * __kf_p2) {
    return (hal_rx_hw_desc_get_ppduid_get)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_sw_mon_desc_info_get(struct hal_soc * __kf_p0, hal_ring_desc_t __kf_p1, hal_rx_mon_desc_info_t __kf_p2) {
    (hal_rx_sw_mon_desc_info_get)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_peek_n_get_next(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_peek_n_get_next)(__kf_p0, __kf_p1);
}

/* TU dp_mon | 25 static-inline wrappers | 0 asm helpers | tracepoints=false */
