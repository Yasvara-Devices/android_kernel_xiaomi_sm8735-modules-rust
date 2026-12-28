/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_pre_cac_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/core/src/wlan_pre_cac_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_qdf_create_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (qdf_create_work)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_flush_work(qdf_work_t * __kf_p0) {
    (qdf_flush_work)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_qdf_sched_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    return (qdf_sched_work)(__kf_p0, __kf_p1);
}

/* TU wlan_pre_cac_main | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
