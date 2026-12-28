/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_sysfs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware/qcom/qcom_scm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sysfs.h"

int __kabi_wrap_msm_kgsl_kgsl_mmu_set_pagefault_policy(struct kgsl_mmu * __kf_p0, unsigned long __kf_p1) {
    return (kgsl_mmu_set_pagefault_policy)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t70_trace_adreno_dcvs_tuning(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_adreno_dcvs_tuning)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU adreno_sysfs | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
