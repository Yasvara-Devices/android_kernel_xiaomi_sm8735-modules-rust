/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_handlers */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_arp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/tracepoint.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_vnd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_handlers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_descriptor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_trace.h"

__u16 __kabi_wrap_rmnet_core___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

void __kabi_wrap_rmnet_core___percpu_add_case_16(void * __kf_p0, unsigned long __kf_p1) {
    (__percpu_add_case_16)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core___percpu_add_case_32(void * __kf_p0, unsigned long __kf_p1) {
    (__percpu_add_case_32)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core___percpu_add_case_64(void * __kf_p0, unsigned long __kf_p1) {
    (__percpu_add_case_64)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core___percpu_add_case_8(void * __kf_p0, unsigned long __kf_p1) {
    (__percpu_add_case_8)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_rmnet_core___skb_dequeue(struct sk_buff_head * __kf_p0) {
    return (__skb_dequeue)(__kf_p0);
}

void __kabi_wrap_rmnet_core___skb_queue_head_init(struct sk_buff_head * __kf_p0) {
    (__skb_queue_head_init)(__kf_p0);
}

void __kabi_wrap_rmnet_core___skb_queue_tail(struct sk_buff_head * __kf_p0, struct sk_buff * __kf_p1) {
    (__skb_queue_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_dev_core_stats_rx_nohandler_inc(struct net_device * __kf_p0) {
    (dev_core_stats_rx_nohandler_inc)(__kf_p0);
}

int __kabi_wrap_rmnet_core_dev_queue_xmit(struct sk_buff * __kf_p0) {
    return (dev_queue_xmit)(__kf_p0);
}

void __kabi_wrap_rmnet_core_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

void * __kabi_wrap_rmnet_core_pskb_pull(struct sk_buff * __kf_p0, unsigned int __kf_p1) {
    return (pskb_pull)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_core_pskb_trim(struct sk_buff * __kf_p0, unsigned int __kf_p1) {
    return (pskb_trim)(__kf_p0, __kf_p1);
}

unsigned char * __kabi_wrap_rmnet_core_rmnet_map_data_ptr(struct sk_buff * __kf_p0) {
    return (rmnet_map_data_ptr)(__kf_p0);
}

void __kabi_wrap_rmnet_core_sk_pacing_shift_update(struct sock * __kf_p0, int __kf_p1) {
    (sk_pacing_shift_update)(__kf_p0, __kf_p1);
}

unsigned char * __kabi_wrap_rmnet_core_skb_end_pointer(const struct sk_buff * __kf_p0) {
    return (skb_end_pointer)(__kf_p0);
}

unsigned int __kabi_wrap_rmnet_core_skb_headroom(const struct sk_buff * __kf_p0) {
    return (skb_headroom)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_skb_is_nonlinear(const struct sk_buff * __kf_p0) {
    return (skb_is_nonlinear)(__kf_p0);
}

struct sk_buff * __kabi_wrap_rmnet_core_skb_peek(const struct sk_buff_head * __kf_p0) {
    return (skb_peek)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_reset_network_header(struct sk_buff * __kf_p0) {
    (skb_reset_network_header)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_reset_transport_header(struct sk_buff * __kf_p0) {
    (skb_reset_transport_header)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_set_mac_header(struct sk_buff * __kf_p0, const int __kf_p1) {
    (skb_set_mac_header)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_rmnet_core_t1_trace_rmnet_low(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_low)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_asm_rmnet_core_rmnet_handlers_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"rmnet_handlers.c\"; .popsection; .long 14472b - .; .short 299; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU rmnet_handlers | 24 static-inline wrappers | 1 asm helpers | tracepoints=true */
