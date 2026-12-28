/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dsi_display */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/qcom-pinctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/video/mipi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_connector.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_display_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_panel_id.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.h"

int __kabi_wrap_msm_drm_c0_device_init_wakeup(struct device * __kf_p0, bool __kf_p1) {
    return (device_init_wakeup)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_dsi_panel_acquire_panel_lock(struct dsi_panel * __kf_p0) {
    (dsi_panel_acquire_panel_lock)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_dsi_panel_initialized(struct dsi_panel * __kf_p0) {
    return (dsi_panel_initialized)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_dsi_panel_release_panel_lock(struct dsi_panel * __kf_p0) {
    (dsi_panel_release_panel_lock)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_dsi_panel_ulps_feature_enabled(struct dsi_panel * __kf_p0) {
    return (dsi_panel_ulps_feature_enabled)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_fls64(__u64 __kf_p0) {
    return (fls64)(__kf_p0);
}

const char * __kabi_wrap_msm_drm_c0_get_disp_id_name(__u32 __kf_p0) {
    return (get_disp_id_name)(__kf_p0);
}

const char * __kabi_wrap_msm_drm_c0_get_disp_intf_type_name(int __kf_p0) {
    return (get_disp_intf_type_name)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_irq_clear_status_flags(unsigned int __kf_p0, unsigned long __kf_p1) {
    (irq_clear_status_flags)(__kf_p0, __kf_p1);
}

enum mi_project_panel_id __kabi_wrap_msm_drm_c0_mi_get_panel_id(u64 __kf_p0) {
    return (mi_get_panel_id)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_spin_lock_irq(spinlock_t * __kf_p0) {
    (spin_lock_irq)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_spin_unlock_irq(spinlock_t * __kf_p0) {
    (spin_unlock_irq)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t115_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t115_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU dsi_display | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
