/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::ce_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/targcfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/targaddrs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/uapi/linux/a_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_assignment.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_tasklet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wbuff/inc/wbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/mp_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_hang_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c6_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_ce_h2t_tx_ce_cleanup(struct CE_handle * __kf_p0) {
    (ce_h2t_tx_ce_cleanup)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_ce_pkt_error_count_incr(struct HIF_CE_state * __kf_p0, enum ol_ath_hif_pkt_ecodes __kf_p1) {
    (ce_pkt_error_count_incr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_ce_t2h_msg_ce_cleanup(struct CE_handle * __kf_p0) {
    (ce_t2h_msg_ce_cleanup)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hif_is_attribute_set(struct hif_softc * __kf_p0, uint32_t __kf_p1) {
    return (hif_is_attribute_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hif_is_nss_wifi_enabled(struct hif_softc * __kf_p0) {
    return (hif_is_nss_wifi_enabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_dec(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_inc(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_inc)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_init(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_init)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_read(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_read)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_qdf_create_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (qdf_create_work)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_destroy_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    (qdf_destroy_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_lro_deinit(qdf_lro_ctx_t __kf_p0) {
    (qdf_lro_deinit)(__kf_p0);
}

qdf_lro_ctx_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_lro_init(void) {
    return (qdf_lro_init)();
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_alloc_fl(qdf_device_t __kf_p0, qdf_size_t __kf_p1, int __kf_p2, int __kf_p3, int __kf_p4, const char * __kf_p5, uint32_t __kf_p6) {
    return (qdf_nbuf_alloc_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_free(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_free)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_get_frag_is_wordstream(qdf_nbuf_t __kf_p0, int __kf_p1) {
    return (qdf_nbuf_get_frag_is_wordstream)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_get_frag_len(qdf_nbuf_t __kf_p0, int __kf_p1) {
    return (qdf_nbuf_get_frag_len)(__kf_p0, __kf_p1);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_get_frag_paddr(qdf_nbuf_t __kf_p0, unsigned int __kf_p1) {
    return (qdf_nbuf_get_frag_paddr)(__kf_p0, __kf_p1);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_len(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_len)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_map_single(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    return (qdf_nbuf_map_single)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_set_pktlen(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    (qdf_nbuf_set_pktlen)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_unmap_single(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    (qdf_nbuf_unmap_single)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_sched_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    return (qdf_sched_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_lock_bh(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_bh)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_unlock_bh(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_spinlock_destroy(qdf_spinlock_t * __kf_p0) {
    (qdf_spinlock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_free(qdf_timer_t * __kf_p0) {
    (qdf_timer_free)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_init(qdf_handle_t __kf_p0, qdf_timer_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3, QDF_TIMER_TYPE __kf_p4) {
    return (qdf_timer_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_mod(qdf_timer_t * __kf_p0, int __kf_p1) {
    return (qdf_timer_mod)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_stop(qdf_timer_t * __kf_p0) {
    return (qdf_timer_stop)(__kf_p0);
}

/* TU ce_main | 35 static-inline wrappers | 0 asm helpers | tracepoints=false */
