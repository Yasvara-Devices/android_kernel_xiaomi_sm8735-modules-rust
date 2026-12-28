/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_be */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rings.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_api.h"

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_desc_pool_get_cmem_base(uint8_t __kf_p0, uint8_t __kf_p1, enum qdf_dp_desc_type __kf_p2) {
    return (dp_desc_pool_get_cmem_base)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_soc_be * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_be_soc_from_dp_soc(struct dp_soc * __kf_p0) {
    return (dp_get_be_soc_from_dp_soc)(__kf_p0);
}

struct dp_vdev_be * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_be_vdev_from_dp_vdev(struct dp_vdev * __kf_p0) {
    return (dp_get_be_vdev_from_dp_vdev)(__kf_p0);
}

dp_mlo_dev_obj_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mlo_dev_list_obj(struct dp_soc_be * __kf_p0) {
    return (dp_get_mlo_dev_list_obj)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rx_hash_key_bytes(struct cdp_lro_hash_config * __kf_p0) {
    (dp_get_rx_hash_key_bytes)(__kf_p0);
}

struct dp_srng * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rxdma_ring(struct dp_pdev * __kf_p0, int __kf_p1) {
    return (dp_get_rxdma_ring)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_mlo_get_chip_id(struct dp_soc * __kf_p0) {
    return (dp_mlo_get_chip_id)(__kf_p0);
}

dp_mld_peer_hash_obj_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_mlo_get_peer_hash_obj(struct dp_soc * __kf_p0) {
    return (dp_mlo_get_peer_hash_obj)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mlo_update_link_to_pdev_unmap(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1) {
    (dp_mlo_update_link_to_pdev_unmap)(__kf_p0, __kf_p1);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_get_context_size_be(enum dp_context_type __kf_p0) {
    return (dp_mon_get_context_size_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_mlo_fill_params(struct dp_pdev * __kf_p0, struct cdp_pdev_attach_params * __kf_p1) {
    (dp_pdev_mlo_fill_params)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_reorder_queue_setup_be(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (dp_peer_rx_reorder_queue_setup_be)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_print_peer_ast_entries(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, void * __kf_p2) {
    (dp_print_peer_ast_entries)(__kf_p0, __kf_p1, __kf_p2);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_reo_qdesc_addr_be(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2, struct dp_txrx_peer * __kf_p3, unsigned int __kf_p4) {
    return (dp_rx_get_reo_qdesc_addr_be)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_peer_metadata_peer_id_get_be(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_rx_peer_metadata_peer_id_get_be)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_link_id_be(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1, uint32_t __kf_p2) {
    (dp_rx_set_link_id_be)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_get_num_soc_be(struct dp_soc * __kf_p0) {
    return (dp_soc_get_num_soc_be)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_mlo_fill_params(struct dp_soc * __kf_p0, struct cdp_soc_attach_params * __kf_p1) {
    (dp_soc_mlo_fill_params)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_tx_comp_ring_desc_mark_invalid(struct dp_soc * __kf_p0, struct dp_srng * __kf_p1) {
    (dp_srng_tx_comp_ring_desc_mark_invalid)(__kf_p0, __kf_p1);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_fast_send_be(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1, qdf_nbuf_t __kf_p2) {
    return (dp_tx_fast_send_be)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_cmem_write(hal_soc_handle_t __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (hal_cmem_write)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_en_mcast_fp_data_filter(hal_soc_handle_t __kf_p0) {
    return (hal_rx_en_mcast_fp_data_filter)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_start_offset_get(hal_soc_handle_t __kf_p0) {
    return (hal_rx_mpdu_start_offset_get)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_offset_get(hal_soc_handle_t __kf_p0) {
    return (hal_rx_msdu_end_offset_get)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_get_wbm_sw0_bm_id(void) {
    return (hal_tx_get_wbm_sw0_bm_id)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_vdev_mcast_ctrl_set(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (hal_tx_vdev_mcast_ctrl_set)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_vdev_mismatch_routing_set(hal_soc_handle_t __kf_p0, enum hal_tx_vdev_mismatch_notify __kf_p1) {
    (hal_tx_vdev_mismatch_routing_set)(__kf_p0, __kf_p1);
}

/* TU dp_be | 27 static-inline wrappers | 0 asm helpers | tracepoints=false */
