/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_profile */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ctype.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"

unsigned char __kabi_wrap_msm_kgsl___tolower(unsigned char __kf_p0) {
    return (__tolower)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_adreno_profile_assignments_ready(struct adreno_profile * __kf_p0) {
    return (adreno_profile_assignments_ready)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_adreno_profile_enabled(struct adreno_profile * __kf_p0) {
    return (adreno_profile_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_arch_static_branch(struct static_key *const __kf_p0, const bool __kf_p1) {
    return (arch_static_branch)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_arch_static_branch_jump(struct static_key *const __kf_p0, const bool __kf_p1) {
    return (arch_static_branch_jump)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_kgsl_cp_identifier(struct adreno_device * __kf_p0, u32 * __kf_p1, u32 __kf_p2) {
    return (cp_identifier)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_kgsl_signal_pending(struct task_struct * __kf_p0) {
    return (signal_pending)(__kf_p0);
}

/* TU adreno_profile | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
