/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::epping_txrx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/wni_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/ptt/inc/wlan_ptt_sock_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/inc/epping_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/inc/epping_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_net_if.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_netif_tx_disable(struct net_device * __kf_p0) {
    (netif_tx_disable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_netif_tx_start_all_queues(struct net_device * __kf_p0) {
    (netif_tx_start_all_queues)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_netif_wake_queue(struct net_device * __kf_p0) {
    (netif_wake_queue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_free(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_free)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_init(qdf_nbuf_queue_t * __kf_p0) {
    (qdf_nbuf_queue_init)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_len(qdf_nbuf_queue_t * __kf_p0) {
    return (qdf_nbuf_queue_len)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_remove(qdf_nbuf_queue_t * __kf_p0) {
    return (qdf_nbuf_queue_remove)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_acquire_skb(qdf_nbuf_t __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    (qdf_net_buf_debug_acquire_skb)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_update_net_device_dev_addr(struct net_device * __kf_p0, const void * __kf_p1, size_t __kf_p2) {
    (qdf_net_update_net_device_dev_addr)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_free(qdf_timer_t * __kf_p0) {
    (qdf_timer_free)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_init(qdf_handle_t __kf_p0, qdf_timer_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3, QDF_TIMER_TYPE __kf_p4) {
    return (qdf_timer_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU epping_txrx | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
