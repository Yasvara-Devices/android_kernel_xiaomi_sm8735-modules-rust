/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_drawctxt */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"

int __kabi_wrap_msm_kgsl_spin_trylock_bh(spinlock_t * __kf_p0) {
    return (spin_trylock_bh)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t40_trace_adreno_drawctxt_invalidate(struct adreno_context * __kf_p0) {
    (trace_adreno_drawctxt_invalidate)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t40_trace_adreno_drawctxt_wait_done(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, int __kf_p3) {
    (trace_adreno_drawctxt_wait_done)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t40_trace_adreno_drawctxt_wait_start(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_adreno_drawctxt_wait_start)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU adreno_drawctxt | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
