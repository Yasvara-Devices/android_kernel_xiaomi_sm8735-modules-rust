/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::target_if_spectral */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/wlan_tgt_def_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_hw_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral_sim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_ucfg_api.h"

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c2_GET_WMI_HDL_FROM_PSOC(struct wlan_objmgr_psoc * __kf_p0) {
    return (GET_WMI_HDL_FROM_PSOC)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_init_160mhz_delivery_state_machine(struct target_if_spectral * __kf_p0) {
    (init_160mhz_delivery_state_machine)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_cancel(qdf_hrtimer_data_t * __kf_p0) {
    return (qdf_hrtimer_cancel)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_init(qdf_hrtimer_data_t * __kf_p0, enum qdf_hrtimer_restart_status (*__kf_p1)(struct __qdf_hrtimer_data_internal_t *), enum qdf_clock_id __kf_p2, enum qdf_hrtimer_mode __kf_p3, enum qdf_context_mode __kf_p4) {
    (qdf_hrtimer_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_kill(__qdf_hrtimer_data_t * __kf_p0) {
    (qdf_hrtimer_kill)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_start(qdf_hrtimer_data_t * __kf_p0, qdf_ktime_t __kf_p1, enum qdf_hrtimer_mode __kf_p2) {
    (qdf_hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_ns_to_ktime(uint64_t __kf_p0) {
    return (qdf_ns_to_ktime)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_lock_bh(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_bh)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_unlock_bh(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_spinlock_create(qdf_spinlock_t * __kf_p0, const char * __kf_p1, int __kf_p2) {
    (qdf_spinlock_create)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_spinlock_destroy(qdf_spinlock_t * __kf_p0) {
    (qdf_spinlock_destroy)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_target_if_populate_fft_bins_info(struct target_if_spectral * __kf_p0, enum spectral_scan_mode __kf_p1) {
    return (target_if_populate_fft_bins_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_target_if_spectral_get_num_fft_bins(uint32_t __kf_p0, enum spectral_report_mode __kf_p1) {
    return (target_if_spectral_get_num_fft_bins)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_target_if_spectral_is_feature_disabled_pdev(struct wlan_objmgr_pdev * __kf_p0) {
    return (target_if_spectral_is_feature_disabled_pdev)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_target_if_spectral_is_feature_disabled_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_spectral_is_feature_disabled_psoc)(__kf_p0);
}

enum phy_ch_width __kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_ch_width(struct wlan_objmgr_vdev * __kf_p0) {
    return (target_if_vdev_get_ch_width)(__kf_p0);
}

int16_t __kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_chan_freq(struct wlan_objmgr_vdev * __kf_p0) {
    return (target_if_vdev_get_chan_freq)(__kf_p0);
}

int16_t __kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_chan_freq_seg2(struct wlan_objmgr_vdev * __kf_p0) {
    return (target_if_vdev_get_chan_freq_seg2)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_sec20chan_freq_mhz(struct wlan_objmgr_vdev * __kf_p0, uint16_t * __kf_p1) {
    return (target_if_vdev_get_sec20chan_freq_mhz)(__kf_p0, __kf_p1);
}

struct wlan_psoc_host_mac_phy_caps * __kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_mac_phy_cap(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_mac_phy_cap)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_preferred_hw_mode(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_preferred_hw_mode)(__kf_p0);
}

struct wlan_psoc_host_service_ext_param * __kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_service_ext_param(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_service_ext_param)(__kf_p0);
}

struct wlan_psoc_host_spectral_scaling_params * __kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_spectral_scaling_params(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_spectral_scaling_params)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_ucfg_dfs_get_rcac_enable(struct wlan_objmgr_pdev * __kf_p0, bool * __kf_p1) {
    return (ucfg_dfs_get_rcac_enable)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_pdev_get_pdev_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_objmgr_pdev_get_pdev_id)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_hw_macaddr(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_hw_macaddr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_ext_cap_clear(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_pdev_nif_feat_ext_cap_clear)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_ext_cap_set(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_pdev_nif_feat_ext_cap_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_obj_lock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_obj_unlock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_unlock)(__kf_p0);
}

struct target_psoc_info * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_tgt_if_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_tgt_if_handle)(__kf_p0);
}

/* TU target_if_spectral | 31 static-inline wrappers | 0 asm helpers | tracepoints=false */
