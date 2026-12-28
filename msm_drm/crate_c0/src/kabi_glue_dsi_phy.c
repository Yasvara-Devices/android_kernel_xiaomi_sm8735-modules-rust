/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dsi_phy */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_phy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_catalog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dbg.h"

bool __kabi_wrap_msm_drm_c0_dsi_is_type_cphy(struct dsi_host_common_cfg * __kf_p0) {
    return (dsi_is_type_cphy)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_dsi_pixel_format_to_bpp(enum dsi_pixel_format __kf_p0) {
    return (dsi_pixel_format_to_bpp)(__kf_p0);
}

/* TU dsi_phy | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
