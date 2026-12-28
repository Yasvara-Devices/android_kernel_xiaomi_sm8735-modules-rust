/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cameramsger::cam_sched */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_msger/cam_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/trace/hooks/sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_msger/cam_msger_common.h"

void __kabi_wrap_cameramsger___preempt_count_add(int __kf_p0) {
    (__preempt_count_add)(__kf_p0);
}

bool __kabi_wrap_cameramsger___preempt_count_dec_and_test(void) {
    return (__preempt_count_dec_and_test)();
}

void * __kabi_wrap_cameramsger__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_cameramsger_cpu_active(unsigned int __kf_p0) {
    return (cpu_active)(__kf_p0);
}

bool __kabi_wrap_cameramsger_cpumask_andnot(struct cpumask * __kf_p0, const struct cpumask * __kf_p1, const struct cpumask * __kf_p2) {
    return (cpumask_andnot)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_cameramsger_cpumask_clear(struct cpumask * __kf_p0) {
    (cpumask_clear)(__kf_p0);
}

void __kabi_wrap_cameramsger_cpumask_copy(struct cpumask * __kf_p0, const struct cpumask * __kf_p1) {
    (cpumask_copy)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_cameramsger_cpumask_empty(const struct cpumask * __kf_p0) {
    return (cpumask_empty)(__kf_p0);
}

unsigned int __kabi_wrap_cameramsger_cpumask_first(const struct cpumask * __kf_p0) {
    return (cpumask_first)(__kf_p0);
}

void __kabi_wrap_cameramsger_cpumask_set_cpu(unsigned int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_set_cpu)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_cameramsger_cpumask_test_cpu(int __kf_p0, const struct cpumask * __kf_p1) {
    return (cpumask_test_cpu)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_cameramsger_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_cameramsger_kasan_check_write(const volatile void * __kf_p0, unsigned int __kf_p1) {
    return (kasan_check_write)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_cameramsger_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_cameramsger_rcu_read_lock(void) {
    (rcu_read_lock)();
}

int __kabi_wrap_cameramsger_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void __kabi_wrap_cameramsger_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

int __kabi_wrap_cameramsger_register_trace_android_rvh_can_migrate_task(void (*__kf_p0)(void *, struct task_struct *, int, int *), void * __kf_p1) {
    return (register_trace_android_rvh_can_migrate_task)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cameramsger_register_trace_android_rvh_is_cpu_allowed(void (*__kf_p0)(void *, struct task_struct *, int, _Bool *), void * __kf_p1) {
    return (register_trace_android_rvh_is_cpu_allowed)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cameramsger_register_trace_android_rvh_sched_newidle_balance(void (*__kf_p0)(void *, struct rq *, struct rq_flags *, int *, int *), void * __kf_p1) {
    return (register_trace_android_rvh_sched_newidle_balance)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cameramsger_register_trace_android_rvh_select_task_rq_fair(void (*__kf_p0)(void *, struct task_struct *, int, int, int, int *), void * __kf_p1) {
    return (register_trace_android_rvh_select_task_rq_fair)(__kf_p0, __kf_p1);
}

void __kabi_asm_cameramsger_cam_sched_1(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU cam_sched | 21 static-inline wrappers | 1 asm helpers | tracepoints=false */
