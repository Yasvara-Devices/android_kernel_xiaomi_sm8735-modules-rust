/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_swlm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_swlm.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_swlm_tcl_reset_session_data(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_swlm_tcl_reset_session_data)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_log_timestamp_usecs(void) {
    return (qdf_get_log_timestamp_usecs)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_mod(qdf_timer_t * __kf_p0, int __kf_p1) {
    return (qdf_timer_mod)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_swlm | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
