/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_ctrl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/completion.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_fixed.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_ctrl.h"

bool __kabi_wrap_msm_drm_c0_drm_dp_tps3_supported(unsigned char *__kf_p0) {
    return (drm_dp_tps3_supported)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_drm_dp_tps4_supported(unsigned char *__kf_p0) {
    return (drm_dp_tps4_supported)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t19_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU dp_ctrl | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
