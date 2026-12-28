/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_debug */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_events.h"

unsigned long __kabi_wrap_msm_video_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_video_kstrtoul(const char * __kf_p0, unsigned int __kf_p1, unsigned long * __kf_p2) {
    return (kstrtoul)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned int __kabi_wrap_msm_video_vb2_get_num_buffers(struct vb2_queue * __kf_p0) {
    return (vb2_get_num_buffers)(__kf_p0);
}

/* TU msm_vidc_debug | 3 static-inline wrappers | 0 asm helpers | tracepoints=true */
