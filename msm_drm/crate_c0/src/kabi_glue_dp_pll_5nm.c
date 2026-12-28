/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_pll_5nm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_hpd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"

bool __kabi_wrap_msm_drm_c0_is_gdsc_disabled(struct dp_pll * __kf_p0) {
    return (is_gdsc_disabled)(__kf_p0);
}

struct dp_pll_vco_clk * __kabi_wrap_msm_drm_c0_to_dp_vco_hw(struct clk_hw * __kf_p0) {
    return (to_dp_vco_hw)(__kf_p0);
}

/* TU dp_pll_5nm | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
