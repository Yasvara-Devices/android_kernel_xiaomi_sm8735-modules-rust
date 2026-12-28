/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_hist.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_buffer_pool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/cmn_dp_api/dp_ratetable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/enet.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4___dp_audio_smmu_map(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1, qdf_size_t __kf_p2) {
    return (__dp_audio_smmu_map)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4___dp_audio_smmu_unmap(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1, qdf_size_t __kf_p2) {
    (__dp_audio_smmu_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_ath_rate_lpf(uint64_t __kf_p0, int __kf_p1) {
    return (dp_ath_rate_lpf)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_audio_smmu_map(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1, qdf_size_t __kf_p2) {
    return (dp_audio_smmu_map)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_check_paddr(struct dp_soc * __kf_p0, qdf_nbuf_t * __kf_p1, qdf_dma_addr_t * __kf_p2, struct rx_desc_pool * __kf_p3) {
    return (dp_check_paddr)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_num_entries(struct dp_pdev * __kf_p0, uint32_t __kf_p1, enum qdf_buff_type_tx_rx __kf_p2) {
    return (dp_get_num_entries)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_handle_rx_buf_smmu_mapping(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1, uint32_t __kf_p2, bool __kf_p3, const char * __kf_p4, uint32_t __kf_p5, uint8_t __kf_p6) {
    return (dp_ipa_handle_rx_buf_smmu_mapping)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_rx_buffers_attach_simple(struct dp_soc * __kf_p0, uint32_t __kf_p1, struct dp_srng * __kf_p2, struct rx_desc_pool * __kf_p3, uint32_t __kf_p4) {
    return (dp_pdev_rx_buffers_attach_simple)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_tgt_peer_by_id(struct dp_soc * __kf_p0, uint16_t __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_peer_get_tgt_peer_by_id)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_tgt_peer_by_vdev(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_peer_get_tgt_peer_by_vdev)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buf_smmu_mapping_lock(struct dp_soc * __kf_p0) {
    (dp_rx_buf_smmu_mapping_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buf_smmu_mapping_unlock(struct dp_soc * __kf_p0) {
    (dp_rx_buf_smmu_mapping_unlock)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buffers_is_critical_threshold(struct rx_desc_pool * __kf_p0) {
    return (dp_rx_buffers_is_critical_threshold)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buffers_replenish_simple(struct dp_soc * __kf_p0, uint32_t __kf_p1, struct dp_srng * __kf_p2, struct rx_desc_pool * __kf_p3, uint32_t __kf_p4, union dp_rx_desc_list_elem_t ** __kf_p5, union dp_rx_desc_list_elem_t ** __kf_p6) {
    (dp_rx_buffers_replenish_simple)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_check_ndi_mdns_fwding(struct dp_txrx_peer * __kf_p0, qdf_nbuf_t __kf_p1, uint8_t __kf_p2) {
    return (dp_rx_check_ndi_mdns_fwding)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_data_is_specific(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, qdf_nbuf_t __kf_p2) {
    return (dp_rx_data_is_specific)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_deliver_raw_passthru(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, struct dp_txrx_peer * __kf_p2, qdf_nbuf_t __kf_p3, uint8_t * __kf_p4) {
    return (dp_rx_deliver_raw_passthru)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_alloc_dbg_info(struct dp_rx_desc * __kf_p0) {
    (dp_rx_desc_alloc_dbg_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_dec_in_use_count(struct rx_desc_pool * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (dp_rx_desc_dec_in_use_count)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_dump(struct dp_rx_desc * __kf_p0) {
    (dp_rx_desc_dump)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_frag_free(struct dp_soc * __kf_p0, struct rx_desc_pool * __kf_p1) {
    (dp_rx_desc_frag_free)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_frag_prep(struct dp_rx_desc * __kf_p0, struct dp_rx_nbuf_frag_info * __kf_p1) {
    (dp_rx_desc_frag_prep)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_paddr_sanity_check(struct dp_rx_desc * __kf_p0, uint64_t __kf_p1) {
    return (dp_rx_desc_paddr_sanity_check)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_prep(struct dp_rx_desc * __kf_p0, struct dp_rx_nbuf_frag_info * __kf_p1) {
    (dp_rx_desc_prep)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_update_dbg_info(struct dp_rx_desc * __kf_p0, const char * __kf_p1, uint8_t __kf_p2) {
    (dp_rx_desc_update_dbg_info)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_num_buffers_required(struct rx_desc_pool * __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_get_num_buffers_required)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_rx_bm_id(struct dp_soc * __kf_p0) {
    return (dp_rx_get_rx_bm_id)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_stats_arr_idx_from_link_id(qdf_nbuf_t __kf_p0, struct dp_txrx_peer * __kf_p1) {
    return (dp_rx_get_stats_arr_idx_from_link_id)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_intrabss_eapol_drop_check(struct dp_soc * __kf_p0, struct dp_txrx_peer * __kf_p1, uint8_t * __kf_p2, qdf_nbuf_t __kf_p3) {
    return (dp_rx_intrabss_eapol_drop_check)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_intrabss_wds_ext_ap_bridge_check(struct dp_txrx_peer * __kf_p0, struct dp_txrx_peer * __kf_p1, bool __kf_p2) {
    return (dp_rx_intrabss_wds_ext_ap_bridge_check)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_is_special_frame(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_is_special_frame)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_schedule_refill_thread(struct dp_soc * __kf_p0) {
    (dp_rx_schedule_refill_thread)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_send_pktlog(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, qdf_nbuf_t __kf_p2, enum qdf_dp_tx_rx_status __kf_p3) {
    (dp_rx_send_pktlog)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_hdr_pad(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    (dp_rx_set_hdr_pad)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_nbuf_band(qdf_nbuf_t __kf_p0, struct dp_txrx_peer * __kf_p1, uint8_t __kf_p2) {
    (dp_rx_set_nbuf_band)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_reo_ctx_mapping_lock_required(struct dp_soc * __kf_p0, bool __kf_p1) {
    (dp_rx_set_reo_ctx_mapping_lock_required)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_first_wow_wakeup_packet(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_get_first_wow_wakeup_packet)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_rx_sequence(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_rx_sequence)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_info_ampdu_flag_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_mpdu_info_ampdu_flag_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_l3_hdr_padding_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_l3_hdr_padding_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_l3_hdr_padding_set(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint32_t __kf_p2) {
    (hal_rx_msdu_end_l3_hdr_padding_set)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_metadata_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, struct hal_rx_msdu_metadata * __kf_p2) {
    (hal_rx_msdu_metadata_get)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_start_nss_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_start_nss_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_start_reception_type_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_start_reception_type_get)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_stats_tlv_resolve(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (hal_rx_msdu_stats_tlv_resolve)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_pkt_hdr_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_pkt_hdr_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_buf_paddr_get(hal_soc_handle_t __kf_p0, hal_ring_desc_t __kf_p1, struct hal_buf_info * __kf_p2) {
    (hal_rx_reo_buf_paddr_get)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_ret_buf_manager_get(hal_soc_handle_t __kf_p0, hal_ring_desc_t __kf_p1) {
    return (hal_rx_ret_buf_manager_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_bw_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_bw_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_decrypt_err_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_decrypt_err_get)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_offload_info(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, struct hal_offload_info * __kf_p2) {
    return (hal_rx_tlv_get_offload_info)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_pkt_type(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_get_pkt_type)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_tcp_chksum(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_get_tcp_chksum)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_mic_err_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_mic_err_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_rate_mcs_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_rate_mcs_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_sgi_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_sgi_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rxdma_buff_addr_info_set(hal_soc_handle_t __kf_p0, void * __kf_p1, qdf_dma_addr_t __kf_p2, uint32_t __kf_p3, uint8_t __kf_p4) {
    (hal_rxdma_buff_addr_info_set)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_end(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_access_end)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_start(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_access_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dump_ring_desc(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, hal_ring_desc_t __kf_p2) {
    (hal_srng_dump_ring_desc)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_num_avail(void * __kf_p0, hal_ring_handle_t __kf_p1, int __kf_p2) {
    return (hal_srng_src_num_avail)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c4_num_possible_cpus(void) {
    return (num_possible_cpus)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_is_pp_nbuf(qdf_nbuf_t __kf_p0) {
    return (qdf_is_pp_nbuf)(__kf_p0);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_get(void) {
    return (qdf_ktime_get)();
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_log_timestamp_to_usecs(uint64_t __kf_p0) {
    return (qdf_log_timestamp_to_usecs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_append_ext_list(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_size_t __kf_p2) {
    (qdf_nbuf_append_ext_list)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_ext_list(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_ext_list)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_lmac_id(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_lmac_id)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_rx_audio_smmu_map(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_rx_audio_smmu_map)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tid_val(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_tid_val)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_timedelta_ms(struct sk_buff * __kf_p0) {
    return (qdf_nbuf_get_timedelta_ms)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_da_mcbc(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_da_mcbc)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_frag(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_frag)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_raw_frame(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_raw_frame)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_chfrag_cont(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_rx_chfrag_cont)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_chfrag_end(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_rx_chfrag_end)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_chfrag_start(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_rx_chfrag_start)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_retry_flag(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_rx_retry_flag)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_mark_wakeup_frame(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_mark_wakeup_frame)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_next(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_queue_next)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_rx_set_band(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_rx_set_band)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_exc_frame(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_exc_frame)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_audio_smmu_map(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_rx_audio_smmu_map)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_chfrag_start(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_rx_chfrag_start)(__kf_p0, __kf_p1);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unshare(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_unshare)(__kf_p0);
}

/* TU dp_rx | 85 static-inline wrappers | 0 asm helpers | tracepoints=false */
