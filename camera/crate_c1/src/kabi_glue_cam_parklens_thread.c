/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_parklens_thread */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_utils/cam_parklens_thread.h"

int __kabi_wrap_camera_c1_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_camera_c1_t20_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU cam_parklens_thread | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
