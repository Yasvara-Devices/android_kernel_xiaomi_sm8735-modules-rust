/* Auto-generated per-TU Layer-2 Kernel ABI C glue: st_fts::fts */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input/mt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/i2c.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/i2c-dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/spi/spi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/panel_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsCompensation.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsIO.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsError.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsFlash.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsFrame.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsGesture.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsTest.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsTime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/st/fts_lib/ftsTool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/qts/qts_core_common.h"

void __kabi_wrap_st_fts_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_st_fts_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_st_fts___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_st_fts___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_st_fts__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_st_fts__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_st_fts_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void * __kabi_wrap_st_fts_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_st_fts_disable_irq_wake(unsigned int __kf_p0) {
    return (disable_irq_wake)(__kf_p0);
}

void __kabi_wrap_st_fts_generic___clear_bit(unsigned long __kf_p0, volatile unsigned long * __kf_p1) {
    (generic___clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_st_fts_generic___set_bit(unsigned long __kf_p0, volatile unsigned long * __kf_p1) {
    (generic___set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_st_fts_gpio_direction_input(unsigned int __kf_p0) {
    return (gpio_direction_input)(__kf_p0);
}

int __kabi_wrap_st_fts_gpio_direction_output(unsigned int __kf_p0, int __kf_p1) {
    return (gpio_direction_output)(__kf_p0, __kf_p1);
}

void __kabi_wrap_st_fts_gpio_set_value(unsigned int __kf_p0, int __kf_p1) {
    (gpio_set_value)(__kf_p0, __kf_p1);
}

int __kabi_wrap_st_fts_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

bool __kabi_wrap_st_fts_i2c_check_functionality(struct i2c_adapter * __kf_p0, u32 __kf_p1) {
    return (i2c_check_functionality)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_st_fts_i2c_get_clientdata(const struct i2c_client * __kf_p0) {
    return (i2c_get_clientdata)(__kf_p0);
}

void __kabi_wrap_st_fts_i2c_set_clientdata(struct i2c_client * __kf_p0, void * __kf_p1) {
    (i2c_set_clientdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_st_fts_input_mt_slot(struct input_dev * __kf_p0, int __kf_p1) {
    (input_mt_slot)(__kf_p0, __kf_p1);
}

void __kabi_wrap_st_fts_input_report_abs(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_abs)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_st_fts_input_report_key(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_key)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_st_fts_input_sync(struct input_dev * __kf_p0) {
    (input_sync)(__kf_p0);
}

bool __kabi_wrap_st_fts_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_st_fts_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_st_fts_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_st_fts_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_st_fts_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_st_fts_of_property_count_strings(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_strings)(__kf_p0, __kf_p1);
}

int __kabi_wrap_st_fts_of_property_read_string_array(const struct device_node * __kf_p0, const char * __kf_p1, const char ** __kf_p2, size_t __kf_p3) {
    return (of_property_read_string_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_st_fts_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_st_fts_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_st_fts_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

int __kabi_wrap_st_fts_request_irq(unsigned int __kf_p0, enum irqreturn (*__kf_p1)(int, void *), unsigned long __kf_p2, const char * __kf_p3, void * __kf_p4) {
    return (request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void * __kabi_wrap_st_fts_spi_get_drvdata(const struct spi_device * __kf_p0) {
    return (spi_get_drvdata)(__kf_p0);
}

void __kabi_wrap_st_fts_spi_set_drvdata(struct spi_device * __kf_p0, void * __kf_p1) {
    (spi_set_drvdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_st_fts_spi_unregister_driver(struct spi_driver * __kf_p0) {
    (spi_unregister_driver)(__kf_p0);
}

void __kabi_wrap_st_fts_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU fts | 37 static-inline wrappers | 0 asm helpers | tracepoints=false */
