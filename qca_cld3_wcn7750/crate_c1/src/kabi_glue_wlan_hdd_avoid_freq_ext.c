/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_hdd_avoid_freq_ext */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_psoc_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_avoid_freq_ext.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/inc/wlan_dcs_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_noop(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    (__qdf_trace_noop)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_noop_ret(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    return (__qdf_trace_noop_ret)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

s32 __kabi_wrap_qca_cld3_wcn7750_c1_nla_get_s32(const struct nlattr * __kf_p0) {
    return (nla_get_s32)(__kf_p0);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u32(const struct nlattr * __kf_p0) {
    return (nla_get_u32)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c1_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

struct nlattr * __kabi_wrap_qca_cld3_wcn7750_c1_nla_next(const struct nlattr * __kf_p0, int * __kf_p1) {
    return (nla_next)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_ok(const struct nlattr * __kf_p0, int __kf_p1) {
    return (nla_ok)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_zero(void * __kf_p0, uint32_t __kf_p1) {
    (qdf_mem_zero)(__kf_p0, __kf_p1);
}

struct device * __kabi_wrap_qca_cld3_wcn7750_c1_wiphy_dev(struct wiphy * __kf_p0) {
    return (wiphy_dev)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_wiphy_priv(struct wiphy * __kf_p0) {
    return (wiphy_priv)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_parse(struct nlattr ** __kf_p0, int __kf_p1, const struct nlattr * __kf_p2, int __kf_p3, const struct nla_policy * __kf_p4) {
    return (wlan_cfg80211_nla_parse)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_objmgr_pdev_get_pdev_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_objmgr_pdev_get_pdev_id)(__kf_p0);
}

/* TU wlan_hdd_avoid_freq_ext | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
