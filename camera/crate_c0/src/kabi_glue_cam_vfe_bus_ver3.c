/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_vfe_bus_ver3 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ratelimit.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/include/uapi/camera/media/cam_isp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_io_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_core/cam_hw_intf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/cam_ife_hw_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_bus/cam_vfe_bus_ver3.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/cam_vfe_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/cam_vfe_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_vmrm/cam_vmrm_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"

int __kabi_wrap_camera_c0_cam_get_ddr_type(void) {
    return (cam_get_ddr_type)();
}

void __kabi_wrap_camera_c0_t61_trace_cam_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3) {
    (trace_cam_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU cam_vfe_bus_ver3 | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
