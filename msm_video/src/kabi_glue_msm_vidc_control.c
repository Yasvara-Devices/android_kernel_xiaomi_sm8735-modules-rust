/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_control */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_venc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"

void __kabi_wrap_msm_video_list_replace_init(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_replace_init)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_video_v4l2_ctrl_modify_range(struct v4l2_ctrl * __kf_p0, s64 __kf_p1, s64 __kf_p2, u64 __kf_p3, s64 __kf_p4) {
    return (v4l2_ctrl_modify_range)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU msm_vidc_control | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
