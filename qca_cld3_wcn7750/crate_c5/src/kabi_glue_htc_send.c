/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::htc_send */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_credit_history.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

PDL_LIST __kabi_wrap_qca_cld3_wcn7750_c5_dl_list_insert_head(PDL_LIST __kf_p0, PDL_LIST __kf_p1) {
    return (dl_list_insert_head)(__kf_p0, __kf_p1);
}

PDL_LIST __kabi_wrap_qca_cld3_wcn7750_c5_dl_list_insert_tail(PDL_LIST __kf_p0, PDL_LIST __kf_p1) {
    return (dl_list_insert_tail)(__kf_p0, __kf_p1);
}

PDL_LIST __kabi_wrap_qca_cld3_wcn7750_c5_dl_list_remove(PDL_LIST __kf_p0) {
    return (dl_list_remove)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dl_list_transfer_items_to_head(PDL_LIST __kf_p0, PDL_LIST __kf_p1) {
    (dl_list_transfer_items_to_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dl_list_transfer_items_to_tail(PDL_LIST __kf_p0, PDL_LIST __kf_p1) {
    (dl_list_transfer_items_to_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_latency_detect_credit_record_time(enum hif_credit_exchange_type __kf_p0, struct hif_opaque_softc * __kf_p1) {
    (hif_latency_detect_credit_record_time)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_system_pm_set_state_suspending(struct hif_opaque_softc * __kf_p0) {
    (hif_system_pm_set_state_suspending)(__kf_p0);
}

HTC_PACKET * __kabi_wrap_qca_cld3_wcn7750_c5_htc_get_pkt_at_head(HTC_PACKET_QUEUE * __kf_p0) {
    return (htc_get_pkt_at_head)(__kf_p0);
}

HTC_PACKET * __kabi_wrap_qca_cld3_wcn7750_c5_htc_packet_dequeue(HTC_PACKET_QUEUE * __kf_p0) {
    return (htc_packet_dequeue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_htc_packet_set_magic_cookie(HTC_PACKET * __kf_p0, uint32_t __kf_p1) {
    (htc_packet_set_magic_cookie)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_htc_send_complete_check(HTC_ENDPOINT * __kf_p0, int __kf_p1) {
    (htc_send_complete_check)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_htc_send_complete_poll_timer_start(HTC_ENDPOINT * __kf_p0) {
    (htc_send_complete_poll_timer_start)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_htc_send_complete_poll_timer_stop(HTC_ENDPOINT * __kf_p0) {
    (htc_send_complete_poll_timer_stop)(__kf_p0);
}

unsigned char * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_frag_vaddr(qdf_nbuf_t __kf_p0, int __kf_p1) {
    return (qdf_nbuf_get_frag_vaddr)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_num_frags(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_num_frags)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_headroom(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_headroom)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_map(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    return (qdf_nbuf_map)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_trim_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    (qdf_nbuf_trim_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_unmap(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    (qdf_nbuf_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU htc_send | 19 static-inline wrappers | 0 asm helpers | tracepoints=false */
