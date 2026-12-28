/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_err */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_defrag.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/enet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_buffer_pool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_rx.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4_HAL_IS_DECAP_FORMAT_RAW(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (HAL_IS_DECAP_FORMAT_RAW)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_link_desc_va(struct dp_soc * __kf_p0, struct hal_buf_info * __kf_p1) {
    return (dp_rx_cookie_2_link_desc_va)(__kf_p0, __kf_p1);
}

struct dp_rx_desc * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_va_rxdma_buf(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_cookie_2_va_rxdma_buf)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_check_magic(struct dp_rx_desc * __kf_p0) {
    return (dp_rx_desc_check_magic)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_enable_eol_data_check(struct dp_soc * __kf_p0) {
    return (dp_rx_enable_eol_data_check)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_err_process_passthru_msdu(struct dp_soc * __kf_p0, hal_ring_handle_t __kf_p1, hal_ring_desc_t __kf_p2, struct hal_rx_mpdu_desc_info * __kf_p3, uint32_t * __kf_p4) {
    return (dp_rx_err_process_passthru_msdu)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_defrag_bm_id(struct dp_soc * __kf_p0) {
    return (dp_rx_get_defrag_bm_id)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_loop_pkt_limit(struct dp_soc * __kf_p0) {
    return (dp_rx_get_loop_pkt_limit)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_is_sw_cookie_valid(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_is_sw_cookie_valid)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_set_link_id_from_tlv(struct dp_soc * __kf_p0, uint8_t * __kf_p1, qdf_nbuf_t __kf_p2) {
    (dp_rx_nbuf_set_link_id_from_tlv)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_reap_loop_pkt_limit_hit(struct dp_soc * __kf_p0, int __kf_p1, int __kf_p2) {
    return (dp_rx_reap_loop_pkt_limit_hit)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_update_flow_tag(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, qdf_nbuf_t __kf_p2, uint8_t * __kf_p3, bool __kf_p4) {
    (dp_rx_update_flow_tag)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_update_protocol_tag(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, qdf_nbuf_t __kf_p2, uint8_t * __kf_p3, uint16_t __kf_p4, bool __kf_p5, bool __kf_p6) {
    (dp_rx_update_protocol_tag)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_set_rx_queue(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (dp_set_rx_queue)(__kf_p0, __kf_p1);
}

struct dp_txrx_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_tgt_txrx_peer_get_ref_by_id(struct dp_soc * __kf_p0, uint16_t __kf_p1, dp_txrx_ref_handle * __kf_p2, enum dp_mod_id __kf_p3) {
    return (dp_tgt_txrx_peer_get_ref_by_id)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_is_passthru_mode(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_vdev_is_passthru_mode)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_attn_msdu_done_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_attn_msdu_done_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_buf_cookie_rbm_get(hal_soc_handle_t __kf_p0, uint32_t * __kf_p1, struct hal_buf_info * __kf_p2) {
    (hal_rx_buf_cookie_rbm_get)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_buffer_addr_info_get_paddr(void * __kf_p0, struct hal_buf_info * __kf_p1) {
    (hal_rx_buffer_addr_info_get_paddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_clear_next_msdu_link_desc_buf_addr_info(void * __kf_p0) {
    (hal_rx_clear_next_msdu_link_desc_buf_addr_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_dump_pkt_tlvs(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t __kf_p2) {
    (hal_rx_dump_pkt_tlvs)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_encryption_info_valid(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_encryption_info_valid)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_err_status_get(hal_soc_handle_t __kf_p0, hal_ring_desc_t __kf_p1) {
    return (hal_rx_err_status_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_next_msdu_link_desc_buf_addr_info(void * __kf_p0, struct buffer_addr_info * __kf_p1) {
    (hal_rx_get_next_msdu_link_desc_buf_addr_info)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_reo_error_code(hal_soc_handle_t __kf_p0, hal_ring_desc_t __kf_p1) {
    return (hal_rx_get_reo_error_code)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_is_buf_addr_info_valid(struct buffer_addr_info * __kf_p0) {
    return (hal_rx_is_buf_addr_info_valid)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mon_next_link_desc_get(hal_soc_handle_t __kf_p0, void * __kf_p1, struct hal_buf_info * __kf_p2) {
    (hal_rx_mon_next_link_desc_get)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_desc_info_get(hal_soc_handle_t __kf_p0, void * __kf_p1, struct hal_rx_mpdu_desc_info * __kf_p2) {
    (hal_rx_mpdu_desc_info_get)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_cce_metadata_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_cce_metadata_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_da_is_mcbc_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_da_is_mcbc_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_da_is_valid_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_da_is_valid_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_first_msdu_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_first_msdu_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_is_tkip_mic_err(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_is_tkip_mic_err)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_last_msdu_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_last_msdu_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_sa_is_valid_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_sa_is_valid_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_link_desc_set(hal_soc_handle_t __kf_p0, void * __kf_p1, hal_buff_addrinfo_t __kf_p2, uint8_t __kf_p3) {
    (hal_rx_msdu_link_desc_set)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_list_get(hal_soc_handle_t __kf_p0, void * __kf_p1, struct hal_rx_msdu_list * __kf_p2, uint16_t * __kf_p3) {
    (hal_rx_msdu_list_get)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_priv_info_get_from_tlv(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2, uint32_t __kf_p3) {
    (hal_rx_priv_info_get_from_tlv)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_priv_info_set_in_tlv(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2, uint32_t __kf_p3) {
    (hal_rx_priv_info_set_in_tlv)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_buf_type_get(hal_soc_handle_t __kf_p0, hal_ring_desc_t __kf_p1) {
    return (hal_rx_reo_buf_type_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_buf_paddr_get(hal_soc_handle_t __kf_p0, hal_rxdma_desc_t __kf_p1, struct hal_buf_info * __kf_p2, uint32_t * __kf_p3) {
    (hal_rx_reo_ent_buf_paddr_get)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_rxdma_error_code_get(hal_rxdma_desc_t __kf_p0) {
    return (hal_rx_reo_ent_rxdma_error_code_get)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_rxdma_push_reason_get(hal_rxdma_desc_t __kf_p0) {
    return (hal_rx_reo_ent_rxdma_push_reason_get)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_is_2k_jump(uint32_t __kf_p0) {
    return (hal_rx_reo_is_2k_jump)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_is_bar_oor_2k_jump(uint32_t __kf_p0) {
    return (hal_rx_reo_is_bar_oor_2k_jump)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_is_oor_error(uint32_t __kf_p0) {
    return (hal_rx_reo_is_oor_error)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_prev_pn_get(hal_soc_handle_t __kf_p0, hal_ring_desc_t __kf_p1, uint64_t * __kf_p2) {
    (hal_rx_reo_prev_pn_get)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_peer_meta_data_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tlv_peer_meta_data_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_populate_mpdu_desc_info(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, void * __kf_p2) {
    (hal_rx_tlv_populate_mpdu_desc_info)(__kf_p0, __kf_p1, __kf_p2);
}

hal_ring_desc_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rxdma_desc_to_hal_ring_desc(hal_rxdma_desc_t __kf_p0) {
    return (hal_rxdma_desc_to_hal_ring_desc)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_peek(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_dst_peek)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_log_timestamp_usecs(void) {
    return (qdf_get_log_timestamp_usecs)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_wapi_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_wapi_pkt)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_da_mcbc(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_da_mcbc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_da_valid(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_da_valid)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_chfrag_cont(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_rx_chfrag_cont)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_chfrag_end(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_rx_chfrag_end)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_sa_valid(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_sa_valid)(__kf_p0, __kf_p1);
}

/* TU dp_rx_err | 58 static-inline wrappers | 0 asm helpers | tracepoints=false */
