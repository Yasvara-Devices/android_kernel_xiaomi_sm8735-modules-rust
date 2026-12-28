/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_lmac_if */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_def.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_services_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos_rx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/green_ap/dispatcher/inc/wlan_green_ap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ftm/dispatcher/inc/wlan_ftm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_tgt_if_rx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/dispatcher/inc/wlan_cfr_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_rx_reo_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_tgt_if_rx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_mcc_quota_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/coex/inc/target_if_coex.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_pasn_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_complete_deferred_tasks(struct wlan_objmgr_pdev * __kf_p0) {
    (tgt_dfs_complete_deferred_tasks)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_deinit_tmp_psoc_nol(struct wlan_objmgr_pdev * __kf_p0) {
    (tgt_dfs_deinit_tmp_psoc_nol)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_enable_stadfs(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    (tgt_dfs_enable_stadfs)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_init_tmp_psoc_nol(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    (tgt_dfs_init_tmp_psoc_nol)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_is_stadfs_enabled(struct wlan_objmgr_pdev * __kf_p0) {
    return (tgt_dfs_is_stadfs_enabled)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_process_phyerr(struct wlan_objmgr_pdev * __kf_p0, void * __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint8_t __kf_p4, uint32_t __kf_p5, uint64_t __kf_p6) {
    return (tgt_dfs_process_phyerr)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_reinit_nol_from_psoc_copy(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, uint16_t __kf_p2, uint16_t __kf_p3) {
    (tgt_dfs_reinit_nol_from_psoc_copy)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_reinit_precac_lists(struct wlan_objmgr_pdev * __kf_p0, struct wlan_objmgr_pdev * __kf_p1, uint16_t __kf_p2, uint16_t __kf_p3) {
    (tgt_dfs_reinit_precac_lists)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_reset_spoof_test(struct wlan_objmgr_pdev * __kf_p0) {
    return (tgt_dfs_reset_spoof_test)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_save_dfs_nol_in_psoc(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    (tgt_dfs_save_dfs_nol_in_psoc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_set_fw_adfs_support(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1, bool __kf_p2, bool __kf_p3) {
    (tgt_dfs_set_fw_adfs_support)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_allow_hw_pulses(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    (ucfg_dfs_allow_hw_pulses)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_get_override_status_timeout(struct wlan_objmgr_pdev * __kf_p0, int * __kf_p1) {
    return (ucfg_dfs_get_override_status_timeout)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_is_hw_pulses_allowed(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_dfs_is_hw_pulses_allowed)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_reset_agile_config(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_dfs_reset_agile_config)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_set_override_status_timeout(struct wlan_objmgr_pdev * __kf_p0, int __kf_p1) {
    return (ucfg_dfs_set_override_status_timeout)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_reg_get_unii_5g_bitmap(struct wlan_objmgr_pdev * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_reg_get_unii_5g_bitmap)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_utils_dfs_get_disable_radar_marking(struct wlan_objmgr_pdev * __kf_p0, bool * __kf_p1) {
    return (utils_dfs_get_disable_radar_marking)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_disable_chan_coex(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    return (wlan_reg_disable_chan_coex)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_is_range_overlap_6g(qdf_freq_t __kf_p0, qdf_freq_t __kf_p1) {
    return (wlan_reg_is_range_overlap_6g)(__kf_p0, __kf_p1);
}

/* TU wlan_lmac_if | 20 static-inline wrappers | 0 asm helpers | tracepoints=false */
