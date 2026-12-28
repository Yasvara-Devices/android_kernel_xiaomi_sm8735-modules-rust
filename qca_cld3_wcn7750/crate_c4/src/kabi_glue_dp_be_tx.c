/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_be_tx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_obj_mgmt_api.h"

uintptr_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_cc_desc_find(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_cc_desc_find)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_cc_desc_id_generate(uint32_t __kf_p0, uint16_t __kf_p1) {
    return (dp_cc_desc_id_generate)(__kf_p0, __kf_p1);
}

struct dp_hw_cookie_conversion_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_spcl_tx_cookie_t(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_spcl_tx_cookie_t)(__kf_p0, __kf_p1);
}

struct dp_hw_cookie_conversion_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_cookie_t(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_tx_cookie_t)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_sawf_tag_valid_get(qdf_nbuf_t __kf_p0) {
    return (dp_sawf_tag_valid_get)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_comp_adjust_peer_id_be(struct dp_soc * __kf_p0, uint16_t __kf_p1) {
    return (dp_tx_comp_adjust_peer_id_be)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_comp_get_peer_id_be(struct dp_soc * __kf_p0, void * __kf_p1) {
    return (dp_tx_comp_get_peer_id_be)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_set_ktimestamp(struct dp_vdev * __kf_p0, struct dp_tx_desc_s * __kf_p1) {
    return (dp_tx_desc_set_ktimestamp)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_set_magic(struct dp_tx_desc_s * __kf_p0, uint32_t __kf_p1) {
    (dp_tx_desc_set_magic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hw_desc_update_evt(uint8_t * __kf_p0, hal_ring_handle_t __kf_p1, struct dp_soc * __kf_p2, uint8_t __kf_p3) {
    (dp_tx_hw_desc_update_evt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_is_desc_id_valid(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_tx_is_desc_id_valid)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_mec_handler(struct dp_vdev * __kf_p0, uint8_t * __kf_p1) {
    (dp_tx_mec_handler)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_update_fw_rsn_cnt(struct dp_soc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (dp_update_fw_rsn_cnt)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_peer_stats_update_protocol_cnt_tx(struct dp_vdev * __kf_p0, qdf_nbuf_t __kf_p1) {
    (dp_vdev_peer_stats_update_protocol_cnt_tx)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_get_hp(hal_ring_handle_t __kf_p0) {
    return (hal_srng_src_get_hp)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_cookie_convert_done(void * __kf_p0) {
    return (hal_tx_comp_get_cookie_convert_done)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_desc_id(void * __kf_p0) {
    return (hal_tx_comp_get_desc_id)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_desc_va(void * __kf_p0) {
    return (hal_tx_comp_get_desc_va)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_bank_id(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_bank_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_buf_addr_be(hal_soc_handle_t __kf_p0, void * __kf_p1, dma_addr_t __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4, uint8_t __kf_p5) {
    (hal_tx_desc_set_buf_addr_be)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_buf_length(void * __kf_p0, uint16_t __kf_p1) {
    (hal_tx_desc_set_buf_length)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_buf_offset(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_buf_offset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_cache_set_num(hal_soc_handle_t __kf_p0, void * __kf_p1, uint8_t __kf_p2) {
    (hal_tx_desc_set_cache_set_num)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_flow_override(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_flow_override)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_flow_override_enable(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_flow_override_enable)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_fw_metadata(void * __kf_p0, uint16_t __kf_p1) {
    (hal_tx_desc_set_fw_metadata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_hlos_tid(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_hlos_tid)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_l3_checksum_en(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_l3_checksum_en)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_l4_checksum_en(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_l4_checksum_en)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_lmac_id_be(hal_soc_handle_t __kf_p0, void * __kf_p1, uint8_t __kf_p2) {
    (hal_tx_desc_set_lmac_id_be)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_search_index_be(hal_soc_handle_t __kf_p0, void * __kf_p1, uint32_t __kf_p2) {
    (hal_tx_desc_set_search_index_be)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_to_fw(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_to_fw)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_tx_notify_frame(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_tx_notify_frame)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_vdev_id(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_vdev_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_who_classify_info_sel(void * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_desc_set_who_classify_info_sel)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_sync(void * __kf_p0, void * __kf_p1, uint8_t __kf_p2) {
    (hal_tx_desc_sync)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_get_num_tcl_banks(hal_soc_handle_t __kf_p0) {
    return (hal_tx_get_num_tcl_banks)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_populate_bank_register(hal_soc_handle_t __kf_p0, union hal_tx_bank_config * __kf_p1, uint8_t __kf_p2) {
    (hal_tx_populate_bank_register)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_htt_wbm_event_record(struct htt_logger * __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (htt_wbm_event_record)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_ipa_opt_dpath_disable_clk_req(void * __kf_p0) {
    return (ipa_opt_dpath_disable_clk_req)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_dma_clean_range_no_dsb(const void * __kf_p0, const void * __kf_p1) {
    (qdf_nbuf_dma_clean_range_no_dsb)(__kf_p0, __kf_p1);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_eapol_subtype(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_eapol_subtype)(__kf_p0);
}

qdf_nbuf_tx_cksum_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tx_cksum(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_tx_cksum)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_trace_dp_tx_enqueue(qdf_nbuf_t __kf_p0, uint32_t __kf_p1, uint8_t __kf_p2, int __kf_p3) {
    (qdf_trace_dp_tx_enqueue)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU dp_be_tx | 44 static-inline wrappers | 0 asm helpers | tracepoints=false */
