/* Auto-generated per-TU Layer-2 Kernel ABI C glue: synx_driver::synx_global */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/hwspinlock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_debugfs.h"

unsigned long __kabi_wrap_synx_driver_find_first_zero_bit(const unsigned long * __kf_p0, unsigned long __kf_p1) {
    return (find_first_zero_bit)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_synx_driver_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_synx_driver_hwspin_lock_timeout_irqsave(struct hwspinlock * __kf_p0, unsigned int __kf_p1, unsigned long * __kf_p2) {
    return (hwspin_lock_timeout_irqsave)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_synx_driver_hwspin_unlock_irqrestore(struct hwspinlock * __kf_p0, unsigned long * __kf_p1) {
    (hwspin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver_hwspin_unlock_raw(struct hwspinlock * __kf_p0) {
    (hwspin_unlock_raw)(__kf_p0);
}

bool __kabi_wrap_synx_driver_synx_is_valid_idx(u32 __kf_p0) {
    return (synx_is_valid_idx)(__kf_p0);
}

/* TU synx_global | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
