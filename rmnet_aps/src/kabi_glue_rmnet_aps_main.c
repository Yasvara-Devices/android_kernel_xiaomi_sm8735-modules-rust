/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_aps::rmnet_aps_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/timer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/list_sort.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/workqueue.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/aps/rmnet_aps.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/aps/rmnet_aps_genl.h"

void __kabi_wrap_rmnet_aps_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

__u16 __kabi_wrap_rmnet_aps___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_aps___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

void * __kabi_wrap_rmnet_aps___skb_header_pointer(const struct sk_buff * __kf_p0, int __kf_p1, int __kf_p2, const void * __kf_p3, int __kf_p4, void * __kf_p5) {
    return (__skb_header_pointer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void * __kabi_wrap_rmnet_aps__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_rmnet_aps_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_aps_dev_put(struct net_device * __kf_p0) {
    (dev_put)(__kf_p0);
}

struct net * __kabi_wrap_rmnet_aps_genl_info_net(const struct genl_info * __kf_p0) {
    return (genl_info_net)(__kf_p0);
}

void __kabi_wrap_rmnet_aps_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_rmnet_aps_genlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (genlmsg_new)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_aps_genlmsg_unicast(struct net * __kf_p0, struct sk_buff * __kf_p1, u32 __kf_p2) {
    return (genlmsg_unicast)(__kf_p0, __kf_p1, __kf_p2);
}

__be32 __kabi_wrap_rmnet_aps_ip6_flowinfo(const struct ipv6hdr * __kf_p0) {
    return (ip6_flowinfo)(__kf_p0);
}

__be32 __kabi_wrap_rmnet_aps_ip6_flowlabel(const struct ipv6hdr * __kf_p0) {
    return (ip6_flowlabel)(__kf_p0);
}

u8 __kabi_wrap_rmnet_aps_ip6_tclass(__be32 __kf_p0) {
    return (ip6_tclass)(__kf_p0);
}

bool __kabi_wrap_rmnet_aps_ip_is_fragment(const struct iphdr * __kf_p0) {
    return (ip_is_fragment)(__kf_p0);
}

bool __kabi_wrap_rmnet_aps_kasan_check_write(const volatile void * __kf_p0, unsigned int __kf_p1) {
    return (kasan_check_write)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_aps_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

s64 __kabi_wrap_rmnet_aps_ktime_divns(const ktime_t __kf_p0, s64 __kf_p1) {
    return (ktime_divns)(__kf_p0, __kf_p1);
}

ktime_t __kabi_wrap_rmnet_aps_ktime_get_boottime(void) {
    return (ktime_get_boottime)();
}

ktime_t __kabi_wrap_rmnet_aps_ktime_get_coarse_boottime(void) {
    return (ktime_get_coarse_boottime)();
}

void __kabi_wrap_rmnet_aps_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_aps_list_add_rcu(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_aps_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_rmnet_aps_list_del_rcu(struct list_head * __kf_p0) {
    (list_del_rcu)(__kf_p0);
}

int __kabi_wrap_rmnet_aps_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_rmnet_aps_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_aps_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

ktime_t __kabi_wrap_rmnet_aps_ms_to_ktime(u64 __kf_p0) {
    return (ms_to_ktime)(__kf_p0);
}

struct net_device * __kabi_wrap_rmnet_aps_netdev_notifier_info_to_dev(const struct netdev_notifier_info * __kf_p0) {
    return (netdev_notifier_info_to_dev)(__kf_p0);
}

void * __kabi_wrap_rmnet_aps_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

int __kabi_wrap_rmnet_aps_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

int __kabi_wrap_rmnet_aps_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void * __kabi_wrap_rmnet_aps_rmnet_frag_data_ptr(struct rmnet_frag_descriptor * __kf_p0) {
    return (rmnet_frag_data_ptr)(__kf_p0);
}

void __kabi_wrap_rmnet_aps_rmnet_module_hook_unregister(const struct rmnet_module_hook_register_info * __kf_p0, int __kf_p1) {
    (rmnet_module_hook_unregister)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_aps_schedule_delayed_work(struct delayed_work * __kf_p0, unsigned long __kf_p1) {
    return (schedule_delayed_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_aps_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

unsigned int __kabi_wrap_rmnet_aps_skb_headlen(const struct sk_buff * __kf_p0) {
    return (skb_headlen)(__kf_p0);
}

struct skb_shared_hwtstamps * __kabi_wrap_rmnet_aps_skb_hwtstamps(struct sk_buff * __kf_p0) {
    return (skb_hwtstamps)(__kf_p0);
}

void __kabi_wrap_rmnet_aps_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_rmnet_aps_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

int __kabi_wrap_rmnet_aps_timer_pending(const struct timer_list * __kf_p0) {
    return (timer_pending)(__kf_p0);
}

void __kabi_asm_rmnet_aps_rmnet_aps_main_1(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_rmnet_aps_rmnet_aps_main_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"rmnet_aps_main.c\"; .popsection; .long 14472b - .; .short 414; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_aps_rmnet_aps_main_3(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_rmnet_aps_rmnet_aps_main_4(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_rmnet_aps_rmnet_aps_main_5(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU rmnet_aps_main | 41 static-inline wrappers | 5 asm helpers | tracepoints=false */
