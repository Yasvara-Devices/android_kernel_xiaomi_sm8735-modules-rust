/* Auto-generated per-TU Layer-2 Kernel ABI C glue: nt36532_touch::nt36xxx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input/mt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/unaligned.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/nt36532/nt36xxx.h"

void __kabi_wrap_nt36532_touch_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_nt36532_touch_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_nt36532_touch___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36532_touch___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_nt36532_touch__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_nt36532_touch__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_nt36532_touch_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_nt36532_touch_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_nt36532_touch_cpu_possible(unsigned int __kf_p0) {
    return (cpu_possible)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_cpumask_clear(struct cpumask * __kf_p0) {
    (cpumask_clear)(__kf_p0);
}

bool __kabi_wrap_nt36532_touch_cpumask_empty(const struct cpumask * __kf_p0) {
    return (cpumask_empty)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_cpumask_set_cpu(unsigned int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_set_cpu)(__kf_p0, __kf_p1);
}

int __kabi_wrap_nt36532_touch_device_init_wakeup(struct device * __kf_p0, bool __kf_p1) {
    return (device_init_wakeup)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_nt36532_touch_device_may_wakeup(struct device * __kf_p0) {
    return (device_may_wakeup)(__kf_p0);
}

int __kabi_wrap_nt36532_touch_disable_irq_wake(unsigned int __kf_p0) {
    return (disable_irq_wake)(__kf_p0);
}

int __kabi_wrap_nt36532_touch_enable_irq_wake(unsigned int __kf_p0) {
    return (enable_irq_wake)(__kf_p0);
}

struct task_struct * __kabi_wrap_nt36532_touch_get_current(void) {
    return (get_current)();
}

int __kabi_wrap_nt36532_touch_gpio_direction_input(unsigned int __kf_p0) {
    return (gpio_direction_input)(__kf_p0);
}

int __kabi_wrap_nt36532_touch_gpio_get_value(unsigned int __kf_p0) {
    return (gpio_get_value)(__kf_p0);
}

bool __kabi_wrap_nt36532_touch_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

int __kabi_wrap_nt36532_touch_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_input_mt_slot(struct input_dev * __kf_p0, int __kf_p1) {
    (input_mt_slot)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36532_touch_input_report_abs(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_abs)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_nt36532_touch_input_report_key(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_key)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_nt36532_touch_input_set_events_per_packet(struct input_dev * __kf_p0, int __kf_p1) {
    (input_set_events_per_packet)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36532_touch_input_sync(struct input_dev * __kf_p0) {
    (input_sync)(__kf_p0);
}

ktime_t __kabi_wrap_nt36532_touch_ktime_add_ms(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_ms)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_nt36532_touch_ktime_before(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_before)(__kf_p0, __kf_p1);
}

u64 __kabi_wrap_nt36532_touch_ktime_get_ns(void) {
    return (ktime_get_ns)();
}

bool __kabi_wrap_nt36532_touch_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_nt36532_touch_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

int __kabi_wrap_nt36532_touch_of_property_count_u32_elems(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_u32_elems)(__kf_p0, __kf_p1);
}

int __kabi_wrap_nt36532_touch_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_nt36532_touch_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_nt36532_touch_pm_wakeup_event(struct device * __kf_p0, unsigned int __kf_p1) {
    (pm_wakeup_event)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_nt36532_touch_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_nt36532_touch_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36532_touch_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_spi_message_add_tail(struct spi_transfer * __kf_p0, struct spi_message * __kf_p1) {
    (spi_message_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36532_touch_spi_message_init(struct spi_message * __kf_p0) {
    (spi_message_init)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_spi_set_drvdata(struct spi_device * __kf_p0, void * __kf_p1) {
    (spi_set_drvdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36532_touch_spi_unregister_driver(struct spi_driver * __kf_p0) {
    (spi_unregister_driver)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

void __kabi_wrap_nt36532_touch_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nt36532_touch_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU nt36xxx | 46 static-inline wrappers | 0 asm helpers | tracepoints=false */
