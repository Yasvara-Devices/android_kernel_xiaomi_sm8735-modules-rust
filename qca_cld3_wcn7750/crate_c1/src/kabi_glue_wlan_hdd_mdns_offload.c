/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_hdd_mdns_offload */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_vdev_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/fw_offload/inc/os_if_fwol.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_mdns_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_get_flag(const struct nlattr * __kf_p0) {
    return (nla_get_flag)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u16(const struct nlattr * __kf_p0) {
    return (nla_get_u16)(__kf_p0);
}

ssize_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_strscpy(char * __kf_p0, const struct nlattr * __kf_p1, size_t __kf_p2) {
    return (wlan_cfg80211_nla_strscpy)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_hdd_mdns_offload | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
