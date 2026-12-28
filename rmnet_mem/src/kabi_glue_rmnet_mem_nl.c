/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_mem::rmnet_mem_nl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem_priv.h"

void __kabi_wrap_rmnet_mem_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_rmnet_mem_genlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (genlmsg_new)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_mem_genlmsg_reply(struct sk_buff * __kf_p0, struct genl_info * __kf_p1) {
    return (genlmsg_reply)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_mem_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU rmnet_mem_nl | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
