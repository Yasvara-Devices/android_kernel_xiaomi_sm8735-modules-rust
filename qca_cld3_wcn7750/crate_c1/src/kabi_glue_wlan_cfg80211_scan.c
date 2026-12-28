/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_cfg80211_scan */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/scan/inc/wlan_cfg80211_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_ucfg_api.h"

struct cfg80211_bss * __kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_get_bss(struct wiphy * __kf_p0, struct ieee80211_channel * __kf_p1, const u8 * __kf_p2, const u8 * __kf_p3, size_t __kf_p4, enum ieee80211_bss_type __kf_p5, enum ieee80211_privacy __kf_p6) {
    return (cfg80211_get_bss)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

u64 __kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u64(const struct nlattr * __kf_p0) {
    return (nla_get_u64)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_put_s8(struct sk_buff * __kf_p0, int __kf_p1, s8 __kf_p2) {
    return (nla_put_s8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u64_64bit(struct sk_buff * __kf_p0, int __kf_p1, u64 __kf_p2, int __kf_p3) {
    return (nla_put_u64_64bit)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_dec(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_dec)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_cancel(struct scan_cancel_request * __kf_p0) {
    return (ucfg_scan_cancel)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_cfg_honour_nl_scan_policy_flags(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_scan_cfg_honour_nl_scan_policy_flags)(__kf_p0);
}

wlan_scan_id __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_get_scan_id(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_scan_get_scan_id)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_init_default_params(struct wlan_objmgr_vdev * __kf_p0, struct scan_start_request * __kf_p1) {
    return (ucfg_scan_init_default_params)(__kf_p0, __kf_p1);
}

wlan_scan_requester __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_register_requester(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1, void (*__kf_p2)(struct wlan_objmgr_vdev *, struct scan_event *, void *), void * __kf_p3) {
    return (ucfg_scan_register_requester)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_start(struct scan_start_request * __kf_p0) {
    return (ucfg_scan_start)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_unregister_requester(struct wlan_objmgr_psoc * __kf_p0, wlan_scan_requester __kf_p1) {
    (ucfg_scan_unregister_requester)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wiphy_ext_feature_set(struct wiphy * __kf_p0, enum nl80211_ext_feature_index __kf_p1) {
    (wiphy_ext_feature_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_put_u64(struct sk_buff * __kf_p0, int __kf_p1, u64 __kf_p2) {
    return (wlan_cfg80211_nla_put_u64)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_get_cached_scan_report_fw_cap(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_scan_get_cached_scan_report_fw_cap)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_request_cached_scan_report(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_scan_request_cached_scan_report)(__kf_p0);
}

/* TU wlan_cfg80211_scan | 16 static-inline wrappers | 0 asm helpers | tracepoints=false */
