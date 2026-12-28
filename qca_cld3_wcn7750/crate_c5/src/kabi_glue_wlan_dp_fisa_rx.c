/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_fisa_rx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_rx_flow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_stc.h"

__u32 __kabi_wrap_qca_cld3_wcn7750_c5___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

struct dp_vdev * __kabi_wrap_qca_cld3_wcn7750_c5_dp_vdev_get_ref_by_id(struct dp_soc * __kf_p0, uint8_t __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_vdev_get_ref_by_id)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_dump_pkt_tlvs(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint8_t __kf_p2) {
    (hal_rx_dump_pkt_tlvs)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_fisa_cumulative_ip_length(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_fisa_cumulative_ip_length)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_fisa_flow_agg_continuation(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_fisa_flow_agg_continuation)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_fisa_flow_agg_count(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_get_fisa_flow_agg_count)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_l3_l4_offsets(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3) {
    return (hal_rx_get_l3_l4_offsets)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_proto_params(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, void * __kf_p2) {
    return (hal_rx_get_proto_params)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_cce_match_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_cce_match_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_end_l3_hdr_padding_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_end_l3_hdr_padding_get)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_fse_metadata_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_fse_metadata_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_get_flow_params(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, bool * __kf_p2, bool * __kf_p3, uint32_t * __kf_p4) {
    (hal_rx_msdu_get_flow_params)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_get_reo_destination_indication(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint32_t * __kf_p2) {
    (hal_rx_msdu_get_reo_destination_indication)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_start_msdu_len_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1) {
    return (hal_rx_msdu_start_msdu_len_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_tlv_csum_err_get(hal_soc_handle_t __kf_p0, uint8_t * __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3, uint32_t * __kf_p4) {
    (hal_rx_tlv_csum_err_get)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

__sum16 __kabi_wrap_qca_cld3_wcn7750_c5_ip_fast_csum(const void * __kf_p0, unsigned int __kf_p1) {
    return (ip_fast_csum)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_inc_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_inc_return)(__kf_p0);
}

__sum16 __kabi_wrap_qca_cld3_wcn7750_c5_qdf_csum_tcpudp_magic(uint32_t __kf_p0, uint32_t __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4) {
    return (qdf_csum_tcpudp_magic)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_ip_fast_csum(qdf_net_iphdr_t * __kf_p0, uint8_t __kf_p1) {
    return (qdf_ip_fast_csum)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_list_size(qdf_list_t * __kf_p0) {
    return (qdf_list_size)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_only_data_len(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_only_data_len)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_rx_reo_dest_ind_or_sw_excpt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_rx_reo_dest_ind_or_sw_excpt)(__kf_p0);
}

qdf_nbuf_shared_info_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_shinfo(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_shinfo)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_head(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_head)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_da_mcbc(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_da_mcbc)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_exc_frame(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_exc_frame)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_pull_head(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_pull_head)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_push_head(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_push_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_csum_offset(qdf_nbuf_t __kf_p0, uint16_t __kf_p1) {
    (qdf_nbuf_set_csum_offset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_csum_start(qdf_nbuf_t __kf_p0, uint16_t __kf_p1) {
    (qdf_nbuf_set_csum_start)(__kf_p0, __kf_p1);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_data_len(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_nbuf_set_data_len)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_gso_segs(qdf_nbuf_t __kf_p0, uint16_t __kf_p1) {
    (qdf_nbuf_set_gso_segs)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_gso_size(qdf_nbuf_t __kf_p0, unsigned int __kf_p1) {
    (qdf_nbuf_set_gso_size)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_gso_type_udp_l4(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_set_gso_type_udp_l4)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_hash(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    (qdf_nbuf_set_hash)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_ip_summed_partial(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_set_ip_summed_partial)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_is_frag(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_set_is_frag)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_len(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    (qdf_nbuf_set_len)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_queue_work(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1, qdf_work_t * __kf_p2) {
    return (qdf_queue_work)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_cfg_is_rx_fisa_lru_del_enabled(struct wlan_dp_psoc_cfg * __kf_p0) {
    return (wlan_dp_cfg_is_rx_fisa_lru_del_enabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_rx_flow_retire_ind(struct wlan_dp_psoc_context * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (wlan_dp_stc_rx_flow_retire_ind)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_dp_fisa_rx | 41 static-inline wrappers | 0 asm helpers | tracepoints=false */
