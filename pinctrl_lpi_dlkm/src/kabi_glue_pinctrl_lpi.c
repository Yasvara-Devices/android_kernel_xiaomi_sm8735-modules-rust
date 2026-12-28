/* Auto-generated per-TU Layer-2 Kernel ABI C glue: pinctrl_lpi_dlkm::pinctrl_lpi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/pinconf-generic.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/pinconf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/pinmux.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/snd_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/digital-cdc-rsc-mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/audio_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio/driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/soc/core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/soc/pinctrl-utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/seq_file.h"

void __kabi_wrap_pinctrl_lpi_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_pinctrl_lpi_dlkm_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_pinctrl_lpi_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

const char * __kabi_wrap_pinctrl_lpi_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void * __kabi_wrap_pinctrl_lpi_dlkm_devm_kcalloc(struct device * __kf_p0, size_t __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (devm_kcalloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_pinctrl_lpi_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_pinctrl_lpi_dlkm_gpiochip_add_pin_range(struct gpio_chip * __kf_p0, const char * __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4) {
    return (gpiochip_add_pin_range)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

u32 __kabi_wrap_pinctrl_lpi_dlkm_ioread32(const volatile void * __kf_p0) {
    return (ioread32)(__kf_p0);
}

void __kabi_wrap_pinctrl_lpi_dlkm_iowrite32(u32 __kf_p0, volatile void * __kf_p1) {
    (iowrite32)(__kf_p0, __kf_p1);
}

void __kabi_wrap_pinctrl_lpi_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

int __kabi_wrap_pinctrl_lpi_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_pinctrl_lpi_dlkm_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_pinctrl_lpi_dlkm_pinconf_generic_dt_node_to_map_group(struct pinctrl_dev * __kf_p0, struct device_node * __kf_p1, struct pinctrl_map ** __kf_p2, unsigned int * __kf_p3) {
    return (pinconf_generic_dt_node_to_map_group)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

u32 __kabi_wrap_pinctrl_lpi_dlkm_pinconf_to_config_argument(unsigned long __kf_p0) {
    return (pinconf_to_config_argument)(__kf_p0);
}

unsigned long __kabi_wrap_pinctrl_lpi_dlkm_pinconf_to_config_packed(enum pin_config_param __kf_p0, u32 __kf_p1) {
    return (pinconf_to_config_packed)(__kf_p0, __kf_p1);
}

enum pin_config_param __kabi_wrap_pinctrl_lpi_dlkm_pinconf_to_config_param(unsigned long __kf_p0) {
    return (pinconf_to_config_param)(__kf_p0);
}

void * __kabi_wrap_pinctrl_lpi_dlkm_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

void __kabi_wrap_pinctrl_lpi_dlkm_platform_set_drvdata(struct platform_device * __kf_p0, void * __kf_p1) {
    (platform_set_drvdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_disable(struct device * __kf_p0) {
    (pm_runtime_disable)(__kf_p0);
}

bool __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_enabled(struct device * __kf_p0) {
    return (pm_runtime_enabled)(__kf_p0);
}

int __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

void __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_mark_last_busy(struct device * __kf_p0) {
    (pm_runtime_mark_last_busy)(__kf_p0);
}

int __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_put_autosuspend(struct device * __kf_p0) {
    return (pm_runtime_put_autosuspend)(__kf_p0);
}

int __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_set_suspended(struct device * __kf_p0) {
    return (pm_runtime_set_suspended)(__kf_p0);
}

bool __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_suspended(struct device * __kf_p0) {
    return (pm_runtime_suspended)(__kf_p0);
}

void __kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_use_autosuspend(struct device * __kf_p0) {
    (pm_runtime_use_autosuspend)(__kf_p0);
}

void __kabi_wrap_pinctrl_lpi_dlkm_seq_puts(struct seq_file * __kf_p0, const char * __kf_p1) {
    (seq_puts)(__kf_p0, __kf_p1);
}

void __kabi_wrap_pinctrl_lpi_dlkm_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void __kabi_asm_pinctrl_lpi_dlkm_pinctrl_lpi_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"soc/pinctrl-lpi.c\"; .popsection; .long 14472b - .; .short 734; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU pinctrl_lpi | 28 static-inline wrappers | 1 asm helpers | tracepoints=false */
