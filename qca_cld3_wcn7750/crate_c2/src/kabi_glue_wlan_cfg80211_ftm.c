/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_cfg80211_ftm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/ftm/inc/wlan_cfg80211_ftm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ftm/dispatcher/inc/wlan_ftm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_testmode_alloc_event_skb(struct wiphy * __kf_p0, int __kf_p1, gfp_t __kf_p2) {
    return (cfg80211_testmode_alloc_event_skb)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_testmode_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_testmode_event)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c2_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c2_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

/* TU wlan_cfg80211_ftm | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
