/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_wlan::rmnet_wlan_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/genetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/tcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_fragment.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_connection.h"

void __kabi_wrap_rmnet_wlan_INIT_HLIST_NODE(struct hlist_node * __kf_p0) {
    (INIT_HLIST_NODE)(__kf_p0);
}

__u16 __kabi_wrap_rmnet_wlan___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

int __kabi_wrap_rmnet_wlan___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_rmnet_wlan___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void * __kabi_wrap_rmnet_wlan__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

__wsum __kabi_wrap_rmnet_wlan_csum_add(__wsum __kf_p0, __wsum __kf_p1) {
    return (csum_add)(__kf_p0, __kf_p1);
}

__sum16 __kabi_wrap_rmnet_wlan_csum_fold(__wsum __kf_p0) {
    return (csum_fold)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_csum_replace2(__sum16 * __kf_p0, __be16 __kf_p1, __be16 __kf_p2) {
    (csum_replace2)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_wlan_csum_replace4(__sum16 * __kf_p0, __be32 __kf_p1, __be32 __kf_p2) {
    (csum_replace4)(__kf_p0, __kf_p1, __kf_p2);
}

__wsum __kabi_wrap_rmnet_wlan_csum_sub(__wsum __kf_p0, __wsum __kf_p1) {
    return (csum_sub)(__kf_p0, __kf_p1);
}

__wsum __kabi_wrap_rmnet_wlan_csum_unfold(__sum16 __kf_p0) {
    return (csum_unfold)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_dev_hold(struct net_device * __kf_p0) {
    (dev_hold)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_dev_put(struct net_device * __kf_p0) {
    (dev_put)(__kf_p0);
}

int __kabi_wrap_rmnet_wlan_dev_queue_xmit(struct sk_buff * __kf_p0) {
    return (dev_queue_xmit)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_rmnet_wlan_genlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (genlmsg_new)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_rmnet_wlan_genlmsg_put_reply(struct sk_buff * __kf_p0, struct genl_info * __kf_p1, const struct genl_family * __kf_p2, int __kf_p3, u8 __kf_p4) {
    return (genlmsg_put_reply)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

u32 __kabi_wrap_rmnet_wlan_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_rmnet_wlan_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_wlan_hash_del_rcu(struct hlist_node * __kf_p0) {
    (hash_del_rcu)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_hlist_add_head_rcu(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head_rcu)(__kf_p0, __kf_p1);
}

struct iphdr * __kabi_wrap_rmnet_wlan_ip_hdr(const struct sk_buff * __kf_p0) {
    return (ip_hdr)(__kf_p0);
}

bool __kabi_wrap_rmnet_wlan_ip_is_fragment(const struct iphdr * __kf_p0) {
    return (ip_is_fragment)(__kf_p0);
}

struct ipv6hdr * __kabi_wrap_rmnet_wlan_ipv6_hdr(const struct sk_buff * __kf_p0) {
    return (ipv6_hdr)(__kf_p0);
}

bool __kabi_wrap_rmnet_wlan_ipv6_masked_addr_cmp(const struct in6_addr * __kf_p0, const struct in6_addr * __kf_p1, const struct in6_addr * __kf_p2) {
    return (ipv6_masked_addr_cmp)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_rmnet_wlan_kasan_check_write(const volatile void * __kf_p0, unsigned int __kf_p1) {
    return (kasan_check_write)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_wlan_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

bool __kabi_wrap_rmnet_wlan_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

struct net_device * __kabi_wrap_rmnet_wlan_netdev_notifier_info_to_dev(const struct netdev_notifier_info * __kf_p0) {
    return (netdev_notifier_info_to_dev)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_nla_nest_cancel(struct sk_buff * __kf_p0, struct nlattr * __kf_p1) {
    (nla_nest_cancel)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_wlan_nla_nest_end(struct sk_buff * __kf_p0, struct nlattr * __kf_p1) {
    return (nla_nest_end)(__kf_p0, __kf_p1);
}

struct nlattr * __kabi_wrap_rmnet_wlan_nla_nest_start(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_nest_start)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_wlan_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

bool __kabi_wrap_rmnet_wlan_pskb_may_pull(struct sk_buff * __kf_p0, unsigned int __kf_p1) {
    return (pskb_may_pull)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_wlan_rcu_read_lock(void) {
    (rcu_read_lock)();
}

void __kabi_wrap_rmnet_wlan_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

int __kabi_wrap_rmnet_wlan_skb_clone_writable(const struct sk_buff * __kf_p0, unsigned int __kf_p1) {
    return (skb_clone_writable)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_wlan_skb_cloned(const struct sk_buff * __kf_p0) {
    return (skb_cloned)(__kf_p0);
}

void * __kabi_wrap_rmnet_wlan_skb_header_pointer(const struct sk_buff * __kf_p0, int __kf_p1, int __kf_p2, void * __kf_p3) {
    return (skb_header_pointer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_rmnet_wlan_skb_tailroom(const struct sk_buff * __kf_p0) {
    return (skb_tailroom)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_rmnet_wlan_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void __kabi_asm_rmnet_wlan_rmnet_wlan_main_1(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_rmnet_wlan_rmnet_wlan_main_2(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU rmnet_wlan_main | 42 static-inline wrappers | 2 asm helpers | tracepoints=false */
