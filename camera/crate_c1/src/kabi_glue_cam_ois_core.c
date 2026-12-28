/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_ois_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_utils/cam_sensor_cmn_header.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_res_mgr/cam_res_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/xiaomi_flash_ois.h"

void * __kabi_wrap_camera_c1__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_camera_c1_parklens_atomic_read(parklens_atomic_t * __kf_p0) {
    return (parklens_atomic_read)(__kf_p0);
}

void __kabi_wrap_camera_c1_t9_trace_cam_i2c_write_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, int32_t __kf_p3, const char * __kf_p4, uint32_t __kf_p5, uint32_t __kf_p6) {
    (trace_cam_i2c_write_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

/* TU cam_ois_core | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
