/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_shs::rmnet_shs_wq_genl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq_genl.h"

struct net * __kabi_wrap_rmnet_shs_genl_info_net(const struct genl_info * __kf_p0) {
    return (genl_info_net)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_shs_genlmsg_multicast(const struct genl_family * __kf_p0, struct sk_buff * __kf_p1, u32 __kf_p2, unsigned int __kf_p3, gfp_t __kf_p4) {
    return (genlmsg_multicast)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct sk_buff * __kabi_wrap_rmnet_shs_genlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (genlmsg_new)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_shs_genlmsg_unicast(struct net * __kf_p0, struct sk_buff * __kf_p1, u32 __kf_p2) {
    return (genlmsg_unicast)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_rmnet_shs_hweight_long(unsigned long __kf_p0) {
    return (hweight_long)(__kf_p0);
}

int __kabi_wrap_rmnet_shs_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_shs_t7_trace_rmnet_shs_wq_high(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_wq_high)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

/* TU rmnet_shs_wq_genl | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
