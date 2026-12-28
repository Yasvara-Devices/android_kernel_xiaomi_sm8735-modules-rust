/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_cci_soc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"

void __kabi_wrap_camera_c0_t113_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_camera_c0_t113_sema_init(struct semaphore * __kf_p0, int __kf_p1) {
    (sema_init)(__kf_p0, __kf_p1);
}

/* TU cam_cci_soc | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
