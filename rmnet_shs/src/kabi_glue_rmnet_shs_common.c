/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_shs::rmnet_shs_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"

void __kabi_wrap_rmnet_shs_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_list_add_rcu(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_list_del_rcu(struct list_head * __kf_p0) {
    (list_del_rcu)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_list_move(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_move)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_rmnet_shs_skb_frag_address(const skb_frag_t * __kf_p0) {
    return (skb_frag_address)(__kf_p0);
}

unsigned int __kabi_wrap_rmnet_shs_skb_frag_size(const skb_frag_t * __kf_p0) {
    return (skb_frag_size)(__kf_p0);
}

unsigned int __kabi_wrap_rmnet_shs_skb_headlen(const struct sk_buff * __kf_p0) {
    return (skb_headlen)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_t3_trace_rmnet_shs_high(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_high)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_rmnet_shs_t3_trace_rmnet_shs_low(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_low)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_rmnet_shs_t3_trace_rmnet_shs_wq_low(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_wq_low)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

/* TU rmnet_shs_common | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
