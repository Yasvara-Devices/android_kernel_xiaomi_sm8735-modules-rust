/* Auto-generated per-TU Layer-2 Kernel ABI C glue: sia91xx_dlkm::sipa */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/i2c.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gameport.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/pcm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/pcm_params.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpufreq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/syscalls.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_regmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_tuning_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_91xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_parameter.h"

void * __kabi_wrap_sia91xx_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_sia91xx_dlkm_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_sia91xx_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_sia91xx_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void __kabi_wrap_sia91xx_dlkm_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_sia91xx_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_sia91xx_dlkm_gpio_direction_input(unsigned int __kf_p0) {
    return (gpio_direction_input)(__kf_p0);
}

int __kabi_wrap_sia91xx_dlkm_gpio_direction_output(unsigned int __kf_p0, int __kf_p1) {
    return (gpio_direction_output)(__kf_p0, __kf_p1);
}

int __kabi_wrap_sia91xx_dlkm_gpio_get_value(unsigned int __kf_p0) {
    return (gpio_get_value)(__kf_p0);
}

int __kabi_wrap_sia91xx_dlkm_gpio_get_value_cansleep(unsigned int __kf_p0) {
    return (gpio_get_value_cansleep)(__kf_p0);
}

bool __kabi_wrap_sia91xx_dlkm_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

void __kabi_wrap_sia91xx_dlkm_gpio_set_value(unsigned int __kf_p0, int __kf_p1) {
    (gpio_set_value)(__kf_p0, __kf_p1);
}

void __kabi_wrap_sia91xx_dlkm_gpio_set_value_cansleep(unsigned int __kf_p0, int __kf_p1) {
    (gpio_set_value_cansleep)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_sia91xx_dlkm_i2c_check_functionality(struct i2c_adapter * __kf_p0, u32 __kf_p1) {
    return (i2c_check_functionality)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_sia91xx_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

struct device_node * __kabi_wrap_sia91xx_dlkm_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_sia91xx_dlkm_of_property_read_s32(const struct device_node * __kf_p0, const char * __kf_p1, s32 * __kf_p2) {
    return (of_property_read_s32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_sia91xx_dlkm_of_property_read_string_index(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2, const char ** __kf_p3) {
    return (of_property_read_string_index)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_sia91xx_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_sia91xx_dlkm_snd_soc_component_get_drvdata(struct snd_soc_component * __kf_p0) {
    return (snd_soc_component_get_drvdata)(__kf_p0);
}

void __kabi_wrap_sia91xx_dlkm_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_sia91xx_dlkm_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

struct timespec64 __kabi_wrap_sia91xx_dlkm_timespec64_sub(struct timespec64 __kf_p0, struct timespec64 __kf_p1) {
    return (timespec64_sub)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_sia91xx_dlkm_timespec64_to_ns(const struct timespec64 * __kf_p0) {
    return (timespec64_to_ns)(__kf_p0);
}

void __kabi_wrap_sia91xx_dlkm_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

void __kabi_wrap_sia91xx_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU sipa | 26 static-inline wrappers | 0 asm helpers | tracepoints=false */
