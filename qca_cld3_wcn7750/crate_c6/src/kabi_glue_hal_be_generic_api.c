/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::hal_be_generic_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_reo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/hw/wcn7750/v1/rx_reo_queue_1k.h"

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_dump_wbm_rel_desc(void * __kf_p0) {
    (hal_dump_wbm_rel_desc)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_hal_get_reo_ent_desc_qdesc_addr_be(uint8_t * __kf_p0) {
    return (hal_get_reo_ent_desc_qdesc_addr_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_reo_config(struct hal_soc * __kf_p0, uint32_t __kf_p1, struct hal_reo_params * __kf_p2) {
    (hal_reo_config)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_link_desc_msdu0_ptr(void * __kf_p0, struct hal_soc * __kf_p1) {
    return (hal_rx_link_desc_msdu0_ptr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_desc_info_get_be(void * __kf_p0, void * __kf_p1) {
    (hal_rx_mpdu_desc_info_get_be)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_ext_desc_info_get_ptr(void * __kf_p0, struct hal_soc * __kf_p1) {
    return (hal_rx_msdu_ext_desc_info_get_ptr)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flags_get_be(rx_msdu_desc_info_t __kf_p0) {
    return (hal_rx_msdu_flags_get_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_parse_eht_sig_hdr_be(struct hal_soc * __kf_p0, uint8_t * __kf_p1, void * __kf_p2) {
    (hal_rx_parse_eht_sig_hdr_be)(__kf_p0, __kf_p1, __kf_p2);
}

int8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_phy_legacy_get_rssi_be(uint8_t * __kf_p0) {
    return (hal_rx_phy_legacy_get_rssi_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_proc_phyrx_all_sigb_tlv_be(void * __kf_p0, void * __kf_p1) {
    (hal_rx_proc_phyrx_all_sigb_tlv_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_ru_info_details_be(void * __kf_p0, void * __kf_p1) {
    (hal_rx_ru_info_details_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_pn_num_be(uint8_t * __kf_p0, uint64_t * __kf_p1) {
    (hal_rx_tlv_get_pn_num_be)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_wbm_get_cookie_convert_done(void * __kf_p0) {
    return (hal_rx_wbm_get_cookie_convert_done)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_set_reo_ent_desc_reo_dest_ind_be(uint8_t * __kf_p0, uint32_t __kf_p1) {
    (hal_set_reo_ent_desc_reo_dest_ind_be)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_t13_hal_read32_mb(struct hal_soc * __kf_p0, uint32_t __kf_p1) {
    return (hal_read32_mb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_t13_hal_write32_mb(struct hal_soc * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (hal_write32_mb)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU hal_be_generic_api | 16 static-inline wrappers | 0 asm helpers | tracepoints=false */
