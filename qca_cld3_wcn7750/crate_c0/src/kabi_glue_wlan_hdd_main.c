/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wbuff/inc/wbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_connectivity_logging.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wowl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_talloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/addrconf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inetdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ext_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/suspend.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd_wext.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_softap_tx_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_green_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_v2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ocb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_debugfs_csr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_driver_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/inc/epping_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_data_stall_detection.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_mpta_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/bmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_regulatory.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_disa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/init_deinit/dispatcher/inc/dispatcher_init_deinit.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_oemdata.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/nan/inc/os_if_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_afc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_rx_monitor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_power_save_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/enet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/disa/dispatcher/inc/wlan_disa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/disa/dispatcher/inc/wlan_disa_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/dispatcher/inc/wlan_action_oui_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_nud_tracking.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_apf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/qc_sap_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_cfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/p2p/inc/wlan_cfg80211_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/interop_issues_ap/inc/wlan_cfg80211_interop_issues_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_cfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_rssi_monitor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_twt_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_func_tracker.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_pre_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/ocb/dispatcher/inc/wlan_ocb_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_spectralscan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/green_ap/dispatcher/inc/wlan_green_ap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/interop_issues_ap/dispatcher/inc/wlan_interop_issues_ap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_debugfs_coex.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_debugfs_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/ftm_time_sync/dispatcher/inc/ftm_time_sync_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_pre_cac_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/txrx/ol_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/mac_init_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sar_limits.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/cfg_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_btc_chain_mode.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_debugfs_unit_test.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_debugfs_mibstat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_hang_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/global_lmac_if/inc/wlan_global_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/coex/dispatcher/inc/wlan_coex_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_thermal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_gpio_wakeup.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_bootup_marker.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_medium_assess.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_son.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_vdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/wifi_pos/dispatcher/inc/wifi_pos_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/inc/osif_vdev_mgr_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/son/dispatcher/inc/son_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/twt/inc/osif_twt_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_mcc_quota.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/pre_cac/inc/osif_pre_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/pkt_cls.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/qmi/inc/os_if_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/qmi/dispatcher/inc/wlan_qmi_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_local_pkt_capture.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/mlme/sap/ll_sap/inc/os_if_ll_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_obj_mgr_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mgmt_rx_srng/dispatcher/inc/wlan_mgmt_rx_srng_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wondertap.h"

unsigned int __kabi_wrap_qca_cld3_wcn7750_c0___ffs(unsigned long __kf_p0) {
    return (__ffs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0___preempt_count_add(int __kf_p0) {
    (__preempt_count_add)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0___preempt_count_dec_and_test(void) {
    return (__preempt_count_dec_and_test)();
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c0_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_arch_irqs_disabled_flags(unsigned long __kf_p0) {
    return (arch_irqs_disabled_flags)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_arch_local_save_flags(void) {
    return (arch_local_save_flags)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c0_cdp_cfg_get(ol_txrx_soc_handle __kf_p0, enum cdp_dp_cfg __kf_p1) {
    return (cdp_cfg_get)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_clear_peer(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct qdf_mac_addr __kf_p2) {
    return (cdp_clear_peer)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_clear_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    return (cdp_clear_stats)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cdp_fc_vdev_flush(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_fc_vdev_flush)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_flow_pool_map(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    return (cdp_flow_pool_map)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cdp_flow_pool_unmap(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (cdp_flow_pool_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_cdp_hl_fc_register(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void (*__kf_p2)(unsigned char, enum netif_action_type, enum netif_reason_type)) {
    return (cdp_hl_fc_register)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_mlo_dev_ctxt_detach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_mlo_dev_ctxt_detach)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_register_pause_cb(ol_txrx_soc_handle __kf_p0, void (*__kf_p1)(unsigned char, enum netif_action_type, enum netif_reason_type)) {
    return (cdp_register_pause_cb)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_loaded(void) {
    return (cds_is_driver_loaded)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_loading(void) {
    return (cds_is_driver_loading)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_packet_log_enabled(void) {
    return (cds_is_packet_log_enabled)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_pcie_link_resume_fail(void) {
    return (cds_is_pcie_link_resume_fail)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_set_driver_state_module_stop(bool __kf_p0) {
    (cds_set_driver_state_module_stop)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_stop_iface(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, gfp_t __kf_p2) {
    (cfg80211_stop_iface)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cpumask_clear(struct cpumask * __kf_p0) {
    (cpumask_clear)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cpumask_set_cpu(unsigned int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_set_cpu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_dev_hold(struct net_device * __kf_p0) {
    (dev_hold)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_dev_put(struct net_device * __kf_p0) {
    (dev_put)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_find_next_andnot_bit(const unsigned long * __kf_p0, const unsigned long * __kf_p1, unsigned long __kf_p2, unsigned long __kf_p3) {
    return (find_next_andnot_bit)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

struct task_struct * __kabi_wrap_qca_cld3_wcn7750_c0_get_current(void) {
    return (get_current)();
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_index_of_link_info(struct wlan_hdd_link_info * __kf_p0) {
    return (hdd_adapter_get_index_of_link_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_ops_record_event(struct hdd_context * __kf_p0, enum hdd_adapter_ops_event __kf_p1, int __kf_p2) {
    (hdd_adapter_ops_record_event)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_beacon_latency_event_cb(uint32_t __kf_p0) {
    (hdd_beacon_latency_event_cb)(__kf_p0);
}

struct hdd_context * __kabi_wrap_qca_cld3_wcn7750_c0_hdd_cb_handle_to_context(hdd_cb_handle __kf_p0) {
    return (hdd_cb_handle_to_context)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_deregister_hl_netdev_fc_timer(struct hdd_adapter * __kf_p0) {
    (hdd_deregister_hl_netdev_fc_timer)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_deregister_tx_flow_control(struct hdd_adapter * __kf_p0) {
    (hdd_deregister_tx_flow_control)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_deinit(struct hdd_context * __kf_p0) {
    (hdd_fils_hlp_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_init(struct hdd_context * __kf_p0) {
    (hdd_fils_hlp_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_rx(uint8_t __kf_p0, hdd_cb_handle __kf_p1, qdf_nbuf_t __kf_p2) {
    (hdd_fils_hlp_rx)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_workqueue_init(struct hdd_context * __kf_p0) {
    (hdd_fils_hlp_workqueue_init)(__kf_p0);
}

struct hdd_adapter * __kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_ml_adapter(struct hdd_context * __kf_p0) {
    return (hdd_get_ml_adapter)(__kf_p0);
}

netdev_features_t __kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_tso_csum_feature_flags(void) {
    return (hdd_get_tso_csum_feature_flags)();
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_tx_flow_low_watermark(hdd_cb_handle __kf_p0, qdf_netdev_t __kf_p1) {
    return (hdd_get_tx_flow_low_watermark)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_tx_resource(uint8_t __kf_p0, struct qdf_mac_addr * __kf_p1) {
    (hdd_get_tx_resource)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_hastings_bt_war_disable_fw(struct hdd_context * __kf_p0) {
    return (hdd_hastings_bt_war_disable_fw)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_hastings_bt_war_enable_fw(struct hdd_context * __kf_p0) {
    return (hdd_hastings_bt_war_enable_fw)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_hif_set_enable_detection(struct hif_opaque_softc * __kf_p0, bool __kf_p1) {
    (hdd_hif_set_enable_detection)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_hold_rtnl_lock(void) {
    return (hdd_hold_rtnl_lock)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_send_nbuf_to_network(qdf_nbuf_t __kf_p0, qdf_netdev_t __kf_p1) {
    (hdd_ipa_send_nbuf_to_network)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_set_mcc_mode(bool __kf_p0) {
    (hdd_ipa_set_mcc_mode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_set_perf_level_bw(enum hw_mode_bandwidth __kf_p0) {
    (hdd_ipa_set_perf_level_bw)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_is_pkt_capture_mon_enable(struct hdd_adapter * __kf_p0) {
    return (hdd_is_pkt_capture_mon_enable)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_napi_apply_throughput_policy(struct hdd_context * __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2) {
    return (hdd_napi_apply_throughput_policy)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_pktlog_enable_disable(struct hdd_context * __kf_p0, bool __kf_p1, uint8_t __kf_p2, int __kf_p3) {
    return (hdd_pktlog_enable_disable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_hostapd_wext(struct net_device * __kf_p0) {
    (hdd_register_hostapd_wext)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_wdev(struct hdd_adapter * __kf_p0, struct hdd_adapter * __kf_p1, struct hdd_adapter_create_param * __kf_p2) {
    (hdd_register_wdev)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_wext(struct net_device * __kf_p0) {
    (hdd_register_wext)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_release_rtnl_lock(void) {
    (hdd_release_rtnl_lock)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_reset_monitor_interface(struct hdd_adapter * __kf_p0) {
    (hdd_reset_monitor_interface)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_send_oem_data_rsp_msg(void * __kf_p0) {
    (hdd_send_oem_data_rsp_msg)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_sme_passthrough_mode_callback(uint8_t __kf_p0, bool __kf_p1) {
    (hdd_sme_passthrough_mode_callback)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_register_callbacks(struct hdd_context * __kf_p0) {
    (hdd_son_register_callbacks)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_send_module_status_event(enum hdd_wlan_module_status_evt_type __kf_p0) {
    (hdd_son_send_module_status_event)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_trace_init(void) {
    (hdd_trace_init)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_latency_register_cb(void * __kf_p0) {
    return (hdd_tx_latency_register_cb)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_latency_restore_config(struct wlan_hdd_link_info * __kf_p0) {
    return (hdd_tx_latency_restore_config)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_resume_cb(void * __kf_p0, bool __kf_p1) {
    (hdd_tx_resume_cb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wext_unregister(struct net_device * __kf_p0, bool __kf_p1) {
    (hdd_wext_unregister)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wlan_register_mlo_interfaces(struct hdd_context * __kf_p0) {
    (hdd_wlan_register_mlo_interfaces)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wlan_unregister_mlo_interfaces(struct hdd_adapter * __kf_p0, bool __kf_p1) {
    return (hdd_wlan_unregister_mlo_interfaces)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hif_config_irq_set_perf_affinity_hint(struct hif_opaque_softc * __kf_p0) {
    (hif_config_irq_set_perf_affinity_hint)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ipa_deinit(void) {
    return (ipa_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ipa_disable_register_cb(void) {
    (ipa_disable_register_cb)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ipa_init(void) {
    return (ipa_init)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ipa_register_is_ipa_ready(struct wlan_objmgr_pdev * __kf_p0) {
    return (ipa_register_is_ipa_ready)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

const char * __kabi_wrap_qca_cld3_wcn7750_c0_netdev_name(const struct net_device * __kf_p0) {
    return (netdev_name)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_netif_carrier_ok(const struct net_device * __kf_p0) {
    return (netif_carrier_ok)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_netif_running(const struct net_device * __kf_p0) {
    return (netif_running)(__kf_p0);
}

struct sock * __kabi_wrap_qca_cld3_wcn7750_c0_netlink_kernel_create(struct net * __kf_p0, int __kf_p1, struct netlink_kernel_cfg * __kf_p2) {
    return (netlink_kernel_create)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ocb_psoc_disable(struct wlan_objmgr_psoc * __kf_p0) {
    return (ocb_psoc_disable)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ocb_psoc_enable(struct wlan_objmgr_psoc * __kf_p0) {
    return (ocb_psoc_enable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ol_cds_free(void) {
    (ol_cds_free)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ol_cds_init(qdf_device_t __kf_p0, void * __kf_p1) {
    return (ol_cds_init)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ol_init_ini_config(struct ol_context * __kf_p0, struct ol_config_info * __kf_p1) {
    (ol_init_ini_config)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ol_set_fw_crashed_cb(struct ol_context * __kf_p0, void (*__kf_p1)(void)) {
    (ol_set_fw_crashed_cb)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_os_if_dp_local_pkt_capture_stop(struct wlan_objmgr_psoc * __kf_p0, enum QDF_OPMODE __kf_p1) {
    return (os_if_dp_local_pkt_capture_stop)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c0_pld_get_wlan_derived_mac_address(struct device * __kf_p0, uint32_t * __kf_p1) {
    return (pld_get_wlan_derived_mac_address)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c0_pld_get_wlan_mac_address(struct device * __kf_p0, uint32_t * __kf_p1) {
    return (pld_get_wlan_mac_address)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_pld_get_wlan_unsafe_channel(struct device * __kf_p0, u16 * __kf_p1, u16 * __kf_p2, u16 __kf_p3) {
    return (pld_get_wlan_unsafe_channel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_pld_increment_driver_load_cnt(struct device * __kf_p0) {
    (pld_increment_driver_load_cnt)(__kf_p0);
}

qdf_workqueue_t * __kabi_wrap_qca_cld3_wcn7750_c0_qdf_alloc_high_prior_ordered_workqueue(char * __kf_p0) {
    return (qdf_alloc_high_prior_ordered_workqueue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_dec(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_dec)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_dec_and_test(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_and_test)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_dec_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_return)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_cancel_work(qdf_work_t * __kf_p0) {
    return (qdf_cancel_work)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_qdf_create_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (qdf_create_work)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_delayed_work_feature_deinit(void) {
    (qdf_delayed_work_feature_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_delayed_work_feature_init(void) {
    (qdf_delayed_work_feature_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_destroy_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_destroy_workqueue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_dma_invalid_buf_list_deinit(void) {
    (qdf_dma_invalid_buf_list_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_dp_trace_deinit(void) {
    (qdf_dp_trace_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_flush_work(qdf_work_t * __kf_p0) {
    (qdf_flush_work)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_flush_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_flush_workqueue)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_monotonic_boottime(void) {
    return (qdf_get_monotonic_boottime)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_random_bytes(void * __kf_p0, int __kf_p1) {
    (qdf_get_random_bytes)(__kf_p0, __kf_p1);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_system_uptime(void) {
    return (qdf_get_system_uptime)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_list_create(__qdf_list_t * __kf_p0, uint32_t __kf_p1) {
    (qdf_list_create)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_list_destroy(qdf_list_t * __kf_p0) {
    (qdf_list_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_mc_timer_manager_exit(void) {
    (qdf_mc_timer_manager_exit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_mc_timer_manager_init(void) {
    (qdf_mc_timer_manager_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_minidump_deinit(void) {
    (qdf_minidump_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_minidump_init(void) {
    (qdf_minidump_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_init_replenish_timer(void) {
    (qdf_nbuf_init_replenish_timer)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_periodic_work_feature_deinit(void) {
    (qdf_periodic_work_feature_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_periodic_work_feature_init(void) {
    (qdf_periodic_work_feature_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_lock(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_lock_irqsave(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_irqsave)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_unlock(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_unlock_irqrestore(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_irqrestore)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spinlock_create(qdf_spinlock_t * __kf_p0, const char * __kf_p1, int __kf_p2) {
    (qdf_spinlock_create)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spinlock_destroy(qdf_spinlock_t * __kf_p0) {
    (qdf_spinlock_destroy)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_eq(const char * __kf_p0, const char * __kf_p1) {
    return (qdf_str_eq)(__kf_p0, __kf_p1);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_lcopy(char * __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    return (qdf_str_lcopy)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_ncmp(const char * __kf_p0, const char * __kf_p1, qdf_size_t __kf_p2) {
    return (qdf_str_ncmp)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_msecs_to_ticks(uint32_t __kf_p0) {
    return (qdf_system_msecs_to_ticks)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_ticks_to_msecs(unsigned long __kf_p0) {
    return (qdf_system_ticks_to_msecs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_talloc_feature_deinit(void) {
    (qdf_talloc_feature_deinit)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_qdf_talloc_feature_init(void) {
    return (qdf_talloc_feature_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_trace_deinit(void) {
    (qdf_trace_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_trace_init(void) {
    (qdf_trace_init)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_qdf_trace_spin_lock_init(void) {
    return (qdf_trace_spin_lock_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_wake_lock_feature_deinit(void) {
    (qdf_wake_lock_feature_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_wake_lock_feature_init(void) {
    (qdf_wake_lock_feature_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_sme_deregister_oem_data_rsp_callback(mac_handle_t __kf_p0) {
    (sme_deregister_oem_data_rsp_callback)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_sme_ext_scan_register_callback(mac_handle_t __kf_p0, void (*__kf_p1)(struct opaque_hdd_handle *, unsigned short, void *)) {
    return (sme_ext_scan_register_callback)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_sme_register_oem_data_rsp_callback(mac_handle_t __kf_p0, void * __kf_p1) {
    return (sme_register_oem_data_rsp_callback)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_sme_set_beacon_latency_event_cb(mac_handle_t __kf_p0, void (*__kf_p1)(unsigned int)) {
    return (sme_set_beacon_latency_event_cb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_target_psoc_get_version_info(struct target_psoc_info * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2, uint8_t * __kf_p3, uint8_t * __kf_p4) {
    (target_psoc_get_version_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_target_psoc_get_wmi_ready(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_wmi_ready)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_target_psoc_set_total_mac_phy_cnt(struct target_psoc_info * __kf_p0, uint8_t __kf_p1) {
    (target_psoc_set_total_mac_phy_cnt)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_link_speed_update(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    (ucfg_cm_roam_link_speed_update)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_dp_is_local_pkt_capture_enabled(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_dp_is_local_pkt_capture_enabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ftm_time_sync_deinit(void) {
    (ucfg_ftm_time_sync_deinit)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ftm_time_sync_init(void) {
    return (ucfg_ftm_time_sync_init)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_fwol_set_adaptive_dwelltime_config(struct adaptive_dwelltime_params * __kf_p0) {
    return (ucfg_fwol_set_adaptive_dwelltime_config)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_get_tx_power(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_get_tx_power)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_component_config_free(void) {
    (ucfg_ipa_component_config_free)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_component_config_update(struct wlan_objmgr_psoc * __kf_p0) {
    (ucfg_ipa_component_config_update)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_flush(struct wlan_objmgr_pdev * __kf_p0) {
    (ucfg_ipa_flush)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_flush_pending_vdev_events(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    (ucfg_ipa_flush_pending_vdev_events)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_reg_is_driver_unloading_cb(struct wlan_objmgr_pdev * __kf_p0, _Bool (*__kf_p1)(void)) {
    (ucfg_ipa_reg_is_driver_unloading_cb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_reg_sap_xmit_cb(struct wlan_objmgr_pdev * __kf_p0, QDF_STATUS (*__kf_p1)(struct sk_buff *, struct net_device *)) {
    (ucfg_ipa_reg_sap_xmit_cb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_reg_send_to_nw_cb(struct wlan_objmgr_pdev * __kf_p0, void (*__kf_p1)(struct sk_buff *, struct net_device *)) {
    (ucfg_ipa_reg_send_to_nw_cb)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_send_mcc_scc_msg(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    return (ucfg_ipa_send_mcc_scc_msg)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_dp_handle(struct wlan_objmgr_psoc * __kf_p0, void * __kf_p1) {
    return (ucfg_ipa_set_dp_handle)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_perf_level_bw_enabled(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_ipa_set_perf_level_bw_enabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_pld_enable(bool __kf_p0) {
    (ucfg_ipa_set_pld_enable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_shared_smmu_enable(bool __kf_p0) {
    (ucfg_ipa_set_shared_smmu_enable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_cleanup_sta(struct wlan_objmgr_pdev * __kf_p0, qdf_netdev_t __kf_p1, uint8_t __kf_p2) {
    (ucfg_ipa_uc_cleanup_sta)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_is_enabled(void) {
    return (ucfg_ipa_uc_is_enabled)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_ol_deinit(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_ipa_uc_ol_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_shutdown_opt_dp_ctrl_cleanup(struct wlan_objmgr_pdev * __kf_p0) {
    (ucfg_ipa_uc_shutdown_opt_dp_ctrl_cleanup)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mgmt_rx_srng_deinit(void) {
    (ucfg_mgmt_rx_srng_deinit)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mgmt_rx_srng_init(void) {
    return (ucfg_mgmt_rx_srng_init)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_assemble_rate_code(uint8_t __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    return (ucfg_mlme_assemble_rate_code)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_he_caps(struct wlan_objmgr_psoc * __kf_p0, tDot11fIEhe_cap * __kf_p1) {
    return (ucfg_mlme_cfg_get_he_caps)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_ht_smps(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_ht_smps)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_ampdu_len_exp(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_vht_ampdu_len_exp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_max_mpdu_len(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_vht_max_mpdu_len)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_rx_mcs_map(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_vht_rx_mcs_map)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_tx_mcs_map(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_vht_tx_mcs_map)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_wlm_level(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_wlm_level)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_wlm_reset(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_cfg_get_wlm_reset)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_tx_bfee_ant_supp(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_cfg_set_vht_tx_bfee_ant_supp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_configure_chain_mask(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_configure_chain_mask)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_acs_with_more_param(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_acs_with_more_param)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_crash_inject(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_crash_inject)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_dtim_selection_diversity(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_dtim_selection_diversity)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_enable_dynamic_nss_chains_cfg(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_enable_dynamic_nss_chains_cfg)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_fw_timeout_crash(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_fw_timeout_crash)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ht_mpdu_density(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_ht_mpdu_density)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ito_repeat_count(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_ito_repeat_count)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_max_modulated_dtim_ms(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_max_modulated_dtim_ms)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_num_11ag_tx_chains(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_num_11ag_tx_chains)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_num_11b_tx_chains(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_num_11b_tx_chains)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_prevent_link_down(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_prevent_link_down)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_roaming_triggers(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_get_roaming_triggers)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_rtt_mac_randomization(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_rtt_mac_randomization)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_get_peer_info(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_sap_get_peer_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_internal_restart(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_sap_internal_restart)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_modulated_dtim(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_sap_max_modulated_dtim)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_offload_peers(struct wlan_objmgr_psoc * __kf_p0, int * __kf_p1) {
    return (ucfg_mlme_get_sap_max_offload_peers)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_offload_reorder_buffs(struct wlan_objmgr_psoc * __kf_p0, int * __kf_p1) {
    return (ucfg_mlme_get_sap_max_offload_reorder_buffs)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_tx_chainmask_1ss(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_tx_chainmask_1ss)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_11d_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_11d_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_11h_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_11h_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_imps_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_imps_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_relaxed_lpi_conn_policy_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_relaxed_lpi_conn_policy_enabled)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_sta_mon_conc_supported(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_is_sta_mon_conc_supported)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_standard_6ghz_conn_policy_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_standard_6ghz_conn_policy_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_11d_enabled(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_11d_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_connection_roaming_ini_present(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_connection_roaming_ini_present)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ht_mpdu_density(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_ht_mpdu_density)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_p2p_device_mac_addr(struct wlan_objmgr_vdev * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    return (ucfg_mlme_set_p2p_device_mac_addr)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_get_peer_info(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_sap_get_peer_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_uapsd_flag(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_sap_uapsd_flag)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sub_20_chan_width(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_sub_20_chan_width)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_t2lm_negotiation_supported(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_t2lm_negotiation_supported)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_user_ps(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    return (ucfg_mlme_set_user_ps)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_vht_ch_width(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_mlme_set_vht_ch_width)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_dynamic_nss_chains_support(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_update_dynamic_nss_chains_support)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_tgt_mlo_cap(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_update_tgt_mlo_cap)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_vht_cap(struct wlan_objmgr_psoc * __kf_p0, struct wma_tgt_vht_cap * __kf_p1) {
    return (ucfg_mlme_update_vht_cap)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ocb_deinit(void) {
    return (ucfg_ocb_deinit)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ocb_init(void) {
    return (ucfg_ocb_init)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_deinit(void) {
    (ucfg_pkt_capture_deinit)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_deregister_callbacks(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_pkt_capture_deregister_callbacks)(__kf_p0);
}

enum pkt_capture_mode __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_get_mode(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_pkt_capture_get_mode)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_init(void) {
    return (ucfg_pkt_capture_init)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pmo_enhanced_mc_filter_disable(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_pmo_enhanced_mc_filter_disable)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pmo_enhanced_mc_filter_enable(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_pmo_enhanced_mc_filter_enable)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_son_disable_cbs(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_son_disable_cbs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_unregister_netdevice(struct net_device * __kf_p0) {
    (unregister_netdevice)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wifi_pos_get_pasn_peer_max_num_per_vdev(void) {
    return (wifi_pos_get_pasn_peer_max_num_per_vdev)();
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_register_netdevice(struct net_device * __kf_p0) {
    return (wlan_cfg80211_register_netdevice)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_unregister_netdevice(struct net_device * __kf_p0) {
    (wlan_cfg80211_unregister_netdevice)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_connectivity_logging_stop(void) {
    (wlan_connectivity_logging_stop)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_cfg80211_extscan_callback(hdd_handle_t __kf_p0, const uint16_t __kf_p1, void * __kf_p2) {
    (wlan_hdd_cfg80211_extscan_callback)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_cfg80211_extscan_init(struct hdd_context * __kf_p0) {
    (wlan_hdd_cfg80211_extscan_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_dcc_register_for_dcc_stats_event(struct hdd_context * __kf_p0) {
    (wlan_hdd_dcc_register_for_dcc_stats_event)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_debugfs_unit_test_host_create(struct hdd_context * __kf_p0) {
    return (wlan_hdd_debugfs_unit_test_host_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_del_p2p_interface(struct hdd_context * __kf_p0) {
    (wlan_hdd_del_p2p_interface)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_get_default_pm_qos_cpu_latency(void) {
    return (wlan_hdd_get_default_pm_qos_cpu_latency)();
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_gpio_wakeup_deinit(struct hdd_context * __kf_p0) {
    return (wlan_hdd_gpio_wakeup_deinit)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_gpio_wakeup_init(struct hdd_context * __kf_p0) {
    return (wlan_hdd_gpio_wakeup_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_mod_fc_timer(struct hdd_adapter * __kf_p0, enum netif_action_type __kf_p1) {
    (wlan_hdd_mod_fc_timer)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_mpta_helper_enable(struct coex_config_params * __kf_p0, struct wlan_fwol_coex_config * __kf_p1) {
    return (wlan_hdd_mpta_helper_enable)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_nl_init(struct hdd_context * __kf_p0) {
    return (wlan_hdd_nl_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_register_afc_pld_cb(struct wlan_objmgr_psoc * __kf_p0) {
    (wlan_hdd_register_afc_pld_cb)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_register_btc_chain_mode_handler(struct wlan_objmgr_psoc * __kf_p0) {
    (wlan_hdd_register_btc_chain_mode_handler)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_set_lpc_powersave_disabled(struct hdd_context * __kf_p0, bool __kf_p1) {
    (wlan_hdd_set_lpc_powersave_disabled)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_start_connectivity_logging(struct hdd_context * __kf_p0) {
    (wlan_hdd_start_connectivity_logging)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_get_vdev_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_vdev_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_obj_lock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_obj_unlock(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_obj_unlock)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_vdev_list_peek_head(qdf_list_t * __kf_p0) {
    return (wlan_pdev_vdev_list_peek_head)(__kf_p0);
}

struct target_psoc_info * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_get_tgt_if_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_tgt_if_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_roam_debug_deinit(void) {
    (wlan_roam_debug_deinit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_roam_debug_init(void) {
    (wlan_roam_debug_init)();
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_next_vdev_of_pdev(qdf_list_t * __kf_p0, struct wlan_objmgr_vdev * __kf_p1) {
    return (wlan_vdev_get_next_vdev_of_pdev)(__kf_p0, __kf_p1);
}

struct vdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_ospriv(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_ospriv)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_mldaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_mldaddr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_set_max_peer_count(struct wlan_objmgr_vdev * __kf_p0, uint16_t __kf_p1) {
    (wlan_vdev_set_max_peer_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_set_mlo_external_sae_auth_conversion(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_set_mlo_external_sae_auth_conversion)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wma_d0_wow_is_supported(void) {
    return (wma_d0_wow_is_supported)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_t8_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU wlan_hdd_main | 256 static-inline wrappers | 0 asm helpers | tracepoints=false */
