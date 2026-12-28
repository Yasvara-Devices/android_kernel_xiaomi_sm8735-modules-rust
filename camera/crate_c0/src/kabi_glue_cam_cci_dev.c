/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_cci_dev */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_debug_util.h"

struct task_struct * __kabi_wrap_camera_c0_get_current(void) {
    return (get_current)();
}

int __kabi_wrap_camera_c0_task_nice(const struct task_struct * __kf_p0) {
    return (task_nice)(__kf_p0);
}

void __kabi_wrap_camera_c0_t111_trace_cam_cci_burst(const int32_t __kf_p0, int32_t __kf_p1, int32_t __kf_p2, const char * __kf_p3, uint32_t __kf_p4) {
    (trace_cam_cci_burst)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU cam_cci_dev | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
