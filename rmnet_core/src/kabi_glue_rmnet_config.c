/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_config */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/sock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_handlers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_vnd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_descriptor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"

void * __kabi_wrap_rmnet_core__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_core_dev_hold(struct net_device * __kf_p0) {
    (dev_hold)(__kf_p0);
}

struct net * __kabi_wrap_rmnet_core_dev_net(const struct net_device * __kf_p0) {
    return (dev_net)(__kf_p0);
}

void __kabi_wrap_rmnet_core_dev_put(struct net_device * __kf_p0) {
    (dev_put)(__kf_p0);
}

unsigned long __kabi_wrap_rmnet_core_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_core_hlist_add_head(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_hlist_add_head_rcu(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_hlist_del(struct hlist_node * __kf_p0) {
    (hlist_del)(__kf_p0);
}

void __kabi_wrap_rmnet_core_hlist_del_init_rcu(struct hlist_node * __kf_p0) {
    (hlist_del_init_rcu)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_lockdep_rtnl_is_held(void) {
    return (lockdep_rtnl_is_held)();
}

bool __kabi_wrap_rmnet_core_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

struct net_device * __kabi_wrap_rmnet_core_netdev_notifier_info_to_dev(const struct netdev_notifier_info * __kf_p0) {
    return (netdev_notifier_info_to_dev)(__kf_p0);
}

void * __kabi_wrap_rmnet_core_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

void * __kabi_wrap_rmnet_core_nla_data(const struct nlattr * __kf_p0) {
    return (nla_data)(__kf_p0);
}

u16 __kabi_wrap_rmnet_core_nla_get_u16(const struct nlattr * __kf_p0) {
    return (nla_get_u16)(__kf_p0);
}

u32 __kabi_wrap_rmnet_core_nla_get_u32(const struct nlattr * __kf_p0) {
    return (nla_get_u32)(__kf_p0);
}

u8 __kabi_wrap_rmnet_core_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

u16 __kabi_wrap_rmnet_core_nla_len(const struct nlattr * __kf_p0) {
    return (nla_len)(__kf_p0);
}

int __kabi_wrap_rmnet_core_nla_put_u16(struct sk_buff * __kf_p0, int __kf_p1, u16 __kf_p2) {
    return (nla_put_u16)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_rmnet_core_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

void __kabi_wrap_rmnet_core_rcu_read_lock(void) {
    (rcu_read_lock)();
}

int __kabi_wrap_rmnet_core_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void __kabi_wrap_rmnet_core_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

unsigned int __kabi_wrap_rmnet_core_u64_stats_fetch_begin(const struct u64_stats_sync * __kf_p0) {
    return (u64_stats_fetch_begin)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_u64_stats_fetch_retry(const struct u64_stats_sync * __kf_p0, unsigned int __kf_p1) {
    return (u64_stats_fetch_retry)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_unregister_netdevice(struct net_device * __kf_p0) {
    (unregister_netdevice)(__kf_p0);
}

void __kabi_asm_rmnet_core_rmnet_config_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"rmnet_config.c\"; .popsection; .long 14472b - .; .short 124; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_core_rmnet_config_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"rmnet_config.c\"; .popsection; .long 14472b - .; .short 317; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU rmnet_config | 26 static-inline wrappers | 2 asm helpers | tracepoints=false */
