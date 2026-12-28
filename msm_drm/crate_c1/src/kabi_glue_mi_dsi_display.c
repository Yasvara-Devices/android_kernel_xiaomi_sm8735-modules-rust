/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::mi_dsi_display */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_connector.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_sde_encoder.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_panel_id.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_flatmode.h"

void __kabi_wrap_msm_drm_c1_dsi_panel_acquire_panel_lock(struct dsi_panel * __kf_p0) {
    (dsi_panel_acquire_panel_lock)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_dsi_panel_release_panel_lock(struct dsi_panel * __kf_p0) {
    (dsi_panel_release_panel_lock)(__kf_p0);
}

const char * __kabi_wrap_msm_drm_c1_get_disp_feature_id_name(__u32 __kf_p0) {
    return (get_disp_feature_id_name)(__kf_p0);
}

enum mi_panel_build_id __kabi_wrap_msm_drm_c1_mi_get_panel_build_id(u64 __kf_p0, u64 __kf_p1) {
    return (mi_get_panel_build_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_t35_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU mi_dsi_display | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
