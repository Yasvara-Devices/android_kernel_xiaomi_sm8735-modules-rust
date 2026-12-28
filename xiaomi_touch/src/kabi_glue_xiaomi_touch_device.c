/* Auto-generated per-TU Layer-2 Kernel ABI C glue: xiaomi_touch::xiaomi_touch_device */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input/mt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpufreq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/xiaomi/xiaomi_touch.h"

unsigned long __kabi_wrap_xiaomi_touch_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_xiaomi_touch_generic___clear_bit(unsigned long __kf_p0, volatile unsigned long * __kf_p1) {
    (generic___clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_xiaomi_touch_generic___set_bit(unsigned long __kf_p0, volatile unsigned long * __kf_p1) {
    (generic___set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_xiaomi_touch_input_abs_get_max(struct input_dev * __kf_p0, unsigned int __kf_p1) {
    return (input_abs_get_max)(__kf_p0, __kf_p1);
}

void __kabi_wrap_xiaomi_touch_input_mt_slot(struct input_dev * __kf_p0, int __kf_p1) {
    (input_mt_slot)(__kf_p0, __kf_p1);
}

void __kabi_wrap_xiaomi_touch_input_report_abs(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_abs)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_xiaomi_touch_input_report_key(struct input_dev * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (input_report_key)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_xiaomi_touch_input_sync(struct input_dev * __kf_p0) {
    (input_sync)(__kf_p0);
}

u64 __kabi_wrap_xiaomi_touch_ktime_get_ns(void) {
    return (ktime_get_ns)();
}

bool __kabi_wrap_xiaomi_touch_mod_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (mod_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU xiaomi_touch_device | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
