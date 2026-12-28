/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cnss2::genl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/err.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/netlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/genetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/genl.h"

void __kabi_wrap_cnss2_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cnss2_genlmsg_multicast(const struct genl_family * __kf_p0, struct sk_buff * __kf_p1, u32 __kf_p2, unsigned int __kf_p3, gfp_t __kf_p4) {
    return (genlmsg_multicast)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct sk_buff * __kabi_wrap_cnss2_genlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (genlmsg_new)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cnss2_nla_get_flag(const struct nlattr * __kf_p0) {
    return (nla_get_flag)(__kf_p0);
}

s32 __kabi_wrap_cnss2_nla_get_s32(const struct nlattr * __kf_p0) {
    return (nla_get_s32)(__kf_p0);
}

u8 __kabi_wrap_cnss2_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

int __kabi_wrap_cnss2_nla_put_flag(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_put_flag)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cnss2_nla_put_s32(struct sk_buff * __kf_p0, int __kf_p1, s32 __kf_p2) {
    return (nla_put_s32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_cnss2_nla_put_string(struct sk_buff * __kf_p0, int __kf_p1, const char * __kf_p2) {
    return (nla_put_string)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_cnss2_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_cnss2_nla_put_u8(struct sk_buff * __kf_p0, int __kf_p1, u8 __kf_p2) {
    return (nla_put_u8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_cnss2_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

void __kabi_wrap_cnss2_nlmsg_free(struct sk_buff * __kf_p0) {
    (nlmsg_free)(__kf_p0);
}

/* TU genl | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
