/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::osif_twt_ext_rsp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/twt/inc/osif_twt_ext_req.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/twt/inc/osif_twt_rsp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/twt/inc/osif_twt_ext_rsp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_cfg80211_vendor_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_vendor_event)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c5_cfg80211_vendor_event_alloc(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, int __kf_p2, int __kf_p3, gfp_t __kf_p4) {
    return (cfg80211_vendor_event_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_put_u16(struct sk_buff * __kf_p0, int __kf_p1, u16 __kf_p2) {
    return (nla_put_u16)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU osif_twt_ext_rsp | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
