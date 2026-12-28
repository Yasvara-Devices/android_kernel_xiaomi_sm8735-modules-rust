/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_dispatch */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/msm_performance.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_timeline.h"

void __kabi_wrap_msm_kgsl_adreno_clear_gpu_halt(struct adreno_device * __kf_p0) {
    (adreno_clear_gpu_halt)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_set_dispatch_ops(struct adreno_device * __kf_p0, const struct adreno_dispatch_ops * __kf_p1) {
    (adreno_set_dispatch_ops)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_adreno_set_gpu_fault(struct adreno_device * __kf_p0, int __kf_p1) {
    (adreno_set_gpu_fault)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_adreno_write_gmureg(struct adreno_device * __kf_p0, enum adreno_regs __kf_p1, unsigned int __kf_p2) {
    (adreno_write_gmureg)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_atomic64_inc(atomic64_t * __kf_p0) {
    (atomic64_inc)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_atomic_add(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_bitmap_zero(unsigned long * __kf_p0, unsigned int __kf_p1) {
    (bitmap_zero)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_msm_kgsl_find_first_bit(const unsigned long * __kf_p0, unsigned long __kf_p1) {
    return (find_first_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_init_llist_head(struct llist_head * __kf_p0) {
    (init_llist_head)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_pagefault_resume(struct kgsl_mmu * __kf_p0, bool __kf_p1) {
    (kgsl_mmu_pagefault_resume)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_msm_kgsl_ktime_ms_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_ms_delta)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_llist_add(struct llist_node * __kf_p0, struct llist_head * __kf_p1) {
    return (llist_add)(__kf_p0, __kf_p1);
}

struct llist_node * __kabi_wrap_msm_kgsl_llist_del_all(struct llist_head * __kf_p0) {
    return (llist_del_all)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_rt_task(struct task_struct * __kf_p0) {
    return (rt_task)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t39_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_done(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_adreno_cmdbatch_done)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_fault(struct kgsl_drawobj_cmd * __kf_p0, unsigned int __kf_p1) {
    (trace_adreno_cmdbatch_fault)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_queued(struct kgsl_drawobj * __kf_p0, unsigned int __kf_p1) {
    (trace_adreno_cmdbatch_queued)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_ready(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (trace_adreno_cmdbatch_ready)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_recovery(struct kgsl_drawobj_cmd * __kf_p0, unsigned int __kf_p1) {
    (trace_adreno_cmdbatch_recovery)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_retired(struct kgsl_context * __kf_p0, struct retire_info * __kf_p1, unsigned int __kf_p2, int __kf_p3, unsigned long __kf_p4) {
    (trace_adreno_cmdbatch_retired)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_submitted(struct kgsl_drawobj * __kf_p0, struct submission_info * __kf_p1, uint64_t __kf_p2, unsigned long __kf_p3, unsigned long __kf_p4, int __kf_p5) {
    (trace_adreno_cmdbatch_submitted)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_drawctxt_sleep(struct adreno_context * __kf_p0) {
    (trace_adreno_drawctxt_sleep)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_drawctxt_wake(struct adreno_context * __kf_p0) {
    (trace_adreno_drawctxt_wake)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t39_trace_adreno_gpu_fault(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4, u64 __kf_p5, unsigned int __kf_p6, u64 __kf_p7, unsigned int __kf_p8, int __kf_p9) {
    (trace_adreno_gpu_fault)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9);
}

void __kabi_wrap_msm_kgsl_t39_trace_dispatch_queue_context(struct adreno_context * __kf_p0) {
    (trace_dispatch_queue_context)(__kf_p0);
}

void __kabi_asm_msm_kgsl_adreno_dispatch_106(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_dispatch.c\"; .popsection; .long 14472b - .; .short 368; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_dispatch_107(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_dispatch.c\"; .popsection; .long 14472b - .; .short 2069; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_dispatch_108(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_dispatch.c\"; .popsection; .long 14472b - .; .short 2737; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_dispatch_109(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_dispatch.c\"; .popsection; .long 14472b - .; .short 2787; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_dispatch_110(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_dispatch.c\"; .popsection; .long 14472b - .; .short 2808; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_dispatch | 26 static-inline wrappers | 5 asm helpers | tracepoints=false */
