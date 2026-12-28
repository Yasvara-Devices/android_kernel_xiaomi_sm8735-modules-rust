/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_vbif */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_vbif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/rotator/sde_rotator_vbif.h"

bool __kabi_wrap_msm_drm_c0_sde_kms_is_vbif_operation_allowed(struct sde_kms * __kf_p0) {
    return (sde_kms_is_vbif_operation_allowed)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t50_trace_sde_perf_set_ot(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_sde_perf_set_ot)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU sde_vbif | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
