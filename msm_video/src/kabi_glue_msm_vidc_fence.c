/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_fence */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"

void __kabi_wrap_msm_video_dma_fence_put(struct dma_fence * __kf_p0) {
    (dma_fence_put)(__kf_p0);
}

void __kabi_wrap_msm_video_dma_fence_set_error(struct dma_fence * __kf_p0, int __kf_p1) {
    (dma_fence_set_error)(__kf_p0, __kf_p1);
}

/* TU msm_vidc_fence | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
