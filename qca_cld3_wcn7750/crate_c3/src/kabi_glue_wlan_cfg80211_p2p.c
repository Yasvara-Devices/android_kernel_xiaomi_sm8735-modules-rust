/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cfg80211_p2p */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_public_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/p2p/inc/wlan_cfg80211_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/inc/osif_vdev_mgr_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_mgmt_tx_status(struct wireless_dev * __kf_p0, u64 __kf_p1, const u8 * __kf_p2, size_t __kf_p3, bool __kf_p4, gfp_t __kf_p5) {
    (cfg80211_mgmt_tx_status)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_rx_mgmt(struct wireless_dev * __kf_p0, int __kf_p1, int __kf_p2, const u8 * __kf_p3, size_t __kf_p4, u32 __kf_p5) {
    return (cfg80211_rx_mgmt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c3_nla_get_u32(const struct nlattr * __kf_p0) {
    return (nla_get_u32)(__kf_p0);
}

u8 __kabi_wrap_qca_cld3_wcn7750_c3_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_get_p2p_gc_keep_awake_during_noa(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_get_p2p_gc_keep_awake_during_noa)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_get_p2p_go_cancel_one_shot_noa(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_get_p2p_go_cancel_one_shot_noa)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_set_p2p_gc_keep_awake_during_noa(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_p2p_gc_keep_awake_during_noa)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_set_p2p_go_cancel_one_shot_noa(struct wlan_objmgr_psoc * __kf_p0, bool __kf_p1) {
    return (ucfg_mlme_set_p2p_go_cancel_one_shot_noa)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_ucfg_p2p_is_fw_cancel_one_shot_noa_supported(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_p2p_is_fw_cancel_one_shot_noa_supported)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_wlan_cfg80211_nla_parse(struct nlattr ** __kf_p0, int __kf_p1, const struct nlattr * __kf_p2, int __kf_p3, const struct nla_policy * __kf_p4) {
    return (wlan_cfg80211_nla_parse)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU wlan_cfg80211_p2p | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
