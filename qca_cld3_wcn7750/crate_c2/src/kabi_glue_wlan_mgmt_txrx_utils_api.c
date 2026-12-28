/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mgmt_txrx_utils_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/core/src/wlan_mgmt_txrx_main_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_rx_reo_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c2_mgmt_txrx_get_peer(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (mgmt_txrx_get_peer)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mgmt_txrx_tx_completion_handler(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, void * __kf_p3) {
    return (mgmt_txrx_tx_completion_handler)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_deinit(void) {
    return (wlan_mgmt_rx_reo_deinit)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_init(void) {
    return (wlan_mgmt_rx_reo_init)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_pdev_obj_create_notification(struct wlan_objmgr_pdev * __kf_p0, struct mgmt_txrx_priv_pdev_context * __kf_p1) {
    return (wlan_mgmt_rx_reo_pdev_obj_create_notification)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_pdev_obj_destroy_notification(struct wlan_objmgr_pdev * __kf_p0, struct mgmt_txrx_priv_pdev_context * __kf_p1) {
    return (wlan_mgmt_rx_reo_pdev_obj_destroy_notification)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_psoc_obj_create_notification(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_mgmt_rx_reo_psoc_obj_create_notification)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_psoc_obj_destroy_notification(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_mgmt_rx_reo_psoc_obj_destroy_notification)(__kf_p0);
}

/* TU wlan_mgmt_txrx_utils_api | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
