/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_genl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/sock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"

int __kabi_wrap_rmnet_core___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_rmnet_core___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

struct net * __kabi_wrap_rmnet_core_genl_info_net(const struct genl_info * __kf_p0) {
    return (genl_info_net)(__kf_p0);
}

void __kabi_wrap_rmnet_core_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_rmnet_core_genlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (genlmsg_new)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_core_genlmsg_unicast(struct net * __kf_p0, struct sk_buff * __kf_p1, u32 __kf_p2) {
    return (genlmsg_unicast)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_rmnet_core_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_rmnet_core_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_hash_del(struct hlist_node * __kf_p0) {
    (hash_del)(__kf_p0);
}

/* TU rmnet_genl | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
