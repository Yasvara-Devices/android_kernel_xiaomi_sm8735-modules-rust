/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::htc_credit_history */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_credit_history.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_hang_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"

const char * __kabi_wrap_qca_cld3_wcn7750_c5_htc_credit_exchange_type_str(enum htc_credit_exchange_type __kf_p0) {
    return (htc_credit_exchange_type_str)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_log_timestamp_to_secs(uint64_t __kf_p0, uint64_t * __kf_p1, uint64_t * __kf_p2) {
    (qdf_log_timestamp_to_secs)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_minidump_log(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_minidump_remove(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_remove)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU htc_credit_history | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
