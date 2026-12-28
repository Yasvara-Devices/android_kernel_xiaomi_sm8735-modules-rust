/* Auto-generated per-TU Layer-2 Kernel ABI C glue: goodix_ts::goodix_brl_hw */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_core.h"

__u16 __kabi_wrap_goodix_ts___le16_to_cpup(const __le16 * __kf_p0) {
    return (__le16_to_cpup)(__kf_p0);
}

int __kabi_wrap_goodix_ts_atomic_cmpxchg(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_cmpxchg)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_goodix_ts_gpio_direction_output(unsigned int __kf_p0, int __kf_p1) {
    return (gpio_direction_output)(__kf_p0, __kf_p1);
}

/* TU goodix_brl_hw | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
