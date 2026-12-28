/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_sensor_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_utils/cam_sensor_cmn_header.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor/cam_sensor_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_packet_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_dump_util.h"

int __kabi_wrap_camera_c1_cam_sensor_util_aon_ops(bool __kf_p0, uint32_t __kf_p1) {
    return (cam_sensor_util_aon_ops)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c1_ktime_get_clocktai_ts64(struct timespec64 * __kf_p0) {
    (ktime_get_clocktai_ts64)(__kf_p0);
}

void __kabi_wrap_camera_c1_t12_trace_cam_apply_req(const char * __kf_p0, uint32_t __kf_p1, uint64_t __kf_p2, int32_t __kf_p3) {
    (trace_cam_apply_req)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_camera_c1_t12_trace_cam_i2c_write_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, int32_t __kf_p3, const char * __kf_p4, uint32_t __kf_p5, uint32_t __kf_p6) {
    (trace_cam_i2c_write_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_camera_c1_t12_trace_cam_notify_frame_skip(const char * __kf_p0, uint64_t __kf_p1) {
    (trace_cam_notify_frame_skip)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c1_t12_trace_opcode_name(int32_t __kf_p0, const char * __kf_p1) {
    (trace_opcode_name)(__kf_p0, __kf_p1);
}

/* TU cam_sensor_core | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
