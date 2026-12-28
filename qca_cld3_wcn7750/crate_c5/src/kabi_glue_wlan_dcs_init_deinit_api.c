/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dcs_init_deinit_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/inc/wlan_dcs_init_deinit_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/core/src/wlan_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/inc/cfg_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_free(qdf_timer_t * __kf_p0) {
    (qdf_timer_free)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_init(qdf_handle_t __kf_p0, qdf_timer_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3, QDF_TIMER_TYPE __kf_p4) {
    return (qdf_timer_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU wlan_dcs_init_deinit_api | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
