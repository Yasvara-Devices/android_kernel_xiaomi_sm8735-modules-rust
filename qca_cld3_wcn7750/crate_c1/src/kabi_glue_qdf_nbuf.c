/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_nbuf */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/hashtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff_ref.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inetdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_atomic.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_nbuf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_str.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_tracker.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ieee80211_radiotap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/igmp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/mld.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ieee80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mc_timer.h"

__u32 __kabi_wrap_qca_cld3_wcn7750_c1___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

enum dma_data_direction __kabi_wrap_qca_cld3_wcn7750_c1___qdf_dma_dir_to_os(qdf_dma_dir_t __kf_p0) {
    return (__qdf_dma_dir_to_os)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_data(struct sk_buff * __kf_p0) {
    return (__qdf_nbuf_data)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_end_offset(__qdf_nbuf_t __kf_p0) {
    return (__qdf_nbuf_get_end_offset)(__kf_p0);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_ext_list(struct sk_buff * __kf_p0) {
    return (__qdf_nbuf_get_ext_list)(__kf_p0);
}

__qdf_frag_t __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_frag_addr(__qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    return (__qdf_nbuf_get_frag_addr)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_last_frag_list_nbuf(struct sk_buff * __kf_p0) {
    return (__qdf_nbuf_get_last_frag_list_nbuf)(__kf_p0);
}

size_t __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_nr_frags(struct sk_buff * __kf_p0) {
    return (__qdf_nbuf_get_nr_frags)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_has_fraglist(struct sk_buff * __kf_p0) {
    return (__qdf_nbuf_has_fraglist)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_map_nbytes_single(qdf_device_t __kf_p0, struct sk_buff * __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3) {
    return (__qdf_nbuf_map_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_trim_add_frag_size(__qdf_nbuf_t __kf_p0, uint8_t __kf_p1, int __kf_p2, unsigned int __kf_p3) {
    (__qdf_nbuf_trim_add_frag_size)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_unmap_nbytes_single(qdf_device_t __kf_p0, struct sk_buff * __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3) {
    (__qdf_nbuf_unmap_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_record_nbuf_nbytes(int __kf_p0, qdf_dma_dir_t __kf_p1, bool __kf_p2) {
    (__qdf_record_nbuf_nbytes)(__kf_p0, __kf_p1, __kf_p2);
}

dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c1___skb_frag_dma_map(struct device * __kf_p0, const skb_frag_t * __kf_p1, size_t __kf_p2, size_t __kf_p3, enum dma_data_direction __kf_p4) {
    return (__skb_frag_dma_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dev_consume_skb_any(struct sk_buff * __kf_p0) {
    (dev_consume_skb_any)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dma_mapping_error(struct device * __kf_p0, dma_addr_t __kf_p1) {
    return (dma_mapping_error)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dma_unmap_single_attrs(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    (dma_unmap_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct ethhdr * __kabi_wrap_qca_cld3_wcn7750_c1_eth_hdr(const struct sk_buff * __kf_p0) {
    return (eth_hdr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_ether_addr_equal(const u8 * __kf_p0, const u8 * __kf_p1) {
    return (ether_addr_equal)(__kf_p0, __kf_p1);
}

u8 * __kabi_wrap_qca_cld3_wcn7750_c1_ieee80211_get_DA(struct ieee80211_hdr * __kf_p0) {
    return (ieee80211_get_DA)(__kf_p0);
}

u16 __kabi_wrap_qca_cld3_wcn7750_c1_ieee80211_get_radiotap_len(const char * __kf_p0) {
    return (ieee80211_get_radiotap_len)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_ip6_flow_hdr(struct ipv6hdr * __kf_p0, unsigned int __kf_p1, __be32 __kf_p2) {
    (ip6_flow_hdr)(__kf_p0, __kf_p1, __kf_p2);
}

__be32 __kabi_wrap_qca_cld3_wcn7750_c1_ip6_flowinfo(const struct ipv6hdr * __kf_p0) {
    return (ip6_flowinfo)(__kf_p0);
}

__be32 __kabi_wrap_qca_cld3_wcn7750_c1_ip6_flowlabel(const struct ipv6hdr * __kf_p0) {
    return (ip6_flowlabel)(__kf_p0);
}

u8 __kabi_wrap_qca_cld3_wcn7750_c1_ip6_tclass(__be32 __kf_p0) {
    return (ip6_tclass)(__kf_p0);
}

struct iphdr * __kabi_wrap_qca_cld3_wcn7750_c1_ip_hdr(const struct sk_buff * __kf_p0) {
    return (ip_hdr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_broadcast_ether_addr(const u8 * __kf_p0) {
    return (is_broadcast_ether_addr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_multicast_ether_addr(const u8 * __kf_p0) {
    return (is_multicast_ether_addr)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_lowmem_page_address(const struct page * __kf_p0) {
    return (lowmem_page_address)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_page_frag_alloc(struct page_frag_cache * __kf_p0, unsigned int __kf_p1, gfp_t __kf_p2) {
    return (page_frag_alloc)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1_pld_nbuf_pre_alloc(size_t __kf_p0) {
    return (pld_nbuf_pre_alloc)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_pld_nbuf_pre_alloc_free(struct sk_buff * __kf_p0) {
    return (pld_nbuf_pre_alloc_free)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_put_page(struct page * __kf_p0) {
    (put_page)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_put_unaligned_le16(u16 __kf_p0, void * __kf_p1) {
    (put_unaligned_le16)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_put_unaligned_le32(u32 __kf_p0, void * __kf_p1) {
    (put_unaligned_le32)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_put_unaligned_le64(u64 __kf_p0, void * __kf_p1) {
    (put_unaligned_le64)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_count_inc(uint32_t __kf_p0) {
    (qdf_frag_count_inc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_add_rx_frag(qdf_frag_t __kf_p0, qdf_nbuf_t __kf_p1, int __kf_p2, int __kf_p3, unsigned int __kf_p4, bool __kf_p5) {
    (qdf_nbuf_add_rx_frag)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_append_ext_list(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_size_t __kf_p2) {
    (qdf_nbuf_append_ext_list)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_count_dec(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_count_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_count_inc(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_count_inc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_frag_count_dec(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_frag_count_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_frag_count_inc(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_frag_count_inc)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_frag_size_by_idx(qdf_nbuf_t __kf_p0, uint8_t __kf_p1) {
    return (qdf_nbuf_get_frag_size_by_idx)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_nr_frags(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_nr_frags)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_arp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_arp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_dhcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_dhcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_eapol_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_eapol_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_tcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_tcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_wapi_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_wapi_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv6_tcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv6_tcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_nonlinear(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_nonlinear)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_push_head(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_push_head)(__kf_p0, __kf_p1);
}

qdf_page_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_page_pool_alloc_frag(qdf_page_pool_t __kf_p0, uint32_t * __kf_p1, size_t __kf_p2) {
    return (qdf_page_pool_alloc_frag)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_page_pool_put_page(qdf_page_pool_t __kf_p0, qdf_page_t __kf_p1, bool __kf_p2) {
    (qdf_page_pool_put_page)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_skip_dma_map_unmap(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    return (qdf_skip_dma_map_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_tso_seg_dbg_record(struct qdf_tso_seg_elem_t * __kf_p0, short __kf_p1) {
    return (qdf_tso_seg_dbg_record)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_refcount_inc(refcount_t * __kf_p0) {
    (refcount_inc)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_refcount_read(const refcount_t * __kf_p0) {
    return (refcount_read)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_refcount_set(refcount_t * __kf_p0, int __kf_p1) {
    (refcount_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_sk_fullsock(const struct sock * __kf_p0) {
    return (sk_fullsock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skb_add_rx_frag(struct sk_buff * __kf_p0, int __kf_p1, struct page * __kf_p2, int __kf_p3, int __kf_p4, unsigned int __kf_p5) {
    (skb_add_rx_frag)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_skb_end_offset(const struct sk_buff * __kf_p0) {
    return (skb_end_offset)(__kf_p0);
}

unsigned char * __kabi_wrap_qca_cld3_wcn7750_c1_skb_end_pointer(const struct sk_buff * __kf_p0) {
    return (skb_end_pointer)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_address_safe(const skb_frag_t * __kf_p0) {
    return (skb_frag_address_safe)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_off(const skb_frag_t * __kf_p0) {
    return (skb_frag_off)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_off_set(skb_frag_t * __kf_p0, unsigned int __kf_p1) {
    (skb_frag_off_set)(__kf_p0, __kf_p1);
}

struct page * __kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_page(const skb_frag_t * __kf_p0) {
    return (skb_frag_page)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_ref(struct sk_buff * __kf_p0, int __kf_p1) {
    (skb_frag_ref)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_size(const skb_frag_t * __kf_p0) {
    return (skb_frag_size)(__kf_p0);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1_skb_get(struct sk_buff * __kf_p0) {
    return (skb_get)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_skb_headlen(const struct sk_buff * __kf_p0) {
    return (skb_headlen)(__kf_p0);
}

unsigned char * __kabi_wrap_qca_cld3_wcn7750_c1_skb_mac_header(const struct sk_buff * __kf_p0) {
    return (skb_mac_header)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skb_mark_for_recycle(struct sk_buff * __kf_p0) {
    (skb_mark_for_recycle)(__kf_p0);
}

unsigned char * __kabi_wrap_qca_cld3_wcn7750_c1_skb_network_header(const struct sk_buff * __kf_p0) {
    return (skb_network_header)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skb_reserve(struct sk_buff * __kf_p0, int __kf_p1) {
    (skb_reserve)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skb_reset_tail_pointer(struct sk_buff * __kf_p0) {
    (skb_reset_tail_pointer)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_skb_shared(const struct sk_buff * __kf_p0) {
    return (skb_shared)(__kf_p0);
}

unsigned char * __kabi_wrap_qca_cld3_wcn7750_c1_skb_transport_header(const struct sk_buff * __kf_p0) {
    return (skb_transport_header)(__kf_p0);
}

struct tcphdr * __kabi_wrap_qca_cld3_wcn7750_c1_tcp_hdr(const struct sk_buff * __kf_p0) {
    return (tcp_hdr)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_tcp_hdrlen(const struct sk_buff * __kf_p0) {
    return (tcp_hdrlen)(__kf_p0);
}

struct page * __kabi_wrap_qca_cld3_wcn7750_c1_virt_to_head_page(const void * __kf_p0) {
    return (virt_to_head_page)(__kf_p0);
}

__be16 __kabi_wrap_qca_cld3_wcn7750_c1_vlan_get_protocol(const struct sk_buff * __kf_p0) {
    return (vlan_get_protocol)(__kf_p0);
}

dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c1_t79_dma_map_single_attrs(struct device * __kf_p0, void * __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    return (dma_map_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU qdf_nbuf | 85 static-inline wrappers | 0 asm helpers | tracepoints=false */
