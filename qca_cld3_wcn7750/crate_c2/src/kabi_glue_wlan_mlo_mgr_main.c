/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_mgr_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_setup.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlo_mgr/inc/target_if_mlo_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_public_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_create(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1) {
    return (cdp_mlo_dev_ctxt_create)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_destroy(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1) {
    return (cdp_mlo_dev_ctxt_destroy)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_detach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_mlo_dev_ctxt_detach)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_create(struct wlan_mlo_sta * __kf_p0) {
    (copied_conn_req_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_destroy(struct wlan_mlo_sta * __kf_p0) {
    (copied_conn_req_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_create(struct wlan_epcs_context * __kf_p0) {
    (epcs_dev_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_destroy(struct wlan_epcs_context * __kf_p0) {
    (epcs_dev_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_create(struct mlo_mgr_context * __kf_p0) {
    (ml_aid_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_destroy(struct mlo_mgr_context * __kf_p0) {
    (ml_aid_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_acquire(struct mlo_mgr_context * __kf_p0) {
    (ml_link_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_create(struct mlo_mgr_context * __kf_p0) {
    (ml_link_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_destroy(struct mlo_mgr_context * __kf_p0) {
    (ml_link_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_release(struct mlo_mgr_context * __kf_p0) {
    (ml_link_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_create(struct mlo_mgr_context * __kf_p0) {
    (ml_peerid_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_destroy(struct mlo_mgr_context * __kf_p0) {
    (ml_peerid_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_peerlist_lock_acquire(struct wlan_mlo_peer_list * __kf_p0) {
    (ml_peerlist_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_peerlist_lock_release(struct wlan_mlo_peer_list * __kf_p0) {
    (ml_peerlist_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_create(struct wlan_mlo_ap * __kf_p0) {
    (mlo_ap_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_destroy(struct wlan_mlo_ap * __kf_p0) {
    (mlo_ap_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_acquire(struct wlan_mlo_dev_context * __kf_p0) {
    (mlo_dev_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_create(struct wlan_mlo_dev_context * __kf_p0) {
    (mlo_dev_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_destroy(struct wlan_mlo_dev_context * __kf_p0) {
    (mlo_dev_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_release(struct wlan_mlo_dev_context * __kf_p0) {
    (mlo_dev_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlo_setup_deinit(void) {
    (mlo_setup_deinit)();
}

struct wlan_lmac_if_mlo_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c2_target_if_mlo_get_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_mlo_get_tx_ops)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_tsf_recalculation_lock_create(struct wlan_mlo_dev_context * __kf_p0) {
    (tsf_recalculation_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_tsf_recalculation_lock_destroy(struct wlan_mlo_dev_context * __kf_p0) {
    (tsf_recalculation_lock_destroy)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_unregister_link_switch_notifier(enum wlan_umac_comp_id __kf_p0) {
    return (wlan_mlo_mgr_unregister_link_switch_notifier)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_t2lm_register_link_update_notify_handler(struct wlan_mlo_dev_context * __kf_p0) {
    return (wlan_mlo_t2lm_register_link_update_notify_handler)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_op_flags_clear(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_op_flags_clear)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_reset_mldaddr(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_mlme_reset_mldaddr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_link_id(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_set_link_id)(__kf_p0, __kf_p1);
}

/* TU wlan_mlo_mgr_main | 32 static-inline wrappers | 0 asm helpers | tracepoints=false */
