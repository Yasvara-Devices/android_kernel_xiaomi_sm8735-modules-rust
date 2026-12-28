/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_sm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam_sm.h"

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_connect_req(struct cm_connect_req * __kf_p0) {
    return (cm_is_link_switch_connect_req)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_connect_resp(struct wlan_cm_connect_resp * __kf_p0) {
    return (cm_is_link_switch_connect_resp)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_disconnect_resp(struct wlan_cm_discon_rsp * __kf_p0) {
    return (cm_is_link_switch_disconnect_resp)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_acquire(struct cnx_mgr * __kf_p0) {
    (cm_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_create(struct cnx_mgr * __kf_p0) {
    (cm_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_destroy(struct cnx_mgr * __kf_p0) {
    (cm_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_release(struct cnx_mgr * __kf_p0) {
    (cm_lock_release)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_peer_create_on_bss_select_ind_resp(struct cnx_mgr * __kf_p0, wlan_cm_id * __kf_p1) {
    return (cm_peer_create_on_bss_select_ind_resp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_reassoc_complete(struct cnx_mgr * __kf_p0, struct wlan_cm_connect_resp * __kf_p1) {
    return (cm_reassoc_complete)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_sm_deliver_event_sync(struct cnx_mgr * __kf_p0, enum wlan_cm_sm_evt __kf_p1, uint16_t __kf_p2, void * __kf_p3) {
    return (cm_sm_deliver_event_sync)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_sm_transition_to(struct cnx_mgr * __kf_p0, enum wlan_cm_sm_state __kf_p1) {
    (cm_sm_transition_to)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_preauth_entry(void * __kf_p0) {
    (cm_subst_preauth_entry)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_preauth_event(void * __kf_p0, uint16_t __kf_p1, uint16_t __kf_p2, void * __kf_p3) {
    return (cm_subst_preauth_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_preauth_exit(void * __kf_p0) {
    (cm_subst_preauth_exit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_reassoc_entry(void * __kf_p0) {
    (cm_subst_reassoc_entry)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_reassoc_event(void * __kf_p0, uint16_t __kf_p1, uint16_t __kf_p2, void * __kf_p3) {
    return (cm_subst_reassoc_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_reassoc_exit(void * __kf_p0) {
    (cm_subst_reassoc_exit)(__kf_p0);
}

/* TU wlan_cm_sm | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
