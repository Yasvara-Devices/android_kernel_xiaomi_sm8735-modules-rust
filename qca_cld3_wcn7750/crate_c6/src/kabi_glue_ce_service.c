/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::ce_service */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_tracepoint.h"

void __kabi_wrap_qca_cld3_wcn7750_c6_arch_local_irq_restore(unsigned long __kf_p0) {
    (arch_local_irq_restore)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c6_arch_local_irq_save(void) {
    return (arch_local_irq_save)();
}

int __kabi_wrap_qca_cld3_wcn7750_c6_ce_ring_get_clear_event(struct CE_ring_state * __kf_p0, int __kf_p1) {
    return (ce_ring_get_clear_event)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_ce_ring_set_event(struct CE_ring_state * __kf_p0, int __kf_p1) {
    (ce_ring_set_event)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_hif_is_target_register_access_allowed(struct hif_softc * __kf_p0) {
    return (hif_is_target_register_access_allowed)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_log_timestamp(void) {
    return (qdf_get_log_timestamp)();
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_next(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_next)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_set_next(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_set_next)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_lock(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_unlock(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock)(__kf_p0);
}

unsigned long long __kabi_wrap_qca_cld3_wcn7750_c6_qdf_time_sched_clock(void) {
    return (qdf_time_sched_clock)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_trace_dp_ce_tasklet_sched_latency(uint8_t __kf_p0, uint64_t __kf_p1) {
    (qdf_trace_dp_ce_tasklet_sched_latency)(__kf_p0, __kf_p1);
}

/* TU ce_service | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
