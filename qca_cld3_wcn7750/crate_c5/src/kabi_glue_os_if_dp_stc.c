/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::os_if_dp_stc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_stc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"

struct in6_addr __kabi_wrap_qca_cld3_wcn7750_c5_nla_get_in6_addr(const struct nlattr * __kf_p0) {
    return (nla_get_in6_addr)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_put_in6_addr(struct sk_buff * __kf_p0, int __kf_p1, const struct in6_addr * __kf_p2) {
    return (nla_put_in6_addr)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU os_if_dp_stc | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
