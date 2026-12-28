/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rings_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lro.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rings.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/cmn_dp_api/dp_ratetable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt_ppdu_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wlan_module_ids.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_passthru_ampdu_support(struct dp_soc * __kf_p0) {
    return (dp_get_passthru_ampdu_support)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_ring_resource_setup(struct dp_soc * __kf_p0) {
    return (dp_ipa_ring_resource_setup)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_uc_attach(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1) {
    return (dp_ipa_uc_attach)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_uc_detach(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1) {
    return (dp_ipa_uc_detach)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_is_mon_mask_valid(struct dp_soc * __kf_p0, struct dp_intr * __kf_p1) {
    return (dp_is_mon_mask_valid)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_vdev_timer_running(struct dp_soc * __kf_p0) {
    return (dp_monitor_is_vdev_timer_running)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tx_init(struct dp_pdev * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_monitor_peer_tx_init)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_cfg_init(struct dp_soc * __kf_p0) {
    return (dp_monitor_soc_cfg_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_deinit(struct dp_soc * __kf_p0) {
    (dp_monitor_soc_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_init(struct dp_soc * __kf_p0) {
    (dp_monitor_soc_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mec_spinlock_create(struct dp_soc * __kf_p0) {
    (dp_peer_mec_spinlock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mec_spinlock_destroy(struct dp_soc * __kf_p0) {
    (dp_peer_mec_spinlock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mlo_setup_err_assert(void) {
    (dp_peer_mlo_setup_err_assert)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_ppdu_delayed_ba_init(struct dp_peer * __kf_p0) {
    (dp_peer_ppdu_delayed_ba_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_deinit(struct dp_soc * __kf_p0) {
    (dp_peer_unmap_track_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_init(struct dp_soc * __kf_p0) {
    (dp_peer_unmap_track_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_sg_list_deinit(struct dp_soc * __kf_p0) {
    (dp_rx_wbm_sg_list_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_set_max_page_size(struct qdf_mem_multi_page_t * __kf_p0, uint32_t __kf_p1) {
    (dp_set_max_page_size)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_skip_msi_cfg(struct dp_soc * __kf_p0, int __kf_p1) {
    return (dp_skip_msi_cfg)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_get_mon_mask_for_interrupt_mode(struct dp_soc * __kf_p0, int __kf_p1) {
    return (dp_soc_get_mon_mask_for_interrupt_mode)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_peer_unmap_track_cookie_init(struct dp_soc * __kf_p0) {
    (dp_soc_peer_unmap_track_cookie_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_sawf_deinit(struct dp_soc * __kf_p0) {
    (dp_soc_sawf_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_sawf_init(struct dp_soc * __kf_p0) {
    (dp_soc_sawf_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_umac_reset_trigger_pre_reset_notify_cb(struct dp_soc * __kf_p0) {
    (dp_umac_reset_trigger_pre_reset_notify_cb)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_compute_reo_remap_ix0(hal_soc_handle_t __kf_p0, uint32_t * __kf_p1) {
    (hal_compute_reo_remap_ix0)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_compute_reo_remap_ix2_ix3(hal_soc_handle_t __kf_p0, uint32_t * __kf_p1, uint32_t __kf_p2, uint32_t * __kf_p3, uint32_t * __kf_p4) {
    (hal_compute_reo_remap_ix2_ix3)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_ba_aging_timeout(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint32_t * __kf_p2) {
    (hal_get_ba_aging_timeout)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_idle_list_num_scatter_bufs(hal_soc_handle_t __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (hal_idle_list_num_scatter_bufs)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_idle_list_scatter_buf_size(hal_soc_handle_t __kf_p0) {
    return (hal_idle_list_scatter_buf_size)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_num_mpdu_links_per_queue_desc(hal_soc_handle_t __kf_p0) {
    return (hal_num_mpdu_links_per_queue_desc)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_num_mpdus_per_link_desc(hal_soc_handle_t __kf_p0) {
    return (hal_num_mpdus_per_link_desc)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_num_msdus_per_link_desc(hal_soc_handle_t __kf_p0) {
    return (hal_num_msdus_per_link_desc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_set_ba_aging_timeout(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    (hal_set_ba_aging_timeout)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_end_reap(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_access_end_reap)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_clear_event(hal_ring_handle_t __kf_p0, int __kf_p1) {
    return (hal_srng_get_clear_event)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_set_flush_last_ts(hal_ring_handle_t __kf_p0) {
    (hal_srng_set_flush_last_ts)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_try_access_start(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_try_access_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_set_dscp_tid_map(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t __kf_p2) {
    (hal_tx_set_dscp_tid_map)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_set_pcp_tid_map_default(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    (hal_tx_set_pcp_tid_map_default)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_update_pcp_tid_map(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (hal_tx_update_pcp_tid_map)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hif_config_irq_clear_cpu_affinity(struct hif_opaque_softc * __kf_p0, int __kf_p1, int __kf_p2) {
    (hif_config_irq_clear_cpu_affinity)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hif_event_history_deinit(struct hif_opaque_softc * __kf_p0, uint8_t __kf_p1) {
    (hif_event_history_deinit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hif_event_history_init(struct hif_opaque_softc * __kf_p0, uint8_t __kf_p1) {
    (hif_event_history_init)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_list_create(__qdf_list_t * __kf_p0, uint32_t __kf_p1) {
    (qdf_list_create)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_list_destroy(qdf_list_t * __kf_p0) {
    (qdf_list_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_lro_deinit(qdf_lro_ctx_t __kf_p0) {
    (qdf_lro_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_lro_flush(qdf_lro_ctx_t __kf_p0) {
    (qdf_lro_flush)(__kf_p0);
}

qdf_lro_ctx_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_lro_init(void) {
    return (qdf_lro_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_unmap_nbytes_single(qdf_device_t __kf_p0, qdf_dma_addr_t __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3) {
    (qdf_mem_unmap_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_free(qdf_nbuf_queue_t * __kf_p0) {
    (qdf_nbuf_queue_free)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_str_lcopy(char * __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    return (qdf_str_lcopy)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_rbm_id_for_index(struct wlan_cfg_dp_soc_ctxt * __kf_p0, int __kf_p1) {
    return (wlan_cfg_get_rbm_id_for_index)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_tcl_wbm_ring_num_for_index(struct wlan_cfg_dp_soc_ctxt * __kf_p0, int __kf_p1, int * __kf_p2, int * __kf_p3) {
    (wlan_cfg_get_tcl_wbm_ring_num_for_index)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_wbm_ring_num_for_index(struct wlan_cfg_dp_soc_ctxt * __kf_p0, int __kf_p1) {
    return (wlan_cfg_get_wbm_ring_num_for_index)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_t61_hal_read32_mb(struct hal_soc * __kf_p0, uint32_t __kf_p1) {
    return (hal_read32_mb)(__kf_p0, __kf_p1);
}

/* TU dp_rings_main | 56 static-inline wrappers | 0 asm helpers | tracepoints=false */
