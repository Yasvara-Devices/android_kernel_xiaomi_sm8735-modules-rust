/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_mgr_link_switch */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_link_switch.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_def_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_t2lm_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_dlm_add_bssid_to_reject_list(struct wlan_objmgr_pdev * __kf_p0, struct reject_ap_info * __kf_p1) {
    return (wlan_dlm_add_bssid_to_reject_list)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_update_mlo_reject_ap_info(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, struct reject_ap_info * __kf_p2) {
    (wlan_update_mlo_reject_ap_info)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_clear_mlo_link_rejection_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_mlme_clear_mlo_link_rejection_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_clear_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_mlme_clear_mlo_link_switch_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mlo_link_rejection_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_mlme_set_mlo_link_rejection_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_mlme_set_mlo_link_switch_in_progress)(__kf_p0);
}

/* TU wlan_mlo_mgr_link_switch | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
