/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_cdm_hw_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/include/uapi/camera/media/cam_req_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_soc_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_intf_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_core_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_hw_reg_1_0.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_hw_reg_1_1.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_hw_reg_1_2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_hw_reg_2_0.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_hw_reg_2_1.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_hw_reg_2_2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_vmrm/cam_vmrm_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"

void __kabi_wrap_camera_c0_cam_hw_util_hw_lock(struct cam_hw_info * __kf_p0) {
    (cam_hw_util_hw_lock)(__kf_p0);
}

unsigned long __kabi_wrap_camera_c0_cam_hw_util_hw_lock_irqsave(struct cam_hw_info * __kf_p0) {
    return (cam_hw_util_hw_lock_irqsave)(__kf_p0);
}

void __kabi_wrap_camera_c0_cam_hw_util_hw_unlock(struct cam_hw_info * __kf_p0) {
    (cam_hw_util_hw_unlock)(__kf_p0);
}

void __kabi_wrap_camera_c0_cam_hw_util_hw_unlock_irqrestore(struct cam_hw_info * __kf_p0, unsigned long __kf_p1) {
    (cam_hw_util_hw_unlock_irqrestore)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_cam_hw_util_init_hw_lock(struct cam_hw_info * __kf_p0) {
    (cam_hw_util_init_hw_lock)(__kf_p0);
}

void __kabi_wrap_camera_c0_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

void __kabi_wrap_camera_c0_t32_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_camera_c0_t32_trace_cam_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3) {
    (trace_cam_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU cam_cdm_hw_core | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
