/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::msm_cvp_clocks */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_clocks.h"

void __kabi_wrap_msm_eva_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_msm_eva_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

/* TU msm_cvp_clocks | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
