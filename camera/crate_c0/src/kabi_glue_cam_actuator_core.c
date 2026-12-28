/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_actuator_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_utils/cam_sensor_cmn_header.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_actuator/cam_actuator_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"

int32_t __kabi_wrap_camera_c0_parklens_atomic_read(parklens_atomic_t * __kf_p0) {
    return (parklens_atomic_read)(__kf_p0);
}

void __kabi_wrap_camera_c0_t108_trace_cam_apply_req(const char * __kf_p0, uint32_t __kf_p1, uint64_t __kf_p2, int32_t __kf_p3) {
    (trace_cam_apply_req)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_camera_c0_t108_trace_cam_i2c_write_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, int32_t __kf_p3, const char * __kf_p4, uint32_t __kf_p5, uint32_t __kf_p6) {
    (trace_cam_i2c_write_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

/* TU cam_actuator_core | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
