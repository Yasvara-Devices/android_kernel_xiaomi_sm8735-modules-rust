/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_threads */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_threads.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sched/walt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_defer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sort.h"

ssize_t __kabi_wrap_qca_cld3_wcn7750_c1_cpumap_print_to_pagebuf(bool __kf_p0, char * __kf_p1, const struct cpumask * __kf_p2) {
    return (cpumap_print_to_pagebuf)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_and(struct cpumask * __kf_p0, const struct cpumask * __kf_p1, const struct cpumask * __kf_p2) {
    return (cpumask_and)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_andnot(struct cpumask * __kf_p0, const struct cpumask * __kf_p1, const struct cpumask * __kf_p2) {
    return (cpumask_andnot)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_clear(struct cpumask * __kf_p0) {
    (cpumask_clear)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_clear_cpu(int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_clear_cpu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_copy(struct cpumask * __kf_p0, const struct cpumask * __kf_p1) {
    (cpumask_copy)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_empty(const struct cpumask * __kf_p0) {
    return (cpumask_empty)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_equal(const struct cpumask * __kf_p0, const struct cpumask * __kf_p1) {
    return (cpumask_equal)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_first(const struct cpumask * __kf_p0) {
    return (cpumask_first)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_or(struct cpumask * __kf_p0, const struct cpumask * __kf_p1, const struct cpumask * __kf_p2) {
    (cpumask_or)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_set_cpu(unsigned int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_set_cpu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_setall(struct cpumask * __kf_p0) {
    (cpumask_setall)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_test_cpu(int __kf_p0, const struct cpumask * __kf_p1) {
    return (cpumask_test_cpu)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_cpumask_weight(const struct cpumask * __kf_p0) {
    return (cpumask_weight)(__kf_p0);
}

struct task_struct * __kabi_wrap_qca_cld3_wcn7750_c1_get_task_struct(struct task_struct * __kf_p0) {
    return (get_task_struct)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_set_wake_up_idle(bool __kf_p0) {
    (set_wake_up_idle)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_signal_pending(struct task_struct * __kf_p0) {
    return (signal_pending)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c1_usecs_to_jiffies(const unsigned int __kf_p0) {
    return (usecs_to_jiffies)(__kf_p0);
}

/* TU qdf_threads | 19 static-inline wrappers | 0 asm helpers | tracepoints=false */
