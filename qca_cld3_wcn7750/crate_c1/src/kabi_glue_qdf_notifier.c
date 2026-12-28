/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_notifier */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/i_qdf_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_status.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_notifier.h"

int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_atomic_notifier_call(__qdf_atomic_notif_head * __kf_p0, unsigned long __kf_p1, void * __kf_p2) {
    return (__qdf_atomic_notifier_call)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_blocking_notfier_call(__qdf_blocking_notif_head * __kf_p0, unsigned long __kf_p1, void * __kf_p2) {
    return (__qdf_blocking_notfier_call)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_register_atomic_notifier_chain(__qdf_atomic_notif_head * __kf_p0, __qdf_notifier_block * __kf_p1) {
    return (__qdf_register_atomic_notifier_chain)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_register_blocking_notifier_chain(__qdf_blocking_notif_head * __kf_p0, __qdf_notifier_block * __kf_p1) {
    return (__qdf_register_blocking_notifier_chain)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_unregister_atomic_notifier_chain(__qdf_atomic_notif_head * __kf_p0, __qdf_notifier_block * __kf_p1) {
    return (__qdf_unregister_atomic_notifier_chain)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_unregister_blocking_notifier_chain(__qdf_blocking_notif_head * __kf_p0, __qdf_notifier_block * __kf_p1) {
    return (__qdf_unregister_blocking_notifier_chain)(__kf_p0, __kf_p1);
}

/* TU qdf_notifier | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
