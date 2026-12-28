/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_roam_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_vdev_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_roam_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_link_force.h"

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_cm_is_vdev_roam_preauth_state(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_cm_is_vdev_roam_preauth_state)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_cm_is_vdev_roam_reassoc_state(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_cm_is_vdev_roam_reassoc_state)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_add_bssid_to_reject_list(struct wlan_objmgr_pdev * __kf_p0, struct reject_ap_info * __kf_p1) {
    return (wlan_dlm_add_bssid_to_reject_list)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_update_mlo_reject_ap_info(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, struct reject_ap_info * __kf_p2) {
    (wlan_update_mlo_reject_ap_info)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_mlo_external_sae_auth_conversion(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_mlo_external_sae_auth_conversion)(__kf_p0);
}

struct wlan_scan_obj * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_scan_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_scan_obj)(__kf_p0);
}

/* TU wlan_cm_roam_api | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
