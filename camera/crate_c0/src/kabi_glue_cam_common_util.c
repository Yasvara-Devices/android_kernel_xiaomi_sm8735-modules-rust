/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_common_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/string.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_common_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_core/cam_hw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/minidump.h"

void __kabi_wrap_camera_c0_cpu_relax(void) {
    (cpu_relax)();
}

int __kabi_wrap_camera_c0_kstrtos32(const char * __kf_p0, unsigned int __kf_p1, s32 * __kf_p2) {
    return (kstrtos32)(__kf_p0, __kf_p1, __kf_p2);
}

ktime_t __kabi_wrap_camera_c0_ktime_add_us(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_us)(__kf_p0, __kf_p1);
}

int __kabi_wrap_camera_c0_ktime_compare(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_compare)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_camera_c0_ktime_ms_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_ms_delta)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_camera_c0_readl(const volatile void * __kf_p0) {
    return (readl)(__kf_p0);
}

/* TU cam_common_util | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
