/* Auto-generated per-TU Layer-2 Kernel ABI C glue: icnss2::power */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pinctrl/qcom-pinctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/cmd-db.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/qcom_aoss.h"

__u32 __kabi_wrap_icnss2___be32_to_cpup(const __be32 * __kf_p0) {
    return (__be32_to_cpup)(__kf_p0);
}

void __kabi_wrap_icnss2_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_icnss2_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

int __kabi_wrap_icnss2_of_property_count_strings(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_strings)(__kf_p0, __kf_p1);
}

int __kabi_wrap_icnss2_of_property_count_u32_elems(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_u32_elems)(__kf_p0, __kf_p1);
}

int __kabi_wrap_icnss2_of_property_read_string_array(const struct device_node * __kf_p0, const char * __kf_p1, const char ** __kf_p2, size_t __kf_p3) {
    return (of_property_read_string_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_icnss2_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_icnss2_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_icnss2_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

/* TU power | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
