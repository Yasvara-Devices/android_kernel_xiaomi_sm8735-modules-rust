/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_tx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_htt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/enet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_hist.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_swlm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_reg.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4___dp_assert_always_internal(bool __kf_p0) {
    return (__dp_assert_always_internal)(__kf_p0);
}

__u16 __kabi_wrap_qca_cld3_wcn7750_c4___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

__u32 __kabi_wrap_qca_cld3_wcn7750_c4___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_completion_indication_for_stack(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, struct dp_txrx_peer * __kf_p2, struct hal_tx_completion_status * __kf_p3, qdf_nbuf_t __kf_p4, uint64_t __kf_p5) {
    return (dp_get_completion_indication_for_stack)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_ext_tx_desc_pool_num(struct dp_soc * __kf_p0) {
    return (dp_get_ext_tx_desc_pool_num)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mcs_array_index_by_pkt_type_mcs(uint32_t __kf_p0, uint32_t __kf_p1) {
    return (dp_get_mcs_array_index_by_pkt_type_mcs)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rtpm_tput_policy_requirement(struct dp_soc * __kf_p0) {
    return (dp_get_rtpm_tput_policy_requirement)(__kf_p0);
}

struct dp_tx_desc_pool_s * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_desc_pool(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_tx_desc_pool)(__kf_p0, __kf_p1);
}

struct dp_tx_desc_pool_s * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_desc_pool_wrapper(struct dp_soc * __kf_p0) {
    return (dp_get_tx_desc_pool_wrapper)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_is_vdev_tx_delay_stats_enabled(struct dp_vdev * __kf_p0) {
    return (dp_is_vdev_tx_delay_stats_enabled)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_add_to_comp_queue(struct dp_soc * __kf_p0, struct dp_tx_desc_s * __kf_p1, struct hal_tx_completion_status * __kf_p2, uint16_t __kf_p3) {
    return (dp_monitor_tx_add_to_comp_queue)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_is_wds_ext_peer(struct dp_txrx_peer * __kf_p0) {
    return (dp_peer_is_wds_ext_peer)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_ppeds_tx_desc_free(struct dp_soc * __kf_p0, struct dp_tx_desc_s * __kf_p1) {
    return (dp_ppeds_tx_desc_free)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_get(struct dp_soc * __kf_p0) {
    return (dp_runtime_get)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_put(struct dp_soc * __kf_p0) {
    return (dp_runtime_put)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_send_completion_to_pkt_capture(struct dp_soc * __kf_p0, struct dp_tx_desc_s * __kf_p1, struct hal_tx_completion_status * __kf_p2) {
    (dp_send_completion_to_pkt_capture)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_access_end(struct dp_intr * __kf_p0, struct dp_soc * __kf_p1, hal_ring_handle_t __kf_p2) {
    (dp_srng_access_end)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_access_start(struct dp_intr * __kf_p0, struct dp_soc * __kf_p1, hal_ring_handle_t __kf_p2) {
    return (dp_srng_access_start)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_dst_get_next(struct dp_soc * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (dp_srng_dst_get_next)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_dst_inv_cached_descs(struct dp_soc * __kf_p0, hal_ring_handle_t __kf_p1, uint32_t __kf_p2) {
    return (dp_srng_dst_inv_cached_descs)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_dst_prefetch_32_byte_desc(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, uint32_t __kf_p2) {
    return (dp_srng_dst_prefetch_32_byte_desc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_stats_tso_segment_histogram_update(struct dp_pdev * __kf_p0, uint8_t __kf_p1) {
    (dp_stats_tso_segment_histogram_update)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_swlm_query_policy(struct dp_soc * __kf_p0, int __kf_p1, union swlm_data __kf_p2) {
    return (dp_swlm_query_policy)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_swlm_tcl_pre_check(struct dp_soc * __kf_p0, struct dp_swlm_tcl_data * __kf_p1) {
    return (dp_swlm_tcl_pre_check)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_swlm_tcl_reset_session_data(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_swlm_tcl_reset_session_data)(__kf_p0, __kf_p1);
}

struct qdf_tso_num_seg_elem_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_num_seg_alloc(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_tso_num_seg_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_num_seg_free(struct dp_soc * __kf_p0, uint8_t __kf_p1, struct qdf_tso_num_seg_elem_t * __kf_p2) {
    (dp_tso_num_seg_free)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_packet_update(struct dp_pdev * __kf_p0, uint32_t __kf_p1, qdf_nbuf_t __kf_p2, uint16_t __kf_p3) {
    (dp_tso_packet_update)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_segment_stats_update(struct dp_pdev * __kf_p0, struct qdf_tso_seg_elem_t * __kf_p1, uint32_t __kf_p2) {
    (dp_tso_segment_stats_update)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_check_if_more_desc_available(uint32_t __kf_p0, uint32_t __kf_p1, hal_ring_handle_t __kf_p2, hal_soc_handle_t __kf_p3) {
    return (dp_tx_check_if_more_desc_available)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_comp_process_tx_status_n_desc_wrapper(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, struct dp_tx_desc_s * __kf_p2, struct hal_tx_completion_status * __kf_p3, struct dp_txrx_peer * __kf_p4, uint8_t __kf_p5) {
    (dp_tx_comp_process_tx_status_n_desc_wrapper)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_check_corruption(struct dp_tx_desc_s * __kf_p0) {
    (dp_tx_desc_check_corruption)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_clear(struct dp_tx_desc_s * __kf_p0) {
    (dp_tx_desc_clear)(__kf_p0);
}

struct dp_tx_desc_s * __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_find(struct dp_soc * __kf_p0, uint8_t __kf_p1, uint16_t __kf_p2, uint16_t __kf_p3, bool __kf_p4) {
    return (dp_tx_desc_find)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_free_list(struct dp_tx_desc_pool_s * __kf_p0, struct dp_tx_desc_s * __kf_p1, struct dp_tx_desc_s * __kf_p2, uint32_t __kf_p3) {
    (dp_tx_desc_free_list)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_update_bcast_flag(struct dp_soc * __kf_p0, struct dp_tx_desc_s * __kf_p1, qdf_nbuf_t __kf_p2) {
    (dp_tx_desc_update_bcast_flag)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_update_fast_comp_flag(struct dp_soc * __kf_p0, struct dp_tx_desc_s * __kf_p1, uint8_t __kf_p2) {
    (dp_tx_desc_update_fast_comp_flag)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_dump_tx_desc(struct dp_tx_desc_s * __kf_p0) {
    (dp_tx_dump_tx_desc)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_exception_limit_check(struct dp_vdev * __kf_p0, uint8_t __kf_p1) {
    return (dp_tx_exception_limit_check)(__kf_p0, __kf_p1);
}

struct dp_tx_ext_desc_elem_s * __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_ext_desc_alloc(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_tx_ext_desc_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_ext_desc_free(struct dp_soc * __kf_p0, struct dp_tx_ext_desc_elem_s * __kf_p1, uint8_t __kf_p2) {
    (dp_tx_ext_desc_free)(__kf_p0, __kf_p1, __kf_p2);
}

hal_ring_handle_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_get_hal_ring_hdl(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_tx_get_hal_ring_hdl)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_get_pkt_len(struct dp_tx_desc_s * __kf_p0) {
    return (dp_tx_get_pkt_len)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_get_queue(struct dp_vdev * __kf_p0, qdf_nbuf_t __kf_p1, struct dp_tx_queue * __kf_p2) {
    (dp_tx_get_queue)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hal_ring_access_end(struct dp_soc * __kf_p0, hal_ring_handle_t __kf_p1) {
    (dp_tx_hal_ring_access_end)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hal_ring_access_end_reap(struct dp_soc * __kf_p0, hal_ring_handle_t __kf_p1) {
    (dp_tx_hal_ring_access_end_reap)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hal_ring_access_start(struct dp_soc * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (dp_tx_hal_ring_access_start)(__kf_p0, __kf_p1);
}

enum qdf_dp_tx_rx_status __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hw_to_qdf(uint16_t __kf_p0) {
    return (dp_tx_hw_to_qdf)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_limit_check(struct dp_vdev * __kf_p0, qdf_nbuf_t __kf_p1) {
    return (dp_tx_limit_check)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_me_free_buf(struct dp_pdev * __kf_p0, struct dp_tx_me_buf_t * __kf_p1) {
    (dp_tx_me_free_buf)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_dev_kfree_list(qdf_nbuf_queue_head_t * __kf_p0) {
    (dp_tx_nbuf_dev_kfree_list)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_dev_queue_free(qdf_nbuf_queue_head_t * __kf_p0, struct dp_tx_desc_s * __kf_p1) {
    (dp_tx_nbuf_dev_queue_free)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_dev_queue_free_no_flag(qdf_nbuf_queue_head_t * __kf_p0, qdf_nbuf_t __kf_p1) {
    (dp_tx_nbuf_dev_queue_free_no_flag)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_queue_head_init(qdf_nbuf_queue_head_t * __kf_p0) {
    (dp_tx_nbuf_queue_head_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_outstanding_dec(struct dp_pdev * __kf_p0) {
    (dp_tx_outstanding_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_outstanding_inc(struct dp_pdev * __kf_p0) {
    (dp_tx_outstanding_inc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_outstanding_sub(struct dp_pdev * __kf_p0, uint32_t __kf_p1) {
    (dp_tx_outstanding_sub)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_pkt_tracepoints_enabled(void) {
    return (dp_tx_pkt_tracepoints_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_prefetch_hw_sw_nbuf_desc(struct dp_soc * __kf_p0, hal_soc_handle_t __kf_p1, uint32_t __kf_p2, hal_ring_handle_t __kf_p3, void ** __kf_p4, struct dp_tx_desc_s ** __kf_p5, void * __kf_p6) {
    (dp_tx_prefetch_hw_sw_nbuf_desc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_send_pktlog(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, struct dp_tx_desc_s * __kf_p2, qdf_nbuf_t __kf_p3, enum qdf_dp_tx_rx_status __kf_p4) {
    (dp_tx_send_pktlog)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_set_nbuf_band(qdf_nbuf_t __kf_p0, struct dp_txrx_peer * __kf_p1, uint8_t __kf_p2) {
    (dp_tx_set_nbuf_band)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_tx_desc_s * __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_spcl_desc_alloc(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_tx_spcl_desc_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_spcl_desc_free(struct dp_soc * __kf_p0, struct dp_tx_desc_s * __kf_p1, uint8_t __kf_p2) {
    (dp_tx_spcl_desc_free)(__kf_p0, __kf_p1, __kf_p2);
}

struct qdf_tso_seg_elem_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_tso_desc_alloc(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_tx_tso_desc_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_tso_desc_free(struct dp_soc * __kf_p0, uint8_t __kf_p1, struct qdf_tso_seg_elem_t * __kf_p2) {
    (dp_tx_tso_desc_free)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_txrx_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_txrx_peer_get_ref_by_id(struct dp_soc * __kf_p0, uint16_t __kf_p1, dp_txrx_ref_handle * __kf_p2, enum dp_mod_id __kf_p3) {
    return (dp_txrx_peer_get_ref_by_id)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_update_tqm_rsn_cnt(struct dp_soc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint8_t __kf_p3) {
    (dp_update_tqm_rsn_cnt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_update_wbm_rsm_stats(struct dp_soc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (dp_update_wbm_rsm_stats)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_dump_comp_desc(void * __kf_p0) {
    (hal_dump_comp_desc)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_wbm_internal_error(hal_soc_handle_t __kf_p0, void * __kf_p1) {
    return (hal_get_wbm_internal_error)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_dec_tp(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_dst_dec_tp)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_num_valid(void * __kf_p0, hal_ring_handle_t __kf_p1, int __kf_p2) {
    return (hal_srng_dst_num_valid)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_num_valid_locked(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, int __kf_p2) {
    return (hal_srng_dst_num_valid_locked)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_peek_sync_locked(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_dst_peek_sync_locked)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_num_entries(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_get_num_entries)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_inc_flush_cnt(hal_ring_handle_t __kf_p0) {
    (hal_srng_inc_flush_cnt)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_set_event(hal_ring_handle_t __kf_p0, int __kf_p1) {
    (hal_srng_set_event)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_update_ring_usage_wm_no_lock(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_update_ring_usage_wm_no_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_desc_sync(void * __kf_p0, struct hal_tx_desc_comp_s * __kf_p1, bool __kf_p2) {
    (hal_tx_comp_desc_sync)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_buffer_source(hal_soc_handle_t __kf_p0, void * __kf_p1) {
    return (hal_tx_comp_get_buffer_source)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_buffer_type(void * __kf_p0) {
    return (hal_tx_comp_get_buffer_type)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_htt_desc(void * __kf_p0, uint8_t * __kf_p1) {
    (hal_tx_comp_get_htt_desc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_status(void * __kf_p0, void * __kf_p1, hal_soc_handle_t __kf_p2) {
    (hal_tx_comp_get_status)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_tx_status(void * __kf_p0) {
    return (hal_tx_comp_get_tx_status)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_get_frag_info(void * __kf_p0, uint8_t __kf_p1, qdf_dma_addr_t * __kf_p2, uint32_t * __kf_p3) {
    (hal_tx_ext_desc_get_frag_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_get_tso_enable(void * __kf_p0) {
    return (hal_tx_ext_desc_get_tso_enable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_buffer(void * __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2, uint16_t __kf_p3, uint16_t __kf_p4) {
    (hal_tx_ext_desc_set_buffer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_ip_id(void * __kf_p0, uint16_t __kf_p1) {
    (hal_tx_ext_desc_set_ip_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_msdu_length(void * __kf_p0, uint16_t __kf_p1, uint16_t __kf_p2) {
    (hal_tx_ext_desc_set_msdu_length)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_tcp_seq(void * __kf_p0, uint32_t __kf_p1) {
    (hal_tx_ext_desc_set_tcp_seq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_tso_flags(void * __kf_p0, uint32_t __kf_p1) {
    (hal_tx_ext_desc_set_tso_flags)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_sync(uint8_t * __kf_p0, uint8_t * __kf_p1) {
    (hal_tx_ext_desc_sync)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_add(int __kf_p0, qdf_atomic_t * __kf_p1) {
    (qdf_atomic_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_dmaaddr_to_32s(qdf_dma_addr_t __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2) {
    (qdf_dmaaddr_to_32s)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_dp_trace_log_pkt(uint8_t __kf_p0, struct sk_buff * __kf_p1, enum qdf_proto_dir __kf_p2, uint8_t __kf_p3, enum QDF_OPMODE __kf_p4) {
    return (qdf_dp_trace_log_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_real_get(void) {
    return (qdf_ktime_real_get)();
}

int64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_to_ms(qdf_ktime_t __kf_p0) {
    return (qdf_ktime_to_ms)(__kf_p0);
}

int64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_to_us(qdf_ktime_t __kf_p0) {
    return (qdf_ktime_to_us)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_unmap_page(qdf_device_t __kf_p0, qdf_dma_addr_t __kf_p1, size_t __kf_p2, qdf_dma_dir_t __kf_p3) {
    (qdf_mem_unmap_page)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_clone(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_clone)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_copy(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_copy)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_frag_map(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, int __kf_p2, qdf_dma_dir_t __kf_p3, int __kf_p4) {
    return (qdf_nbuf_frag_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_frag_size(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_nbuf_get_frag_size)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_nr_frags(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_nr_frags)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_priority(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_priority)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_timestamp(struct sk_buff * __kf_p0) {
    return (qdf_nbuf_get_timestamp)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tso_info(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, struct qdf_tso_info_t * __kf_p2) {
    return (qdf_nbuf_get_tso_info)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tso_num_seg(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_tso_num_seg)(__kf_p0);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tx_frag_paddr(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_tx_frag_paddr)(__kf_p0);
}

enum cb_ftype __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tx_ftype(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_tx_ftype)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_vdev_xmit_type(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_vdev_xmit_type)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_headlen(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_headlen)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_headroom(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_headroom)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_inc_users(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_inc_users)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_cloned(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_cloned)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_arp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_arp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_dhcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_dhcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_eapol_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_eapol_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv6_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv6_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_nonlinear(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_nonlinear)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_tso(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_tso)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_linearize(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_linearize)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_map_nbytes_single(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3) {
    return (qdf_nbuf_map_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_mapped_paddr_get(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_mapped_paddr_get)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_mapped_paddr_set(qdf_nbuf_t __kf_p0, qdf_dma_addr_t __kf_p1) {
    (qdf_nbuf_mapped_paddr_set)(__kf_p0, __kf_p1);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_realloc_headroom(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_nbuf_realloc_headroom)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_reset(qdf_nbuf_t __kf_p0, int __kf_p1, int __kf_p2) {
    (qdf_nbuf_reset)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_next(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_set_next)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_tx_notify_comp_get(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_tx_notify_comp_get)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_tx_set_band(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_tx_set_band)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    (qdf_nbuf_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_nbytes_single(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3) {
    (qdf_nbuf_unmap_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_nbytes_single_paddr(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_addr_t __kf_p2, qdf_dma_dir_t __kf_p3, int __kf_p4) {
    (qdf_nbuf_unmap_nbytes_single_paddr)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_tso_segment(qdf_device_t __kf_p0, struct qdf_tso_seg_elem_t * __kf_p1, bool __kf_p2) {
    (qdf_nbuf_unmap_tso_segment)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_system_ticks(void) {
    return (qdf_system_ticks)();
}

struct dp_tx_desc_s * __kabi_wrap_qca_cld3_wcn7750_c4_t50_dp_tx_desc_alloc(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_tx_desc_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_t50_dp_tx_desc_free(struct dp_soc * __kf_p0, struct dp_tx_desc_s * __kf_p1, uint8_t __kf_p2) {
    (dp_tx_desc_free)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU dp_tx | 138 static-inline wrappers | 0 asm helpers | tracepoints=false */
