/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_ll_lt_sap_bearer_switch */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/core/src/wlan_ll_sap_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/core/src/wlan_ll_lt_sap_bearer_switch.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ll_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/inc/wlan_dcs_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_acquire(struct bearer_switch_info * __kf_p0) {
    (bs_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_create(struct bearer_switch_info * __kf_p0) {
    (bs_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_destroy(struct bearer_switch_info * __kf_p0) {
    (bs_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_release(struct bearer_switch_info * __kf_p0) {
    (bs_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_bs_sm_transition_to(struct bearer_switch_info * __kf_p0, enum wlan_bearer_switch_sm_state __kf_p1) {
    (bs_sm_transition_to)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_dec_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_return)(__kf_p0);
}

/* TU wlan_ll_lt_sap_bearer_switch | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
