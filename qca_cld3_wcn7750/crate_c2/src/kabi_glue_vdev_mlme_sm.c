/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::vdev_mlme_sm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/sm_engine/inc/wlan_sm_engine.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mlme_sm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_mlme_cmn.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_chan_switch_disable_notify_dfs(struct vdev_mlme_obj * __kf_p0) {
    return (mlme_vdev_chan_switch_disable_notify_dfs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_cmd_mutex_create(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_cmd_mutex_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_cmd_mutex_destroy(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_cmd_mutex_destroy)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_dfs_cac_timer_stop(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_dfs_cac_timer_stop)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_dfs_cac_wait_notify(struct vdev_mlme_obj * __kf_p0) {
    return (mlme_vdev_dfs_cac_wait_notify)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_disconnect_peers(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2, bool __kf_p3) {
    return (mlme_vdev_disconnect_peers)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_down_cmpl_notify_mlo_mgr(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_down_cmpl_notify_mlo_mgr)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_down_send(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_down_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_init_down(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_init_down)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_is_newchan_no_cac(struct vdev_mlme_obj * __kf_p0) {
    return (mlme_vdev_is_newchan_no_cac)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_down_complete(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_notify_down_complete)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_mlo_sync_wait_entry(struct vdev_mlme_obj * __kf_p0) {
    return (mlme_vdev_notify_mlo_sync_wait_entry)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_roam_start(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_notify_roam_start)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_start_state_exit(struct vdev_mlme_obj * __kf_p0) {
    return (mlme_vdev_notify_start_state_exit)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_up_complete(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_notify_up_complete)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_restart_send(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_restart_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sm_spinlock_create(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_sm_spinlock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sm_spinlock_destroy(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_sm_spinlock_destroy)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sta_conn_start(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_sta_conn_start)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sta_disconn_start(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_sta_disconn_start)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_continue(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_start_continue)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_req_failed(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_start_req_failed)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_rsp_notify_mlo_mgr(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_start_rsp_notify_mlo_mgr)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_send(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_start_send)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_stop_continue(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_stop_continue)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_stop_send(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_stop_send)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_stop_start_send(struct vdev_mlme_obj * __kf_p0, uint8_t __kf_p1, uint16_t __kf_p2, void * __kf_p3) {
    return (mlme_vdev_stop_start_send)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_up_active_notify_mlo_mgr(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_up_active_notify_mlo_mgr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_up_notify_mlo_mgr(struct vdev_mlme_obj * __kf_p0) {
    return (mlme_vdev_up_notify_mlo_mgr)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_up_send(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_up_send)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_update_beacon(struct vdev_mlme_obj * __kf_p0, enum beacon_update_op __kf_p1, uint16_t __kf_p2, void * __kf_p3) {
    return (mlme_vdev_update_beacon)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_validate_basic_params(struct vdev_mlme_obj * __kf_p0, uint16_t __kf_p1, void * __kf_p2) {
    return (mlme_vdev_validate_basic_params)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_ap_sync_disabled(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_ap_sync_disabled)(__kf_p0);
}

/* TU vdev_mlme_sm | 33 static-inline wrappers | 0 asm helpers | tracepoints=false */
