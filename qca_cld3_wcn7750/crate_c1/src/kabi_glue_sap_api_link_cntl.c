/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::sap_api_link_cntl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/csr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/ani_global.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/src/csr/csr_inside_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_pre_cac_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/scan/inc/wlan_cfg80211_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_dnw_api.h"

struct mac_context * __kabi_wrap_qca_cld3_wcn7750_c1_MAC_CONTEXT(mac_handle_t __kf_p0) {
    return (MAC_CONTEXT)(__kf_p0);
}

struct mac_context * __kabi_wrap_qca_cld3_wcn7750_c1_sap_get_mac_context(void) {
    return (sap_get_mac_context)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_if_mgr_deliver_event(struct wlan_objmgr_vdev * __kf_p0, enum wlan_if_mgr_evt __kf_p1, struct if_mgr_event_data * __kf_p2) {
    return (ucfg_if_mgr_deliver_event)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_peer_count(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_peer_count)(__kf_p0);
}

/* TU sap_api_link_cntl | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
