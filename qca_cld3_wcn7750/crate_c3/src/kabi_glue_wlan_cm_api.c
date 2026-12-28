/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_bss_select_ind_rsp(struct wlan_objmgr_vdev * __kf_p0, QDF_STATUS __kf_p1) {
    return (cm_bss_select_ind_rsp)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_reassoc_hw_mode_change_resp(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, wlan_cm_id __kf_p2, QDF_STATUS __kf_p3) {
    (cm_reassoc_hw_mode_change_resp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_roam_bss_peer_create_rsp(struct wlan_objmgr_vdev * __kf_p0, QDF_STATUS __kf_p1, struct qdf_mac_addr * __kf_p2) {
    return (cm_roam_bss_peer_create_rsp)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_roam_disconnect_rsp(struct wlan_objmgr_vdev * __kf_p0, struct wlan_cm_discon_rsp * __kf_p1) {
    return (cm_roam_disconnect_rsp)(__kf_p0, __kf_p1);
}

/* TU wlan_cm_api | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
