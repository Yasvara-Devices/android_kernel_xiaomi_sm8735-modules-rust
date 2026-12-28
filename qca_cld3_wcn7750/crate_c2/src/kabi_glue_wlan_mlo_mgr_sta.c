/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_mgr_sta */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_mlme_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_public_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_acquire(struct wlan_mlo_sta * __kf_p0) {
    (copied_conn_req_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_release(struct wlan_mlo_sta * __kf_p0) {
    (copied_conn_req_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_clear_connect_req_links_bmap(struct wlan_objmgr_vdev * __kf_p0) {
    (mlo_clear_connect_req_links_bmap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_mlo_mgr_is_link_switch_supported(struct wlan_objmgr_vdev * __kf_p0) {
    return (mlo_mgr_is_link_switch_supported)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_update_connected_links(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (mlo_update_connected_links)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_zero_macaddr(struct qdf_mac_addr * __kf_p0) {
    (qdf_zero_macaddr)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_util_scan_get_ml_partner_info(struct scan_cache_entry * __kf_p0, struct mlo_partner_info * __kf_p1) {
    return (util_scan_get_ml_partner_info)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_is_link_switch_on_assoc_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_mlo_mgr_is_link_switch_on_assoc_vdev)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_link_switch_get_assoc_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_mlo_mgr_link_switch_get_assoc_vdev)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_is_mlo(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_is_mlo)(__kf_p0);
}

qdf_list_t * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_scan_get_result(struct wlan_objmgr_pdev * __kf_p0, struct scan_filter * __kf_p1) {
    return (wlan_scan_get_result)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_scan_purge_results(qdf_list_t * __kf_p0) {
    return (wlan_scan_purge_results)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_ssid(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (wlan_vdev_mlme_get_ssid)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_assoc_sta_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_assoc_sta_vdev)(__kf_p0);
}

/* TU wlan_mlo_mgr_sta | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
