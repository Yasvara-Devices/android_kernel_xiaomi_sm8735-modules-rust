/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_ptt_sock_svc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/nlink/inc/wlan_nlink_srv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/ptt/inc/wlan_ptt_sock_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"

__u16 __kabi_wrap_qca_cld3_wcn7750_c1___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1_dev_alloc_skb(unsigned int __kf_p0) {
    return (dev_alloc_skb)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_data(const struct nlmsghdr * __kf_p0) {
    return (nlmsg_data)(__kf_p0);
}

struct nlmsghdr * __kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_put(struct sk_buff * __kf_p0, u32 __kf_p1, u32 __kf_p2, int __kf_p3, int __kf_p4, int __kf_p5) {
    return (nlmsg_put)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

/* TU wlan_ptt_sock_svc | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
