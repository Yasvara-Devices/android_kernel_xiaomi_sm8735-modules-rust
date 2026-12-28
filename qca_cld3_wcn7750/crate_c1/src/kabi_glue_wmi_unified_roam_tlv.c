/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wmi_unified_roam_tlv */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_cdp_update_roaming_peer_in_vdev(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, uint32_t __kf_p3) {
    (cdp_update_roaming_peer_in_vdev)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dlm_get_max_allowed_11be_failure(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_dlm_get_max_allowed_11be_failure)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wmi_unified_extract_ml_roam_info(wmi_unified_t __kf_p0, void * __kf_p1, struct roam_frame_info * __kf_p2, uint64_t __kf_p3, uint8_t __kf_p4) {
    return (wmi_unified_extract_ml_roam_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU wmi_unified_roam_tlv | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
