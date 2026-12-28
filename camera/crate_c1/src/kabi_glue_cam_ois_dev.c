/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_ois_dev */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_debug_util.h"

void __kabi_wrap_camera_c1_parklens_atomic_set(parklens_atomic_t * __kf_p0, int __kf_p1) {
    (parklens_atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c1_t8_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU cam_ois_dev | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
