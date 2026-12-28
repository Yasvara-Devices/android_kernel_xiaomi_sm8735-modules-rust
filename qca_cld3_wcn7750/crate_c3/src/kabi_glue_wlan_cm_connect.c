/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_connect */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_t2lm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/inc/wlan_action_oui_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_op.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"

__u32 __kabi_wrap_qca_cld3_wcn7750_c3___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_connect_rsp_get_mld_addr_or_bssid(struct wlan_cm_connect_resp * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    (cm_connect_rsp_get_mld_addr_or_bssid)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_is_nontx_scan_params_valid(struct cm_connect_req * __kf_p0) {
    return (cm_is_nontx_scan_params_valid)(__kf_p0);
}

struct qdf_mac_addr * __kabi_wrap_qca_cld3_wcn7750_c3_mlo_get_sta_ctx_bss_mld_addr(struct wlan_objmgr_vdev * __kf_p0) {
    return (mlo_get_sta_ctx_bss_mld_addr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_mlo_is_sta_bridge_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (mlo_is_sta_bridge_vdev)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_mlo_set_sta_ctx_bss_mld_addr(struct wlan_objmgr_vdev * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    (mlo_set_sta_ctx_bss_mld_addr)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_qdf_is_macaddr_broadcast(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_broadcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_is_hidden_ap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_is_hidden_ap)(__kf_p0);
}

struct qdf_mac_addr * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_mldaddr(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_mldaddr)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_get_ml_info(struct scan_cache_entry * __kf_p0, char * __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (util_scan_get_ml_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_update_bssid_connect_params(struct wlan_objmgr_pdev * __kf_p0, struct qdf_mac_addr __kf_p1, enum dlm_connection_state __kf_p2) {
    (wlan_dlm_update_bssid_connect_params)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_list_t * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_get_result(struct wlan_objmgr_pdev * __kf_p0, struct scan_filter * __kf_p1) {
    return (wlan_scan_get_result)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_purge_results(qdf_list_t * __kf_p0) {
    return (wlan_scan_purge_results)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_rsno_gen_supported(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_rsno_gen_supported)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_macaddr(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1) {
    (wlan_vdev_mlme_set_macaddr)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_ssid(struct wlan_objmgr_vdev * __kf_p0, const uint8_t * __kf_p1, uint8_t __kf_p2) {
    return (wlan_vdev_mlme_set_ssid)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_obj_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_obj_unlock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_set_link_id(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_set_link_id)(__kf_p0, __kf_p1);
}

/* TU wlan_cm_connect | 19 static-inline wrappers | 0 asm helpers | tracepoints=false */
