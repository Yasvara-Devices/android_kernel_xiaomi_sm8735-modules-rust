/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_vnd */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/etherdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_arp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/icmp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/icmpv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ethtool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/pkt_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/gso.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_handlers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_vnd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_trace.h"

bool __kabi_wrap_rmnet_core_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

unsigned long __kabi_wrap_rmnet_core___kern_my_cpu_offset(void) {
    return (__kern_my_cpu_offset)();
}

void __kabi_wrap_rmnet_core_eth_random_addr(u8 * __kf_p0) {
    (eth_random_addr)(__kf_p0);
}

struct task_struct * __kabi_wrap_rmnet_core_get_current(void) {
    return (get_current)();
}

struct icmp6hdr * __kabi_wrap_rmnet_core_icmp6_hdr(const struct sk_buff * __kf_p0) {
    return (icmp6_hdr)(__kf_p0);
}

struct icmphdr * __kabi_wrap_rmnet_core_icmp_hdr(const struct sk_buff * __kf_p0) {
    return (icmp_hdr)(__kf_p0);
}

void __kabi_wrap_rmnet_core_netif_stop_queue(struct net_device * __kf_p0) {
    (netif_stop_queue)(__kf_p0);
}

void __kabi_wrap_rmnet_core_netif_wake_queue(struct net_device * __kf_p0) {
    (netif_wake_queue)(__kf_p0);
}

struct sk_buff * __kabi_wrap_rmnet_core_skb_gso_segment(struct sk_buff * __kf_p0, netdev_features_t __kf_p1) {
    return (skb_gso_segment)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_core_skb_is_gso(const struct sk_buff * __kf_p0) {
    return (skb_is_gso)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_mark_not_on_list(struct sk_buff * __kf_p0) {
    (skb_mark_not_on_list)(__kf_p0);
}

pid_t __kabi_wrap_rmnet_core_task_pid_nr(struct task_struct * __kf_p0) {
    return (task_pid_nr)(__kf_p0);
}

void __kabi_wrap_rmnet_core_u64_stats_update_begin(struct u64_stats_sync * __kf_p0) {
    (u64_stats_update_begin)(__kf_p0);
}

void __kabi_wrap_rmnet_core_u64_stats_update_end(struct u64_stats_sync * __kf_p0) {
    (u64_stats_update_end)(__kf_p0);
}

void __kabi_wrap_rmnet_core_t7_trace_print_icmp_tx(struct sk_buff * __kf_p0, u16 __kf_p1, u8 __kf_p2, __be16 __kf_p3, const char * __kf_p4, const char * __kf_p5) {
    (trace_print_icmp_tx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_rmnet_core_t7_trace_print_icmp_tx_enabled(void) {
    return (trace_print_icmp_tx_enabled)();
}

void __kabi_wrap_rmnet_core_t7_trace_print_skb_gso(struct sk_buff * __kf_p0, __be16 __kf_p1, __be16 __kf_p2, u16 __kf_p3, u16 __kf_p4, const char * __kf_p5, const char * __kf_p6) {
    (trace_print_skb_gso)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

bool __kabi_wrap_rmnet_core_t7_trace_print_skb_gso_enabled(void) {
    return (trace_print_skb_gso_enabled)();
}

void __kabi_wrap_rmnet_core_t7_trace_print_tcp_tx(struct sk_buff * __kf_p0, const char * __kf_p1, const char * __kf_p2, struct tcphdr * __kf_p3) {
    (trace_print_tcp_tx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_rmnet_core_t7_trace_print_tcp_tx_enabled(void) {
    return (trace_print_tcp_tx_enabled)();
}

void __kabi_wrap_rmnet_core_t7_trace_print_udp_tx(struct sk_buff * __kf_p0, const char * __kf_p1, const char * __kf_p2, struct udphdr * __kf_p3, u16 __kf_p4) {
    (trace_print_udp_tx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_rmnet_core_t7_trace_print_udp_tx_enabled(void) {
    return (trace_print_udp_tx_enabled)();
}

void __kabi_wrap_rmnet_core_t7_trace_rmnet_xmit_skb(struct sk_buff * __kf_p0) {
    (trace_rmnet_xmit_skb)(__kf_p0);
}

void __kabi_asm_rmnet_core_rmnet_vnd_6(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU rmnet_vnd | 23 static-inline wrappers | 1 asm helpers | tracepoints=false */
