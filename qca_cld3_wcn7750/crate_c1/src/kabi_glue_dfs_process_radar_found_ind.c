/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::dfs_process_radar_found_ind */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_zero_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_process_radar_found_ind.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_services_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_internal.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_stop(struct wlan_dfs * __kf_p0) {
    (dfs_cac_stop)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_disable_radar_and_flush_pulses(struct wlan_dfs * __kf_p0) {
    (dfs_disable_radar_and_flush_pulses)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_agile_detector_id(struct wlan_dfs * __kf_p0) {
    return (dfs_get_agile_detector_id)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_handle_radar_puncturing(struct wlan_dfs * __kf_p0, uint16_t * __kf_p1, uint16_t * __kf_p2, uint8_t __kf_p3, bool * __kf_p4) {
    (dfs_handle_radar_puncturing)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_hw_mode_switch_in_progress(struct wlan_dfs * __kf_p0) {
    return (dfs_is_hw_mode_switch_in_progress)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_precac_timer_running(struct wlan_dfs * __kf_p0) {
    return (dfs_is_precac_timer_running)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_mark_precac_nol_for_freq(struct wlan_dfs * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint16_t * __kf_p3, uint8_t __kf_p4) {
    (dfs_mark_precac_nol_for_freq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_mlme_acquire_radar_mode_switch_lock(struct wlan_objmgr_pdev * __kf_p0) {
    (dfs_mlme_acquire_radar_mode_switch_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_mlme_release_radar_mode_switch_lock(struct wlan_objmgr_pdev * __kf_p0) {
    (dfs_mlme_release_radar_mode_switch_lock)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_dfs_process_radar_ind_on_agile_chan(struct wlan_dfs * __kf_p0, struct radar_found_info * __kf_p1) {
    return (dfs_process_radar_ind_on_agile_chan)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_send_nol_ie_and_rcsa(struct wlan_dfs * __kf_p0, struct radar_found_info * __kf_p1, uint16_t * __kf_p2, uint8_t __kf_p3, bool * __kf_p4) {
    (dfs_send_nol_ie_and_rcsa)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_dfs_update_cac_elements(struct wlan_dfs * __kf_p0, uint16_t * __kf_p1, uint8_t __kf_p2, struct dfs_channel * __kf_p3, enum WLAN_DFS_EVENTS __kf_p4) {
    return (dfs_update_cac_elements)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_start(qdf_timer_t * __kf_p0, int __kf_p1) {
    (qdf_timer_start)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_send_subchan_marking(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    return (tgt_dfs_send_subchan_marking)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_utils_is_dfs_chan_for_freq(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (utils_is_dfs_chan_for_freq)(__kf_p0, __kf_p1);
}

/* TU dfs_process_radar_found_ind | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
