/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_mc_timer */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_debug_domain.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mc_timer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_timer.h"

ktime_t __kabi_wrap_qca_cld3_wcn7750_c1_ktime_get_boottime(void) {
    return (ktime_get_boottime)();
}

s64 __kabi_wrap_qca_cld3_wcn7750_c1_ktime_to_ns(const ktime_t __kf_p0) {
    return (ktime_to_ns)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_lock_irqsave(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_irqsave)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_unlock_irqrestore(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_irqrestore)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_delete(struct timer_list * __kf_p0) {
    return (qdf_timer_delete)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_delete_sync(struct timer_list * __kf_p0) {
    return (qdf_timer_delete_sync)(__kf_p0);
}

/* TU qdf_mc_timer | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
