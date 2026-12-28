/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_sync_dma_fence */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sync/cam_sync_dma_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sync/cam_sync_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"

s64 __kabi_wrap_camera_c0_atomic64_inc_return(atomic64_t * __kf_p0) {
    return (atomic64_inc_return)(__kf_p0);
}

struct dma_fence * __kabi_wrap_camera_c0_dma_fence_get(struct dma_fence * __kf_p0) {
    return (dma_fence_get)(__kf_p0);
}

int __kabi_wrap_camera_c0_dma_fence_get_status_locked(struct dma_fence * __kf_p0) {
    return (dma_fence_get_status_locked)(__kf_p0);
}

bool __kabi_wrap_camera_c0_dma_fence_is_signaled_locked(struct dma_fence * __kf_p0) {
    return (dma_fence_is_signaled_locked)(__kf_p0);
}

void __kabi_wrap_camera_c0_dma_fence_put(struct dma_fence * __kf_p0) {
    (dma_fence_put)(__kf_p0);
}

void __kabi_wrap_camera_c0_dma_fence_set_error(struct dma_fence * __kf_p0, int __kf_p1) {
    (dma_fence_set_error)(__kf_p0, __kf_p1);
}

spinlock_t * __kabi_wrap_camera_c0_dma_fence_spinlock(struct dma_fence * __kf_p0) {
    return (dma_fence_spinlock)(__kf_p0);
}

/* TU cam_sync_dma_fence | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
