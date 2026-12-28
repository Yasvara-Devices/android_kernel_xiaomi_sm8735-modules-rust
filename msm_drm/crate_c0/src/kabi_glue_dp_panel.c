/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_panel */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_panel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_fixed.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dsc_helper.h"

u32 __kabi_wrap_msm_drm_c0_dp_link_bit_depth_to_bpp(u32 __kf_p0) {
    return (dp_link_bit_depth_to_bpp)(__kf_p0);
}

ssize_t __kabi_wrap_msm_drm_c0_drm_dp_dpcd_readb(struct drm_dp_aux * __kf_p0, unsigned int __kf_p1, u8 * __kf_p2) {
    return (drm_dp_dpcd_readb)(__kf_p0, __kf_p1, __kf_p2);
}

ssize_t __kabi_wrap_msm_drm_c0_drm_dp_dpcd_writeb(struct drm_dp_aux * __kf_p0, unsigned int __kf_p1, u8 __kf_p2) {
    return (drm_dp_dpcd_writeb)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_drm_c0_drm_dp_enhanced_frame_cap(unsigned char *__kf_p0) {
    return (drm_dp_enhanced_frame_cap)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_drm_fixp2int_ceil(s64 __kf_p0) {
    return (drm_fixp2int_ceil)(__kf_p0);
}

s64 __kabi_wrap_msm_drm_c0_drm_fixp_div(s64 __kf_p0, s64 __kf_p1) {
    return (drm_fixp_div)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_msm_drm_c0_drm_int2fixp(int __kf_p0) {
    return (drm_int2fixp)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_is_lane_count_valid(u32 __kf_p0) {
    return (is_lane_count_valid)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_is_link_rate_valid(u32 __kf_p0) {
    return (is_link_rate_valid)(__kf_p0);
}

/* TU dp_panel | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
