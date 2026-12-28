/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_deinit(struct cnx_mgr * __kf_p0) {
    (cm_req_history_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_init(struct cnx_mgr * __kf_p0) {
    (cm_req_history_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_copy_macaddr(struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (qdf_copy_macaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_list_create(__qdf_list_t * __kf_p0, uint32_t __kf_p1) {
    (qdf_list_create)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_update_mlme_by_bssinfo(struct wlan_objmgr_pdev * __kf_p0, struct bss_info * __kf_p1, struct mlme_info * __kf_p2) {
    return (wlan_scan_update_mlme_by_bssinfo)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_assoc_sta_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_assoc_sta_vdev)(__kf_p0);
}

/* TU wlan_cm_main | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
