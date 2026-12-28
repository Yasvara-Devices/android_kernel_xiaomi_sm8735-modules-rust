/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_vdev_mgr_tgt_if_tx_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_tgt_if_tx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cdp_vdev_attach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_vdev_info * __kf_p2) {
    return (cdp_vdev_attach)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cdp_vdev_detach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (cdp_vdev_detach)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct wlan_lmac_if_mlme_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c3_target_if_vdev_mgr_get_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_vdev_mgr_get_tx_ops)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_dp_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_dp_handle)(__kf_p0);
}

/* TU wlan_vdev_mgr_tgt_if_tx_api | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
