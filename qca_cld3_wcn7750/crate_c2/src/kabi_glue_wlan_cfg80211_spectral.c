/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_cfg80211_spectral */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/inc/wlan_spectral_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/spectral/inc/wlan_cfg80211_spectral.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/core/spectral_defs_i.h"

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_vendor_cmd_alloc_reply_skb(struct wiphy * __kf_p0, int __kf_p1) {
    return (cfg80211_vendor_cmd_alloc_reply_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_vendor_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_vendor_event)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_vendor_event_alloc(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, int __kf_p2, int __kf_p3, gfp_t __kf_p4) {
    return (cfg80211_vendor_event_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c2_nla_get_u32(const struct nlattr * __kf_p0) {
    return (nla_get_u32)(__kf_p0);
}

u8 __kabi_wrap_qca_cld3_wcn7750_c2_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_nla_put_flag(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_put_flag)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_nla_put_u16(struct sk_buff * __kf_p0, int __kf_p1, u16 __kf_p2) {
    return (nla_put_u16)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_nla_put_u8(struct sk_buff * __kf_p0, int __kf_p1, u8 __kf_p2) {
    return (nla_put_u8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_wlan_cfg80211_nla_parse(struct nlattr ** __kf_p0, int __kf_p1, const struct nlattr * __kf_p2, int __kf_p3, const struct nla_policy * __kf_p4) {
    return (wlan_cfg80211_nla_parse)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_wlan_cfg80211_nla_put_u64(struct sk_buff * __kf_p0, int __kf_p1, u64 __kf_p2) {
    return (wlan_cfg80211_nla_put_u64)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_wlan_cfg80211_qal_devcfg_send_response(qdf_nbuf_t __kf_p0) {
    return (wlan_cfg80211_qal_devcfg_send_response)(__kf_p0);
}

struct pdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_ospriv(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_ospriv)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_id)(__kf_p0);
}

/* TU wlan_cfg80211_spectral | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
