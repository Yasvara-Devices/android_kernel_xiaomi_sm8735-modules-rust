/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_perf::rmnet_perf_tcp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/hashtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/inet_hashtables.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/inet6_hashtables.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/tcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/perf/rmnet_perf_tcp.h"

void __kabi_wrap_rmnet_perf_INIT_HLIST_NODE(struct hlist_node * __kf_p0) {
    (INIT_HLIST_NODE)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_perf___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

int __kabi_wrap_rmnet_perf___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_rmnet_perf___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void __kabi_wrap_rmnet_perf___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_perf_before(__u32 __kf_p0, __u32 __kf_p1) {
    return (before)(__kf_p0, __kf_p1);
}

struct net * __kabi_wrap_rmnet_perf_dev_net(const struct net_device * __kf_p0) {
    return (dev_net)(__kf_p0);
}

u32 __kabi_wrap_rmnet_perf_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_rmnet_perf_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_hash_del_rcu(struct hlist_node * __kf_p0) {
    (hash_del_rcu)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_hlist_add_head_rcu(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_inet_csk_schedule_ack(struct sock * __kf_p0) {
    (inet_csk_schedule_ack)(__kf_p0);
}

struct sock * __kabi_wrap_rmnet_perf_inet_lookup_established(struct net * __kf_p0, const __be32 __kf_p1, const __be16 __kf_p2, const __be32 __kf_p3, const __be16 __kf_p4, const int __kf_p5) {
    return (inet_lookup_established)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_rmnet_perf_ipv6_addr_cmp(const struct in6_addr * __kf_p0, const struct in6_addr * __kf_p1) {
    return (ipv6_addr_cmp)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_rmnet_perf_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_rcu_read_lock(void) {
    (rcu_read_lock)();
}

void __kabi_wrap_rmnet_perf_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

bool __kabi_wrap_rmnet_perf_schedule_delayed_work(struct delayed_work * __kf_p0, unsigned long __kf_p1) {
    return (schedule_delayed_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_perf_sk_fullsock(const struct sock * __kf_p0) {
    return (sk_fullsock)(__kf_p0);
}

bool __kabi_wrap_rmnet_perf_sk_unhashed(const struct sock * __kf_p0) {
    return (sk_unhashed)(__kf_p0);
}

bool __kabi_wrap_rmnet_perf_skb_transport_header_was_set(const struct sk_buff * __kf_p0) {
    return (skb_transport_header_was_set)(__kf_p0);
}

bool __kabi_wrap_rmnet_perf_sock_flag(const struct sock * __kf_p0, enum sock_flags __kf_p1) {
    return (sock_flag)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_rmnet_perf_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

struct tcphdr * __kabi_wrap_rmnet_perf_tcp_hdr(const struct sk_buff * __kf_p0) {
    return (tcp_hdr)(__kf_p0);
}

struct delayed_work * __kabi_wrap_rmnet_perf_to_delayed_work(struct work_struct * __kf_p0) {
    return (to_delayed_work)(__kf_p0);
}

/* TU rmnet_perf_tcp | 29 static-inline wrappers | 0 asm helpers | tracepoints=false */
