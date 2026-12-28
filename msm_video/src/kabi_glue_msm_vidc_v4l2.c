/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_v4l2 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_v4l2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_inst.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_events.h"

bool __kabi_wrap_msm_video_is_session_error(struct msm_vidc_inst * __kf_p0) {
    return (is_session_error)(__kf_p0);
}

void * __kabi_wrap_msm_video_video_drvdata(struct file * __kf_p0) {
    return (video_drvdata)(__kf_p0);
}

void __kabi_wrap_msm_video_t16_trace_msm_v4l2_vidc_close(char * __kf_p0, struct msm_vidc_inst * __kf_p1) {
    (trace_msm_v4l2_vidc_close)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_t16_trace_msm_v4l2_vidc_open(char * __kf_p0, struct msm_vidc_inst * __kf_p1) {
    (trace_msm_v4l2_vidc_open)(__kf_p0, __kf_p1);
}

/* TU msm_vidc_v4l2 | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
