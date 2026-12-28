/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_req_mgr_dev */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/highmem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-fh.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/include/uapi/camera/media/cam_req_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_subdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_vmrm/cam_vmrm_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_dump_util.h"

bool __kabi_wrap_camera_c0_cam_debugfs_available(void) {
    return (cam_debugfs_available)();
}

unsigned long __kabi_wrap_camera_c0_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_camera_c0_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c0_media_entity_cleanup(struct media_entity * __kf_p0) {
    (media_entity_cleanup)(__kf_p0);
}

struct i2c_client * __kabi_wrap_camera_c0_of_find_i2c_device_by_node(struct device_node * __kf_p0) {
    return (of_find_i2c_device_by_node)(__kf_p0);
}

void __kabi_wrap_camera_c0_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

int __kabi_wrap_camera_c0_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c0_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_camera_c0_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_sysfs_remove_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    (sysfs_remove_file)(__kf_p0, __kf_p1);
}

int __kabi_wrap_camera_c0_v4l2_device_register_subdev_nodes(struct v4l2_device * __kf_p0) {
    return (v4l2_device_register_subdev_nodes)(__kf_p0);
}

void __kabi_wrap_camera_c0_v4l2_set_subdevdata(struct v4l2_subdev * __kf_p0, void * __kf_p1) {
    (v4l2_set_subdevdata)(__kf_p0, __kf_p1);
}

const char * __kabi_wrap_camera_c0_video_device_node_name(struct video_device * __kf_p0) {
    return (video_device_node_name)(__kf_p0);
}

int __kabi_wrap_camera_c0_video_register_device(struct video_device * __kf_p0, enum vfl_devnode_type __kf_p1, int __kf_p2) {
    return (video_register_device)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU cam_req_mgr_dev | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
