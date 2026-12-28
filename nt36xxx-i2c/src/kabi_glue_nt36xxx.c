/* Auto-generated per-TU Layer-2 Kernel ABI C glue: nt36xxx_i2c::nt36xxx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input/mt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/panel_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/nt36xxx/nt36xxx.h"

void __kabi_wrap_nt36xxx_i2c_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_nt36xxx_i2c___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36xxx_i2c___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_nt36xxx_i2c__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_nt36xxx_i2c__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_nt36xxx_i2c_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_nt36xxx_i2c_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_nt36xxx_i2c_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_nt36xxx_i2c_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

void __kabi_wrap_nt36xxx_i2c_gpio_set_value(unsigned int __kf_p0, int __kf_p1) {
    (gpio_set_value)(__kf_p0, __kf_p1);
}

int __kabi_wrap_nt36xxx_i2c_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

bool __kabi_wrap_nt36xxx_i2c_i2c_check_functionality(struct i2c_adapter * __kf_p0, u32 __kf_p1) {
    return (i2c_check_functionality)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36xxx_i2c_i2c_set_clientdata(struct i2c_client * __kf_p0, void * __kf_p1) {
    (i2c_set_clientdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36xxx_i2c_input_mt_slot(struct input_dev * __kf_p0, int __kf_p1) {
    (input_mt_slot)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36xxx_i2c_input_report_abs(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_abs)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_nt36xxx_i2c_input_report_key(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_key)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_nt36xxx_i2c_input_sync(struct input_dev * __kf_p0) {
    (input_sync)(__kf_p0);
}

bool __kabi_wrap_nt36xxx_i2c_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_nt36xxx_i2c_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_nt36xxx_i2c_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_nt36xxx_i2c_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_nt36xxx_i2c_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_nt36xxx_i2c_of_property_count_strings(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_strings)(__kf_p0, __kf_p1);
}

int __kabi_wrap_nt36xxx_i2c_of_property_read_string_array(const struct device_node * __kf_p0, const char * __kf_p1, const char ** __kf_p2, size_t __kf_p3) {
    return (of_property_read_string_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_nt36xxx_i2c_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_nt36xxx_i2c_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU nt36xxx | 26 static-inline wrappers | 0 asm helpers | tracepoints=false */
