/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_ucfg_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_bus_bandwidth.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_periodic_sta_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_net_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_prealloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_public_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_lapb_flow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_haps.h"

void __kabi_wrap_qca_cld3_wcn7750_c5___qdf_clear_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5___qdf_set_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_set_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5___qdf_test_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    return (__qdf_test_bit)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_host_get_per_link_peer_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, struct cdp_peer_stats * __kf_p3, enum cdp_peer_type __kf_p4, uint8_t __kf_p5) {
    return (cdp_host_get_per_link_peer_stats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_cdp_host_get_vdev_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_vdev_stats * __kf_p2, bool __kf_p3) {
    return (cdp_host_get_vdev_stats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_register_rx_mic_error_ind_handler(ol_txrx_soc_handle __kf_p0, void (*__kf_p1)(struct cdp_ctrl_objmgr_psoc *, unsigned char, struct cdp_rx_mic_err_info *)) {
    (cdp_register_rx_mic_error_ind_handler)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_tx_pause(ol_txrx_soc_handle __kf_p0, bool __kf_p1) {
    (cdp_set_tx_pause)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_update_config_parameters(ol_txrx_soc_handle __kf_p0, struct cdp_config_params * __kf_p1) {
    return (cdp_update_config_parameters)(__kf_p0, __kf_p1);
}

struct cdp_vdev * __kabi_wrap_qca_cld3_wcn7750_c5_cdp_vdev_register(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, ol_osif_vdev_handle __kf_p2, struct ol_txrx_ops * __kf_p3) {
    return (cdp_vdev_register)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cds_set_rx_thread_cpu_mask(uint8_t __kf_p0) {
    (cds_set_rx_thread_cpu_mask)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cds_set_rx_thread_ul_cpu_mask(uint8_t __kf_p0) {
    (cds_set_rx_thread_ul_cpu_mask)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_add_latency_critical_client(struct wlan_objmgr_vdev * __kf_p0, enum qca_wlan_802_11_mode __kf_p1) {
    (dp_add_latency_critical_client)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_clear_haps_stats(struct wlan_objmgr_psoc * __kf_p0) {
    (dp_clear_haps_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_clear_net_dev_stats(struct wlan_dp_intf * __kf_p0) {
    (dp_clear_net_dev_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_del_latency_critical_client(struct wlan_objmgr_vdev * __kf_p0, enum qca_wlan_802_11_mode __kf_p1) {
    (dp_del_latency_critical_client)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_arp_request_ctx(struct wlan_objmgr_psoc * __kf_p0) {
    return (dp_get_arp_request_ctx)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_bus_bw_high_threshold(struct wlan_dp_psoc_context * __kf_p0) {
    return (dp_get_bus_bw_high_threshold)(__kf_p0);
}

enum pld_bus_width_type __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_current_throughput_level(struct wlan_dp_psoc_context * __kf_p0) {
    return (dp_get_current_throughput_level)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_net_dev_stats(struct wlan_dp_intf * __kf_p0, qdf_net_dev_stats * __kf_p1) {
    (dp_get_net_dev_stats)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_haps_init(struct wlan_objmgr_psoc * __kf_p0) {
    (dp_haps_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_haps_set_fail_safe_timeout(struct wlan_dp_intf * __kf_p0, bool __kf_p1, uint16_t __kf_p2) {
    (dp_haps_set_fail_safe_timeout)(__kf_p0, __kf_p1, __kf_p2);
}

struct wlan_dp_psoc_sb_ops * __kabi_wrap_qca_cld3_wcn7750_c5_dp_intf_get_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (dp_intf_get_tx_ops)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_dp_is_fisa_in_cmem(struct wlan_dp_psoc_context * __kf_p0) {
    return (dp_is_fisa_in_cmem)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_lro_set_reset(struct wlan_dp_intf * __kf_p0, uint8_t __kf_p1) {
    return (dp_lro_set_reset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_init(struct wlan_dp_intf * __kf_p0) {
    (dp_periodic_sta_stats_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_mutex_create(struct wlan_dp_intf * __kf_p0) {
    (dp_periodic_sta_stats_mutex_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_mutex_destroy(struct wlan_dp_intf * __kf_p0) {
    (dp_periodic_sta_stats_mutex_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_start(struct wlan_objmgr_vdev * __kf_p0) {
    (dp_periodic_sta_stats_start)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_stop(struct wlan_objmgr_vdev * __kf_p0) {
    (dp_periodic_sta_stats_stop)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_print_haps_stats(struct wlan_objmgr_psoc * __kf_p0) {
    return (dp_print_haps_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_set_current_throughput_level(struct wlan_objmgr_psoc * __kf_p0, enum pld_bus_width_type __kf_p1) {
    (dp_set_current_throughput_level)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_set_high_bus_bw_request(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    (dp_set_high_bus_bw_request)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_softap_hlp_deinit(struct wlan_dp_intf * __kf_p0) {
    (dp_softap_hlp_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_softap_hlp_init(struct wlan_dp_intf * __kf_p0) {
    (dp_softap_hlp_init)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_start_xmit_passthru(struct wlan_dp_link * __kf_p0, qdf_nbuf_t __kf_p1) {
    return (dp_start_xmit_passthru)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_ext_dump_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (dp_txrx_ext_dump_stats)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_flush_pkts_by_vdev_id(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (dp_txrx_flush_pkts_by_vdev_id)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_resume(ol_txrx_soc_handle __kf_p0) {
    return (dp_txrx_resume)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_set_cpu_mask(ol_txrx_soc_handle __kf_p0, qdf_cpu_mask * __kf_p1) {
    return (dp_txrx_set_cpu_mask)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_suspend(ol_txrx_soc_handle __kf_p0) {
    return (dp_txrx_suspend)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_dec(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_inc(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_inc)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_cpu(void) {
    return (qdf_get_cpu)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_rx_bytes(qdf_net_dev_stats * __kf_p0, uint32_t __kf_p1) {
    (qdf_net_stats_add_rx_bytes)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_rx_pkts(qdf_net_dev_stats * __kf_p0, uint32_t __kf_p1) {
    (qdf_net_stats_add_rx_pkts)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_reg_rps_enable_cb(struct wlan_objmgr_pdev * __kf_p0, void (*__kf_p1)(unsigned char, _Bool)) {
    (ucfg_ipa_reg_rps_enable_cb)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_cfg_is_rx_fisa_enabled(struct wlan_dp_psoc_cfg * __kf_p0) {
    return (wlan_dp_cfg_is_rx_fisa_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_fb_enabled(struct wlan_dp_psoc_context * __kf_p0) {
    return (wlan_dp_fb_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_ml_mon_supported(void) {
    return (wlan_dp_ml_mon_supported)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_rx_is_latency_sensitive_reo_enabled(void) {
    return (wlan_dp_rx_is_latency_sensitive_reo_enabled)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wlan_mlo_mgr_register_link_switch_notifier(enum wlan_umac_comp_id __kf_p0, QDF_STATUS (*__kf_p1)(struct wlan_objmgr_vdev *, struct wlan_mlo_link_switch_req *, enum wlan_mlo_link_switch_notify_reason)) {
    return (wlan_mlo_mgr_register_link_switch_notifier)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wlan_mlo_mgr_unregister_link_switch_notifier(enum wlan_umac_comp_id __kf_p0) {
    return (wlan_mlo_mgr_unregister_link_switch_notifier)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wlan_pkt_capture_register_callbacks(struct wlan_objmgr_vdev * __kf_p0, QDF_STATUS (*__kf_p1)(void *, struct sk_buff *), void * __kf_p2) {
    return (wlan_pkt_capture_register_callbacks)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_dp_ucfg_api | 53 static-inline wrappers | 0 asm helpers | tracepoints=false */
