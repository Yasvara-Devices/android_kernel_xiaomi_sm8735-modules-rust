/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a5xx_ringbuffer */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a5xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

bool __kabi_wrap_msm_kgsl_adreno_drawctxt_detached(struct adreno_context * __kf_p0) {
    return (adreno_drawctxt_detached)(__kf_p0);
}

struct kgsl_pagetable * __kabi_wrap_msm_kgsl_adreno_drawctxt_get_pagetable(struct adreno_context * __kf_p0) {
    return (adreno_drawctxt_get_pagetable)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t24_trace_adreno_drawctxt_switch(struct adreno_ringbuffer * __kf_p0, struct adreno_context * __kf_p1) {
    (trace_adreno_drawctxt_switch)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t24_trace_kgsl_issueibcmds(struct kgsl_device * __kf_p0, int __kf_p1, unsigned int __kf_p2, int __kf_p3, int __kf_p4, int __kf_p5, unsigned int __kf_p6) {
    (trace_kgsl_issueibcmds)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

/* TU adreno_a5xx_ringbuffer | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
