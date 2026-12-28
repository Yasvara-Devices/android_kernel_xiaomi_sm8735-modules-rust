/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_object_manager */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/spectral/inc/os_if_spectral_netlink.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_phy_max_freq_range(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3, uint32_t * __kf_p4) {
    return (ucfg_mlme_get_phy_max_freq_range)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct pdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_get_ospriv(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_ospriv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_reset_ospriv(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_reset_ospriv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_mlme_set_auth_state(struct wlan_objmgr_peer * __kf_p0, bool __kf_p1) {
    (wlan_peer_mlme_set_auth_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_mlme_set_state(struct wlan_objmgr_peer * __kf_p0, enum wlan_peer_state __kf_p1) {
    (wlan_peer_mlme_set_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_obj_lock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_obj_unlock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_set_max_vdev_count(struct wlan_objmgr_psoc * __kf_p0, uint16_t __kf_p1) {
    (wlan_psoc_set_max_vdev_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_set_qdf_dev(struct wlan_objmgr_psoc * __kf_p0, qdf_device_t __kf_p1) {
    (wlan_psoc_set_qdf_dev)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_object_manager | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
