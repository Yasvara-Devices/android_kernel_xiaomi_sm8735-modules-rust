/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dcs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dcs/inc/target_if_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/core/src/wlan_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ll_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c5___qdf_trace_noop_ret(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    return (__qdf_trace_noop_ret)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_random_bytes(void * __kf_p0, int __kf_p1) {
    (qdf_get_random_bytes)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_system_timestamp(void) {
    return (qdf_get_system_timestamp)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_start(qdf_timer_t * __kf_p0, int __kf_p1) {
    (qdf_timer_start)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_stop(qdf_timer_t * __kf_p0) {
    return (qdf_timer_stop)(__kf_p0);
}

struct wlan_target_if_dcs_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c5_target_if_dcs_get_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_dcs_get_tx_ops)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dcs_pdev_obj_lock(struct dcs_pdev_priv_obj * __kf_p0) {
    (wlan_dcs_pdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dcs_pdev_obj_unlock(struct dcs_pdev_priv_obj * __kf_p0) {
    (wlan_dcs_pdev_obj_unlock)(__kf_p0);
}

/* TU wlan_dcs | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
