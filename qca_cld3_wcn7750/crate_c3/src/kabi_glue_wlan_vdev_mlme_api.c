/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_vdev_mlme_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mlme_sm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_mlme_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

void __kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_cmd_mutex_acquire(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_cmd_mutex_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_cmd_mutex_release(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_cmd_mutex_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_sm_spin_lock(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_sm_spin_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_sm_spin_unlock(struct vdev_mlme_obj * __kf_p0) {
    (mlme_vdev_sm_spin_unlock)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_non_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_non_srg_pd_offset)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_sr_ctrl(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_sr_ctrl)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    (wlan_vdev_mlme_get_srg_pd_offset)(__kf_p0, __kf_p1, __kf_p2);
}

enum wlan_vdev_state __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_state(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_state)(__kf_p0);
}

enum wlan_vdev_state __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_substate(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_substate)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_mlo_link_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_vdev)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_op_flags_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_op_flags_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_current_non_srg_pd_threshold(struct wlan_objmgr_vdev * __kf_p0, int32_t __kf_p1) {
    (wlan_vdev_mlme_set_current_non_srg_pd_threshold)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_current_srg_pd_threshold(struct wlan_objmgr_vdev * __kf_p0, int32_t __kf_p1) {
    (wlan_vdev_mlme_set_current_srg_pd_threshold)(__kf_p0, __kf_p1);
}

/* TU wlan_vdev_mlme_api | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
