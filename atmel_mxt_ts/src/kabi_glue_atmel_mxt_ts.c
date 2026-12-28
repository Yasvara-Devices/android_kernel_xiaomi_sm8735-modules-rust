/* Auto-generated per-TU Layer-2 Kernel ABI C glue: atmel_mxt_ts::atmel_mxt_ts */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/acpi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/i2c.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input/mt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/panel_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/unaligned.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/v4l2-ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/videobuf2-v4l2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/media/videobuf2-vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"

bool __kabi_wrap_atmel_mxt_ts_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void * __kabi_wrap_atmel_mxt_ts__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_atmel_mxt_ts__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_atmel_mxt_ts__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_atmel_mxt_ts_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void * __kabi_wrap_atmel_mxt_ts_devm_kmalloc_array(struct device * __kf_p0, size_t __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (devm_kmalloc_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_atmel_mxt_ts_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_atmel_mxt_ts_generic___set_bit(unsigned long __kf_p0, volatile unsigned long * __kf_p1) {
    (generic___set_bit)(__kf_p0, __kf_p1);
}

u16 __kabi_wrap_atmel_mxt_ts_get_unaligned_le16(const void * __kf_p0) {
    return (get_unaligned_le16)(__kf_p0);
}

void * __kabi_wrap_atmel_mxt_ts_i2c_get_clientdata(const struct i2c_client * __kf_p0) {
    return (i2c_get_clientdata)(__kf_p0);
}

int __kabi_wrap_atmel_mxt_ts_i2c_master_send(const struct i2c_client * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (i2c_master_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_atmel_mxt_ts_i2c_set_clientdata(struct i2c_client * __kf_p0, void * __kf_p1) {
    (i2c_set_clientdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_atmel_mxt_ts_input_abs_set_res(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_abs_set_res)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_atmel_mxt_ts_input_mt_report_slot_inactive(struct input_dev * __kf_p0) {
    (input_mt_report_slot_inactive)(__kf_p0);
}

void __kabi_wrap_atmel_mxt_ts_input_mt_slot(struct input_dev * __kf_p0, int __kf_p1) {
    (input_mt_slot)(__kf_p0, __kf_p1);
}

void __kabi_wrap_atmel_mxt_ts_input_report_abs(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_abs)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_atmel_mxt_ts_input_report_key(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_key)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_atmel_mxt_ts_input_set_drvdata(struct input_dev * __kf_p0, void * __kf_p1) {
    (input_set_drvdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_atmel_mxt_ts_input_sync(struct input_dev * __kf_p0) {
    (input_sync)(__kf_p0);
}

bool __kabi_wrap_atmel_mxt_ts_irqd_is_level_type(struct irq_data * __kf_p0) {
    return (irqd_is_level_type)(__kf_p0);
}

bool __kabi_wrap_atmel_mxt_ts_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_atmel_mxt_ts_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_atmel_mxt_ts_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_atmel_mxt_ts_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_atmel_mxt_ts_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_atmel_mxt_ts_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

void __kabi_wrap_atmel_mxt_ts_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_atmel_mxt_ts_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU atmel_mxt_ts | 28 static-inline wrappers | 0 asm helpers | tracepoints=false */
