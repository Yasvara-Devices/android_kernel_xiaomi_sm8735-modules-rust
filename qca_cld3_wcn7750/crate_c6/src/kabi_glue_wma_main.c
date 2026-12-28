/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::wma_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/ol_fw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_ocb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_legacy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_v2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_fips_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_nan_datapath.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_fw_state.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/scan/inc/target_if_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/global_lmac_if/inc/wlan_global_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/inc/target_if_pmo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_he.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_event_handler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/green_ap/inc/target_if_green_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/cfg_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_cmd_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_coex.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_twt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_rx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_cfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/inc/target_if_psoc_timer_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/ftm_time_sync/dispatcher/inc/ftm_time_sync_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/connection_mgr/inc/target_if_cm_roam_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/inc/wlan_twt_cfg_ext_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_pasn_peer_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/mgmt_rx_srng/inc/target_if_mgmt_rx_srng.h"

int __kabi_wrap_qca_cld3_wcn7750_c6_cdp_aggr_cfg(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, int __kf_p2, int __kf_p3) {
    return (cdp_aggr_cfg)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_set_new_htt_msg_format(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_cfg_set_new_htt_msg_format)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_set_peer_unmap_conf_support(ol_txrx_soc_handle __kf_p0, bool __kf_p1) {
    (cdp_cfg_set_peer_unmap_conf_support)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_set_tx_compl_tsf64(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_cfg_set_tx_compl_tsf64)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_tx_set_is_mgmt_over_wmi_enabled(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_cfg_tx_set_is_mgmt_over_wmi_enabled)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_fc_vdev_flush(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_fc_vdev_flush)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_mark_first_wakeup_packet(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (cdp_mark_first_wakeup_packet)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_post_data_stall_event(ol_txrx_soc_handle __kf_p0, enum data_stall_log_event_indicator __kf_p1, enum data_stall_log_event_type __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4, enum data_stall_log_recovery_type __kf_p5) {
    (cdp_post_data_stall_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_set_desc_global_pool_size(ol_txrx_soc_handle __kf_p0, uint32_t __kf_p1) {
    (cdp_set_desc_global_pool_size)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cds_is_driver_recovering(void) {
    return (cds_is_driver_recovering)();
}

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c6_get_wmi_unified_hdl_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (get_wmi_unified_hdl_from_psoc)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hif_get_hal_handle(struct hif_opaque_softc * __kf_p0) {
    return (hif_get_hal_handle)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_mlme_check_index_setparam(struct dev_set_param * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint8_t __kf_p3, uint8_t __kf_p4) {
    return (mlme_check_index_setparam)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_list_create(__qdf_list_t * __kf_p0, uint32_t __kf_p1) {
    (qdf_list_create)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_list_size(qdf_list_t * __kf_p0) {
    return (qdf_list_size)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_conc_scan_config_bits(struct target_psoc_info * __kf_p0) {
    return (target_if_get_conc_scan_config_bits)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_fw_config_bits(struct target_psoc_info * __kf_p0) {
    return (target_if_get_fw_config_bits)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_fw_version(struct target_psoc_info * __kf_p0) {
    return (target_if_get_fw_version)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_ht_cap_info(struct target_psoc_info * __kf_p0) {
    return (target_if_get_ht_cap_info)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_max_frag_entry(struct target_psoc_info * __kf_p0) {
    return (target_if_get_max_frag_entry)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_num_rf_chains(struct target_psoc_info * __kf_p0) {
    return (target_if_get_num_rf_chains)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_phy_capability(struct target_psoc_info * __kf_p0) {
    return (target_if_get_phy_capability)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_vht_cap_info(struct target_psoc_info * __kf_p0) {
    return (target_if_get_vht_cap_info)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_wmi_fw_sub_feat_caps(struct target_psoc_info * __kf_p0) {
    return (target_if_get_wmi_fw_sub_feat_caps)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_if_mgmt_rx_srng_update_support(struct wlan_objmgr_psoc * __kf_p0, wmi_unified_t __kf_p1) {
    (target_if_mgmt_rx_srng_update_support)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_if_set_max_frag_entry(struct target_psoc_info * __kf_p0, int __kf_p1) {
    (target_if_set_max_frag_entry)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_if_set_phy_capability(struct target_psoc_info * __kf_p0, int __kf_p1) {
    (target_if_set_phy_capability)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_if_spectral_process_phyerr(struct wlan_objmgr_pdev * __kf_p0, uint8_t * __kf_p1, uint32_t __kf_p2, struct target_if_spectral_rfqual_info * __kf_p3, struct target_if_spectral_chan_info * __kf_p4, uint64_t __kf_p5, struct target_if_spectral_acs_stats * __kf_p6) {
    (target_if_spectral_process_phyerr)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

struct wlan_psoc_host_mac_phy_caps * __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_mac_phy_cap(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_mac_phy_cap)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_num_hw_modes(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_num_hw_modes)(__kf_p0);
}

uint32_t * __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_service_bitmap(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_service_bitmap)(__kf_p0);
}

struct wlan_psoc_host_service_ext2_param * __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_service_ext2_param(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_service_ext2_param)(__kf_p0);
}

struct wlan_psoc_host_service_ext_param * __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_service_ext_param(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_service_ext_param)(__kf_p0);
}

struct wlan_psoc_target_capability_info * __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_target_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_caps)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_total_mac_phy_cnt(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_total_mac_phy_cnt)(__kf_p0);
}

target_resource_config * __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_wlan_res_cfg(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_wlan_res_cfg)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_device_mode(struct target_psoc_info * __kf_p0, uint32_t __kf_p1) {
    (target_psoc_set_device_mode)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_htc_hdl(struct target_psoc_info * __kf_p0, HTC_HANDLE __kf_p1) {
    (target_psoc_set_htc_hdl)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_num_radios(struct target_psoc_info * __kf_p0, uint8_t __kf_p1) {
    (target_psoc_set_num_radios)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_target_type(struct target_psoc_info * __kf_p0, uint32_t __kf_p1) {
    (target_psoc_set_target_type)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_wmi_hdl(struct target_psoc_info * __kf_p0, struct wmi_unified * __kf_p1) {
    (target_psoc_set_wmi_hdl)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_dp_is_local_pkt_capture_enabled(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_dp_is_local_pkt_capture_enabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_ftm_time_sync_set_enable(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    (ucfg_ftm_time_sync_set_enable)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_ipa_is_enabled(void) {
    return (ucfg_ipa_is_enabled)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_is_ftm_time_sync_enable(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_is_ftm_time_sync_enable)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_mlme_get_peer_unmap_conf(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_get_peer_unmap_conf)(__kf_p0);
}

enum pkt_capture_mode __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_get_mode(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_pkt_capture_get_mode)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_wifi_pos_init_cir_cfr_rings(struct wlan_objmgr_psoc * __kf_p0, void * __kf_p1, uint8_t __kf_p2, void * __kf_p3) {
    return (wifi_pos_init_cir_cfr_rings)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct wlan_lmac_if_dfs_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_lmac_if_get_dfs_rx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_lmac_if_get_dfs_rx_ops)(__kf_p0);
}

struct target_psoc_info * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_get_tgt_if_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_tgt_if_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_nif_fw_ext_cap_set(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_fw_ext_cap_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wma_d0_wow_is_supported(void) {
    return (wma_d0_wow_is_supported)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_wma_get_vdev_rate_flag(struct wlan_objmgr_vdev * __kf_p0, uint32_t * __kf_p1) {
    return (wma_get_vdev_rate_flag)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wma_is_epm_supported_cfg(WMA_HANDLE __kf_p0) {
    return (wma_is_epm_supported_cfg)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_wma_ocb_register_callbacks(tp_wma_handle __kf_p0) {
    return (wma_ocb_register_callbacks)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wma_update_hdd_cfg_ndp(tp_wma_handle __kf_p0, struct wma_tgt_cfg * __kf_p1) {
    (wma_update_hdd_cfg_ndp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_get_beacon_interval(uint8_t __kf_p0, uint16_t * __kf_p1) {
    return (wma_vdev_get_beacon_interval)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_get_dtim_period(uint8_t __kf_p0, uint8_t * __kf_p1) {
    return (wma_vdev_get_dtim_period)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_get_pause_bitmap(uint8_t __kf_p0) {
    return (wma_vdev_get_pause_bitmap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_is_device_in_low_pwr_mode(uint8_t __kf_p0) {
    return (wma_vdev_is_device_in_low_pwr_mode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_update_pause_bitmap(uint8_t __kf_p0, uint16_t __kf_p1) {
    (wma_vdev_update_pause_bitmap)(__kf_p0, __kf_p1);
}

/* TU wma_main | 62 static-inline wrappers | 0 asm helpers | tracepoints=false */
