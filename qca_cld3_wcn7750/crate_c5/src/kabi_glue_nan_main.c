/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::nan_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/nan/inc/target_if_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_vdev_mgr_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_public_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"

struct nan_peer_priv_obj * __kabi_wrap_qca_cld3_wcn7750_c5_nan_get_peer_priv_obj(struct wlan_objmgr_peer * __kf_p0) {
    return (nan_get_peer_priv_obj)(__kf_p0);
}

struct nan_psoc_priv_obj * __kabi_wrap_qca_cld3_wcn7750_c5_nan_get_psoc_priv_obj(struct wlan_objmgr_psoc * __kf_p0) {
    return (nan_get_psoc_priv_obj)(__kf_p0);
}

struct nan_vdev_priv_obj * __kabi_wrap_qca_cld3_wcn7750_c5_nan_get_vdev_priv_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (nan_get_vdev_priv_obj)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_is_macaddr_equal(const struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    return (qdf_is_macaddr_equal)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_is_macaddr_zero(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_zero)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_obj_lock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_obj_unlock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_unlock)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_vdev(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_vdev)(__kf_p0);
}

/* TU nan_main | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
