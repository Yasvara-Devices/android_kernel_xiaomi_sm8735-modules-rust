/* Auto-generated per-TU Layer-2 Kernel ABI C glue: aw882xx_dlkm::aw882xx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/i2c.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/pcm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/pcm_params.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/syscalls.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_log.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_bin_parse.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_spin.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/miev/mievent.h"

void __kabi_wrap_aw882xx_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_aw882xx_dlkm___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_aw882xx_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_aw882xx_dlkm__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_aw882xx_dlkm_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_aw882xx_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_aw882xx_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

const char * __kabi_wrap_aw882xx_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void __kabi_wrap_aw882xx_dlkm_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_aw882xx_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_aw882xx_dlkm_gpio_get_value_cansleep(unsigned int __kf_p0) {
    return (gpio_get_value_cansleep)(__kf_p0);
}

bool __kabi_wrap_aw882xx_dlkm_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

void __kabi_wrap_aw882xx_dlkm_gpio_set_value_cansleep(unsigned int __kf_p0, int __kf_p1) {
    (gpio_set_value_cansleep)(__kf_p0, __kf_p1);
}

int __kabi_wrap_aw882xx_dlkm_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

bool __kabi_wrap_aw882xx_dlkm_i2c_check_functionality(struct i2c_adapter * __kf_p0, u32 __kf_p1) {
    return (i2c_check_functionality)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_aw882xx_dlkm_i2c_get_clientdata(const struct i2c_client * __kf_p0) {
    return (i2c_get_clientdata)(__kf_p0);
}

int __kabi_wrap_aw882xx_dlkm_i2c_master_send(const struct i2c_client * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (i2c_master_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_aw882xx_dlkm_i2c_set_clientdata(struct i2c_client * __kf_p0, void * __kf_p1) {
    (i2c_set_clientdata)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_aw882xx_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_aw882xx_dlkm_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

int __kabi_wrap_aw882xx_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_aw882xx_dlkm_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_aw882xx_dlkm_snd_soc_component_get_drvdata(struct snd_soc_component * __kf_p0) {
    return (snd_soc_component_get_drvdata)(__kf_p0);
}

void __kabi_wrap_aw882xx_dlkm_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

/* TU aw882xx | 24 static-inline wrappers | 0 asm helpers | tracepoints=false */
