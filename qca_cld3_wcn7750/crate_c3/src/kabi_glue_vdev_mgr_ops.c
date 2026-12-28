/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::vdev_mgr_ops */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mgr_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_pdev_mlme.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_tgt_if_tx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_vdev_mgr_interface.h"

void __kabi_wrap_qca_cld3_wcn7750_c3___qdf_trace_noop(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    (__qdf_trace_noop)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_mlo_ap_get_vdev_list_no_flag(struct wlan_objmgr_vdev * __kf_p0, uint16_t * __kf_p1, struct wlan_objmgr_vdev ** __kf_p2) {
    (mlo_ap_get_vdev_list_no_flag)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_tgt_dfs_is_stadfs_enabled(struct wlan_objmgr_pdev * __kf_p0) {
    return (tgt_dfs_is_stadfs_enabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_free_cache_entry(struct scan_cache_entry * __kf_p0) {
    (util_scan_free_cache_entry)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_utils_dfs_agile_sm_deliver_evt(struct wlan_objmgr_pdev * __kf_p0, enum dfs_agile_sm_evt __kf_p1) {
    (utils_dfs_agile_sm_deliver_evt)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_utils_is_dfs_chan_for_freq(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (utils_is_dfs_chan_for_freq)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_vdev_mgr_fetch_ratecode(struct vdev_mlme_obj * __kf_p0) {
    return (vdev_mgr_fetch_ratecode)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlo_get_pdev_hw_link_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_mlo_get_pdev_hw_link_id)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_objmgr_pdev_get_pdev_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_objmgr_pdev_get_pdev_id)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_get_max_vdev_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_max_vdev_count)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_nif_feat_cap_get(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_pdev_nif_feat_cap_get)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_reg_is_49ghz_freq(qdf_freq_t __kf_p0) {
    return (wlan_reg_is_49ghz_freq)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_id)(__kf_p0);
}

struct wlan_objmgr_pdev * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_pdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_pdev)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_cap_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_cap_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_feat_ext2_cap_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_feat_ext2_cap_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_feat_ext_cap_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_feat_ext_cap_get)(__kf_p0, __kf_p1);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_bss_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_bss_chan)(__kf_p0);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_des_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_des_chan)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_macaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_macaddr)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_mldaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_mldaddr)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_opmode)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_ssid(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (wlan_vdev_mlme_get_ssid)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_mlo_bridge_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_bridge_vdev)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_switch_in_progress)(__kf_p0);
}

/* TU vdev_mgr_ops | 26 static-inline wrappers | 0 asm helpers | tracepoints=false */
