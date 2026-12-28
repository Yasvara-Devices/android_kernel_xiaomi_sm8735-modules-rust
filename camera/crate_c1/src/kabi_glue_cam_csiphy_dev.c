/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_csiphy_dev */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_csiphy/cam_csiphy_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_csiphy/cam_csiphy_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"

void __kabi_wrap_camera_c1___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_camera_c1_cam_debugfs_available(void) {
    return (cam_debugfs_available)();
}

void * __kabi_wrap_camera_c1_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c1_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void * __kabi_wrap_camera_c1_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

void __kabi_wrap_camera_c1_platform_set_drvdata(struct platform_device * __kf_p0, void * __kf_p1) {
    (platform_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_camera_c1_v4l2_get_subdevdata(const struct v4l2_subdev * __kf_p0) {
    return (v4l2_get_subdevdata)(__kf_p0);
}

void __kabi_wrap_camera_c1_v4l2_set_subdevdata(struct v4l2_subdev * __kf_p0, void * __kf_p1) {
    (v4l2_set_subdevdata)(__kf_p0, __kf_p1);
}

/* TU cam_csiphy_dev | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
