/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_encoder_phys_wb */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/uapi/display/drm/sde_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder_phys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_core_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_wb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_vbif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_crtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"

void __kabi_wrap_msm_drm_c0_drm_gem_object_put(struct drm_gem_object * __kf_p0) {
    (drm_gem_object_put)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_sde_connector_get_dnsc_blur_io_res(struct drm_connector_state * __kf_p0, struct sde_io_res * __kf_p1) {
    (sde_connector_get_dnsc_blur_io_res)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_sde_crtc_get_ds_io_res(struct drm_crtc_state * __kf_p0, struct sde_io_res * __kf_p1) {
    (sde_crtc_get_ds_io_res)(__kf_p0, __kf_p1);
}

struct sde_wb_device * __kabi_wrap_msm_drm_c0_sde_wb_connector_get_wb(struct drm_connector * __kf_p0) {
    return (sde_wb_connector_get_wb)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t94_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU sde_encoder_phys_wb | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
