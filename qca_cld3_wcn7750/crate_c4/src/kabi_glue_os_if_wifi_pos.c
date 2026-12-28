/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::os_if_wifi_pos */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/nlink/inc/wlan_nlink_srv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/ptt/inc/wlan_ptt_sock_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wifi_pos/inc/os_if_wifi_pos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_def.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/genetlink.h"

void __kabi_wrap_qca_cld3_wcn7750_c4_cfg80211_vendor_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_vendor_event)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c4_cfg80211_vendor_event_alloc(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, int __kf_p2, int __kf_p3, gfp_t __kf_p4) {
    return (cfg80211_vendor_event_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c4_nla_get_u32(const struct nlattr * __kf_p0) {
    return (nla_get_u32)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_nla_nest_end(struct sk_buff * __kf_p0, struct nlattr * __kf_p1) {
    return (nla_nest_end)(__kf_p0, __kf_p1);
}

struct nlattr * __kabi_wrap_qca_cld3_wcn7750_c4_nla_nest_start(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_nest_start)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_nla_put_flag(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_put_flag)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_nla_put_u16(struct sk_buff * __kf_p0, int __kf_p1, u16 __kf_p2) {
    return (nla_put_u16)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_nla_put_u8(struct sk_buff * __kf_p0, int __kf_p1, u8 __kf_p2) {
    return (nla_put_u8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

struct vdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_ospriv(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_ospriv)(__kf_p0);
}

/* TU os_if_wifi_pos | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
