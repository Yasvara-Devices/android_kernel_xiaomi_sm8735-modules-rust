/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_shs::rmnet_shs_ll */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/sock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/icmp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inet.h"

void __kabi_wrap_rmnet_shs_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

__u16 __kabi_wrap_rmnet_shs___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

int __kabi_wrap_rmnet_shs___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_rmnet_shs___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void * __kabi_wrap_rmnet_shs__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_shs_atomic_long_inc(atomic_long_t * __kf_p0) {
    (atomic_long_inc)(__kf_p0);
}

long __kabi_wrap_rmnet_shs_atomic_long_read(const atomic_long_t * __kf_p0) {
    return (atomic_long_read)(__kf_p0);
}

struct task_struct * __kabi_wrap_rmnet_shs_get_current(void) {
    return (get_current)();
}

u32 __kabi_wrap_rmnet_shs_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_rmnet_shs_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_hash_del_rcu(struct hlist_node * __kf_p0) {
    (hash_del_rcu)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_hlist_add_head(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_hlist_add_head_rcu(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head_rcu)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_shs_ip_is_fragment(const struct iphdr * __kf_p0) {
    return (ip_is_fragment)(__kf_p0);
}

bool __kabi_wrap_rmnet_shs_ipv6_addr_equal(const struct in6_addr * __kf_p0, const struct in6_addr * __kf_p1) {
    return (ipv6_addr_equal)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_shs_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_shs_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned char * __kabi_wrap_rmnet_shs_skb_end_pointer(const struct sk_buff * __kf_p0) {
    return (skb_end_pointer)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_shs_skb_get_hash(struct sk_buff * __kf_p0) {
    return (skb_get_hash)(__kf_p0);
}

void * __kabi_wrap_rmnet_shs_skb_header_pointer(const struct sk_buff * __kf_p0, int __kf_p1, int __kf_p2, void * __kf_p3) {
    return (skb_header_pointer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_rmnet_shs_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_t1_trace_print_icmp_rx(struct sk_buff * __kf_p0, u16 __kf_p1, u8 __kf_p2, __be16 __kf_p3, const char * __kf_p4, const char * __kf_p5) {
    (trace_print_icmp_rx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_rmnet_shs_t1_trace_print_icmp_rx_enabled(void) {
    return (trace_print_icmp_rx_enabled)();
}

void __kabi_wrap_rmnet_shs_t1_trace_rmnet_shs_low(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_low)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

/* TU rmnet_shs_ll | 25 static-inline wrappers | 0 asm helpers | tracepoints=false */
