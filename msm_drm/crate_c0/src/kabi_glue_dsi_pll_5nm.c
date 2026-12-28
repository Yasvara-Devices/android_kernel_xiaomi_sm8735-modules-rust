/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dsi_pll_5nm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/err.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_pll_5nm.h"

u64 __kabi_wrap_msm_drm_c0_div_u64_rem(u64 __kf_p0, u32 __kf_p1, u32 * __kf_p2) {
    return (div_u64_rem)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c0_ndelay(unsigned long __kf_p0) {
    (ndelay)(__kf_p0);
}

struct dsi_pll_clk * __kabi_wrap_msm_drm_c0_to_pll_clk_hw(struct clk_hw * __kf_p0) {
    return (to_pll_clk_hw)(__kf_p0);
}

/* TU dsi_pll_5nm | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
