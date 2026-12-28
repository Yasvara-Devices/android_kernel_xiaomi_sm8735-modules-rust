/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_perf_tether::rmnet_perf_tether_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/tcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_descriptor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"

void __kabi_wrap_rmnet_perf_tether_INIT_HLIST_NODE(struct hlist_node * __kf_p0) {
    (INIT_HLIST_NODE)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_tether_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

__u16 __kabi_wrap_rmnet_perf_tether___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

int __kabi_wrap_rmnet_perf_tether___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_rmnet_perf_tether___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void * __kabi_wrap_rmnet_perf_tether__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_rmnet_perf_tether_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_tether_dev_put(struct net_device * __kf_p0) {
    (dev_put)(__kf_p0);
}

u32 __kabi_wrap_rmnet_perf_tether_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_rmnet_perf_tether_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_tether_hash_del(struct hlist_node * __kf_p0) {
    (hash_del)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_tether_hlist_add_head(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head)(__kf_p0, __kf_p1);
}

struct iphdr * __kabi_wrap_rmnet_perf_tether_ip_hdr(const struct sk_buff * __kf_p0) {
    return (ip_hdr)(__kf_p0);
}

struct ipv6hdr * __kabi_wrap_rmnet_perf_tether_ipv6_hdr(const struct sk_buff * __kf_p0) {
    return (ipv6_hdr)(__kf_p0);
}

u32 __kabi_wrap_rmnet_perf_tether_jhash2(const u32 * __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    return (jhash2)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_perf_tether_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_tether_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_rmnet_perf_tether_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_perf_tether_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

struct net_device * __kabi_wrap_rmnet_perf_tether_netdev_notifier_info_to_dev(const struct netdev_notifier_info * __kf_p0) {
    return (netdev_notifier_info_to_dev)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_tether_rmnet_module_hook_unregister(const struct rmnet_module_hook_register_info * __kf_p0, int __kf_p1) {
    (rmnet_module_hook_unregister)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_tether_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_rmnet_perf_tether_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

struct tcphdr * __kabi_wrap_rmnet_perf_tether_tcp_hdr(const struct sk_buff * __kf_p0) {
    return (tcp_hdr)(__kf_p0);
}

/* TU rmnet_perf_tether_main | 24 static-inline wrappers | 0 asm helpers | tracepoints=false */
