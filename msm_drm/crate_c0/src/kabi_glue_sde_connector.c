/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_connector */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dbg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_connector.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_cooling_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_crtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_probe_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/shd_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/panel_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/video/mipi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"

int __kabi_wrap_msm_drm_c0_backlight_update_status(struct backlight_device * __kf_p0) {
    return (backlight_update_status)(__kf_p0);
}

void * __kabi_wrap_msm_drm_c0_bl_get_data(struct backlight_device * __kf_p0) {
    return (bl_get_data)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_drm_framebuffer_get(struct drm_framebuffer * __kf_p0) {
    (drm_framebuffer_get)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_mi_get_register_log_mask(u8 __kf_p0) {
    return (mi_get_register_log_mask)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_schedule_delayed_work(struct delayed_work * __kf_p0, unsigned long __kf_p1) {
    return (schedule_delayed_work)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_drm_c0_sde_conn_get_max_mode_width(struct drm_connector * __kf_p0) {
    return (sde_conn_get_max_mode_width)(__kf_p0);
}

struct sde_kms * __kabi_wrap_msm_drm_c0_sde_connector_get_kms(struct drm_connector * __kf_p0) {
    return (sde_connector_get_kms)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_crtc_is_reset_required(struct drm_crtc * __kf_p0) {
    return (sde_crtc_is_reset_required)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_encoder_register_misr_event(struct drm_encoder * __kf_p0, bool __kf_p1) {
    return (sde_encoder_register_misr_event)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_t48_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU sde_connector | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
