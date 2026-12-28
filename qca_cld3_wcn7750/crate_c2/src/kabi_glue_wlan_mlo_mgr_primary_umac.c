/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_mgr_primary_umac */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_setup.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_services_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_rx_reo_utils_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2_mlo_vdevs_check_single_soc(struct wlan_objmgr_vdev ** __kf_p0, uint8_t __kf_p1) {
    return (mlo_vdevs_check_single_soc)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_psoc_id(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_psoc_id)(__kf_p0);
}

int8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_rssi(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_rssi)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_psoc_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc_id)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_skip_pumac(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_skip_pumac)(__kf_p0);
}

/* TU wlan_mlo_mgr_primary_umac | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
