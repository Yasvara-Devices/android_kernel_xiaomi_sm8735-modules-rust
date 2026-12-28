/* Auto-generated per-TU Layer-2 Kernel ABI C glue: nxp_nci::common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/qcom-pinctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/nxp/opensource/driver/nfc/common.h"

unsigned long __kabi_wrap_nxp_nci_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

const char * __kabi_wrap_nxp_nci_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

struct task_struct * __kabi_wrap_nxp_nci_get_current(void) {
    return (get_current)();
}

int __kabi_wrap_nxp_nci_gpio_direction_input(unsigned int __kf_p0) {
    return (gpio_direction_input)(__kf_p0);
}

int __kabi_wrap_nxp_nci_gpio_direction_output(unsigned int __kf_p0, int __kf_p1) {
    return (gpio_direction_output)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_nxp_nci_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

void __kabi_wrap_nxp_nci_gpio_set_value(unsigned int __kf_p0, int __kf_p1) {
    (gpio_set_value)(__kf_p0, __kf_p1);
}

int __kabi_wrap_nxp_nci_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

int __kabi_wrap_nxp_nci_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_nxp_nci_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_nxp_nci_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU common | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
