/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_dp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip6_checksum.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dmapool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/msm_gsi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem.h"

struct page * __kabi_wrap_ipam___dev_alloc_pages_noprof(gfp_t __kf_p0, unsigned int __kf_p1) {
    return (__dev_alloc_pages_noprof)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_ipam___dev_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (__dev_alloc_skb)(__kf_p0, __kf_p1);
}

__u16 __kabi_wrap_ipam___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

dma_addr_t __kabi_wrap_ipam___skb_frag_dma_map(struct device * __kf_p0, const skb_frag_t * __kf_p1, size_t __kf_p2, size_t __kf_p3, enum dma_data_direction __kf_p4) {
    return (__skb_frag_dma_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct sk_buff * __kabi_wrap_ipam_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

int __kabi_wrap_ipam_atomic_cmpxchg(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_cmpxchg)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_ipam_atomic_dec_return(atomic_t * __kf_p0) {
    return (atomic_dec_return)(__kf_p0);
}

__sum16 __kabi_wrap_ipam_csum_tcpudp_magic(__be32 __kf_p0, __be32 __kf_p1, __u32 __kf_p2, __u8 __kf_p3, __wsum __kf_p4) {
    return (csum_tcpudp_magic)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_ipam_dev_kfree_skb_any(struct sk_buff * __kf_p0) {
    (dev_kfree_skb_any)(__kf_p0);
}

int __kabi_wrap_ipam_dma_mapping_error(struct device * __kf_p0, dma_addr_t __kf_p1) {
    return (dma_mapping_error)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_dma_sync_single_for_cpu(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3) {
    (dma_sync_single_for_cpu)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_ipam_dma_sync_single_for_device(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3) {
    (dma_sync_single_for_device)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_ipam_dma_unmap_single_attrs(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    (dma_unmap_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_ipam_get_order(unsigned long __kf_p0) {
    return (get_order)(__kf_p0);
}

void __kabi_wrap_ipam_hrtimer_start(struct hrtimer * __kf_p0, ktime_t __kf_p1, const enum hrtimer_mode __kf_p2) {
    (hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipam_init_page_count(struct page * __kf_p0) {
    (init_page_count)(__kf_p0);
}

__sum16 __kabi_wrap_ipam_ip_fast_csum(const void * __kf_p0, unsigned int __kf_p1) {
    return (ip_fast_csum)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_ipahal_write_reg_fields(enum ipahal_reg_name __kf_p0, const void * __kf_p1) {
    (ipahal_write_reg_fields)(__kf_p0, __kf_p1);
}

ktime_t __kabi_wrap_ipam_ktime_set(const s64 __kf_p0, const unsigned long __kf_p1) {
    return (ktime_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

void __kabi_wrap_ipam_list_splice(const struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_splice)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_ipam_napi_complete(struct napi_struct * __kf_p0) {
    return (napi_complete)(__kf_p0);
}

bool __kabi_wrap_ipam_napi_schedule(struct napi_struct * __kf_p0) {
    return (napi_schedule)(__kf_p0);
}

void __kabi_wrap_ipam_netif_napi_add_tx_weight(struct net_device * __kf_p0, struct napi_struct * __kf_p1, int (*__kf_p2)(struct napi_struct *, int), int __kf_p3) {
    (netif_napi_add_tx_weight)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_ipam_page_ref_count(const struct page * __kf_p0) {
    return (page_ref_count)(__kf_p0);
}

void __kabi_wrap_ipam_page_ref_dec(struct page * __kf_p0) {
    (page_ref_dec)(__kf_p0);
}

void __kabi_wrap_ipam_page_ref_inc(struct page * __kf_p0) {
    (page_ref_inc)(__kf_p0);
}

void __kabi_wrap_ipam_skb_add_rx_frag(struct sk_buff * __kf_p0, int __kf_p1, struct page * __kf_p2, int __kf_p3, int __kf_p4, unsigned int __kf_p5) {
    (skb_add_rx_frag)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

unsigned char * __kabi_wrap_ipam_skb_end_pointer(const struct sk_buff * __kf_p0) {
    return (skb_end_pointer)(__kf_p0);
}

unsigned int __kabi_wrap_ipam_skb_frag_size(const skb_frag_t * __kf_p0) {
    return (skb_frag_size)(__kf_p0);
}

unsigned int __kabi_wrap_ipam_skb_headlen(const struct sk_buff * __kf_p0) {
    return (skb_headlen)(__kf_p0);
}

bool __kabi_wrap_ipam_skb_is_gso(const struct sk_buff * __kf_p0) {
    return (skb_is_gso)(__kf_p0);
}

int __kabi_wrap_ipam_skb_linearize(struct sk_buff * __kf_p0) {
    return (skb_linearize)(__kf_p0);
}

unsigned char * __kabi_wrap_ipam_skb_network_header(const struct sk_buff * __kf_p0) {
    return (skb_network_header)(__kf_p0);
}

void * __kabi_wrap_ipam_skb_put_data(struct sk_buff * __kf_p0, const void * __kf_p1, unsigned int __kf_p2) {
    return (skb_put_data)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipam_skb_reserve(struct sk_buff * __kf_p0, int __kf_p1) {
    (skb_reserve)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_skb_reset_mac_header(struct sk_buff * __kf_p0) {
    (skb_reset_mac_header)(__kf_p0);
}

void __kabi_wrap_ipam_skb_reset_network_header(struct sk_buff * __kf_p0) {
    (skb_reset_network_header)(__kf_p0);
}

void __kabi_wrap_ipam_skb_reset_transport_header(struct sk_buff * __kf_p0) {
    (skb_reset_transport_header)(__kf_p0);
}

void __kabi_wrap_ipam_skb_set_tail_pointer(struct sk_buff * __kf_p0, const int __kf_p1) {
    (skb_set_tail_pointer)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_ipam_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_ipam_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_ipam_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_ipam_tasklet_schedule(struct tasklet_struct * __kf_p0) {
    (tasklet_schedule)(__kf_p0);
}

dma_addr_t __kabi_wrap_ipam_t10_dma_map_single_attrs(struct device * __kf_p0, void * __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    return (dma_map_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_ipam_t10_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_ipam_t10_trace_handle_page_completion(struct page * __kf_p0, struct sk_buff * __kf_p1, u16 __kf_p2, bool __kf_p3, enum ipa_client_type __kf_p4) {
    (trace_handle_page_completion)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_ipam_t10_trace_idle_sleep_enter3(unsigned long __kf_p0) {
    (trace_idle_sleep_enter3)(__kf_p0);
}

void __kabi_wrap_ipam_t10_trace_idle_sleep_exit3(unsigned long __kf_p0) {
    (trace_idle_sleep_exit3)(__kf_p0);
}

void __kabi_wrap_ipam_t10_trace_ipa3_napi_poll_entry(unsigned long __kf_p0) {
    (trace_ipa3_napi_poll_entry)(__kf_p0);
}

void __kabi_wrap_ipam_t10_trace_ipa3_napi_poll_exit(unsigned long __kf_p0) {
    (trace_ipa3_napi_poll_exit)(__kf_p0);
}

void __kabi_wrap_ipam_t10_trace_ipa3_napi_rx_poll_cnt(unsigned long __kf_p0, int __kf_p1) {
    (trace_ipa3_napi_rx_poll_cnt)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_t10_trace_ipa3_napi_rx_poll_num(unsigned long __kf_p0, int __kf_p1) {
    (trace_ipa3_napi_rx_poll_num)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_t10_trace_ipa3_napi_schedule(unsigned long __kf_p0) {
    (trace_ipa3_napi_schedule)(__kf_p0);
}

void __kabi_wrap_ipam_t10_trace_ipa3_replenish_rx_page_recycle(u32 __kf_p0, struct page * __kf_p1, bool __kf_p2) {
    (trace_ipa3_replenish_rx_page_recycle)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipam_t10_trace_ipa3_rx_napi_chain(struct sk_buff * __kf_p0, struct sk_buff * __kf_p1, struct sk_buff * __kf_p2) {
    (trace_ipa3_rx_napi_chain)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipam_t10_trace_ipa3_tx_done(unsigned long __kf_p0) {
    (trace_ipa3_tx_done)(__kf_p0);
}

void __kabi_wrap_ipam_t10_trace_ipa_tx_dp(const struct sk_buff * __kf_p0, const char * __kf_p1, unsigned long __kf_p2) {
    (trace_ipa_tx_dp)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipam_t10_trace_poll_to_intr3(unsigned long __kf_p0) {
    (trace_poll_to_intr3)(__kf_p0);
}

void __kabi_asm_ipam_ipa_dp_22(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 383; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_23(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 653; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_24(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 665; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_25(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 893; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_26(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 958; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_27(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 973; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_28(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 1034; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_29(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 1048; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_30(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 1333; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_31(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 2177; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_32(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 2197; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_33(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3207; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_34(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3475; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_35(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3503; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_36(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3580; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_37(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3607; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_38(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3689; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_39(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3717; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_40(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3762; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_41(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 3779; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_42(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 4049; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_43(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 4110; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_44(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 4162; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_45(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 4388; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_46(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 4423; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_47(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 4437; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_48(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 4443; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_49(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 5443; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_50(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 5752; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_51(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 5765; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_52(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 5778; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_53(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 5787; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_54(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 6098; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_55(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 6776; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipam_ipa_dp_56(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"ipa/ipa_v3/ipa_dp.c\"; .popsection; .long 14472b - .; .short 7091; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU ipa_dp | 60 static-inline wrappers | 35 asm helpers | tracepoints=false */
