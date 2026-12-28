/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_encoder_phys_cmd */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder_phys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_core_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_sde_encoder.h"

bool __kabi_wrap_msm_drm_c0__sde_encoder_phys_is_ppsplit(struct sde_encoder_phys * __kf_p0) {
    return (_sde_encoder_phys_is_ppsplit)(__kf_p0);
}

s64 __kabi_wrap_msm_drm_c0_div_s64(s64 __kf_p0, s32 __kf_p1) {
    return (div_s64)(__kf_p0, __kf_p1);
}

enum sde_rm_topology_name __kabi_wrap_msm_drm_c0_sde_connector_get_old_topology_name(struct drm_connector_state * __kf_p0) {
    return (sde_connector_get_old_topology_name)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_connector_panel_dead(struct drm_connector * __kf_p0) {
    return (sde_connector_panel_dead)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t40_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU sde_encoder_phys_cmd | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
