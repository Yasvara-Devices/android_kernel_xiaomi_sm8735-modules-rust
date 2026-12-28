/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_parser */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"

const char * __kabi_wrap_msm_drm_c0_dp_parser_pm_name(enum dp_pm_type __kf_p0) {
    return (dp_parser_pm_name)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_of_get_available_child_count(const struct device_node * __kf_p0) {
    return (of_get_available_child_count)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_of_property_count_strings(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_strings)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_of_property_count_u32_elems(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_u32_elems)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_of_property_read_string_index(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2, const char ** __kf_p3) {
    return (of_property_read_string_index)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_msm_drm_c0_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU dp_parser | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
