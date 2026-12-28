/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::osif_cm_connect_rsp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/nl80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/src/osif_cm_rsp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/inc/osif_cm_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/scan/inc/wlan_cfg80211_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_connect_bss(struct net_device * __kf_p0, const u8 * __kf_p1, struct cfg80211_bss * __kf_p2, const u8 * __kf_p3, size_t __kf_p4, const u8 * __kf_p5, size_t __kf_p6, int __kf_p7, gfp_t __kf_p8, enum nl80211_timeout_reason __kf_p9) {
    (cfg80211_connect_bss)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_connect_timeout(struct net_device * __kf_p0, const u8 * __kf_p1, const u8 * __kf_p2, size_t __kf_p3, gfp_t __kf_p4, enum nl80211_timeout_reason __kf_p5) {
    (cfg80211_connect_timeout)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

struct ieee80211_channel * __kabi_wrap_qca_cld3_wcn7750_c1_ieee80211_get_channel(struct wiphy * __kf_p0, int __kf_p1) {
    return (ieee80211_get_channel)(__kf_p0, __kf_p1);
}

/* TU osif_cm_connect_rsp | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
