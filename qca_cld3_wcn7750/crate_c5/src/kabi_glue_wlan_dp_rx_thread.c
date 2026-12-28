/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_rx_thread */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_rx_thread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_prealloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_os_rx_handles_from_vdev(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, ol_txrx_rx_fp * __kf_p2, ol_osif_vdev_handle * __kf_p3) {
    (cdp_get_os_rx_handles_from_vdev)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_register_rx_refill_thread_sched_handler(ol_txrx_soc_handle __kf_p0, void (*__kf_p1)(struct cdp_soc_t *)) {
    (cdp_register_rx_refill_thread_sched_handler)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_get_dp_txrx_handle(ol_txrx_soc_handle __kf_p0) {
    return (cdp_soc_get_dp_txrx_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_set_dp_txrx_handle(ol_txrx_soc_handle __kf_p0, void * __kf_p1) {
    (cdp_soc_set_dp_txrx_handle)(__kf_p0, __kf_p1);
}

struct dp_pdev * __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_pdev_from_soc_pdev_id_wifi3(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_pdev_from_soc_pdev_id_wifi3)(__kf_p0, __kf_p1);
}

struct cdp_pdev * __kabi_wrap_qca_cld3_wcn7750_c5_dp_pdev_to_cdp_pdev(struct dp_pdev * __kf_p0) {
    return (dp_pdev_to_cdp_pdev)(__kf_p0);
}

struct dp_txrx_handle_cmn * __kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_thread_get_txrx_handle(struct dp_rx_tm_handle_cmn * __kf_p0) {
    return (dp_rx_thread_get_txrx_handle)(__kf_p0);
}

struct dp_txrx_handle_cmn * __kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_get_cmn_hdl_frm_ext_hdl(struct dp_txrx_handle * __kf_p0) {
    return (dp_txrx_get_cmn_hdl_frm_ext_hdl)(__kf_p0);
}

ol_txrx_soc_handle __kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_get_soc_from_ext_handle(struct dp_txrx_handle_cmn * __kf_p0) {
    return (dp_txrx_get_soc_from_ext_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_local_bh_disable(void) {
    (qdf_local_bh_disable)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_local_bh_enable(void) {
    (qdf_local_bh_enable)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_napi_disable(struct napi_struct * __kf_p0) {
    (qdf_napi_disable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_napi_enable(struct napi_struct * __kf_p0) {
    (qdf_napi_enable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_append_ext_list(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_size_t __kf_p2) {
    (qdf_nbuf_append_ext_list)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_ext_list(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_ext_list)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_list_free(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_list_free)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_dequeue(qdf_nbuf_queue_head_t * __kf_p0) {
    return (qdf_nbuf_queue_head_dequeue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_enqueue_tail(qdf_nbuf_queue_head_t * __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_queue_head_enqueue_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_init(qdf_nbuf_queue_head_t * __kf_p0) {
    (qdf_nbuf_queue_head_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_lock(qdf_nbuf_queue_head_t * __kf_p0) {
    (qdf_nbuf_queue_head_lock)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_qlen(qdf_nbuf_queue_head_t * __kf_p0) {
    return (qdf_nbuf_queue_head_qlen)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_unlock(qdf_nbuf_queue_head_t * __kf_p0) {
    (qdf_nbuf_queue_head_unlock)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_next(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_queue_next)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_unlink_no_lock(qdf_nbuf_t __kf_p0, qdf_nbuf_queue_head_t * __kf_p1) {
    (qdf_nbuf_unlink_no_lock)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_create_dummy_if(struct qdf_net_if ** __kf_p0) {
    return (qdf_net_if_create_dummy_if)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_destroy_dummy_if(struct qdf_net_if * __kf_p0) {
    (qdf_net_if_destroy_dummy_if)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_hold_dev(struct qdf_net_if * __kf_p0) {
    return (qdf_net_if_hold_dev)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_release_dev(struct qdf_net_if * __kf_p0) {
    return (qdf_net_if_release_dev)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_netif_napi_add(struct net_device * __kf_p0, struct napi_struct * __kf_p1, int (*__kf_p2)(struct napi_struct *, int), int __kf_p3) {
    (qdf_netif_napi_add)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_netif_napi_del(struct napi_struct * __kf_p0) {
    (qdf_netif_napi_del)(__kf_p0);
}

/* TU wlan_dp_rx_thread | 30 static-inline wrappers | 0 asm helpers | tracepoints=false */
