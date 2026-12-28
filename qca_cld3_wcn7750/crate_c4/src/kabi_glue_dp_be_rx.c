/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_be_rx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_hist.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_buffer_pool.h"

int __kabi_wrap_qca_cld3_wcn7750_c4__dp_srng_test_and_update_nf_params(struct dp_soc * __kf_p0, struct dp_srng * __kf_p1, int * __kf_p2) {
    return (_dp_srng_test_and_update_nf_params)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_check_qwrap_multicast_loopback(struct dp_vdev * __kf_p0, qdf_nbuf_t __kf_p1) {
    return (check_qwrap_multicast_loopback)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_mpdu_status(struct dp_pdev * __kf_p0, struct dp_soc * __kf_p1, uint8_t * __kf_p2, uint8_t __kf_p3) {
    (dp_monitor_get_mpdu_status)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pkt_get_timestamp(uint64_t * __kf_p0) {
    (dp_pkt_get_timestamp)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_pm_mark_last_busy(struct dp_soc * __kf_p0) {
    (dp_runtime_pm_mark_last_busy)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_add_to_ipa_desc_free_list(struct dp_soc * __kf_p0, struct dp_rx_desc * __kf_p1, uint8_t __kf_p2) {
    return (dp_rx_add_to_ipa_desc_free_list)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_can_reap_all_frags(struct dp_soc * __kf_p0, hal_ring_handle_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (dp_rx_can_reap_all_frags)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_check_ap_bridge(struct dp_vdev * __kf_p0) {
    return (dp_rx_check_ap_bridge)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cksum_offload(struct dp_pdev * __kf_p0, qdf_nbuf_t __kf_p1, uint8_t * __kf_p2) {
    (dp_rx_cksum_offload)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_check_and_invalidate(hal_ring_desc_t __kf_p0) {
    return (dp_rx_cookie_check_and_invalidate)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_reset_invalid_bit(hal_ring_desc_t __kf_p0) {
    (dp_rx_cookie_reset_invalid_bit)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_copy_desc_info_in_nbuf_cb(struct dp_soc * __kf_p0, hal_ring_desc_t __kf_p1, qdf_nbuf_t __kf_p2, uint8_t __kf_p3, uint8_t * __kf_p4) {
    return (dp_rx_copy_desc_info_in_nbuf_cb)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_sw_cc_check(struct dp_soc * __kf_p0, uint32_t __kf_p1, struct dp_rx_desc ** __kf_p2) {
    (dp_rx_desc_sw_cc_check)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_err_cce_drop(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, qdf_nbuf_t __kf_p2, uint8_t * __kf_p3, bool __kf_p4) {
    return (dp_rx_err_cce_drop)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_peer_id_be(qdf_nbuf_t __kf_p0) {
    return (dp_rx_get_peer_id_be)(__kf_p0);
}

struct dp_txrx_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_txrx_peer_and_vdev(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1, uint16_t __kf_p2, dp_txrx_ref_handle * __kf_p3, bool __kf_p4, struct dp_vdev ** __kf_p5, struct dp_pdev ** __kf_p6, uint32_t * __kf_p7, uint32_t * __kf_p8) {
    return (dp_rx_get_txrx_peer_and_vdev)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_is_list_ready(qdf_nbuf_t __kf_p0, struct dp_vdev * __kf_p1, struct dp_txrx_peer * __kf_p2, uint16_t __kf_p3, uint8_t __kf_p4) {
    return (dp_rx_is_list_ready)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mcast_echo_check(struct dp_soc * __kf_p0, struct dp_txrx_peer * __kf_p1, uint8_t * __kf_p2, qdf_nbuf_t __kf_p3) {
    return (dp_rx_mcast_echo_check)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_list_deliver(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, struct dp_txrx_peer * __kf_p2, uint16_t __kf_p3, uint8_t __kf_p4, qdf_nbuf_t __kf_p5, qdf_nbuf_t __kf_p6) {
    (dp_rx_nbuf_list_deliver)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_unmap(struct dp_soc * __kf_p0, struct dp_rx_desc * __kf_p1, uint8_t __kf_p2) {
    (dp_rx_nbuf_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_per_core_stats_update(struct dp_soc * __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    (dp_rx_per_core_stats_update)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_pkt_tracepoints_enabled(void) {
    return (dp_rx_pkt_tracepoints_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_prefetch_hw_sw_nbuf_32_byte_desc(struct dp_soc * __kf_p0, hal_soc_handle_t __kf_p1, uint32_t __kf_p2, hal_ring_handle_t __kf_p3, hal_ring_desc_t * __kf_p4, struct dp_rx_desc ** __kf_p5) {
    (dp_rx_prefetch_hw_sw_nbuf_32_byte_desc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_prefetch_nbuf_data_be(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1) {
    (dp_rx_prefetch_nbuf_data_be)(__kf_p0, __kf_p1);
}

struct dp_soc * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_replenish_soc_get(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_rx_replenish_soc_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_ring_record_entry(struct dp_soc * __kf_p0, uint8_t __kf_p1, hal_ring_desc_t __kf_p2) {
    (dp_rx_ring_record_entry)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_mpdu_seq_number_be(qdf_nbuf_t __kf_p0, uint8_t * __kf_p1) {
    (dp_rx_set_mpdu_seq_number_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_srng_access_end(struct dp_intr * __kf_p0, struct dp_soc * __kf_p1, hal_ring_handle_t __kf_p2) {
    (dp_rx_srng_access_end)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_srng_access_start(struct dp_intr * __kf_p0, struct dp_soc * __kf_p1, hal_ring_handle_t __kf_p2) {
    return (dp_rx_srng_access_start)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_err_copy_desc_info_in_nbuf(struct dp_soc * __kf_p0, hal_ring_desc_t __kf_p1, qdf_nbuf_t __kf_p2, uint8_t __kf_p3) {
    return (dp_rx_wbm_err_copy_desc_info_in_nbuf)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_err_msdu_continuation_get(struct dp_soc * __kf_p0, hal_ring_desc_t __kf_p1, qdf_nbuf_t __kf_p2) {
    return (dp_rx_wbm_err_msdu_continuation_get)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wds_srcport_learn(struct dp_soc * __kf_p0, uint8_t * __kf_p1, struct dp_txrx_peer * __kf_p2, qdf_nbuf_t __kf_p3, struct hal_rx_msdu_metadata __kf_p4) {
    (dp_rx_wds_srcport_learn)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_l3_pad_bytes_be(qdf_nbuf_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_l3_pad_bytes_be)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_mac_ad4_valid_be(uint8_t * __kf_p0) {
    return (hal_rx_get_mpdu_mac_ad4_valid_be)(__kf_p0);
}

uintptr_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_reo_desc_va(void * __kf_p0) {
    return (hal_rx_get_reo_desc_va)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_is_unicast(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_is_unicast)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_sa_idx_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_sa_idx_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_packet_metadata_get_generic_be(uint8_t * __kf_p0, void * __kf_p1) {
    (hal_rx_msdu_packet_metadata_get_generic_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tid_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tid_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_msdu_done_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_msdu_done_get_be)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_wbm_get_cookie_convert_done(void * __kf_p0) {
    return (hal_rx_wbm_get_cookie_convert_done)(__kf_p0);
}

uintptr_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_wbm_get_desc_va(void * __kf_p0) {
    return (hal_rx_wbm_get_desc_va)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_dp_trace_set_track(qdf_nbuf_t __kf_p0, enum qdf_proto_dir __kf_p1) {
    (qdf_dp_trace_set_track)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_dsb(void) {
    (qdf_dsb)();
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_da_valid(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_da_valid)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_priority(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    (qdf_nbuf_set_priority)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_raw_frame(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_raw_frame)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_timestamp(struct sk_buff * __kf_p0) {
    (qdf_nbuf_set_timestamp)(__kf_p0);
}

/* TU dp_be_rx | 48 static-inline wrappers | 0 asm helpers | tracepoints=false */
