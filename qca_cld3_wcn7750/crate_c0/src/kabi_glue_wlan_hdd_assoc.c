/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_assoc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/src/csr/csr_inside_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_green_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ipa.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_power_save_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/txrx/ol_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_bcn_recv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_twt_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/crypto/inc/wlan_cfg80211_crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ftm_time_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/utf/inc/cm_utf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_bootup_marker.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_son.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c0___qdf_set_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0___qdf_trace_noop(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    (__qdf_trace_noop)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0___qdf_trace_noop_ret(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    return (__qdf_trace_noop_ret)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cdp_fc_vdev_unpause(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    (cdp_fc_vdev_unpause)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_register(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct ol_txrx_desc_type * __kf_p2) {
    return (cdp_peer_register)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_state_update(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, enum ol_txrx_peer_state __kf_p2) {
    return (cdp_peer_state_update)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_txrx_set_vdev_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum cdp_vdev_param_type __kf_p2, cdp_config_param_type __kf_p3) {
    return (cdp_txrx_set_vdev_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cm_utf_register_os_if_cb(void) {
    return (cm_utf_register_os_if_cb)();
}

mac_handle_t __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_mac_handle(struct hdd_adapter * __kf_p0) {
    return (hdd_adapter_get_mac_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_next_active_link_info(struct hdd_adapter * __kf_p0, struct wlan_hdd_link_info ** __kf_p1) {
    (hdd_adapter_get_next_active_link_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_get_tx_pipe(struct hdd_context * __kf_p0, struct wlan_hdd_link_info * __kf_p1, bool * __kf_p2) {
    return (hdd_ipa_get_tx_pipe)(__kf_p0, __kf_p1, __kf_p2);
}

struct csr_roam_profile * __kabi_wrap_qca_cld3_wcn7750_c0_hdd_roam_profile(struct wlan_hdd_link_info * __kf_p0) {
    return (hdd_roam_profile)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_peer_authorize_event(struct wlan_hdd_link_info * __kf_p0, uint8_t * __kf_p1) {
    (hdd_son_deliver_peer_authorize_event)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wext_send_event(struct net_device * __kf_p0, unsigned int __kf_p1, union iwreq_data * __kf_p2, const char * __kf_p3) {
    (hdd_wext_send_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_copy_macaddr(struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (qdf_copy_macaddr)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_broadcast(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_broadcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_equal(const struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    return (qdf_is_macaddr_equal)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_zero(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_zero)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_mem_zero(void * __kf_p0, uint32_t __kf_p1) {
    (qdf_mem_zero)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_sched_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    return (qdf_sched_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_lock_bh(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_bh)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_unlock_bh(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_zero_macaddr(struct qdf_mac_addr * __kf_p0) {
    (qdf_zero_macaddr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_is_sae_auth_addr_conversion_required(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_cm_is_sae_auth_addr_conversion_required)(__kf_p0);
}

struct qdf_mac_addr * __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roaming_get_peer_mld_addr(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_cm_roaming_get_peer_mld_addr)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_if_mgr_deliver_event(struct wlan_objmgr_vdev * __kf_p0, enum wlan_if_mgr_evt __kf_p1, struct if_mgr_event_data * __kf_p2) {
    return (ucfg_if_mgr_deliver_event)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_is_enabled(void) {
    return (ucfg_ipa_is_enabled)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_wlan_evt(struct wlan_objmgr_pdev * __kf_p0, qdf_netdev_t __kf_p1, uint8_t __kf_p2, uint8_t __kf_p3, enum wlan_ipa_wlan_event __kf_p4, const uint8_t * __kf_p5, bool __kf_p6) {
    return (ucfg_ipa_wlan_evt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_auto_bmps_timer_value(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_auto_bmps_timer_value)(__kf_p0, __kf_p1);
}

enum phy_ch_width __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ch_width_from_phymode(enum wlan_phymode __kf_p0) {
    return (ucfg_mlme_get_ch_width_from_phymode)(__kf_p0);
}

enum phy_ch_width __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_peer_ch_width(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_peer_ch_width)(__kf_p0, __kf_p1);
}

enum wlan_wds_mode __kabi_wrap_qca_cld3_wcn7750_c0_wlan_mlme_get_wds_mode(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_mlme_get_wds_mode)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_switch_in_progress)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_sap_go_move_before_sta(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_sap_go_move_before_sta)(__kf_p0);
}

/* TU wlan_hdd_assoc | 34 static-inline wrappers | 0 asm helpers | tracepoints=false */
