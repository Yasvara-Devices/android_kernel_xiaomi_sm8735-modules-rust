/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_fence */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sync_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/msm_hw_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder.h"

struct dma_fence * __kabi_wrap_msm_drm_c0_dma_fence_get(struct dma_fence * __kf_p0) {
    return (dma_fence_get)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_dma_fence_is_array(struct dma_fence * __kf_p0) {
    return (dma_fence_is_array)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_dma_fence_set_error(struct dma_fence * __kf_p0, int __kf_p1) {
    (dma_fence_set_error)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_kref_get(struct kref * __kf_p0) {
    (kref_get)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

/* TU sde_fence | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
