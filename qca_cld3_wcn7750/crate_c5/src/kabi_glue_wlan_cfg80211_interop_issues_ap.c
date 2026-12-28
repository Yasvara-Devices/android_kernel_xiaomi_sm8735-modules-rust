/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_cfg80211_interop_issues_ap */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/interop_issues_ap/dispatcher/inc/wlan_interop_issues_ap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/interop_issues_ap/inc/wlan_cfg80211_interop_issues_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_psoc_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"

void * __kabi_wrap_qca_cld3_wcn7750_c5_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c5_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c5_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

struct nlattr * __kabi_wrap_qca_cld3_wcn7750_c5_nla_next(const struct nlattr * __kf_p0, int * __kf_p1) {
    return (nla_next)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_ok(const struct nlattr * __kf_p0, int __kf_p1) {
    return (nla_ok)(__kf_p0, __kf_p1);
}

struct device * __kabi_wrap_qca_cld3_wcn7750_c5_wiphy_dev(struct wiphy * __kf_p0) {
    return (wiphy_dev)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg80211_nla_parse(struct nlattr ** __kf_p0, int __kf_p1, const struct nlattr * __kf_p2, int __kf_p3, const struct nla_policy * __kf_p4) {
    return (wlan_cfg80211_nla_parse)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct pdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_get_ospriv(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_ospriv)(__kf_p0);
}

/* TU wlan_cfg80211_interop_issues_ap | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
