/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_eeprom_dev */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_eeprom/cam_eeprom_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_eeprom/cam_eeprom_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_eeprom/cam_eeprom_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_debug_util.h"

void __kabi_wrap_camera_c1_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

const char * __kabi_wrap_camera_c1_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

bool __kabi_wrap_camera_c1_i2c_check_functionality(struct i2c_adapter * __kf_p0, u32 __kf_p1) {
    return (i2c_check_functionality)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_camera_c1_i2c_get_clientdata(const struct i2c_client * __kf_p0) {
    return (i2c_get_clientdata)(__kf_p0);
}

void __kabi_wrap_camera_c1_i2c_set_clientdata(struct i2c_client * __kf_p0, void * __kf_p1) {
    (i2c_set_clientdata)(__kf_p0, __kf_p1);
}

struct device_node * __kabi_wrap_camera_c1_of_find_node_by_path(const char * __kf_p0) {
    return (of_find_node_by_path)(__kf_p0);
}

const char * __kabi_wrap_camera_c1_of_node_full_name(const struct device_node * __kf_p0) {
    return (of_node_full_name)(__kf_p0);
}

struct device_node * __kabi_wrap_camera_c1_of_node_get(struct device_node * __kf_p0) {
    return (of_node_get)(__kf_p0);
}

void __kabi_wrap_camera_c1_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

void __kabi_wrap_camera_c1_spi_unregister_driver(struct spi_driver * __kf_p0) {
    (spi_unregister_driver)(__kf_p0);
}

void __kabi_wrap_camera_c1_t5_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU cam_eeprom_dev | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
