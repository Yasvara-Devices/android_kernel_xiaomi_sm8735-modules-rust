/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::dfs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_zero_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_lmac_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_filter_init.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_process_radar_found_ind.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_allow_hw_pulses(struct wlan_dfs * __kf_p0, bool __kf_p1) {
    (dfs_allow_hw_pulses)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_bang_radar(struct wlan_dfs * __kf_p0, void * __kf_p1, uint32_t __kf_p2) {
    return (dfs_bang_radar)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_timer_attach(struct wlan_dfs * __kf_p0) {
    (dfs_cac_timer_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_timer_detach(struct wlan_dfs * __kf_p0) {
    (dfs_cac_timer_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_timer_reset(struct wlan_dfs * __kf_p0) {
    (dfs_cac_timer_reset)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_clear_nolhistory(struct wlan_dfs * __kf_p0) {
    (dfs_clear_nolhistory)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_false_radarfound_reset_vars(struct wlan_dfs * __kf_p0) {
    (dfs_false_radarfound_reset_vars)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_disable_radar_marking(struct wlan_dfs * __kf_p0) {
    return (dfs_get_disable_radar_marking)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_thresholds(struct wlan_dfs * __kf_p0, struct wlan_dfs_phyerr_param * __kf_p1) {
    return (dfs_get_thresholds)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_handle_dfs_puncture_unpuncture(struct wlan_dfs * __kf_p0) {
    (dfs_handle_dfs_puncture_unpuncture)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_host_wait_timer_detach(struct wlan_dfs * __kf_p0) {
    (dfs_host_wait_timer_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_host_wait_timer_reset(struct wlan_dfs * __kf_p0) {
    (dfs_host_wait_timer_reset)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_dfs_inject_synthetic_pulse_sequence(struct wlan_dfs * __kf_p0, unsigned char * __kf_p1) {
    return (dfs_inject_synthetic_pulse_sequence)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_attach(struct wlan_dfs * __kf_p0) {
    return (dfs_main_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_detach(struct wlan_dfs * __kf_p0) {
    (dfs_main_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_timer_detach(struct wlan_dfs * __kf_p0) {
    (dfs_main_timer_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_timer_reset(struct wlan_dfs * __kf_p0) {
    (dfs_main_timer_reset)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_postnol_attach(struct wlan_dfs * __kf_p0) {
    (dfs_postnol_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_print_precaclists(struct wlan_dfs * __kf_p0) {
    (dfs_print_precaclists)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_puncture_cac_timer_detach(struct wlan_dfs * __kf_p0) {
    (dfs_puncture_cac_timer_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_reset_precac_lists(struct wlan_dfs * __kf_p0) {
    (dfs_reset_precac_lists)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_set_thresholds(struct wlan_dfs * __kf_p0, const uint32_t __kf_p1, const uint32_t __kf_p2) {
    return (dfs_set_thresholds)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_attach(struct wlan_dfs * __kf_p0) {
    (dfs_zero_cac_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_detach(struct wlan_dfs * __kf_p0) {
    (dfs_zero_cac_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_reset(struct wlan_dfs * __kf_p0) {
    (dfs_zero_cac_reset)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_timer_detach(struct dfs_soc_priv_obj * __kf_p0) {
    (dfs_zero_cac_timer_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_timer_init(struct dfs_soc_priv_obj * __kf_p0) {
    (dfs_zero_cac_timer_init)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lmac_is_host_dfs_check_support_enabled(struct wlan_objmgr_pdev * __kf_p0) {
    return (lmac_is_host_dfs_check_support_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_sync_cancel(qdf_timer_t * __kf_p0) {
    return (qdf_timer_sync_cancel)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_send_usenol_pdev_param(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    return (tgt_dfs_send_usenol_pdev_param)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dfs_dfsparam_to_ioctlparam(struct wlan_dfs_phyerr_param * __kf_p0, struct dfs_ioctl_params * __kf_p1) {
    (wlan_dfs_dfsparam_to_ioctlparam)(__kf_p0, __kf_p1);
}

/* TU dfs | 31 static-inline wrappers | 0 asm helpers | tracepoints=false */
