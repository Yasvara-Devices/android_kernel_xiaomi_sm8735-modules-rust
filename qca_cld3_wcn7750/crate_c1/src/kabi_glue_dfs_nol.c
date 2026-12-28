/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::dfs_nol */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_zero_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"

qdf_freq_t __kabi_wrap_qca_cld3_wcn7750_c1_dfs_bwexpand_find_usr_cnf_chan(struct wlan_dfs * __kf_p0) {
    return (dfs_bwexpand_find_usr_cnf_chan)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_handle_nol_puncture(struct wlan_dfs * __kf_p0, qdf_freq_t __kf_p1) {
    (dfs_handle_nol_puncture)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_restart_rcac_on_nol_expiry(struct wlan_dfs * __kf_p0) {
    return (dfs_restart_rcac_on_nol_expiry)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_dfs_switch_to_postnol_chan_if_nol_expired(struct wlan_dfs * __kf_p0) {
    return (dfs_switch_to_postnol_chan_if_nol_expired)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_qdf_create_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (qdf_create_work)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_destroy_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    (qdf_destroy_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_flush_work(qdf_work_t * __kf_p0) {
    (qdf_flush_work)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_cancel(qdf_hrtimer_data_t * __kf_p0) {
    return (qdf_hrtimer_cancel)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_init(qdf_hrtimer_data_t * __kf_p0, enum qdf_hrtimer_restart_status (*__kf_p1)(struct __qdf_hrtimer_data_internal_t *), enum qdf_clock_id __kf_p2, enum qdf_hrtimer_mode __kf_p3, enum qdf_context_mode __kf_p4) {
    (qdf_hrtimer_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_kill(__qdf_hrtimer_data_t * __kf_p0) {
    (qdf_hrtimer_kill)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_start(qdf_hrtimer_data_t * __kf_p0, qdf_ktime_t __kf_p1, enum qdf_hrtimer_mode __kf_p2) {
    (qdf_hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_sched_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    return (qdf_sched_work)(__kf_p0, __kf_p1);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_time_ms_to_ktime(uint64_t __kf_p0) {
    return (qdf_time_ms_to_ktime)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_utils_dfs_agile_sm_deliver_evt(struct wlan_objmgr_pdev * __kf_p0, enum dfs_agile_sm_evt __kf_p1) {
    (utils_dfs_agile_sm_deliver_evt)(__kf_p0, __kf_p1);
}

/* TU dfs_nol | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
