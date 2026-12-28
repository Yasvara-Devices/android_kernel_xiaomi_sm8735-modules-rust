/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::hal_wcn7750 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_nbuf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/hw/wcn7750/v1/wcss_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_flow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/hw/wcn7750/v1/rx_flow_search_entry.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_rx_flow_info.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/hw/wcn7750/v1/reo_destination_ring_with_pn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/hw/wcn7750/v1/rx_reo_queue_1k.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/wcn7750/hal_wcn7750_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/wcn7750/hal_wcn7750_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_generic_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_cookie_conversion_reg_cfg_generic_be(hal_soc_handle_t __kf_p0, struct hal_hw_cc_config * __kf_p1) {
    (hal_cookie_conversion_reg_cfg_generic_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_get_ba_aging_timeout_be_generic(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint32_t * __kf_p2) {
    (hal_get_ba_aging_timeout_be_generic)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_get_hw_hptp_generic(struct hal_soc * __kf_p0, hal_ring_handle_t __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3, uint8_t __kf_p4) {
    (hal_get_hw_hptp_generic)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_desc_is_first_msdu_be(void * __kf_p0) {
    return (hal_rx_desc_is_first_msdu_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_encryption_info_valid_be(uint8_t * __kf_p0) {
    return (hal_rx_encryption_info_valid_be)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_flow_delete_entry_be(uint8_t * __kf_p0, void * __kf_p1) {
    return (hal_rx_flow_delete_entry_be)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_flow_get_tuple_info_be(uint8_t * __kf_p0, uint32_t __kf_p1, uint8_t * __kf_p2) {
    return (hal_rx_flow_get_tuple_info_be)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_fst_get_fse_size_be(void) {
    return (hal_rx_fst_get_fse_size_be)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_bb_info_7750(void * __kf_p0, void * __kf_p1) {
    (hal_rx_get_bb_info_7750)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fc_valid_be(uint8_t * __kf_p0) {
    return (hal_rx_get_fc_valid_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fisa_cumulative_ip_length_be(uint8_t * __kf_p0) {
    return (hal_rx_get_fisa_cumulative_ip_length_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fisa_cumulative_l4_checksum_be(uint8_t * __kf_p0) {
    return (hal_rx_get_fisa_cumulative_l4_checksum_be)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fisa_timeout_be(uint8_t * __kf_p0) {
    return (hal_rx_get_fisa_timeout_be)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_flow_agg_continuation_be(uint8_t * __kf_p0) {
    return (hal_rx_get_flow_agg_continuation_be)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_flow_agg_count_be(uint8_t * __kf_p0) {
    return (hal_rx_get_flow_agg_count_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_frame_ctrl_field_be(uint8_t * __kf_p0) {
    return (hal_rx_get_frame_ctrl_field_be)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_l3_l4_offsets_be(uint8_t * __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2) {
    return (hal_rx_get_l3_l4_offsets_be)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mac_addr2_valid_be(uint8_t * __kf_p0) {
    return (hal_rx_get_mac_addr2_valid_be)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mpdu_frame_control_valid_be(uint8_t * __kf_p0) {
    return (hal_rx_get_mpdu_frame_control_valid_be)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mpdu_mac_ad4_valid_be(uint8_t * __kf_p0) {
    return (hal_rx_get_mpdu_mac_ad4_valid_be)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mpdu_sequence_control_valid_be(uint8_t * __kf_p0) {
    return (hal_rx_get_mpdu_sequence_control_valid_be)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_proto_params_be(uint8_t * __kf_p0, void * __kf_p1) {
    return (hal_rx_get_proto_params_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_rtt_info_7750(void * __kf_p0, void * __kf_p1) {
    (hal_rx_get_rtt_info_7750)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_rx_fragment_number_be(uint8_t * __kf_p0) {
    return (hal_rx_get_rx_fragment_number_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_rx_sequence_be(uint8_t * __kf_p0) {
    return (hal_rx_get_rx_sequence_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_tlv_size_generic_be(uint16_t * __kf_p0, uint16_t * __kf_p1) {
    (hal_rx_get_tlv_size_generic_be)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_to_ds_flag_be(uint8_t * __kf_p0) {
    return (hal_rx_get_to_ds_flag_be)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_udp_proto_be(uint8_t * __kf_p0) {
    return (hal_rx_get_udp_proto_be)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_is_unicast_be(uint8_t * __kf_p0) {
    return (hal_rx_is_unicast_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mon_hw_desc_get_mpdu_status_be(void * __kf_p0, struct mon_rx_status * __kf_p1) {
    (hal_rx_mon_hw_desc_get_mpdu_status_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_addr1_be(uint8_t * __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_mpdu_get_addr1_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_addr2_be(uint8_t * __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_mpdu_get_addr2_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_addr3_be(uint8_t * __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_mpdu_get_addr3_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_fr_ds_be(uint8_t * __kf_p0) {
    return (hal_rx_mpdu_get_fr_ds_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_to_ds_be(uint8_t * __kf_p0) {
    return (hal_rx_mpdu_get_to_ds_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_start_offset_get_generic(void) {
    return (hal_rx_mpdu_start_offset_get_generic)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_start_wmask_get_be(void) {
    return (hal_rx_mpdu_start_wmask_get_be)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_cce_match_get_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_cce_match_get_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_cce_metadata_get_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_cce_metadata_get_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_end_da_idx_get_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_end_da_idx_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_end_offset_get_generic(void) {
    return (hal_rx_msdu_end_offset_get_generic)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_end_wmask_get_be(void) {
    return (hal_rx_msdu_end_wmask_get_be)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flow_idx_get_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_flow_idx_get_be)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flow_idx_invalid_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_flow_idx_invalid_be)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flow_idx_timeout_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_flow_idx_timeout_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_fse_metadata_get_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_fse_metadata_get_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_get_flow_params_be(uint8_t * __kf_p0, bool * __kf_p1, bool * __kf_p2, uint32_t * __kf_p3) {
    (hal_rx_msdu_get_flow_params_be)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_get_reo_destination_indication_be(uint8_t * __kf_p0, uint32_t * __kf_p1) {
    (hal_rx_msdu_get_reo_destination_indication_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_is_wlan_mcast_generic_be(qdf_nbuf_t __kf_p0) {
    return (hal_rx_msdu_is_wlan_mcast_generic_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_packet_metadata_get_generic_be(uint8_t * __kf_p0, void * __kf_p1) {
    (hal_rx_msdu_packet_metadata_get_generic_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_start_msdu_len_get_be(uint8_t * __kf_p0) {
    return (hal_rx_msdu_start_msdu_len_get_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_start_msdu_len_set_be(uint8_t * __kf_p0, uint32_t __kf_p1) {
    (hal_rx_msdu_start_msdu_len_set_be)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_pkt_hdr_get_be(uint8_t * __kf_p0) {
    return (hal_rx_pkt_hdr_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_status_get_tlv_info_wrapper_be(void * __kf_p0, void * __kf_p1, hal_soc_handle_t __kf_p2, qdf_nbuf_t __kf_p3) {
    return (hal_rx_status_get_tlv_info_wrapper_be)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tid_get_be(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_tid_get_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_bw_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_bw_get_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_csum_err_get_be(uint8_t * __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3) {
    (hal_rx_tlv_csum_err_get_be)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_da_is_mcbc_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_da_is_mcbc_get_be)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_da_is_valid_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_da_is_valid_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_decap_format_get_be(void * __kf_p0) {
    return (hal_rx_tlv_decap_format_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_decrypt_err_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_decrypt_err_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_first_mpdu_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_first_mpdu_get_be)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_first_msdu_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_first_msdu_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_is_decrypted_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_get_is_decrypted_be)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_offload_info_be(uint8_t * __kf_p0, struct hal_offload_info * __kf_p1) {
    return (hal_rx_tlv_get_offload_info_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_pkt_type_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_get_pkt_type_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_tcp_chksum_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_get_tcp_chksum_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_l3_hdr_padding_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_l3_hdr_padding_get_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_l3_hdr_padding_set_be(uint8_t * __kf_p0, uint32_t __kf_p1) {
    (hal_rx_tlv_l3_hdr_padding_set_be)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_last_msdu_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_last_msdu_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_mic_err_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_mic_err_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_mpdu_fcs_err_get_be(void * __kf_p0) {
    return (hal_rx_tlv_mpdu_fcs_err_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_mpdu_len_err_get_be(void * __kf_p0) {
    return (hal_rx_tlv_mpdu_len_err_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_msdu_done_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_msdu_done_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_nss_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_nss_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_rate_mcs_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_rate_mcs_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_reception_type_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_reception_type_get_be)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_sa_idx_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_sa_idx_get_be)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_sa_is_valid_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_sa_is_valid_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_sgi_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_sgi_get_be)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_tid_get_be(uint8_t * __kf_p0) {
    return (hal_rx_tlv_tid_get_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_set_ba_aging_timeout_be_generic(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    (hal_set_ba_aging_timeout_be_generic)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_setup_link_idle_list_generic_be(struct hal_soc * __kf_p0, unsigned long long *__kf_p1, void * *__kf_p2, uint32_t __kf_p3, uint32_t __kf_p4, uint32_t __kf_p5, uint32_t __kf_p6) {
    (hal_setup_link_idle_list_generic_be)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_hw_init_generic(struct hal_soc * __kf_p0, struct hal_srng * __kf_p1, bool __kf_p2, uint32_t __kf_p3) {
    (hal_srng_dst_hw_init_generic)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_hw_reg_offset_init_generic(struct hal_soc * __kf_p0) {
    (hal_srng_hw_reg_offset_init_generic)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_set_msi_config(hal_ring_handle_t __kf_p0, void * __kf_p1) {
    return (hal_srng_set_msi_config)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_hw_init_generic(struct hal_soc * __kf_p0, struct hal_srng * __kf_p1, bool __kf_p2, uint32_t __kf_p3) {
    (hal_srng_src_hw_init_generic)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_comp_get_status_generic_be(void * __kf_p0, void * __kf_p1, struct hal_soc * __kf_p2) {
    (hal_tx_comp_get_status_generic_be)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_config_rbm_mapping_be_7750(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, uint8_t __kf_p2) {
    (hal_tx_config_rbm_mapping_be_7750)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_init_cmd_credit_ring_7750(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_tx_init_cmd_credit_ring_7750)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_mcast_mlo_reinject_routing_set_generic_be(hal_soc_handle_t __kf_p0, enum hal_tx_mcast_mlo_reinject_notify __kf_p1) {
    (hal_tx_mcast_mlo_reinject_routing_set_generic_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_populate_bank_register_be(hal_soc_handle_t __kf_p0, union hal_tx_bank_config * __kf_p1, uint8_t __kf_p2) {
    (hal_tx_populate_bank_register_be)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_set_dscp_tid_map_7750(struct hal_soc * __kf_p0, uint8_t * __kf_p1, uint8_t __kf_p2) {
    (hal_tx_set_dscp_tid_map_7750)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_set_pcp_tid_map_generic_be(struct hal_soc * __kf_p0, uint8_t * __kf_p1) {
    (hal_tx_set_pcp_tid_map_generic_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_update_dscp_tid_7750(struct hal_soc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint8_t __kf_p3) {
    (hal_tx_update_dscp_tid_7750)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_update_pcp_tid_generic_be(struct hal_soc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (hal_tx_update_pcp_tid_generic_be)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_update_tidmap_prty_generic_be(struct hal_soc * __kf_p0, uint8_t __kf_p1) {
    (hal_tx_update_tidmap_prty_generic_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_vdev_mcast_ctrl_set_be(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (hal_tx_vdev_mcast_ctrl_set_be)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_vdev_mismatch_routing_set_generic_be(hal_soc_handle_t __kf_p0, enum hal_tx_vdev_mismatch_notify __kf_p1) {
    (hal_tx_vdev_mismatch_routing_set_generic_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_read32_mb(struct hal_soc * __kf_p0, uint32_t __kf_p1) {
    return (hal_read32_mb)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_read32_mb_cmem(struct hal_soc * __kf_p0, uint32_t __kf_p1) {
    return (hal_read32_mb_cmem)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_rx_get_ppdu_id_be(uint8_t * __kf_p0) {
    return (hal_rx_get_ppdu_id_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_rx_print_pn_be(uint8_t * __kf_p0) {
    (hal_rx_print_pn_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_write32_mb(struct hal_soc * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (hal_write32_mb)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_write32_mb_cmem(struct hal_soc * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (hal_write32_mb_cmem)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU hal_wcn7750 | 105 static-inline wrappers | 0 asm helpers | tracepoints=false */
