/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::if_ipci */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_arp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_bmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_hw_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/mp_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_tasklet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/targaddrs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/dispatcher/ipci_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c6___qdf_trace_noop(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    (__qdf_trace_noop)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c6_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hif_ce_irq_remove_affinity_hint(int __kf_p0) {
    (hif_ce_irq_remove_affinity_hint)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hif_dummy_grp_done(struct hif_exec_context * __kf_p0, int __kf_p1) {
    return (hif_dummy_grp_done)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_hif_get_num_active_tasklets(struct hif_softc * __kf_p0) {
    return (hif_get_num_active_tasklets)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_hif_get_perf_cluster_bitmap(void) {
    return (hif_get_perf_cluster_bitmap)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hif_is_ep_vote_access_disabled(struct hif_softc * __kf_p0) {
    return (hif_is_ep_vote_access_disabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pfrm_disable_irq_nosync(struct device * __kf_p0, int __kf_p1) {
    (pfrm_disable_irq_nosync)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_pfrm_enable_irq(struct device * __kf_p0, int __kf_p1) {
    (pfrm_enable_irq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pfrm_free_irq(struct device * __kf_p0, int __kf_p1, void * __kf_p2) {
    return (pfrm_free_irq)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_pfrm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (pfrm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_set(qdf_atomic_t * __kf_p0, int __kf_p1) {
    (qdf_atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_mdelay(int __kf_p0) {
    (qdf_mdelay)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_qdf_set_dma_coherent_mask(struct device * __kf_p0, uint8_t __kf_p1) {
    return (qdf_set_dma_coherent_mask)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_spinlock_create(qdf_spinlock_t * __kf_p0, const char * __kf_p1, int __kf_p2) {
    (qdf_spinlock_create)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_ticks(void) {
    return (qdf_system_ticks)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_ticks_to_msecs(unsigned long __kf_p0) {
    return (qdf_system_ticks_to_msecs)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_qdf_topology_physical_package_id(unsigned int __kf_p0) {
    return (qdf_topology_physical_package_id)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_udelay(int __kf_p0) {
    (qdf_udelay)(__kf_p0);
}

/* TU if_ipci | 20 static-inline wrappers | 0 asm helpers | tracepoints=false */
