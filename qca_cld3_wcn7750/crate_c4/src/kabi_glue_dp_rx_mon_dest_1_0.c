/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_mon_dest_1.0 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_buffer_pool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_mon_1.0.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_1.0.h"

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_HAL_RX_MON_DEST_GET_DESC(uint8_t * __kf_p0) {
    return (HAL_RX_MON_DEST_GET_DESC)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_full_mon_attach(struct dp_pdev * __kf_p0) {
    (dp_full_mon_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_full_mon_detach(struct dp_pdev * __kf_p0) {
    (dp_full_mon_detach)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_is_rxdma_dst_ring_common(struct dp_pdev * __kf_p0) {
    return (dp_is_rxdma_dst_ring_common)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_mon_link_desc(struct dp_pdev * __kf_p0, struct hal_buf_info * __kf_p1, uint8_t __kf_p2) {
    return (dp_rx_cookie_2_mon_link_desc)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_rx_desc * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_mon_desc(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_get_mon_desc)(__kf_p0, __kf_p1);
}

struct rx_desc_pool * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_mon_desc_pool(struct dp_soc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    return (dp_rx_get_mon_desc_pool)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_add_msdu_to_list(struct dp_soc * __kf_p0, qdf_nbuf_t * __kf_p1, qdf_nbuf_t __kf_p2, qdf_nbuf_t * __kf_p3, qdf_frag_t __kf_p4, uint32_t __kf_p5, uint32_t __kf_p6) {
    return (dp_rx_mon_add_msdu_to_list)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_add_msdu_to_list_failure_handler(void * __kf_p0, struct dp_pdev * __kf_p1, qdf_nbuf_t * __kf_p2, qdf_nbuf_t * __kf_p3, qdf_nbuf_t * __kf_p4, const char * __kf_p5) {
    (dp_rx_mon_add_msdu_to_list_failure_handler)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_alloc_parent_buffer(qdf_nbuf_t * __kf_p0) {
    return (dp_rx_mon_alloc_parent_buffer)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buffer_free(struct dp_rx_desc * __kf_p0) {
    (dp_rx_mon_buffer_free)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buffer_set_pktlen(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    (dp_rx_mon_buffer_set_pktlen)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buffer_unmap(struct dp_soc * __kf_p0, struct dp_rx_desc * __kf_p1, uint16_t __kf_p2) {
    (dp_rx_mon_buffer_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_get_buffer_data(struct dp_rx_desc * __kf_p0) {
    return (dp_rx_mon_get_buffer_data)(__kf_p0);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_get_paddr_from_desc(struct dp_rx_desc * __kf_p0) {
    return (dp_rx_mon_get_paddr_from_desc)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_get_rx_pkt_tlv_size(struct dp_soc * __kf_p0) {
    return (dp_rx_mon_get_rx_pkt_tlv_size)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_init_tail_msdu(qdf_nbuf_t * __kf_p0, qdf_nbuf_t __kf_p1, qdf_nbuf_t __kf_p2, qdf_nbuf_t * __kf_p3) {
    (dp_rx_mon_init_tail_msdu)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_parse_desc_buffer(struct dp_soc * __kf_p0, struct hal_rx_msdu_desc_info * __kf_p1, bool * __kf_p2, uint32_t * __kf_p3, uint32_t * __kf_p4, uint16_t * __kf_p5, qdf_frag_t __kf_p6, void ** __kf_p7, bool * __kf_p8, void * __kf_p9) {
    (dp_rx_mon_parse_desc_buffer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_remove_raw_frame_fcs_len(struct dp_soc * __kf_p0, struct dp_mon_pdev * __kf_p1, struct hal_rx_ppdu_info * __kf_p2, qdf_nbuf_t * __kf_p3, qdf_nbuf_t * __kf_p4) {
    (dp_rx_mon_remove_raw_frame_fcs_len)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_protocol_flow_tag(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, qdf_nbuf_t __kf_p2, void * __kf_p3) {
    (dp_rx_mon_update_protocol_flow_tag)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_monitor_link_desc_return(struct dp_pdev * __kf_p0, hal_buff_addrinfo_t __kf_p1, uint8_t __kf_p2, uint8_t __kf_p3) {
    return (dp_rx_monitor_link_desc_return)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct dp_srng * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rxdma_get_mon_buf_ring(struct dp_pdev * __kf_p0, uint8_t __kf_p1) {
    return (dp_rxdma_get_mon_buf_ring)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_dp_rxdma_get_mon_dst_ring(struct dp_pdev * __kf_p0, uint8_t __kf_p1) {
    return (dp_rxdma_get_mon_dst_ring)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_desc_get_80211_hdr(hal_soc_handle_t __kf_p0, void * __kf_p1) {
    return (hal_rx_desc_get_80211_hdr)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_desc_is_first_msdu(hal_soc_handle_t __kf_p0, void * __kf_p1) {
    return (hal_rx_desc_is_first_msdu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mon_hw_desc_get_mpdu_status(hal_soc_handle_t __kf_p0, void * __kf_p1, struct mon_rx_status * __kf_p2) {
    (hal_rx_mon_hw_desc_get_mpdu_status)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mon_msdu_link_desc_set(hal_soc_handle_t __kf_p0, void * __kf_p1, hal_buff_addrinfo_t __kf_p2) {
    (hal_rx_mon_msdu_link_desc_set)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_start_tlv_tag_valid(hal_soc_handle_t __kf_p0, void * __kf_p1) {
    return (hal_rx_mpdu_start_tlv_tag_valid)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_get_src_link_id(hal_soc_handle_t __kf_p0, hal_rxdma_desc_t __kf_p1, uint8_t * __kf_p2) {
    return (hal_rx_reo_ent_get_src_link_id)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_mpdu_fcs_err_get(hal_soc_handle_t __kf_p0, void * __kf_p1) {
    return (hal_rx_tlv_mpdu_fcs_err_get)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_initialized(hal_ring_handle_t __kf_p0) {
    return (hal_srng_initialized)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_frag_free(qdf_frag_t __kf_p0) {
    (qdf_frag_free)(__kf_p0);
}

/* TU dp_rx_mon_dest_1.0 | 32 static-inline wrappers | 0 asm helpers | tracepoints=false */
