/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_soc_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_soc_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_cx_ipeak.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_vmrm/cam_vmrm_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/crm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk/qcom.h"

int __kabi_wrap_camera_c0_cam_cx_ipeak_register_cx_ipeak(struct cam_hw_soc_info * __kf_p0) {
    return (cam_cx_ipeak_register_cx_ipeak)(__kf_p0);
}

int __kabi_wrap_camera_c0_cam_cx_ipeak_unvote_cx_ipeak(struct cam_hw_soc_info * __kf_p0) {
    return (cam_cx_ipeak_unvote_cx_ipeak)(__kf_p0);
}

int __kabi_wrap_camera_c0_cam_cx_ipeak_update_vote_cx_ipeak(struct cam_hw_soc_info * __kf_p0, int32_t __kf_p1) {
    return (cam_cx_ipeak_update_vote_cx_ipeak)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_camera_c0_cam_soc_util_r(struct cam_hw_soc_info * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (cam_soc_util_r)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_camera_c0_cam_soc_util_r_mb(struct cam_hw_soc_info * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (cam_soc_util_r_mb)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_camera_c0_cam_soc_util_w_mb(struct cam_hw_soc_info * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (cam_soc_util_w_mb)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_camera_c0_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_camera_c0_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

int __kabi_wrap_camera_c0_devm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (devm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

struct reset_control * __kabi_wrap_camera_c0_devm_reset_control_get(struct device * __kf_p0, const char * __kf_p1) {
    return (devm_reset_control_get)(__kf_p0, __kf_p1);
}

int __kabi_wrap_camera_c0_of_parse_phandle_with_args(const struct device_node * __kf_p0, const char * __kf_p1, const char * __kf_p2, int __kf_p3, struct of_phandle_args * __kf_p4) {
    return (of_parse_phandle_with_args)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_camera_c0_of_property_count_strings(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_strings)(__kf_p0, __kf_p1);
}

int __kabi_wrap_camera_c0_of_property_count_u32_elems(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_u32_elems)(__kf_p0, __kf_p1);
}

int __kabi_wrap_camera_c0_of_property_read_string_index(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2, const char ** __kf_p3) {
    return (of_property_read_string_index)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_camera_c0_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

resource_size_t __kabi_wrap_camera_c0_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

void __kabi_wrap_camera_c0_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_t7_trace_cam_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3) {
    (trace_cam_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU cam_soc_util | 18 static-inline wrappers | 0 asm helpers | tracepoints=false */
