/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_dfs_utils_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_init_deinit_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_zero_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_random_chan_sel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_lmac_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_internal.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_valid_reset_for_freq(struct wlan_dfs * __kf_p0, uint16_t __kf_p1, uint32_t __kf_p2) {
    (dfs_cac_valid_reset_for_freq)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_cancel_cac_timer(struct wlan_dfs * __kf_p0) {
    (dfs_cancel_cac_timer)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_cancel_precac_timer(struct wlan_dfs * __kf_p0) {
    (dfs_cancel_precac_timer)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_deliver_cac_state_events(struct wlan_dfs * __kf_p0) {
    (dfs_deliver_cac_state_events)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_deliver_cac_state_events_for_prevchan(struct wlan_dfs * __kf_p0) {
    (dfs_deliver_cac_state_events_for_prevchan)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_fetch_nol_ie_info(struct wlan_dfs * __kf_p0, uint8_t * __kf_p1, uint16_t * __kf_p2, uint8_t * __kf_p3) {
    (dfs_fetch_nol_ie_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_rcsa_flags(struct wlan_dfs * __kf_p0, bool * __kf_p1, bool * __kf_p2) {
    (dfs_get_rcsa_flags)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_dfs_init_chan_state_array(struct wlan_objmgr_pdev * __kf_p0) {
    return (dfs_init_chan_state_array)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_cac_required(struct wlan_dfs * __kf_p0, struct dfs_channel * __kf_p1, struct dfs_channel * __kf_p2, bool * __kf_p3, bool __kf_p4) {
    return (dfs_is_cac_required)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_precac_done(struct wlan_dfs * __kf_p0, struct dfs_channel * __kf_p1) {
    return (dfs_is_precac_done)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_process_nol_ie_bitmap(struct wlan_dfs * __kf_p0, uint8_t __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3) {
    return (dfs_process_nol_ie_bitmap)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_punc_sm_stop_all(struct wlan_dfs * __kf_p0) {
    (dfs_punc_sm_stop_all)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_radar_disable(struct wlan_dfs * __kf_p0) {
    return (dfs_radar_disable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_reset_precaclists(struct wlan_dfs * __kf_p0) {
    (dfs_reset_precaclists)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_set_rcsa_flags(struct wlan_dfs * __kf_p0, bool __kf_p1, bool __kf_p2) {
    (dfs_set_rcsa_flags)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_stacac_stop(struct wlan_dfs * __kf_p0) {
    (dfs_stacac_stop)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_start_cac_timer(struct wlan_dfs * __kf_p0) {
    (dfs_start_cac_timer)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_start_precac_timer_for_freq(struct wlan_dfs * __kf_p0, uint16_t __kf_p1) {
    (dfs_start_precac_timer_for_freq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_unmark_precac_nol_for_freq(struct wlan_dfs * __kf_p0, uint16_t __kf_p1) {
    (dfs_unmark_precac_nol_for_freq)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_pld_wlan_get_dfs_nol(struct device * __kf_p0, void * __kf_p1, u16 __kf_p2) {
    return (pld_wlan_get_dfs_nol)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_pld_wlan_set_dfs_nol(struct device * __kf_p0, void * __kf_p1, u16 __kf_p2) {
    return (pld_wlan_set_dfs_nol)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_dfs_utils_api | 21 static-inline wrappers | 0 asm helpers | tracepoints=false */
