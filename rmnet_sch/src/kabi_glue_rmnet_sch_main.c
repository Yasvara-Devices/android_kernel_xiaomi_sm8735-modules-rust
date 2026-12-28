/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_sch::rmnet_sch_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rtnetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/pkt_sched.h"

struct sk_buff * __kabi_wrap_rmnet_sch___qdisc_dequeue_head(struct qdisc_skb_head * __kf_p0) {
    return (__qdisc_dequeue_head)(__kf_p0);
}

void __kabi_wrap_rmnet_sch___qdisc_enqueue_tail(struct sk_buff * __kf_p0, struct qdisc_skb_head * __kf_p1) {
    (__qdisc_enqueue_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_sch_kfree_skb_list(struct sk_buff * __kf_p0) {
    (kfree_skb_list)(__kf_p0);
}

struct net_device * __kabi_wrap_rmnet_sch_qdisc_dev(const struct Qdisc * __kf_p0) {
    return (qdisc_dev)(__kf_p0);
}

int __kabi_wrap_rmnet_sch_qdisc_drop(struct sk_buff * __kf_p0, struct Qdisc * __kf_p1, struct sk_buff ** __kf_p2) {
    return (qdisc_drop)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned int __kabi_wrap_rmnet_sch_qdisc_pkt_len(const struct sk_buff * __kf_p0) {
    return (qdisc_pkt_len)(__kf_p0);
}

void __kabi_wrap_rmnet_sch_qdisc_update_stats_at_dequeue(struct Qdisc * __kf_p0, struct sk_buff * __kf_p1) {
    (qdisc_update_stats_at_dequeue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_sch_qdisc_update_stats_at_enqueue(struct Qdisc * __kf_p0, unsigned int __kf_p1) {
    (qdisc_update_stats_at_enqueue)(__kf_p0, __kf_p1);
}

/* TU rmnet_sch_main | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
