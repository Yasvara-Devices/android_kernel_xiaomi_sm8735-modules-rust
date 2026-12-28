/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_sensor_io */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_io/cam_sensor_io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"

int __kabi_wrap_camera_c1_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

int __kabi_wrap_camera_c1_pm_runtime_put_sync(struct device * __kf_p0) {
    return (pm_runtime_put_sync)(__kf_p0);
}

/* TU cam_sensor_io | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
