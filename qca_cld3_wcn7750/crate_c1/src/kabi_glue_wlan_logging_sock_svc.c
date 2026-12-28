/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_logging_sock_svc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_logging_sock_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/panic_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mc_timer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_timer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/ptt/inc/wlan_ptt_sock_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/inc/host_diag_core_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/inc/host_diag_core_log.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_str.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/ani_global.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/pktlog/include/pktlog_ac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_ucfg_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cdp_deregister_packetdump_cb(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_deregister_packetdump_cb)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_cdp_get_opmode(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_get_opmode)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cdp_register_packetdump_cb(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void (*__kf_p2)(struct cdp_soc_t *, unsigned char, unsigned char, struct sk_buff *, enum qdf_dp_tx_rx_status, enum qdf_pkt_type), void (*__kf_p3)(struct cdp_soc_t *, unsigned char, unsigned char, struct sk_buff *, enum qdf_dp_tx_rx_status, enum qdf_pkt_type)) {
    (cdp_register_packetdump_cb)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct task_struct * __kabi_wrap_qca_cld3_wcn7750_c1_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_test_and_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_and_clear_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_test_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_minidump_log(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_minidump_remove(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_remove)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_stop(qdf_timer_t * __kf_p0) {
    return (qdf_timer_stop)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_skb_headroom(const struct sk_buff * __kf_p0) {
    return (skb_headroom)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_skb_tailroom(const struct sk_buff * __kf_p0) {
    return (skb_tailroom)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_t52_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU wlan_logging_sock_svc | 21 static-inline wrappers | 0 asm helpers | tracepoints=false */
