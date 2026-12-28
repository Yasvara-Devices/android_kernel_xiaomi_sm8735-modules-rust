/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_mgr_peer */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_msgq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_setup.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_create(struct wlan_mlo_peer_epcs_info * __kf_p0) {
    (epcs_dev_peer_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_destroy(struct wlan_mlo_peer_epcs_info * __kf_p0) {
    (epcs_dev_peer_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_ml_ptqm_peerid_free(struct wlan_mlo_dev_context * __kf_p0, uint16_t __kf_p1) {
    (mlo_ap_ml_ptqm_peerid_free)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_create(struct wlan_mlo_peer_context * __kf_p0) {
    (mlo_peer_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_destroy(struct wlan_mlo_peer_context * __kf_p0) {
    (mlo_peer_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_populate_mesh_params(struct wlan_mlo_peer_context * __kf_p0, struct mlo_partner_info * __kf_p1) {
    (mlo_peer_populate_mesh_params)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_populate_nawds_params(struct wlan_mlo_peer_context * __kf_p0, struct mlo_partner_info * __kf_p1) {
    (mlo_peer_populate_nawds_params)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_get_pdev_hw_link_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_mlo_get_pdev_hw_link_id)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_get_ref(struct wlan_mlo_peer_context * __kf_p0) {
    (wlan_mlo_peer_get_ref)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_release_ref(struct wlan_mlo_peer_context * __kf_p0) {
    (wlan_mlo_peer_release_ref)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_clear_mlo(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_clear_mlo)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_is_assoc_rejected(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_is_assoc_rejected)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_is_assoc_peer(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_is_assoc_peer)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_ptqm_peer_migrate_ctx_alloc(struct wlan_mlo_peer_context * __kf_p0) {
    return (wlan_ptqm_peer_migrate_ctx_alloc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_ptqm_peer_migrate_ctx_free(struct wlan_mlo_peer_context * __kf_p0) {
    (wlan_ptqm_peer_migrate_ctx_free)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_max_peer_count(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_max_peer_count)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_switch_in_progress)(__kf_p0);
}

/* TU wlan_mlo_mgr_peer | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
