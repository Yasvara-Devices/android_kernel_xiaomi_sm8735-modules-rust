/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::os_if_ll_sap */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/mlme/sap/ll_sap/inc/os_if_ll_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_public_structs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"

void __kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_vendor_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_vendor_event)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_vendor_event_alloc(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, int __kf_p2, int __kf_p3, gfp_t __kf_p4) {
    return (cfg80211_vendor_event_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_nla_put_u8(struct sk_buff * __kf_p0, int __kf_p1, u8 __kf_p2) {
    return (nla_put_u8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

struct vdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_ospriv(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_ospriv)(__kf_p0);
}

/* TU os_if_ll_sap | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
