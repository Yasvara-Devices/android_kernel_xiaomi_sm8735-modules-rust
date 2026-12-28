/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::mi_sde_encoder */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/time.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder_phys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_sde_encoder.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"

s64 __kabi_wrap_msm_drm_c1_ktime_to_ns(const ktime_t __kf_p0) {
    return (ktime_to_ns)(__kf_p0);
}

s64 __kabi_wrap_msm_drm_c1_ktime_us_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_us_delta)(__kf_p0, __kf_p1);
}

/* TU mi_sde_encoder | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
