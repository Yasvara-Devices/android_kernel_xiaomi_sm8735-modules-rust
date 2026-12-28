/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_hostapd */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/wireless.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/qc_sap_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd_wext.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_green_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_softap_tx_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mmc/sdio_func.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_regulatory.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/dispatcher/inc/wlan_action_oui_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/ftm_time_sync/dispatcher/inc/ftm_time_sync_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_twt_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_bootup_marker.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_medium_assess.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/spatial_reuse/dispatcher/inc/spatial_reuse_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_son.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_mcc_quota.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_wds.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_pre_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_pre_cac_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ll_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_priv_objs.h"

void __kabi_wrap_qca_cld3_wcn7750_c0_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

struct mac_context * __kabi_wrap_qca_cld3_wcn7750_c0_MAC_CONTEXT(mac_handle_t __kf_p0) {
    return (MAC_CONTEXT)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_atomic_dec_and_test(atomic_t * __kf_p0) {
    return (atomic_dec_and_test)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_cdp_hl_fc_set_td_limit(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (cdp_hl_fc_set_td_limit)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_host_diag_log_work(qdf_wake_lock_t * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (cds_host_diag_log_work)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_del_sta(struct wireless_dev * __kf_p0, const u8 * __kf_p1, gfp_t __kf_p2) {
    (cfg80211_del_sta)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_dev_setup_destructor(struct net_device * __kf_p0) {
    (hdd_dev_setup_destructor)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_mlo_is_last_sta_info(struct hdd_sta_info_obj * __kf_p0, struct hdd_station_info * __kf_p1) {
    return (hdd_mlo_is_last_sta_info)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_place_marker(struct hdd_adapter * __kf_p0, const char * __kf_p1, uint8_t * __kf_p2) {
    (hdd_place_marker)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_hl_netdev_fc_timer(struct hdd_adapter * __kf_p0, void (*__kf_p1)(void *)) {
    (hdd_register_hl_netdev_fc_timer)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_tx_flow_control(struct hdd_adapter * __kf_p0, void (*__kf_p1)(void *), void (*__kf_p2)(void *, _Bool), _Bool (*__kf_p3)(void *)) {
    (hdd_register_tx_flow_control)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_send_peer_status_ind_to_app(struct qdf_mac_addr * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint8_t __kf_p3, struct oem_channel_info * __kf_p4, enum QDF_OPMODE __kf_p5) {
    (hdd_send_peer_status_ind_to_app)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_set_mld_address(struct hdd_adapter * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (hdd_set_mld_address)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_hdd_softap_ind_l2_update(struct hdd_adapter * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    return (hdd_softap_ind_l2_update)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_softap_tx_resume_cb(void * __kf_p0, bool __kf_p1) {
    (hdd_softap_tx_resume_cb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_softap_tx_resume_timer_expired_handler(void * __kf_p0) {
    (hdd_softap_tx_resume_timer_expired_handler)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_acs_complete_event(struct hdd_adapter * __kf_p0) {
    return (hdd_son_deliver_acs_complete_event)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_assoc_disassoc_event(struct hdd_adapter * __kf_p0, struct qdf_mac_addr __kf_p1, uint32_t __kf_p2, enum assoc_disassoc_event __kf_p3) {
    return (hdd_son_deliver_assoc_disassoc_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_cac_status_event(struct hdd_adapter * __kf_p0, qdf_freq_t __kf_p1, bool __kf_p2) {
    return (hdd_son_deliver_cac_status_event)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_chan_change_event(struct hdd_adapter * __kf_p0, qdf_freq_t __kf_p1) {
    return (hdd_son_deliver_chan_change_event)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_flow_control_is_pause(void * __kf_p0) {
    return (hdd_tx_flow_control_is_pause)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_resume_timer_expired_handler(void * __kf_p0) {
    (hdd_tx_resume_timer_expired_handler)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wds_config_dp_repeater_mode(struct wlan_objmgr_vdev * __kf_p0) {
    (hdd_wds_config_dp_repeater_mode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wiphy_lock(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1) {
    (hdd_wiphy_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wiphy_unlock(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1) {
    (hdd_wiphy_unlock)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_ieee80211_frequency_to_channel(int __kf_p0) {
    return (ieee80211_frequency_to_channel)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_inc(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_inc)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_inc_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_inc_return)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_init(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_set_bit)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_log_timestamp(void) {
    return (qdf_get_log_timestamp)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_group(struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_group)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_cmp(const char * __kf_p0, const char * __kf_p1) {
    return (qdf_str_cmp)(__kf_p0, __kf_p1);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_len(const char * __kf_p0) {
    return (qdf_str_len)(__kf_p0);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_ticks(void) {
    return (qdf_system_ticks)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_time_after(qdf_time_t __kf_p0, qdf_time_t __kf_p1) {
    return (qdf_system_time_after)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

raw_spinlock_t * __kabi_wrap_qca_cld3_wcn7750_c0_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ftm_time_sync_update_bss_state(struct wlan_objmgr_vdev * __kf_p0, enum ftm_time_sync_bss_state __kf_p1) {
    (ucfg_ftm_time_sync_update_bss_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_cleanup_dev_iface(struct wlan_objmgr_pdev * __kf_p0, qdf_netdev_t __kf_p1, uint8_t __kf_p2) {
    (ucfg_ipa_cleanup_dev_iface)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_dfs_cac_tx(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    (ucfg_ipa_set_dfs_cac_tx)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_disconnect_ap(struct wlan_objmgr_pdev * __kf_p0, qdf_netdev_t __kf_p1) {
    return (ucfg_ipa_uc_disconnect_ap)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_chn_switch_bcn_count(struct wlan_objmgr_psoc * __kf_p0, int * __kf_p1) {
    return (ucfg_mlme_get_sap_chn_switch_bcn_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_inactivity_override(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    (ucfg_mlme_get_sap_inactivity_override)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sr_enable_modes(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    (ucfg_mlme_get_sr_enable_modes)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wds_mode(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_get_wds_mode)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_6g_sap_fd_enabled(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_is_6g_sap_fd_enabled)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_peer_get_assoc_rsp_ies(struct wlan_objmgr_peer * __kf_p0, const uint8_t ** __kf_p1, size_t * __kf_p2) {
    return (ucfg_mlme_peer_get_assoc_rsp_ies)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_ch_switch_notify(struct net_device * __kf_p0, struct cfg80211_chan_def * __kf_p1, unsigned int __kf_p2, uint16_t __kf_p3) {
    (wlan_cfg80211_ch_switch_notify)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_ch_switch_started_notify(struct net_device * __kf_p0, struct cfg80211_chan_def * __kf_p1, unsigned int __kf_p2, uint8_t __kf_p3, bool __kf_p4, uint16_t __kf_p5) {
    (wlan_cfg80211_ch_switch_started_notify)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_set_tx_flow_info(void) {
    (wlan_hdd_set_tx_flow_info)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_feat_ext_cap_set(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_feat_ext_cap_set)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_hostapd | 57 static-inline wrappers | 0 asm helpers | tracepoints=false */
