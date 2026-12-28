/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_venc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_media_info.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_venc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_control.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/hfi_packet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"

bool __kabi_wrap_msm_video_is_dyn_meta_tx_inp_enabled(struct msm_vidc_inst * __kf_p0, u32 __kf_p1) {
    return (is_dyn_meta_tx_inp_enabled)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_rgb_scanlines(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_rgb_scanlines)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_rgb_stride_bytes(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_rgb_stride_bytes)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_rgb_stride_pix(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_rgb_stride_pix)(__kf_p0, __kf_p1);
}

/* TU msm_venc | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
