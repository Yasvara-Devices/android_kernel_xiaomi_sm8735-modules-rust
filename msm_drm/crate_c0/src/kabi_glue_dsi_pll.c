/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dsi_pll */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_pll.h"

const __be32 * __kabi_wrap_msm_drm_c0_of_get_address(struct device_node * __kf_p0, int __kf_p1, u64 * __kf_p2, unsigned int * __kf_p3) {
    return (of_get_address)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned long __kabi_wrap_msm_drm_c0_of_read_ulong(const __be32 * __kf_p0, int __kf_p1) {
    return (of_read_ulong)(__kf_p0, __kf_p1);
}

/* TU dsi_pll | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
