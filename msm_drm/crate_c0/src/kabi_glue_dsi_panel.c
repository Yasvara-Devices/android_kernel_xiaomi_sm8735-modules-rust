/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dsi_panel */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pwm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/video/mipi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_panel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dbg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dsc_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_vdc_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_catalog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/drivers/misc/hwid/hwid.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_panel_id.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.h"

u64 __kabi_wrap_msm_drm_c0_dsi_h_active_dce(struct dsi_mode_info * __kf_p0) {
    return (dsi_h_active_dce)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_dsi_panel_is_type_oled(struct dsi_panel * __kf_p0) {
    return (dsi_panel_is_type_oled)(__kf_p0);
}

u64 __kabi_wrap_msm_drm_c0_get_jiffies_64(void) {
    return (get_jiffies_64)();
}

int __kabi_wrap_msm_drm_c0_pwm_config(struct pwm_device * __kf_p0, int __kf_p1, int __kf_p2) {
    return (pwm_config)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c0_pwm_disable(struct pwm_device * __kf_p0) {
    (pwm_disable)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_pwm_enable(struct pwm_device * __kf_p0) {
    return (pwm_enable)(__kf_p0);
}

struct dsi_parser_utils * __kabi_wrap_msm_drm_c0_t117_dsi_parser_get_of_utils(void) {
    return (dsi_parser_get_of_utils)();
}

struct dsi_parser_utils * __kabi_wrap_msm_drm_c0_t117_dsi_parser_get_parser_utils(void) {
    return (dsi_parser_get_parser_utils)();
}

/* TU dsi_panel | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
