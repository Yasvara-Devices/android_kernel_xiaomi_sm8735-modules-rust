/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_cfg */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_regulatory.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_green_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_tx_stbc(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_cfg_get_vht_tx_stbc)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_ldpc_coding_cap(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_cfg_set_vht_ldpc_coding_cap)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_rx_supp_data_rate(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_mlme_cfg_set_vht_rx_supp_data_rate)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_tx_supp_data_rate(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_mlme_cfg_set_vht_tx_supp_data_rate)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_80211e_is_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_80211e_is_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_bmps_max_listen_interval(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_bmps_max_listen_interval)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_bmps_min_listen_interval(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_bmps_min_listen_interval)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ht_cap_info(struct wlan_objmgr_psoc * __kf_p0, struct mlme_ht_capabilities_info * __kf_p1) {
    return (ucfg_mlme_get_ht_cap_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_bcast_prob_resp(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_mcc_bcast_prob_resp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_feature(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_mcc_feature)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_rts_cts_prot(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_mcc_rts_cts_prot)(__kf_p0, __kf_p1);
}

char * __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_power_usage(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_get_power_usage)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_restart_sap_on_dynamic_nss_chains_cfg(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_restart_sap_on_dynamic_nss_chains_cfg)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_mcc_chnl_avoid(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_sap_mcc_chnl_avoid)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_miracast_mcc_rest_time(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_sta_miracast_mcc_rest_time)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_num_rx_chains(struct wlan_objmgr_psoc * __kf_p0, struct wlan_objmgr_vdev * __kf_p1, uint8_t * __kf_p2) {
    return (ucfg_mlme_get_sta_num_rx_chains)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_num_tx_chains(struct wlan_objmgr_psoc * __kf_p0, struct wlan_objmgr_vdev * __kf_p1, uint8_t * __kf_p2) {
    return (ucfg_mlme_get_sta_num_tx_chains)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_tx_nss(struct wlan_objmgr_psoc * __kf_p0, struct wlan_objmgr_vdev * __kf_p1, uint8_t * __kf_p2) {
    return (ucfg_mlme_get_sta_tx_nss)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht_enable2x2(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_vht_enable2x2)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mode(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_mode)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_override_bmps_imps(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_override_bmps_imps)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_11h_enabled(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_11h_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_band_capability(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_mlme_set_band_capability)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ht_cap_info(struct wlan_objmgr_psoc * __kf_p0, struct mlme_ht_capabilities_info __kf_p1) {
    return (ucfg_mlme_set_ht_cap_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_listen_interval(struct wlan_objmgr_psoc * __kf_p0, int __kf_p1) {
    return (ucfg_mlme_set_sap_listen_interval)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_vht_enable2x2(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_vht_enable2x2)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_nss_vht_cap(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_update_nss_vht_cap)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_dfs_chan_scan_allowed(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    (ucfg_scan_cfg_get_dfs_chan_scan_allowed)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_id)(__kf_p0);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_des_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_des_chan)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_nss(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_nss)(__kf_p0);
}

/* TU wlan_hdd_cfg | 31 static-inline wrappers | 0 asm helpers | tracepoints=false */
