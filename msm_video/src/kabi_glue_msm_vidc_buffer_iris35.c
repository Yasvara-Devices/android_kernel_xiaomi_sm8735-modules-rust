/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_buffer_iris35 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/variant/iris35/inc/msm_vidc_buffer_iris35.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_media_info.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/variant/iris35/inc/hfi_buffer_iris35.h"

bool __kabi_wrap_msm_video_is_10bit_colorformat(enum msm_vidc_colorformat_type __kf_p0) {
    return (is_10bit_colorformat)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_decode_session(struct msm_vidc_inst * __kf_p0) {
    return (is_decode_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_encode_session(struct msm_vidc_inst * __kf_p0) {
    return (is_encode_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_hierb_type_requested(struct msm_vidc_inst * __kf_p0) {
    return (is_hierb_type_requested)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_image_session(struct msm_vidc_inst * __kf_p0) {
    return (is_image_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_linear_colorformat(enum msm_vidc_colorformat_type __kf_p0) {
    return (is_linear_colorformat)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_rotation_90_or_270(struct msm_vidc_inst * __kf_p0) {
    return (is_rotation_90_or_270)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_scaling_enabled(struct msm_vidc_inst * __kf_p0) {
    return (is_scaling_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_split_mode_enabled(struct msm_vidc_inst * __kf_p0) {
    return (is_split_mode_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_thumbnail_session(struct msm_vidc_inst * __kf_p0) {
    return (is_thumbnail_session)(__kf_p0);
}

unsigned int __kabi_wrap_msm_video_video_uv_meta_scanlines(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_uv_meta_scanlines)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_uv_meta_stride(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_uv_meta_stride)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_uv_scanlines(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_uv_scanlines)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_uv_stride_bytes(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_uv_stride_bytes)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_y_meta_scanlines(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_y_meta_scanlines)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_y_meta_stride(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_y_meta_stride)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_y_scanlines(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_y_scanlines)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_video_video_y_stride_bytes(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_y_stride_bytes)(__kf_p0, __kf_p1);
}

/* TU msm_vidc_buffer_iris35 | 18 static-inline wrappers | 0 asm helpers | tracepoints=false */
