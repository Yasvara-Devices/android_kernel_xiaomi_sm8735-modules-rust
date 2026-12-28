/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_hwsched */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_snapshot.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_timeline.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/include/linux/msm_kgsl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sched/clock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/msm_performance.h"

void __kabi_wrap_msm_kgsl_t64_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_done(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_adreno_cmdbatch_done)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_fault(struct kgsl_drawobj_cmd * __kf_p0, unsigned int __kf_p1) {
    (trace_adreno_cmdbatch_fault)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_queued(struct kgsl_drawobj * __kf_p0, unsigned int __kf_p1) {
    (trace_adreno_cmdbatch_queued)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_ready(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (trace_adreno_cmdbatch_ready)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_submitted(struct kgsl_drawobj * __kf_p0, struct submission_info * __kf_p1, uint64_t __kf_p2, unsigned long __kf_p3, unsigned long __kf_p4, int __kf_p5) {
    (trace_adreno_cmdbatch_submitted)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_sync(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, uint64_t __kf_p3) {
    (trace_adreno_cmdbatch_sync)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_drawctxt_sleep(struct adreno_context * __kf_p0) {
    (trace_adreno_drawctxt_sleep)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_drawctxt_wake(struct adreno_context * __kf_p0) {
    (trace_adreno_drawctxt_wake)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_gpu_fault(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4, u64 __kf_p5, unsigned int __kf_p6, u64 __kf_p7, unsigned int __kf_p8, int __kf_p9) {
    (trace_adreno_gpu_fault)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9);
}

void __kabi_wrap_msm_kgsl_t64_trace_adreno_syncobj_submitted(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, uint64_t __kf_p3) {
    (trace_adreno_syncobj_submitted)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t64_trace_dispatch_queue_context(struct adreno_context * __kf_p0) {
    (trace_dispatch_queue_context)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t64_trace_kgsl_hfi_send(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_hfi_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_adreno_hwsched_154(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_hwsched.c\"; .popsection; .long 14472b - .; .short 332; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_hwsched_155(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_hwsched.c\"; .popsection; .long 14472b - .; .short 2044; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_hwsched_156(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_hwsched.c\"; .popsection; .long 14472b - .; .short 2203; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_hwsched_157(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_hwsched.c\"; .popsection; .long 14472b - .; .short 2232; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_hwsched | 13 static-inline wrappers | 4 asm helpers | tracepoints=false */
