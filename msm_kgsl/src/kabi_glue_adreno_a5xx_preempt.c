/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a5xx_preempt */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a5xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"

bool __kabi_wrap_msm_kgsl_adreno_in_preempt_state(struct adreno_device * __kf_p0, enum adreno_preempt_states __kf_p1) {
    return (adreno_in_preempt_state)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_adreno_move_preempt_state(struct adreno_device * __kf_p0, enum adreno_preempt_states __kf_p1, enum adreno_preempt_states __kf_p2) {
    return (adreno_move_preempt_state)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_adreno_ringbuffer_set_pagetable(struct kgsl_device * __kf_p0, struct adreno_ringbuffer * __kf_p1, struct kgsl_pagetable * __kf_p2) {
    (adreno_ringbuffer_set_pagetable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_adreno_set_preempt_state(struct adreno_device * __kf_p0, enum adreno_preempt_states __kf_p1) {
    (adreno_set_preempt_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t23_trace_adreno_preempt_done(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u64 __kf_p3) {
    (trace_adreno_preempt_done)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t23_trace_adreno_preempt_trigger(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u64 __kf_p3) {
    (trace_adreno_preempt_trigger)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU adreno_a5xx_preempt | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
