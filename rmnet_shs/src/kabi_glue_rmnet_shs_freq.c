/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_shs::rmnet_shs_freq */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpufreq.h"

bool __kabi_wrap_rmnet_shs_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_shs_freq_qos_request_active(struct freq_qos_request * __kf_p0) {
    return (freq_qos_request_active)(__kf_p0);
}

bool __kabi_wrap_rmnet_shs_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_t5_trace_rmnet_freq_boost(u8 __kf_p0, u32 __kf_p1) {
    (trace_rmnet_freq_boost)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_t5_trace_rmnet_freq_reset(u8 __kf_p0, u32 __kf_p1) {
    (trace_rmnet_freq_reset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_t5_trace_rmnet_shs_low(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_low)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

/* TU rmnet_shs_freq | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
