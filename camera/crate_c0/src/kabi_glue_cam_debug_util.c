/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_debug_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_res_mgr/cam_res_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_soc_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"

int __kabi_wrap_camera_c0_gpio_get_value_cansleep(unsigned int __kf_p0) {
    return (gpio_get_value_cansleep)(__kf_p0);
}

void __kabi_wrap_camera_c0_gpio_set_value_cansleep(unsigned int __kf_p0, int __kf_p1) {
    (gpio_set_value_cansleep)(__kf_p0, __kf_p1);
}

int __kabi_wrap_camera_c0_kstrtou64(const char * __kf_p0, unsigned int __kf_p1, u64 * __kf_p2) {
    return (kstrtou64)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c0_t9_trace_cam_log_debug(const char * __kf_p0, va_list * __kf_p1) {
    (trace_cam_log_debug)(__kf_p0, __kf_p1);
}

/* TU cam_debug_util | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
