/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a6xx_snapshot */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_snapshot.h"

int __kabi_wrap_msm_kgsl_adreno_is_a640_family(struct adreno_device * __kf_p0) {
    return (adreno_is_a640_family)(__kf_p0);
}

ktime_t __kabi_wrap_msm_kgsl_ktime_add_ms(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_ms)(__kf_p0, __kf_p1);
}

/* TU adreno_a6xx_snapshot | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
