/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_scan_manager */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_services_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/inc/host_diag_core_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_scm_duration_init(struct wlan_scan_obj * __kf_p0) {
    (scm_duration_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_scm_event_duration_end(struct wlan_scan_obj * __kf_p0) {
    (scm_event_duration_end)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_scm_event_duration_start(struct wlan_scan_obj * __kf_p0) {
    (scm_event_duration_start)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_scm_listener_cb_exe_dur_end(struct wlan_scan_obj * __kf_p0, uint8_t __kf_p1) {
    (scm_listener_cb_exe_dur_end)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_scm_listener_cb_exe_dur_start(struct wlan_scan_obj * __kf_p0, uint8_t __kf_p1) {
    (scm_listener_cb_exe_dur_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_scm_listener_duration_init(struct wlan_scan_obj * __kf_p0) {
    (scm_listener_duration_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_scm_to_post_scan_duration_set(struct wlan_scan_obj * __kf_p0) {
    (scm_to_post_scan_duration_set)(__kf_p0);
}

struct scan_vdev_obj * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_get_vdev_scan_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_get_vdev_scan_obj)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_obj_lock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_obj_unlock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_unlock)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_vdev_list_peek_head(qdf_list_t * __kf_p0) {
    return (wlan_pdev_vdev_list_peek_head)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_next_vdev_of_pdev(qdf_list_t * __kf_p0, struct wlan_objmgr_vdev * __kf_p1) {
    return (wlan_vdev_get_next_vdev_of_pdev)(__kf_p0, __kf_p1);
}

struct pdev_scan_ev_handler * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_pdev_scan_ev_handlers(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_pdev_scan_ev_handlers)(__kf_p0);
}

/* TU wlan_scan_manager | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
