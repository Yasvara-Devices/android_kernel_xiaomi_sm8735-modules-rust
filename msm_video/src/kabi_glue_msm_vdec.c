/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vdec */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_media_info.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vdec.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_control.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/hfi_packet.h"

bool __kabi_wrap_msm_video_is_input_meta_enabled(struct msm_vidc_inst * __kf_p0) {
    return (is_input_meta_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_linear_yuv_colorformat(enum msm_vidc_colorformat_type __kf_p0) {
    return (is_linear_yuv_colorformat)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_meta_tx_out_enabled(struct msm_vidc_inst * __kf_p0, u32 __kf_p1) {
    return (is_meta_tx_out_enabled)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_is_output_meta_enabled(struct msm_vidc_inst * __kf_p0) {
    return (is_output_meta_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_ubwc_colorformat(enum msm_vidc_colorformat_type __kf_p0) {
    return (is_ubwc_colorformat)(__kf_p0);
}

bool __kabi_wrap_msm_video_mod_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (mod_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_msm_video_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_msm_video_vb2_clear_last_buffer_dequeued(struct vb2_queue * __kf_p0) {
    (vb2_clear_last_buffer_dequeued)(__kf_p0);
}

unsigned int __kabi_wrap_msm_video_video_y_stride_pix(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (video_y_stride_pix)(__kf_p0, __kf_p1);
}

/* TU msm_vdec | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
