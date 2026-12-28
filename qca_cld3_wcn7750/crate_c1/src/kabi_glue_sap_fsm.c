/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::sap_fsm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_ieee80211_common_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_pre_cac_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/scan/inc/wlan_cfg80211_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_dnw_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_public_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/inc/wlan_if_mgr_ucfg_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_target_psoc_get_sap_coex_fixed_chan_cap(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_sap_coex_fixed_chan_cap)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_handle_bss_start(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    return (wlan_dnw_handle_bss_start)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_handle_bss_stop(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    return (wlan_dnw_handle_bss_stop)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_handle_radar_found(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    return (wlan_dnw_handle_radar_found)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_set_info(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4, bool __kf_p5, QDF_STATUS (*__kf_p6)(void *, enum phy_ch_width, enum phy_ch_width, enum wlan_dnw_request), void * __kf_p7) {
    return (wlan_dnw_set_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_mlme_is_assoc_peer(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_is_assoc_peer)(__kf_p0);
}

struct target_psoc_info * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_tgt_if_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_tgt_if_handle)(__kf_p0);
}

/* TU sap_fsm | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
