/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_defrag */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_defrag.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/enet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_buffer_pool.h"

void __kabi_wrap_qca_cld3_wcn7750_c4___dp_rx_add_to_free_desc_list(union dp_rx_desc_list_elem_t ** __kf_p0, union dp_rx_desc_list_elem_t ** __kf_p1, struct dp_rx_desc * __kf_p2, const char * __kf_p3) {
    (__dp_rx_add_to_free_desc_list)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_err_send_pktlog(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, struct hal_rx_mpdu_desc_info * __kf_p2, qdf_nbuf_t __kf_p3, enum qdf_dp_tx_rx_status __kf_p4, bool __kf_p5) {
    (dp_rx_err_send_pktlog)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_frag_get_more_frag_bit(struct dp_soc * __kf_p0, uint8_t * __kf_p1) {
    return (dp_rx_frag_get_more_frag_bit)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_frag_get_mpdu_frag_number(struct dp_soc * __kf_p0, uint8_t * __kf_p1) {
    return (dp_rx_frag_get_mpdu_frag_number)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_le32(const uint8_t * __kf_p0) {
    return (dp_rx_get_le32)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_le32_split(uint8_t __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint8_t __kf_p3) {
    return (dp_rx_get_le32_split)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_unmap_pool(struct dp_soc * __kf_p0, struct rx_desc_pool * __kf_p1, qdf_nbuf_t __kf_p2) {
    (dp_rx_nbuf_unmap_pool)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_peer_metadata_peer_id_get(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_peer_metadata_peer_id_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_put_le32(uint8_t * __kf_p0, uint32_t __kf_p1) {
    (dp_rx_put_le32)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_rotl(uint32_t __kf_p0, int __kf_p1) {
    return (dp_rx_rotl)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_rotr(uint32_t __kf_p0, int __kf_p1) {
    return (dp_rx_rotr)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_xswap(uint32_t __kf_p0) {
    return (dp_rx_xswap)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_frame_ctrl_field(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_frame_ctrl_field)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_frame_control_valid(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_mpdu_frame_control_valid)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_mac_ad4_valid(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_mpdu_mac_ad4_valid)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_sequence_control_valid(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_mpdu_sequence_control_valid)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_addr1(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (hal_rx_mpdu_get_addr1)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_addr2(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (hal_rx_mpdu_get_addr2)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_addr3(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (hal_rx_mpdu_get_addr3)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_fr_ds(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_mpdu_get_fr_ds)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_to_ds(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_mpdu_get_to_ds)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_start_tid_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_mpdu_start_tid_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_is_wlan_mcast(hal_soc_handle_t __kf_p0, qdf_nbuf_t __kf_p1) {
    return (hal_rx_msdu_is_wlan_mcast)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_start_msdu_len_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_start_msdu_len_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_print_pn(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    (hal_rx_print_pn)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_pn_num(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint64_t * __kf_p2) {
    (hal_rx_tlv_get_pn_num)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_copy_macaddr(struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (qdf_copy_macaddr)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_copy_bits(qdf_nbuf_t __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, void * __kf_p3) {
    return (qdf_nbuf_copy_bits)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_is_frag(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_is_frag)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_tid_val(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_tid_val)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_trim_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    (qdf_nbuf_trim_tail)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_system_ticks_to_msecs(unsigned long __kf_p0) {
    return (qdf_system_ticks_to_msecs)(__kf_p0);
}

/* TU dp_rx_defrag | 32 static-inline wrappers | 0 asm helpers | tracepoints=false */
