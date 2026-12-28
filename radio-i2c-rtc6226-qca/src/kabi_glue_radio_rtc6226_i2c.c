/* Auto-generated per-TU Layer-2 Kernel ABI C glue: radio_i2c_rtc6226_qca::radio_rtc6226_i2c */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/i2c.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/rtc6226/radio-rtc6226.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"

void __kabi_wrap_radio_i2c_rtc6226_qca_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_radio_i2c_rtc6226_qca_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_radio_i2c_rtc6226_qca___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

int __kabi_wrap_radio_i2c_rtc6226_qca___kfifo_alloc(struct __kfifo * __kf_p0, unsigned int __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (__kfifo_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_radio_i2c_rtc6226_qca___kfifo_int_must_check_helper(int __kf_p0) {
    return (__kfifo_int_must_check_helper)(__kf_p0);
}

void __kabi_wrap_radio_i2c_rtc6226_qca___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_radio_i2c_rtc6226_qca__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_radio_i2c_rtc6226_qca__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_radio_i2c_rtc6226_qca_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

void __kabi_wrap_radio_i2c_rtc6226_qca_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_radio_i2c_rtc6226_qca_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_disable_irq_wake(unsigned int __kf_p0) {
    return (disable_irq_wake)(__kf_p0);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_enable_irq_wake(unsigned int __kf_p0) {
    return (enable_irq_wake)(__kf_p0);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_gpio_direction_input(unsigned int __kf_p0) {
    return (gpio_direction_input)(__kf_p0);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_gpio_direction_output(unsigned int __kf_p0, int __kf_p1) {
    return (gpio_direction_output)(__kf_p0, __kf_p1);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

bool __kabi_wrap_radio_i2c_rtc6226_qca_i2c_check_functionality(struct i2c_adapter * __kf_p0, u32 __kf_p1) {
    return (i2c_check_functionality)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_radio_i2c_rtc6226_qca_i2c_get_clientdata(const struct i2c_client * __kf_p0) {
    return (i2c_get_clientdata)(__kf_p0);
}

void __kabi_wrap_radio_i2c_rtc6226_qca_i2c_set_clientdata(struct i2c_client * __kf_p0, void * __kf_p1) {
    (i2c_set_clientdata)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_radio_i2c_rtc6226_qca_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_radio_i2c_rtc6226_qca_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_radio_i2c_rtc6226_qca_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_radio_i2c_rtc6226_qca_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

raw_spinlock_t * __kabi_wrap_radio_i2c_rtc6226_qca_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void * __kabi_wrap_radio_i2c_rtc6226_qca_video_drvdata(struct file * __kf_p0) {
    return (video_drvdata)(__kf_p0);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_video_is_registered(struct video_device * __kf_p0) {
    return (video_is_registered)(__kf_p0);
}

int __kabi_wrap_radio_i2c_rtc6226_qca_video_register_device(struct video_device * __kf_p0, enum vfl_devnode_type __kf_p1, int __kf_p2) {
    return (video_register_device)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_radio_i2c_rtc6226_qca_video_set_drvdata(struct video_device * __kf_p0, void * __kf_p1) {
    (video_set_drvdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_radio_i2c_rtc6226_qca_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU radio_rtc6226_i2c | 32 static-inline wrappers | 0 asm helpers | tracepoints=false */
