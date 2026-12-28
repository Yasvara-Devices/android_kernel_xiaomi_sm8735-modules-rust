/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_cfg80211 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/etherdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/wireless.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/mac80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wowl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_power_save_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_softap_tx_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/qc_sap_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_twt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/ftm/inc/wlan_cfg80211_ftm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ext_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ocb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_green_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_subnet_detect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_regulatory.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_disa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_apf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_fw_state.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_mpta_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_spectralscan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/cp_stats/inc/wlan_cfg80211_mc_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_cfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_bss_transition.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_concurrency_matrix.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_p2p_listen_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_rssi_monitor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sap_cond_chan_switch.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_station_info.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_tx_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_active_tos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sar_limits.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ota_test.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_twt_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_extscan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/crypto/inc/wlan_nl_to_crypto_params.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/crypto/inc/wlan_cfg80211_crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/interop_issues_ap/inc/wlan_cfg80211_interop_issues_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_coex_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_bcn_recv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_connectivity_logging.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hw_capability.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_oemdata.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/fw_offload/inc/os_if_fwol.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_thermal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_btc_chain_mode.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/nan/inc/os_if_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_cfr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_afc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_medium_assess.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/wfa_config/dispatcher/inc/wlan_wfa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_ucfg_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/inc/osif_cm_req.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_bootup_marker.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_avoid_freq_ext.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_mdns_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/pkt_capture/inc/os_if_pkt_capture.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_local_pkt_capture.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_son.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_mcc_quota.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_peer_txq_flush.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wifi_pos/inc/wlan_cfg80211_wifi_pos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wifi_pos_pasn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/coex/dispatcher/inc/wlan_coex_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_lro.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_coap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_epcs_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/dispatcher/inc/wlan_mlo_epcs_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ll_lt_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ll_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/wlan_osif_fpm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_t2lm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_stc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/telemetry/inc/os_if_telemetry.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/p2p/inc/wlan_cfg80211_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"

__u16 __kabi_wrap_qca_cld3_wcn7750_c0___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0___osif_vdev_sync_wdev_op_start(struct wireless_dev * __kf_p0, struct osif_vdev_sync ** __kf_p1, const char * __kf_p2) {
    return (__osif_vdev_sync_wdev_op_start)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_flush_frags(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    (cdp_peer_flush_frags)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_set_vlan_id(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, uint16_t __kf_p3) {
    (cdp_peer_set_vlan_id)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_vlan_groupkey(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint16_t __kf_p2, uint16_t __kf_p3) {
    return (cdp_set_vlan_groupkey)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_wisa_mode(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    return (cdp_set_wisa_mode)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_txrx_set_peer_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, enum cdp_peer_param_type __kf_p3, cdp_config_param_type __kf_p4) {
    return (cdp_txrx_set_peer_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_vdev_inform_ll_conn(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum vdev_ll_conn_actions __kf_p2) {
    return (cdp_vdev_inform_ll_conn)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_recovering(void) {
    return (cds_is_driver_recovering)();
}

enum nl80211_channel_type __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_get_chandef_type(const struct cfg80211_chan_def * __kf_p0) {
    return (cfg80211_get_chandef_type)(__kf_p0);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_testmode_alloc_event_skb(struct wiphy * __kf_p0, int __kf_p1, gfp_t __kf_p2) {
    return (cfg80211_testmode_alloc_event_skb)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_testmode_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_testmode_event)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_cmd_alloc_reply_skb(struct wiphy * __kf_p0, int __kf_p1) {
    return (cfg80211_vendor_cmd_alloc_reply_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_vendor_event)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_event_alloc(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, int __kf_p2, int __kf_p3, gfp_t __kf_p4) {
    return (cfg80211_vendor_event_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_convert_cw(uint16_t __kf_p0) {
    return (convert_cw)(__kf_p0);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c0_dev_alloc_skb(unsigned int __kf_p0) {
    return (dev_alloc_skb)(__kf_p0);
}

const char * __kabi_wrap_qca_cld3_wcn7750_c0_device_mode_to_string(uint32_t __kf_p0) {
    return (device_mode_to_string)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c0_get_wmi_unified_hdl_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (get_wmi_unified_hdl_from_psoc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_clear_sl_ml_adapter(struct hdd_adapter * __kf_p0) {
    (hdd_adapter_clear_sl_ml_adapter)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_set_sl_ml_adapter(struct hdd_adapter * __kf_p0) {
    (hdd_adapter_set_sl_ml_adapter)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_dynamic_mac_addr_supported(struct hdd_context * __kf_p0) {
    return (hdd_dynamic_mac_addr_supported)(__kf_p0);
}

struct wlan_hdd_link_info * __kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_link_info_by_link_id(struct hdd_adapter * __kf_p0, int __kf_p1) {
    return (hdd_get_link_info_by_link_id)(__kf_p0, __kf_p1);
}

struct hdd_context * __kabi_wrap_qca_cld3_wcn7750_c0_hdd_handle_to_context(hdd_handle_t __kf_p0) {
    return (hdd_handle_to_context)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_link_layer_stats_supported(void) {
    return (hdd_link_layer_stats_supported)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_lpc_is_work_scheduled(struct hdd_context * __kf_p0) {
    return (hdd_lpc_is_work_scheduled)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_nb_get_link_id_from_params(void * __kf_p0, enum hdd_nb_params_id __kf_p1) {
    return (hdd_nb_get_link_id_from_params)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_roaming_supported(struct hdd_context * __kf_p0) {
    return (hdd_roaming_supported)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_scan_random_mac_addr_supported(void) {
    return (hdd_scan_random_mac_addr_supported)();
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_send_get_wifi_generic_command(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, struct nlattr ** __kf_p2) {
    return (hdd_son_send_get_wifi_generic_command)(__kf_p0, __kf_p1, __kf_p2);
}

struct ieee80211_channel * __kabi_wrap_qca_cld3_wcn7750_c0_ieee80211_get_channel(struct wiphy * __kf_p0, int __kf_p1) {
    return (ieee80211_get_channel)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ml_peerlist_lock_acquire(struct wlan_mlo_peer_list * __kf_p0) {
    (ml_peerlist_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ml_peerlist_lock_release(struct wlan_mlo_peer_list * __kf_p0) {
    (ml_peerlist_lock_release)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_mlme_check_index_setparam(struct dev_set_param * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint8_t __kf_p3, uint8_t __kf_p4) {
    return (mlme_check_index_setparam)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_mlo_dev_lock_acquire(struct wlan_mlo_dev_context * __kf_p0) {
    (mlo_dev_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_mlo_dev_lock_release(struct wlan_mlo_dev_context * __kf_p0) {
    (mlo_dev_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_mlo_peer_lock_acquire(struct wlan_mlo_peer_context * __kf_p0) {
    (mlo_peer_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_mlo_peer_lock_release(struct wlan_mlo_peer_context * __kf_p0) {
    (mlo_peer_lock_release)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c0_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c0_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_get_flag(const struct nlattr * __kf_p0) {
    return (nla_get_flag)(__kf_p0);
}

s32 __kabi_wrap_qca_cld3_wcn7750_c0_nla_get_s32(const struct nlattr * __kf_p0) {
    return (nla_get_s32)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c0_nla_get_u16(const struct nlattr * __kf_p0) {
    return (nla_get_u16)(__kf_p0);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c0_nla_get_u32(const struct nlattr * __kf_p0) {
    return (nla_get_u32)(__kf_p0);
}

u8 __kabi_wrap_qca_cld3_wcn7750_c0_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c0_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_nest_end(struct sk_buff * __kf_p0, struct nlattr * __kf_p1) {
    return (nla_nest_end)(__kf_p0, __kf_p1);
}

struct nlattr * __kabi_wrap_qca_cld3_wcn7750_c0_nla_nest_start(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_nest_start)(__kf_p0, __kf_p1);
}

struct nlattr * __kabi_wrap_qca_cld3_wcn7750_c0_nla_next(const struct nlattr * __kf_p0, int * __kf_p1) {
    return (nla_next)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_ok(const struct nlattr * __kf_p0, int __kf_p1) {
    return (nla_ok)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_put_flag(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_put_flag)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_put_string(struct sk_buff * __kf_p0, int __kf_p1, const char * __kf_p2) {
    return (nla_put_string)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_put_u16(struct sk_buff * __kf_p0, int __kf_p1, u16 __kf_p2) {
    return (nla_put_u16)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_put_u8(struct sk_buff * __kf_p0, int __kf_p1, u8 __kf_p2) {
    return (nla_put_u8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

struct nlmsghdr * __kabi_wrap_qca_cld3_wcn7750_c0_nlmsg_hdr(const struct sk_buff * __kf_p0) {
    return (nlmsg_hdr)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_osif_dp_lro_set_reset(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    return (osif_dp_lro_set_reset)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_read(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_read)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_set(qdf_atomic_t * __kf_p0, int __kf_p1) {
    (qdf_atomic_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_qdf_ffs64(uint64_t __kf_p0) {
    return (qdf_ffs64)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_hweight16(unsigned int __kf_p0) {
    return (qdf_get_hweight16)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_hweight32(unsigned int __kf_p0) {
    return (qdf_get_hweight32)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_hweight8(unsigned int __kf_p0) {
    return (qdf_get_hweight8)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_system_timestamp(void) {
    return (qdf_get_system_timestamp)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_mtrace(QDF_MODULE_ID __kf_p0, QDF_MODULE_ID __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4) {
    (qdf_mtrace)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_net_update_net_device_dev_addr(struct net_device * __kf_p0, const void * __kf_p1, size_t __kf_p2) {
    (qdf_net_update_net_device_dev_addr)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_set_macaddr_broadcast(struct qdf_mac_addr * __kf_p0) {
    (qdf_set_macaddr_broadcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_time_before(qdf_time_t __kf_p0, qdf_time_t __kf_p1) {
    return (qdf_system_time_before)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_reg_is_chan_enum_invalid(enum channel_enum __kf_p0) {
    return (reg_is_chan_enum_invalid)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_roaming_offload_enabled(struct hdd_context * __kf_p0) {
    return (roaming_offload_enabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_set_wiphy_dev(struct wiphy * __kf_p0, struct device * __kf_p1) {
    (set_wiphy_dev)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c0_skb_put_data(struct sk_buff * __kf_p0, const void * __kf_p1, unsigned int __kf_p2) {
    return (skb_put_data)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_skb_reserve(struct sk_buff * __kf_p0, int __kf_p1) {
    (skb_reserve)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_skb_reset_mac_header(struct sk_buff * __kf_p0) {
    (skb_reset_mac_header)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_skb_reset_network_header(struct sk_buff * __kf_p0) {
    (skb_reset_network_header)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_skb_set_queue_mapping(struct sk_buff * __kf_p0, u16 __kf_p1) {
    (skb_set_queue_mapping)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_check_ft_status(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_cm_check_ft_status)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_get_associated_ch_info(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, enum phy_ch_width __kf_p2, struct assoc_channel_info * __kf_p3) {
    (ucfg_cm_get_associated_ch_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_get_roam_rt_stats(struct wlan_objmgr_psoc * __kf_p0, enum roam_rt_stats_params __kf_p1) {
    return (ucfg_cm_get_roam_rt_stats)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_is_change_in_band_allowed(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (ucfg_cm_is_change_in_band_allowed)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_is_linkspeed_roam_trigger_supported(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_cm_is_linkspeed_roam_trigger_supported)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_rso_set_roam_trigger(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, struct wlan_roam_triggers * __kf_p2) {
    return (ucfg_cm_rso_set_roam_trigger)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_btm_config(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    return (ucfg_cm_set_btm_config)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_ft_ies(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, const uint8_t * __kf_p2, uint16_t __kf_p3) {
    (ucfg_cm_set_ft_ies)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_roam_band_mask(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (ucfg_cm_set_roam_band_mask)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_roam_scan_high_rssi_offset(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    return (ucfg_cm_set_roam_scan_high_rssi_offset)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_update_roam_rt_stats(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, enum roam_rt_stats_params __kf_p2) {
    return (ucfg_cm_update_roam_rt_stats)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_update_roam_scan_scheme_bitmap(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (ucfg_cm_update_roam_scan_scheme_bitmap)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_update_session_assoc_ie(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, struct element_info * __kf_p2) {
    (ucfg_cm_update_session_assoc_ie)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_extscan_get_enable(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_extscan_get_enable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_ap_ibss_fwd(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    (ucfg_ipa_set_ap_ibss_fwd)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_tx_bfee_ant_supp(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_vht_tx_bfee_ant_supp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_acs_support_for_dfs_ltecoex(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_acs_support_for_dfs_ltecoex)(__kf_p0, __kf_p1);
}

enum host_concurrent_ap_policy __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ap_policy(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_mlme_get_ap_policy)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_band_capability(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_band_capability)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_bigtk_support(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_bigtk_support)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_dual_sta_policy(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_dual_sta_policy)(__kf_p0, __kf_p1);
}

struct wlan_mlme_nss_chains * __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_dynamic_vdev_config(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_mlme_get_dynamic_vdev_config)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_eht_mode(struct wlan_objmgr_psoc * __kf_p0, enum wlan_eht_mode * __kf_p1) {
    return (ucfg_mlme_get_eht_mode)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_external_acs_policy(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_external_acs_policy)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_fils_enabled_info(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_fils_enabled_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_force_sap_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_force_sap_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_go_force_11n_for_11ac(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_go_force_11n_for_11ac)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_keepalive_period(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_mlme_get_keepalive_period)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_duty_cycle_percentage(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_mlme_get_mcc_duty_cycle_percentage)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_oce_sap_enabled_info(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_oce_sap_enabled_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_oce_sta_enabled_info(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_oce_sta_enabled_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ocv_support(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_ocv_support)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_reduce_power_scan_mode(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_reduce_power_scan_mode)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_roam_reason_vsie_status(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_roam_reason_vsie_status)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_allow_all_channels(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_sap_allow_all_channels)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_bcast_deauth_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_sap_bcast_deauth_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_force_11n_for_11ac(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_sap_force_11n_for_11ac)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_peers(struct wlan_objmgr_psoc * __kf_p0, int * __kf_p1) {
    return (ucfg_mlme_get_sap_max_peers)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vendor_acs_support(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_vendor_acs_support)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht_channel_width(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_vht_channel_width)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht_for_24ghz(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_vht_for_24ghz)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_chain_mask_supported(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_is_chain_mask_supported)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_go_11ac_override(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_go_11ac_override)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_multipass_sap(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_is_multipass_sap)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_rf_test_mode_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_rf_test_mode_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_sap_11ac_override(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_sap_11ac_override)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_sap_suspend_supported(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_mlme_is_sap_suspend_supported)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_peer_config_vlan(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_peer_config_vlan)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ap_policy(struct wlan_objmgr_vdev * __kf_p0, enum host_concurrent_ap_policy __kf_p1) {
    return (ucfg_mlme_set_ap_policy)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_dual_sta_policy(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_dual_sta_policy)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_eht_mld_id(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_eht_mld_id)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_eht_mode(struct wlan_objmgr_psoc * __kf_p0, enum wlan_eht_mode __kf_p1) {
    return (ucfg_mlme_set_eht_mode)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_emlsr_mode_enabled(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_emlsr_mode_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_enable_bcast_probe_rsp(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_enable_bcast_probe_rsp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_fils_enabled_info(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_fils_enabled_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_frag_threshold(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_mlme_set_frag_threshold)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ft_over_ds(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_ft_over_ds)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_go_11ac_override(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_go_11ac_override)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_primary_interface(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_primary_interface)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_roam_reason_vsie_status(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_roam_reason_vsie_status)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_rts_threshold(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_mlme_set_rts_threshold)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_11ac_override(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_sap_11ac_override)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_suspend_resume(struct wlan_objmgr_psoc * __kf_p0, struct vdev_suspend_param * __kf_p1) {
    return (ucfg_mlme_set_sap_suspend_resume)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_scan_probe_unicast_ra(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_scan_probe_unicast_ra)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ul_mu_config(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    return (ucfg_mlme_set_ul_mu_config)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_vht_for_24ghz(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_vht_for_24ghz)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_p2p_is_fw_cancel_one_shot_noa_supported(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_p2p_is_fw_cancel_one_shot_noa_supported)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_dfs_chan_scan_allowed(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    (ucfg_scan_cfg_set_dfs_chan_scan_allowed)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_get_cached_scan_report_fw_cap(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_scan_get_cached_scan_report_fw_cap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_is_snr_monitor_enabled(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_scan_is_snr_monitor_enabled)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_send_wfatest_cmd(struct wlan_objmgr_vdev * __kf_p0, struct set_wfatest_params * __kf_p1) {
    return (ucfg_send_wfatest_cmd)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_set_ratemask_params(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1, struct config_ratemask_params * __kf_p2) {
    return (ucfg_set_ratemask_params)(__kf_p0, __kf_p1, __kf_p2);
}

struct device * __kabi_wrap_qca_cld3_wcn7750_c0_wiphy_dev(struct wiphy * __kf_p0) {
    return (wiphy_dev)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wiphy_ext_feature_isset(struct wiphy * __kf_p0, enum nl80211_ext_feature_index __kf_p1) {
    return (wiphy_ext_feature_isset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wiphy_ext_feature_set(struct wiphy * __kf_p0, enum nl80211_ext_feature_index __kf_p1) {
    (wiphy_ext_feature_set)(__kf_p0, __kf_p1);
}

struct wiphy * __kabi_wrap_qca_cld3_wcn7750_c0_wiphy_new(const struct cfg80211_ops * __kf_p0, int __kf_p1) {
    return (wiphy_new)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c0_wiphy_priv(struct wiphy * __kf_p0) {
    return (wiphy_priv)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_nla_parse(struct nlattr ** __kf_p0, int __kf_p1, const struct nlattr * __kf_p2, int __kf_p3, const struct nla_policy * __kf_p4) {
    return (wlan_cfg80211_nla_parse)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_nla_parse_nested(struct nlattr * *__kf_p0, int __kf_p1, const struct nlattr * __kf_p2, const struct nla_policy * __kf_p3) {
    return (wlan_cfg80211_nla_parse_nested)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_nla_put_u64(struct sk_buff * __kf_p0, int __kf_p1, u64 __kf_p2) {
    return (wlan_cfg80211_nla_put_u64)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_is_mon_concurrency(void) {
    return (wlan_hdd_is_mon_concurrency)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_lpc_handle_concurrency(struct hdd_context * __kf_p0, bool __kf_p1) {
    (wlan_hdd_lpc_handle_concurrency)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_objmgr_pdev_get_pdev_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_objmgr_pdev_get_pdev_id)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_get_psoc(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_psoc)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_get_macaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_macaddr)(__kf_p0);
}

enum wlan_peer_type __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_get_peer_type(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_peer_type)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_get_vdev(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_vdev)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_mlme_get_mldaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_get_mldaddr)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_get_dp_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_dp_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_update_mlo_reject_ap_info(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, struct reject_ap_info * __kf_p2) {
    (wlan_update_mlo_reject_ap_info)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_link_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_link_id)(__kf_p0);
}

struct wlan_objmgr_pdev * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_pdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_pdev)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_peer_count(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_peer_count)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_cap_clear(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_cap_clear)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_cap_set(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_cap_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_feat_ext_cap_clear(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_feat_ext_cap_clear)(__kf_p0, __kf_p1);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_bss_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_bss_chan)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_linkaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_linkaddr)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_macaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_macaddr)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_opmode)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_mlo_ap(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_ap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_mlo_link_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_vdev)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_obj_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_obj_unlock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_set_rsno_gen_supported(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_set_rsno_gen_supported)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_cfg80211 | 191 static-inline wrappers | 0 asm helpers | tracepoints=false */
