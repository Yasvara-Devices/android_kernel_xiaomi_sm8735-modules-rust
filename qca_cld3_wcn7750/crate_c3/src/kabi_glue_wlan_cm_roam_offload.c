/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_roam_offload */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_roam_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_tgt_if_tx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_vdev_mgr_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_cfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_vdev_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/cfg_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/interface_mgr/inc/wlan_if_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_i.h"

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_is_open_mode(struct wlan_objmgr_vdev * __kf_p0) {
    return (cm_is_open_mode)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_roam_mlo_setup_info(struct wlan_objmgr_vdev * __kf_p0, struct roam_frame_info * __kf_p1) {
    return (cm_roam_mlo_setup_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_pld_get_wlan_unsafe_channel(struct device * __kf_p0, u16 * __kf_p1, u16 * __kf_p2, u16 __kf_p3) {
    return (pld_get_wlan_unsafe_channel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c3_qdf_get_system_timestamp(void) {
    return (qdf_get_system_timestamp)();
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_ktime_get(void) {
    return (qdf_ktime_get)();
}

int64_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_ktime_to_us(qdf_ktime_t __kf_p0) {
    return (qdf_ktime_to_us)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_get_bssid_reject_list(struct wlan_objmgr_pdev * __kf_p0, struct reject_ap_config_params * __kf_p1, uint8_t __kf_p2, enum dlm_reject_ap_type __kf_p3) {
    return (wlan_dlm_get_bssid_reject_list)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_get_rssi_denylist_threshold(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_dlm_get_rssi_denylist_threshold)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_is_bssid_in_reject_list(struct wlan_objmgr_pdev * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    return (wlan_dlm_is_bssid_in_reject_list)(__kf_p0, __kf_p1);
}

/* TU wlan_cm_roam_offload | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
