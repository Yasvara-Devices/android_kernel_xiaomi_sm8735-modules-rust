/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_descriptor */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip6_checksum.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_descriptor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_handlers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_vnd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem.h"

void __kabi_wrap_rmnet_core_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_core___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

struct sk_buff * __kabi_wrap_rmnet_core_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

__sum16 __kabi_wrap_rmnet_core_csum16_add(__sum16 __kf_p0, __be16 __kf_p1) {
    return (csum16_add)(__kf_p0, __kf_p1);
}

__sum16 __kabi_wrap_rmnet_core_csum_fold(__wsum __kf_p0) {
    return (csum_fold)(__kf_p0);
}

void __kabi_wrap_rmnet_core_csum_replace2(__sum16 * __kf_p0, __be16 __kf_p1, __be16 __kf_p2) {
    (csum_replace2)(__kf_p0, __kf_p1, __kf_p2);
}

__sum16 __kabi_wrap_rmnet_core_csum_tcpudp_magic(__be32 __kf_p0, __be32 __kf_p1, __u32 __kf_p2, __u8 __kf_p3, __wsum __kf_p4) {
    return (csum_tcpudp_magic)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

__wsum __kabi_wrap_rmnet_core_csum_unfold(__sum16 __kf_p0) {
    return (csum_unfold)(__kf_p0);
}

void __kabi_wrap_rmnet_core_get_page(struct page * __kf_p0) {
    (get_page)(__kf_p0);
}

__sum16 __kabi_wrap_rmnet_core_ip_fast_csum(const void * __kf_p0, unsigned int __kf_p1) {
    return (ip_fast_csum)(__kf_p0, __kf_p1);
}

struct iphdr * __kabi_wrap_rmnet_core_ip_hdr(const struct sk_buff * __kf_p0) {
    return (ip_hdr)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_ip_is_fragment(const struct iphdr * __kf_p0) {
    return (ip_is_fragment)(__kf_p0);
}

struct ipv6hdr * __kabi_wrap_rmnet_core_ipv6_hdr(const struct sk_buff * __kf_p0) {
    return (ipv6_hdr)(__kf_p0);
}

void __kabi_wrap_rmnet_core_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_rmnet_core_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_rmnet_core_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_rmnet_core_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_rmnet_core_page_size(const struct page * __kf_p0) {
    return (page_size)(__kf_p0);
}

void __kabi_wrap_rmnet_core_put_page(struct page * __kf_p0) {
    (put_page)(__kf_p0);
}

void * __kabi_wrap_rmnet_core_rmnet_frag_data_ptr(struct rmnet_frag_descriptor * __kf_p0) {
    return (rmnet_frag_data_ptr)(__kf_p0);
}

struct rmnet_map_control_command * __kabi_wrap_rmnet_core_rmnet_map_get_cmd_start(struct sk_buff * __kf_p0) {
    return (rmnet_map_get_cmd_start)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_add_rx_frag(struct sk_buff * __kf_p0, int __kf_p1, struct page * __kf_p2, int __kf_p3, int __kf_p4, unsigned int __kf_p5) {
    (skb_add_rx_frag)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void * __kabi_wrap_rmnet_core_skb_frag_address(const skb_frag_t * __kf_p0) {
    return (skb_frag_address)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_frag_fill_page_desc(skb_frag_t * __kf_p0, struct page * __kf_p1, int __kf_p2, int __kf_p3) {
    (skb_frag_fill_page_desc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned int __kabi_wrap_rmnet_core_skb_frag_off(const skb_frag_t * __kf_p0) {
    return (skb_frag_off)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_frag_off_add(skb_frag_t * __kf_p0, int __kf_p1) {
    (skb_frag_off_add)(__kf_p0, __kf_p1);
}

struct page * __kabi_wrap_rmnet_core_skb_frag_page(const skb_frag_t * __kf_p0) {
    return (skb_frag_page)(__kf_p0);
}

unsigned int __kabi_wrap_rmnet_core_skb_frag_size(const skb_frag_t * __kf_p0) {
    return (skb_frag_size)(__kf_p0);
}

void __kabi_wrap_rmnet_core_skb_frag_size_sub(skb_frag_t * __kf_p0, int __kf_p1) {
    (skb_frag_size_sub)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_skb_reserve(struct sk_buff * __kf_p0, int __kf_p1) {
    (skb_reserve)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_skb_set_transport_header(struct sk_buff * __kf_p0, const int __kf_p1) {
    (skb_set_transport_header)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_core_skb_transport_offset(const struct sk_buff * __kf_p0) {
    return (skb_transport_offset)(__kf_p0);
}

void __kabi_wrap_rmnet_core_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_rmnet_core_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

struct tcphdr * __kabi_wrap_rmnet_core_tcp_hdr(const struct sk_buff * __kf_p0) {
    return (tcp_hdr)(__kf_p0);
}

struct udphdr * __kabi_wrap_rmnet_core_udp_hdr(const struct sk_buff * __kf_p0) {
    return (udp_hdr)(__kf_p0);
}

void __kabi_wrap_rmnet_core_t2_trace_print_pfn(struct sk_buff * __kf_p0, unsigned long * __kf_p1, int __kf_p2) {
    (trace_print_pfn)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_rmnet_core_t2_trace_print_pfn_enabled(void) {
    return (trace_print_pfn_enabled)();
}

void __kabi_wrap_rmnet_core_t2_trace_print_tcp_rx(struct sk_buff * __kf_p0, const char * __kf_p1, const char * __kf_p2, struct tcphdr * __kf_p3) {
    (trace_print_tcp_rx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_rmnet_core_t2_trace_print_tcp_rx_enabled(void) {
    return (trace_print_tcp_rx_enabled)();
}

void __kabi_wrap_rmnet_core_t2_trace_print_udp_rx(struct sk_buff * __kf_p0, const char * __kf_p1, const char * __kf_p2, struct udphdr * __kf_p3, u16 __kf_p4) {
    (trace_print_udp_rx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_rmnet_core_t2_trace_print_udp_rx_enabled(void) {
    return (trace_print_udp_rx_enabled)();
}

/* TU rmnet_descriptor | 43 static-inline wrappers | 0 asm helpers | tracepoints=false */
