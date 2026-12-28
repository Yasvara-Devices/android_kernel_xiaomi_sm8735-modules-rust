/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_mst_sim */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_edid.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/display/drm_dp_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_mst_sim.h"

__u32 __kabi_wrap_msm_drm_c0___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_of_get_child_count(const struct device_node * __kf_p0) {
    return (of_get_child_count)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_of_property_read_u16(const struct device_node * __kf_p0, const char * __kf_p1, u16 * __kf_p2) {
    return (of_property_read_u16)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU dp_mst_sim | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
