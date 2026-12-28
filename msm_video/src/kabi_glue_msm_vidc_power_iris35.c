/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_power_iris35 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/variant/iris35/inc/msm_vidc_power_iris35.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"

int __kabi_wrap_msm_video___bpp(enum msm_vidc_colorformat_type __kf_p0) {
    return (__bpp)(__kf_p0);
}

bool __kabi_wrap_msm_video___ubwc(enum msm_vidc_colorformat_type __kf_p0) {
    return (__ubwc)(__kf_p0);
}

u64 __kabi_wrap_msm_video_div_u64(u64 __kf_p0, u32 __kf_p1) {
    return (div_u64)(__kf_p0, __kf_p1);
}

size_t __kabi_wrap_msm_video_fp_div(size_t __kf_p0, size_t __kf_p1) {
    return (fp_div)(__kf_p0, __kf_p1);
}

size_t __kabi_wrap_msm_video_fp_mult(size_t __kf_p0, size_t __kf_p1) {
    return (fp_mult)(__kf_p0, __kf_p1);
}

size_t __kabi_wrap_msm_video_fp_round(size_t __kf_p0) {
    return (fp_round)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_low_power_session(struct msm_vidc_inst * __kf_p0) {
    return (is_low_power_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_lowlatency_session(struct msm_vidc_inst * __kf_p0) {
    return (is_lowlatency_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_realtime_session(struct msm_vidc_inst * __kf_p0) {
    return (is_realtime_session)(__kf_p0);
}

/* TU msm_vidc_power_iris35 | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
