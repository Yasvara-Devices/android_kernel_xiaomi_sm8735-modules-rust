/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_isp_hw_mgr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/include/cam_isp_hw_mgr_intf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/cam_ife_hw_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/cam_tfe_hw_mgr.h"

void __kabi_wrap_camera_c0_cam_tfe_hw_mgr_deinit(void) {
    (cam_tfe_hw_mgr_deinit)();
}

int __kabi_wrap_camera_c0_cam_tfe_hw_mgr_init(struct cam_hw_mgr_intf * __kf_p0, int * __kf_p1) {
    return (cam_tfe_hw_mgr_init)(__kf_p0, __kf_p1);
}

/* TU cam_isp_hw_mgr | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
