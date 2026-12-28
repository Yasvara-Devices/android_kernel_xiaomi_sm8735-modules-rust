/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_wlan::rmnet_wlan_genl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/genetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_connection.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_fragment.h"

void * __kabi_wrap_rmnet_wlan__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct net * __kabi_wrap_rmnet_wlan_genl_info_net(const struct genl_info * __kf_p0) {
    return (genl_info_net)(__kf_p0);
}

int __kabi_wrap_rmnet_wlan_genlmsg_reply(struct sk_buff * __kf_p0, struct genl_info * __kf_p1) {
    return (genlmsg_reply)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_rmnet_wlan_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

__be16 __kabi_wrap_rmnet_wlan_nla_get_be16(const struct nlattr * __kf_p0) {
    return (nla_get_be16)(__kf_p0);
}

u8 __kabi_wrap_rmnet_wlan_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

u16 __kabi_wrap_rmnet_wlan_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

struct nlattr * __kabi_wrap_rmnet_wlan_nla_next(const struct nlattr * __kf_p0, int * __kf_p1) {
    return (nla_next)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_wlan_nla_ok(const struct nlattr * __kf_p0, int __kf_p1) {
    return (nla_ok)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_wlan_t1_nla_parse_nested(struct nlattr * *__kf_p0, int __kf_p1, const struct nlattr * __kf_p2, const struct nla_policy * __kf_p3, struct netlink_ext_ack * __kf_p4) {
    return (nla_parse_nested)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU rmnet_wlan_genl | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
