/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_snapshot */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/utsname.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_cp_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_snapshot.h"

struct new_utsname * __kabi_wrap_msm_kgsl_init_utsname(void) {
    return (init_utsname)();
}

u64 __kabi_wrap_msm_kgsl_kgsl_mmu_get_current_ttbr0(struct kgsl_mmu * __kf_p0, struct kgsl_context * __kf_p1) {
    return (kgsl_mmu_get_current_ttbr0)(__kf_p0, __kf_p1);
}

/* TU adreno_snapshot | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
