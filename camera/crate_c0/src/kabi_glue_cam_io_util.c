/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_io_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_io_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"

u32 __kabi_wrap_camera_c0_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

void __kabi_wrap_camera_c0_writel(u32 __kf_p0, volatile void * __kf_p1) {
    (writel)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

/* TU cam_io_util | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
