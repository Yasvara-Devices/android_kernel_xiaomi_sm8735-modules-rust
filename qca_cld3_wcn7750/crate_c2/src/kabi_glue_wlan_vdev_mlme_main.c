/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_vdev_mlme_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_mlme_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mlme_sm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/pdev_mgr/dispatcher/inc/wlan_pdev_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_public_api.h"

struct wlan_lmac_if_mlme_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlme_get_lmac_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_mlme_get_lmac_tx_ops)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_link_rej_set_mac_addr_resp(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    return (wlan_mlo_mgr_link_rej_set_mac_addr_resp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_link_switch_set_mac_addr_resp(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    return (wlan_mlo_mgr_link_switch_set_mac_addr_resp)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_link_rejection_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_rejection_in_progress)(__kf_p0);
}

/* TU wlan_vdev_mlme_main | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
