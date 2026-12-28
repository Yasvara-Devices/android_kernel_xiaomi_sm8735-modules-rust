/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_tsf */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/errqueue.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ll_lt_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/ol/inc/ol_txrx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_get_uplink_delay(ol_txrx_soc_handle __kf_p0, uint32_t __kf_p1, uint32_t * __kf_p2) {
    return (cdp_get_uplink_delay)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_delta_tsf(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    (cdp_set_delta_tsf)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_tsf_ul_delay_report(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    return (cdp_set_tsf_ul_delay_report)(__kf_p0, __kf_p1, __kf_p2);
}

u64 __kabi_wrap_qca_cld3_wcn7750_c0_ktime_get_ns(void) {
    return (ktime_get_ns)();
}

u64 __kabi_wrap_qca_cld3_wcn7750_c0_ktime_get_real_ns(void) {
    return (ktime_get_real_ns)();
}

ktime_t __kabi_wrap_qca_cld3_wcn7750_c0_ktime_set(const s64 __kf_p0, const unsigned long __kf_p1) {
    return (ktime_set)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_log_timestamp_to_usecs(uint64_t __kf_p0) {
    return (qdf_log_timestamp_to_usecs)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_clone(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_clone)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_free(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_free)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_net_buf_debug_release_skb(qdf_nbuf_t __kf_p0) {
    (qdf_net_buf_debug_release_skb)(__kf_p0);
}

unsigned char * __kabi_wrap_qca_cld3_wcn7750_c0_skb_end_pointer(const struct sk_buff * __kf_p0) {
    return (skb_end_pointer)(__kf_p0);
}

struct skb_shared_hwtstamps * __kabi_wrap_qca_cld3_wcn7750_c0_skb_hwtstamps(struct sk_buff * __kf_p0) {
    return (skb_hwtstamps)(__kf_p0);
}

/* TU wlan_hdd_tsf | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
