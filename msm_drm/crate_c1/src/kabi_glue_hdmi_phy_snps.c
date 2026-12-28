/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::hdmi_phy_snps */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/hdmi/hdmi_phy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/hdmi/hdmi_reg_snps.h"

bool __kabi_wrap_msm_drm_c1_hdmi_phy_read_poll_timeout(struct hdmi_phy * __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    return (hdmi_phy_read_poll_timeout)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c1_ndelay(unsigned long __kf_p0) {
    (ndelay)(__kf_p0);
}

/* TU hdmi_phy_snps | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
