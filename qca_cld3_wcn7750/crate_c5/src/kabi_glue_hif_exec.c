/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::hif_exec */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_exec.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_net_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_core_ctl_set_boost(bool __kf_p0) {
    return (hif_core_ctl_set_boost)(__kf_p0);
}

struct hif_tasklet_exec_context * __kabi_wrap_qca_cld3_wcn7750_c5_hif_exec_get_tasklet(struct hif_exec_context * __kf_p0) {
    return (hif_exec_get_tasklet)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_irq_affinity_remove(int __kf_p0) {
    (hif_irq_affinity_remove)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_record_event(struct hif_opaque_softc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4, enum hif_event_type __kf_p5) {
    (hif_record_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c5_num_possible_cpus(void) {
    return (num_possible_cpus)();
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_inc_not_zero(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_inc_not_zero)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_tasklet_disable(struct tasklet_struct * __kf_p0) {
    (tasklet_disable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_tasklet_schedule(struct tasklet_struct * __kf_p0) {
    (tasklet_schedule)(__kf_p0);
}

struct task_struct * __kabi_wrap_qca_cld3_wcn7750_c5_this_cpu_ksoftirqd(void) {
    return (this_cpu_ksoftirqd)();
}

/* TU hif_exec | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
