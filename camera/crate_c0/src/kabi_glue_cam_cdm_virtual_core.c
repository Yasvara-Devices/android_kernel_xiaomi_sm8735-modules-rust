/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_cdm_virtual_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_soc_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_intf_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_virtual.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_core_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_soc.h"

void * __kabi_wrap_camera_c0_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

void __kabi_wrap_camera_c0_t31_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU cam_cdm_virtual_core | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
