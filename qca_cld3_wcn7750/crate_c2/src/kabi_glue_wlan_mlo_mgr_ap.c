/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_mgr_ap */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_setup.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_acquire(struct mlo_mgr_context * __kf_p0) {
    (ml_peerid_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_release(struct mlo_mgr_context * __kf_p0) {
    (ml_peerid_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_acquire(struct wlan_mlo_ap * __kf_p0) {
    (mlo_ap_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_release(struct wlan_mlo_ap * __kf_p0) {
    (mlo_ap_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_acquire(struct wlan_mlo_peer_context * __kf_p0) {
    (mlo_peer_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_release(struct wlan_mlo_peer_context * __kf_p0) {
    (mlo_peer_lock_release)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_is_mesh(struct wlan_mlo_peer_context * __kf_p0) {
    return (wlan_mlo_peer_is_mesh)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_is_nawds(struct wlan_mlo_peer_context * __kf_p0) {
    return (wlan_mlo_peer_is_nawds)(__kf_p0);
}

enum wlan_vdev_state __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_substate(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_substate)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_ap(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_ap)(__kf_p0);
}

/* TU wlan_mlo_mgr_ap | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
