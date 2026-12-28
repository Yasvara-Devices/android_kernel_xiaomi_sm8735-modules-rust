/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::mi_disp_parser */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_panel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_panel_id.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/smem.h"

int __kabi_wrap_msm_drm_c1_gpio_direction_input(unsigned int __kf_p0) {
    return (gpio_direction_input)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

enum mi_project_panel_id __kabi_wrap_msm_drm_c1_mi_get_panel_id(u64 __kf_p0) {
    return (mi_get_panel_id)(__kf_p0);
}

/* TU mi_disp_parser | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
