/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::wma_dev_if */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_pasn_peer_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_ocb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_legacy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_nan_datapath.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_pasn_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_he.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/ocb/dispatcher/inc/wlan_ocb_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_twt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mgr_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/coex/dispatcher/inc/wlan_coex_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_vdev_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/inc/wlan_dcs_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dcs/inc/target_if_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/son/dispatcher/inc/son_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c6___qdf_trace_noop_ret(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    return (__qdf_trace_noop_ret)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_get_peer_unmap_conf_support(ol_txrx_soc_handle __kf_p0) {
    return (cdp_cfg_get_peer_unmap_conf_support)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_vdev_rx_set_intrabss_fwd(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    (cdp_cfg_vdev_rx_set_intrabss_fwd)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_data_tx_cb_set(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void (*__kf_p2)(void *, struct sk_buff *, int), void * __kf_p3) {
    (cdp_data_tx_cb_set)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_fc_vdev_pause(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    (cdp_fc_vdev_pause)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_fc_vdev_unpause(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    (cdp_fc_vdev_unpause)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cdp_find_peer_exist(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_find_peer_exist)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cdp_find_peer_exist_on_vdev(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_find_peer_exist_on_vdev)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_cdp_get_vdev_mac_addr(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_get_vdev_mac_addr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_add_last_real_peer(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (cdp_peer_add_last_real_peer)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_copy_mac_addr_raw(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    (cdp_peer_copy_mac_addr_raw)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_create(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_peer_create)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_delete(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, uint32_t __kf_p3) {
    (cdp_peer_delete)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_delete_sync(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, QDF_STATUS (*__kf_p3)(unsigned char, unsigned int, unsigned short *), uint32_t __kf_p4) {
    (cdp_peer_delete_sync)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_detach_force_delete(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    (cdp_peer_detach_force_delete)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_set_peer_as_tdls(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, bool __kf_p3) {
    (cdp_peer_set_peer_as_tdls)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_setup(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, struct cdp_peer_setup_info * __kf_p3) {
    return (cdp_peer_setup)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_state_get(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, bool __kf_p3) {
    return (cdp_peer_state_get)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_state_update(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, enum ol_txrx_peer_state __kf_p2) {
    return (cdp_peer_state_update)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_teardown(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    (cdp_peer_teardown)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_get_pdev_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum cdp_pdev_param_type __kf_p2, cdp_config_param_type * __kf_p3) {
    return (cdp_txrx_get_pdev_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_set_peer_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, enum cdp_peer_param_type __kf_p3, cdp_config_param_type __kf_p4) {
    return (cdp_txrx_set_peer_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_update_mac_id(void * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (cdp_update_mac_id)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_vdev_detach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (cdp_vdev_detach)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cds_is_driver_unloading(void) {
    return (cds_is_driver_unloading)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_is_cdp_peer_detach_force_delete_supported(ol_txrx_soc_handle __kf_p0) {
    return (is_cdp_peer_detach_force_delete_supported)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_dec_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_return)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_broadcast(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_broadcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_equal(const struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    return (qdf_is_macaddr_equal)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_group(struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_group)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_start(qdf_timer_t * __kf_p0, int __kf_p1) {
    (qdf_timer_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_target_pdev_set_wmi_handle(struct target_pdev_info * __kf_p0, struct wmi_unified * __kf_p1) {
    (target_pdev_set_wmi_handle)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_mlme_get_connection_roaming_ini_present(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_connection_roaming_ini_present)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_ocb_config_channel(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_ocb_config_channel)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_utils_is_dfs_chan_for_freq(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (utils_is_dfs_chan_for_freq)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_wlan_objmgr_pdev_get_pdev_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_objmgr_pdev_get_pdev_id)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_macaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_macaddr)(__kf_p0);
}

enum wlan_peer_type __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_peer_type(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_peer_type)(__kf_p0);
}

enum wlan_phymode __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_phymode(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_phymode)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_vdev(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_vdev)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_flag_ext_set(struct wlan_objmgr_peer * __kf_p0, uint32_t __kf_p1) {
    (wlan_peer_mlme_flag_ext_set)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_get_mldaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_get_mldaddr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_is_assoc_peer(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_is_assoc_peer)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_set_assoc_peer(struct wlan_objmgr_peer * __kf_p0, bool __kf_p1) {
    (wlan_peer_mlme_set_assoc_peer)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_set_mldaddr(struct wlan_objmgr_peer * __kf_p0, uint8_t * __kf_p1) {
    (wlan_peer_mlme_set_mldaddr)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_nif_fw_ext_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_fw_ext_cap_get)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_wlan_son_deliver_vdev_stop(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_son_deliver_vdev_stop)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_is_mlo_ap(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_ap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_is_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_switch_in_progress)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wma_is_eht_phymode_supported(enum wlan_phymode __kf_p0) {
    return (wma_is_eht_phymode_supported)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_clear_pause_bit(uint8_t __kf_p0, wmi_tx_pause_type __kf_p1) {
    (wma_vdev_clear_pause_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_set_pause_bit(uint8_t __kf_p0, wmi_tx_pause_type __kf_p1) {
    (wma_vdev_set_pause_bit)(__kf_p0, __kf_p1);
}

/* TU wma_dev_if | 53 static-inline wrappers | 0 asm helpers | tracepoints=false */
