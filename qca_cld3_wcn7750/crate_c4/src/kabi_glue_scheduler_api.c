/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::scheduler_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/scheduler/inc/scheduler_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/scheduler/inc/scheduler_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_platform.h"

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_list_size(qdf_list_t * __kf_p0) {
    return (qdf_list_size)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_lock_irqsave(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_irqsave)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_unlock_irqrestore(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_irqrestore)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_scheduler_post_msg(uint32_t __kf_p0, struct scheduler_msg * __kf_p1) {
    return (scheduler_post_msg)(__kf_p0, __kf_p1);
}

/* TU scheduler_api | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
