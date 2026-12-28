/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_compat */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/socinfo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_eeprom/cam_eeprom_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_eeprom/cam_eeprom_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/rpmh.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-iommu-util.h"

int32_t __kabi_wrap_camera_c0_IClientEnv_open(struct Object __kf_p0, uint32_t __kf_p1, struct Object * __kf_p2) {
    return (IClientEnv_open)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_camera_c0_ITrustedCameraDriver_dynamicProtectSensor(struct Object __kf_p0, const ITCDriverSensorInfo * __kf_p1) {
    return (ITrustedCameraDriver_dynamicProtectSensor)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_camera_c0_Object_release(struct Object __kf_p0) {
    return (Object_release)(__kf_p0);
}

void __kabi_wrap_camera_c0_component_match_add(struct device * __kf_p0, struct component_match ** __kf_p1, int (*__kf_p2)(struct device *, void *), void * __kf_p3) {
    (component_match_add)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

const char * __kabi_wrap_camera_c0_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

struct device_node * __kabi_wrap_camera_c0_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_camera_c0_spi_get_drvdata(const struct spi_device * __kf_p0) {
    return (spi_get_drvdata)(__kf_p0);
}

void * __kabi_wrap_camera_c0_v4l2_get_subdevdata(const struct v4l2_subdev * __kf_p0) {
    return (v4l2_get_subdevdata)(__kf_p0);
}

/* TU cam_compat | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
