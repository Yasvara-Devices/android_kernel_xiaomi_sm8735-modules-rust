/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_ioctl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a5xx.h"

int __kabi_wrap_msm_kgsl_adreno_perfcntr_active_oob_get(struct adreno_device * __kf_p0) {
    return (adreno_perfcntr_active_oob_get)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_perfcntr_active_oob_put(struct adreno_device * __kf_p0) {
    (adreno_perfcntr_active_oob_put)(__kf_p0);
}

s64 __kabi_wrap_msm_kgsl_ktime_to_ns(const ktime_t __kf_p0) {
    return (ktime_to_ns)(__kf_p0);
}

/* TU adreno_ioctl | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
