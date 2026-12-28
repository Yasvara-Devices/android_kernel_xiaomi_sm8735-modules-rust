/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_mon_status_1.0 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_mon_1.0.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_1.0.h"

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_convert_enc_to_cdp_enc(struct mon_rx_user_status * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (dp_convert_enc_to_cdp_enc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_ppdu_status_reset(struct dp_mon_mac * __kf_p0) {
    (dp_mon_rx_ppdu_status_reset)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_handle_local_pkt_capture(struct dp_pdev * __kf_p0, struct hal_rx_ppdu_info * __kf_p1, qdf_nbuf_t __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4) {
    return (dp_rx_handle_local_pkt_capture)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_handle_ppdu_stats(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, struct hal_rx_ppdu_info * __kf_p2) {
    (dp_rx_handle_ppdu_stats)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mcopy_process_ppdu_info(struct dp_pdev * __kf_p0, struct hal_rx_ppdu_info * __kf_p1, uint32_t __kf_p2) {
    (dp_rx_mcopy_process_ppdu_info)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_init_dbg_ppdu_stats(struct hal_rx_ppdu_info * __kf_p0, struct cdp_pdev_mon_stats * __kf_p1) {
    (dp_rx_mon_init_dbg_ppdu_stats)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_dbg_ppdu_stats(struct hal_rx_ppdu_info * __kf_p0, struct cdp_pdev_mon_stats * __kf_p1) {
    (dp_rx_mon_update_dbg_ppdu_stats)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_user_ctrl_frame_stats(struct dp_pdev * __kf_p0, struct hal_rx_ppdu_info * __kf_p1) {
    (dp_rx_mon_update_user_ctrl_frame_stats)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_process_mcopy_mode(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, struct hal_rx_ppdu_info * __kf_p2, uint32_t __kf_p3, qdf_nbuf_t __kf_p4) {
    (dp_rx_process_mcopy_mode)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_rx_status_done(uint8_t * __kf_p0) {
    return (hal_get_rx_status_done)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_status_get_next_tlv(uint8_t * __kf_p0, bool __kf_p1) {
    return (hal_rx_status_get_next_tlv)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_status_get_tlv_info(void * __kf_p0, void * __kf_p1, hal_soc_handle_t __kf_p2, qdf_nbuf_t __kf_p3) {
    return (hal_rx_status_get_tlv_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_dec_hp(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_src_dec_hp)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_get_cur_hp_n_move_next(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_get_cur_hp_n_move_next)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_peek_n_get_next_next(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_peek_n_get_next_next)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_queue_empty(qdf_nbuf_queue_t * __kf_p0) {
    return (qdf_nbuf_is_queue_empty)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_sync_for_cpu(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    (qdf_nbuf_sync_for_cpu)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU dp_rx_mon_status_1.0 | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
