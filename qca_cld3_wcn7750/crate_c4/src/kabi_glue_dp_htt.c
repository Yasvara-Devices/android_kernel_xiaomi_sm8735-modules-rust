/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_htt */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt_ppdu_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wbuff/inc/wbuff.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_DP_HTT_SEND_HTC_PKT(struct htt_soc * __kf_p0, struct dp_htt_htc_pkt * __kf_p1, uint8_t __kf_p2, uint8_t * __kf_p3) {
    return (DP_HTT_SEND_HTC_PKT)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_host_pdev_id_for_target_pdev_id(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_get_host_pdev_id_for_target_pdev_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_hif_update_pipe_callback(struct dp_soc * __kf_p0, void * __kf_p1, QDF_STATUS (*__kf_p2)(void *, struct sk_buff *, unsigned char), uint8_t __kf_p3) {
    (dp_hif_update_pipe_callback)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

enum htt_srng_ring_id __kabi_wrap_qca_cld3_wcn7750_c4_dp_htt_get_mon_htt_ring_id(struct dp_soc * __kf_p0, enum hal_ring_type __kf_p1) {
    return (dp_htt_get_mon_htt_ring_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_config_packet_type_subtype(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2, uint32_t __kf_p3) {
    (dp_mon_rx_config_packet_type_subtype)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_enable_fpmo(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2) {
    (dp_mon_rx_enable_fpmo)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_enable_mpdu_logging(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2) {
    (dp_mon_rx_enable_mpdu_logging)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_enable_pkt_tlv_offset(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2) {
    (dp_mon_rx_enable_pkt_tlv_offset)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_hdr_length_set(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2) {
    (dp_mon_rx_hdr_length_set)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_mac_filter_set(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2) {
    (dp_mon_rx_mac_filter_set)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_packet_length_set(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2) {
    (dp_mon_rx_packet_length_set)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_wmask_subscribe(struct dp_soc * __kf_p0, uint32_t * __kf_p1, int __kf_p2, struct htt_rx_ring_tlv_filter * __kf_p3) {
    (dp_mon_rx_wmask_subscribe)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_ppdu_stats_ind_handler(struct htt_soc * __kf_p0, uint32_t * __kf_p1, qdf_nbuf_t __kf_p2) {
    return (dp_monitor_ppdu_stats_ind_handler)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_ast_index_flow_queue_map_create(void * __kf_p0, bool __kf_p1, uint16_t __kf_p2, uint8_t * __kf_p3, struct dp_ast_flow_override_info * __kf_p4) {
    (dp_peer_ast_index_flow_queue_map_create)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_enable(struct dp_soc * __kf_p0, uint32_t * __kf_p1, struct htt_rx_ring_tlv_filter * __kf_p2) {
    (dp_rx_mon_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_hw_hptp(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3, uint8_t __kf_p4) {
    (hal_get_hw_hptp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_sw_hptp(void * __kf_p0, hal_ring_handle_t __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3) {
    (hal_get_sw_hptp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_hp_addr(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_get_hp_addr)(__kf_p0, __kf_p1);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_tp_addr(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_get_tp_addr)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_htc_packet_get_magic_cookie(HTC_PACKET * __kf_p0) {
    return (htc_packet_get_magic_cookie)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_htc_packet_set_magic_cookie(HTC_PACKET * __kf_p0, uint32_t __kf_p1) {
    (htc_packet_set_magic_cookie)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_htt_event_record(struct htt_logger * __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (htt_event_record)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_htt_interface_logging_deinit(struct htt_logger * __kf_p0) {
    (htt_interface_logging_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_htt_interface_logging_init(struct htt_logger ** __kf_p0, struct cdp_ctrl_objmgr_psoc * __kf_p1) {
    (htt_interface_logging_init)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_disable_work(qdf_work_t * __kf_p0) {
    return (qdf_disable_work)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_flush_work(qdf_work_t * __kf_p0) {
    (qdf_flush_work)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_system_timestamp(void) {
    return (qdf_get_system_timestamp)();
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_put_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_put_tail)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_sched_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    return (qdf_sched_work)(__kf_p0, __kf_p1);
}

/* TU dp_htt | 29 static-inline wrappers | 0 asm helpers | tracepoints=false */
