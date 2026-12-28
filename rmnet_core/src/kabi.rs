// ===========================================================================
// LAYER 2: Thin Kernel ABI Boundary (kabi.rs)
// Auto-discovered by kforge. When migrating Linux 6.12 -> 7.4-rc,
// only signatures in this file need reconciliation.
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;

#[inline(always)]
pub unsafe fn __kforge_is_err<T>(ptr: *const T) -> bool {
    (ptr as usize) >= (usize::MAX - 4094)
}
#[inline(always)]
pub unsafe fn __kforge_ptr_err<T>(ptr: *const T) -> i64 {
    ptr as isize as i64
}
#[inline(always)]
pub unsafe fn __kforge_err_ptr<T>(err: i64) -> *mut T {
    err as isize as *mut T
}
#[repr(transparent)]
pub struct __KfUsedPtr(pub *const ());
unsafe impl Sync for __KfUsedPtr {}

// Kernel ABI Surface Summary (319 total, 159 static-inline wrappers in kabi_glue.c, 15 asm helpers):
//   [driver    ] 7 symbols
//   [irq_work  ] 13 symbols
//   [log       ] 2 symbols
//   [mm        ] 7 symbols
//   [net       ] 67 symbols
//   [other     ] 196 symbols
//   [qcom_ipc  ] 7 symbols
//   [string    ] 2 symbols
//   [sync      ] 10 symbols
//   [time      ] 8 symbols

extern "C" {
    // --- subsystem: driver (7 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_core_dev_consume_skb_any"]
    pub fn dev_consume_skb_any(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core_dev_core_stats_rx_nohandler_inc"]
    pub fn dev_core_stats_rx_nohandler_inc(dev: *mut net_device);
    pub fn dev_get_by_name(net: *mut net, name: *const u8) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_core_dev_hold"]
    pub fn dev_hold(dev: *mut net_device);
    #[link_name = "__kabi_wrap_rmnet_core_dev_net"]
    pub fn dev_net(dev: *const net_device) -> *mut net;
    #[link_name = "__kabi_wrap_rmnet_core_dev_put"]
    pub fn dev_put(dev: *mut net_device);
    #[link_name = "__kabi_wrap_rmnet_core_dev_queue_xmit"]
    pub fn dev_queue_xmit(skb: *mut sk_buff) -> i32;
    // --- subsystem: irq_work (13 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_rmnet_core___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn drain_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_rmnet_core_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_tasklet_schedule"]
    pub fn tasklet_schedule(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_rmnet_core_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (7 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_core__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_get_page"]
    pub fn get_page(page: *mut page);
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_core_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core_lowmem_page_address"]
    pub fn lowmem_page_address(page: *const page) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_page_size"]
    pub fn page_size(page: *const page) -> u64;
    #[link_name = "__kabi_wrap_rmnet_core_put_page"]
    pub fn put_page(page: *mut page);
    // --- subsystem: net (67 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_core___dev_alloc_pages_noprof"]
    pub fn __dev_alloc_pages_noprof(gfp_mask: u32, order: u32) -> *mut page;
    pub fn __dev_get_by_index(net: *mut net, ifindex: i32) -> *mut net_device;
    pub fn __pskb_pull_tail(skb: *mut sk_buff, delta: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core___skb_dequeue"]
    pub fn __skb_dequeue(list: *mut sk_buff_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_core___skb_queue_head"]
    pub fn __skb_queue_head(list: *mut sk_buff_head, newsk: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core___skb_queue_head_init"]
    pub fn __skb_queue_head_init(list: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_rmnet_core___skb_queue_tail"]
    pub fn __skb_queue_tail(list: *mut sk_buff_head, newsk: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn build_skb(data: *mut core::ffi::c_void, frag_size: u32) -> *mut sk_buff;
    pub fn consume_skb(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core_netdev_get_tx_queue"]
    pub fn netdev_get_tx_queue(dev: *const net_device, index: u32) -> *mut netdev_queue;
    #[link_name = "__kabi_wrap_rmnet_core_netdev_notifier_info_to_dev"]
    pub fn netdev_notifier_info_to_dev(info: *const netdev_notifier_info) -> *mut net_device;
    pub fn netdev_printk(level: *const u8, dev: *const net_device, format: *const u8, ...);
    #[link_name = "__kabi_wrap_rmnet_core_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    pub fn netdev_rx_handler_register(dev: *mut net_device, rx_handler: Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>, rx_handler_data: *mut core::ffi::c_void) -> i32;
    pub fn netdev_rx_handler_unregister(dev: *mut net_device);
    pub fn netif_receive_skb(skb: *mut sk_buff) -> i32;
    pub fn netif_rx(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_netif_stop_queue"]
    pub fn netif_stop_queue(dev: *mut net_device);
    pub fn netif_tx_lock(dev: *mut net_device);
    #[link_name = "__kabi_wrap_rmnet_core_netif_tx_stop_queue"]
    pub fn netif_tx_stop_queue(dev_queue: *mut netdev_queue);
    pub fn netif_tx_unlock(dev: *mut net_device);
    #[link_name = "__kabi_wrap_rmnet_core_netif_tx_wake_all_queues"]
    pub fn netif_tx_wake_all_queues(dev: *mut net_device);
    pub fn netif_tx_wake_queue(dev_queue: *mut netdev_queue);
    #[link_name = "__kabi_wrap_rmnet_core_netif_wake_queue"]
    pub fn netif_wake_queue(dev: *mut net_device);
    pub fn pskb_expand_head(skb: *mut sk_buff, nhead: i32, ntail: i32, gfp_mask: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_pskb_pull"]
    pub fn pskb_pull(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_pskb_trim"]
    pub fn pskb_trim(skb: *mut sk_buff, len: u32) -> i32;
    pub fn register_netdevice(dev: *mut net_device) -> i32;
    pub fn register_netdevice_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_add_rx_frag"]
    pub fn skb_add_rx_frag(skb: *mut sk_buff, i: i32, page: *mut page, off: i32, size: i32, truesize: u32);
    pub fn skb_append_pagefrags(skb: *mut sk_buff, page: *mut page, offset: i32, size: u64, max_frags: u64) -> i32;
    pub fn skb_checksum(skb: *const sk_buff, offset: i32, len: i32, csum: u32) -> u32;
    pub fn skb_copy_bits(skb: *const sk_buff, offset: i32, to: *mut core::ffi::c_void, len: i32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_end_pointer"]
    pub fn skb_end_pointer(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_rmnet_core_skb_frag_address"]
    pub fn skb_frag_address(frag: *const skb_frag) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_skb_frag_fill_page_desc"]
    pub fn skb_frag_fill_page_desc(frag: *mut skb_frag, page: *mut page, off: i32, size: i32);
    #[link_name = "__kabi_wrap_rmnet_core_skb_frag_off"]
    pub fn skb_frag_off(frag: *const skb_frag) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_frag_off_add"]
    pub fn skb_frag_off_add(frag: *mut skb_frag, delta: i32);
    #[link_name = "__kabi_wrap_rmnet_core_skb_frag_page"]
    pub fn skb_frag_page(frag: *const skb_frag) -> *mut page;
    #[link_name = "__kabi_wrap_rmnet_core_skb_frag_size"]
    pub fn skb_frag_size(frag: *const skb_frag) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_frag_size_sub"]
    pub fn skb_frag_size_sub(frag: *mut skb_frag, delta: i32);
    #[link_name = "__kabi_wrap_rmnet_core_skb_gso_segment"]
    pub fn skb_gso_segment(skb: *mut sk_buff, features: u64) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_core_skb_headroom"]
    pub fn skb_headroom(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_is_gso"]
    pub fn skb_is_gso(skb: *const sk_buff) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_skb_is_nonlinear"]
    pub fn skb_is_nonlinear(skb: *const sk_buff) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_skb_is_tcp_pure_ack"]
    pub fn skb_is_tcp_pure_ack(skb: *const sk_buff) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_skb_mark_not_on_list"]
    pub fn skb_mark_not_on_list(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core_skb_peek"]
    pub fn skb_peek(list_: *const sk_buff_head) -> *mut sk_buff;
    pub fn skb_push(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_skb_put_data"]
    pub fn skb_put_data(skb: *mut sk_buff, data: *const core::ffi::c_void, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_skb_queue_empty"]
    pub fn skb_queue_empty(list: *const sk_buff_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_queue_len"]
    pub fn skb_queue_len(list_: *const sk_buff_head) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_record_rx_queue"]
    pub fn skb_record_rx_queue(skb: *mut sk_buff, rx_queue: u16);
    #[link_name = "__kabi_wrap_rmnet_core_skb_reserve"]
    pub fn skb_reserve(skb: *mut sk_buff, len: i32);
    #[link_name = "__kabi_wrap_rmnet_core_skb_reset_network_header"]
    pub fn skb_reset_network_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core_skb_reset_transport_header"]
    pub fn skb_reset_transport_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_core_skb_set_mac_header"]
    pub fn skb_set_mac_header(skb: *mut sk_buff, offset: i32);
    #[link_name = "__kabi_wrap_rmnet_core_skb_set_transport_header"]
    pub fn skb_set_transport_header(skb: *mut sk_buff, offset: i32);
    #[link_name = "__kabi_wrap_rmnet_core_skb_tailroom"]
    pub fn skb_tailroom(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_skb_transport_header"]
    pub fn skb_transport_header(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_rmnet_core_skb_transport_offset"]
    pub fn skb_transport_offset(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_unregister_netdevice"]
    pub fn unregister_netdevice(dev: *mut net_device);
    pub fn unregister_netdevice_many(head: *mut list_head);
    pub fn unregister_netdevice_notifier(nb: *mut notifier_block) -> i32;
    pub fn unregister_netdevice_queue(dev: *mut net_device, head: *mut list_head);
    // --- subsystem: other (196 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_core_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn __bad_size_call_parameter();
    pub fn __compiletime_assert_1035();
    pub fn __compiletime_assert_1038();
    pub fn __compiletime_assert_1039();
    pub fn __compiletime_assert_1040();
    pub fn __compiletime_assert_1041();
    pub fn __compiletime_assert_1206();
    pub fn __compiletime_assert_1207();
    pub fn __compiletime_assert_1208();
    pub fn __compiletime_assert_1216();
    pub fn __compiletime_assert_1217();
    pub fn __compiletime_assert_1219();
    pub fn __compiletime_assert_1220();
    pub fn __compiletime_assert_1223();
    pub fn __compiletime_assert_1224();
    pub fn __compiletime_assert_739();
    pub fn __compiletime_assert_740();
    pub fn __compiletime_assert_743();
    pub fn __compiletime_assert_744();
    pub fn __compiletime_assert_821();
    pub fn __compiletime_assert_822();
    pub fn __compiletime_assert_824();
    pub fn __compiletime_assert_826();
    pub fn __compiletime_assert_827();
    pub fn __compiletime_assert_828();
    pub fn __compiletime_assert_829();
    pub fn __compiletime_assert_830();
    pub fn __compiletime_assert_878();
    pub fn __compiletime_assert_881();
    pub fn __compiletime_assert_884();
    pub fn __compiletime_assert_886();
    pub fn __compiletime_assert_890();
    pub fn __compiletime_assert_897();
    pub fn __compiletime_assert_899();
    pub fn __compiletime_assert_904();
    pub fn __compiletime_assert_906();
    pub fn __compiletime_assert_909();
    pub fn __compiletime_assert_911();
    pub fn __compiletime_assert_912();
    pub fn __compiletime_assert_914();
    pub fn __compiletime_assert_916();
    pub fn __compiletime_assert_917();
    pub fn __compiletime_assert_920();
    pub fn __compiletime_assert_922();
    pub fn __compiletime_assert_923();
    pub fn __compiletime_assert_926();
    pub fn __compiletime_assert_929();
    pub fn __compiletime_assert_932();
    pub fn __compiletime_assert_935();
    pub fn __compiletime_assert_938();
    pub fn __compiletime_assert_941();
    pub fn __compiletime_assert_944();
    pub fn __compiletime_assert_947();
    pub fn __compiletime_assert_950();
    pub fn __compiletime_assert_953();
    pub fn __compiletime_assert_956();
    pub fn __compiletime_assert_959();
    pub fn __compiletime_assert_962();
    pub fn __compiletime_assert_965();
    pub fn __compiletime_assert_968();
    pub fn __compiletime_assert_969();
    pub fn __compiletime_assert_971();
    pub fn __compiletime_assert_974();
    pub fn __compiletime_assert_977();
    pub fn __compiletime_assert_980();
    pub fn __compiletime_assert_983();
    pub fn __compiletime_assert_986();
    pub fn __compiletime_assert_989();
    pub fn __compiletime_assert_992();
    pub fn __compiletime_assert_995();
    #[link_name = "__kabi_wrap_rmnet_core___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_core___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core___kern_my_cpu_offset"]
    pub fn __kern_my_cpu_offset() -> u64;
    #[link_name = "__kabi_wrap_rmnet_core___might_resched"]
    pub fn __might_resched(file: *const u8, line: i32, offsets: u32);
    pub fn __nlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, r#type: i32, len: i32, flags: i32) -> *mut nlmsghdr;
    #[link_name = "__kabi_wrap_rmnet_core___percpu_add_case_16"]
    pub fn __percpu_add_case_16(pcp: *mut core::ffi::c_void, val: u64);
    #[link_name = "__kabi_wrap_rmnet_core___percpu_add_case_32"]
    pub fn __percpu_add_case_32(pcp: *mut core::ffi::c_void, val: u64);
    #[link_name = "__kabi_wrap_rmnet_core___percpu_add_case_64"]
    pub fn __percpu_add_case_64(pcp: *mut core::ffi::c_void, val: u64);
    #[link_name = "__kabi_wrap_rmnet_core___percpu_add_case_8"]
    pub fn __percpu_add_case_8(pcp: *mut core::ffi::c_void, val: u64);
    pub fn __skb_gso_segment(skb: *mut sk_buff, features: u64, tx_path: bool, max_segs: u32) -> *mut sk_buff;
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_rmnet_core__cond_resched"]
    pub fn _cond_resched() -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_rmnet_core_csum16_add"]
    pub fn csum16_add(csum: u16, addend: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_core_csum16_sub"]
    pub fn csum16_sub(csum: u16, addend: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_core_csum_fold"]
    pub fn csum_fold(csum: u32) -> u16;
    pub fn csum_ipv6_magic(saddr: *const in6_addr, daddr: *const in6_addr, len: u32, proto: u8, sum: u32) -> u16;
    pub fn csum_partial(buff: *const core::ffi::c_void, len: i32, sum: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_csum_replace2"]
    pub fn csum_replace2(sum: *mut u16, old: u16, new: u16);
    #[link_name = "__kabi_wrap_rmnet_core_csum_tcpudp_magic"]
    pub fn csum_tcpudp_magic(saddr: u32, daddr: u32, len: u32, proto: u8, sum: u32) -> u16;
    #[link_name = "__kabi_wrap_rmnet_core_csum_unfold"]
    pub fn csum_unfold(n: u16) -> u32;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_rmnet_core_eth_random_addr"]
    pub fn eth_random_addr(addr: *mut u8);
    #[link_name = "__kabi_wrap_rmnet_core_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    pub fn free_percpu(__pdata: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_core_genl_info_net"]
    pub fn genl_info_net(info: *const genl_info) -> *mut net;
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_core_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_genlmsg_unicast"]
    pub fn genlmsg_unicast(net: *mut net, skb: *mut sk_buff, portid: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_rmnet_core_get_order"]
    pub fn get_order(size: u64) -> i32;
    pub fn gro_cells_destroy(gcells: *mut gro_cells);
    pub fn gro_cells_init(gcells: *mut gro_cells, dev: *mut net_device) -> i32;
    pub fn gro_cells_receive(gcells: *mut gro_cells, skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_hash_del"]
    pub fn hash_del(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_core_hlist_add_head"]
    pub fn hlist_add_head(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_rmnet_core_hlist_add_head_rcu"]
    pub fn hlist_add_head_rcu(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_rmnet_core_hlist_del"]
    pub fn hlist_del(n: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_core_hlist_del_init_rcu"]
    pub fn hlist_del_init_rcu(n: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_core_icmp6_hdr"]
    pub fn icmp6_hdr(skb: *const sk_buff) -> *mut icmp6hdr;
    #[link_name = "__kabi_wrap_rmnet_core_icmp_hdr"]
    pub fn icmp_hdr(skb: *const sk_buff) -> *mut icmphdr;
    pub fn ip_compute_csum(buff: *const core::ffi::c_void, len: i32) -> u16;
    #[link_name = "__kabi_wrap_rmnet_core_ip_fast_csum"]
    pub fn ip_fast_csum(iph: *const core::ffi::c_void, ihl: u32) -> u16;
    #[link_name = "__kabi_wrap_rmnet_core_ip_hdr"]
    pub fn ip_hdr(skb: *const sk_buff) -> *mut iphdr;
    #[link_name = "__kabi_wrap_rmnet_core_ip_is_fragment"]
    pub fn ip_is_fragment(iph: *const iphdr) -> bool;
    pub fn ipa_register_ipa_ready_cb(ipa_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data: *mut core::ffi::c_void) -> i32;
    pub fn ipa_register_rmnet_ll_cb(ipa_rmnet_ll_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data1: *mut core::ffi::c_void, ipa_rmnet_ll_stop_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data2: *mut core::ffi::c_void, ipa_rmnet_ll_rx_notify_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>, user_data3: *mut core::ffi::c_void) -> i32;
    pub fn ipa_rmnet_ll_xmit(skb: *mut sk_buff) -> i32;
    pub fn ipa_unregister_rmnet_ll_cb() -> i32;
    pub fn ipv6_ext_hdr(nexthdr: u8) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_ipv6_hdr"]
    pub fn ipv6_hdr(skb: *const sk_buff) -> *mut ipv6hdr;
    pub fn ipv6_skip_exthdr(arg0: *const sk_buff, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_kasan_check_write"]
    pub fn kasan_check_write(p: *const core::ffi::c_void, size: u32) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_add_rcu"]
    pub fn list_add_rcu(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_add_tail_rcu"]
    pub fn list_add_tail_rcu(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_del_rcu"]
    pub fn list_del_rcu(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_list_move_tail"]
    pub fn list_move_tail(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_list_splice_tail_init"]
    pub fn list_splice_tail_init(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_core_local_bh_disable"]
    pub fn local_bh_disable();
    #[link_name = "__kabi_wrap_rmnet_core_local_bh_enable"]
    pub fn local_bh_enable();
    #[link_name = "__kabi_wrap_rmnet_core_lockdep_rtnl_is_held"]
    pub fn lockdep_rtnl_is_held() -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn module_put(module: *mut module);
    #[link_name = "__kabi_wrap_rmnet_core_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_rmnet_core_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_nla_get_u16"]
    pub fn nla_get_u16(nla: *const nlattr) -> u16;
    #[link_name = "__kabi_wrap_rmnet_core_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_rmnet_core_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_nla_put_u16"]
    pub fn nla_put_u16(skb: *mut sk_buff, attrtype: i32, value: u16) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_nlmsg_data"]
    pub fn nlmsg_data(nlh: *const nlmsghdr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_nlmsg_end"]
    pub fn nlmsg_end(skb: *mut sk_buff, nlh: *mut nlmsghdr);
    #[link_name = "__kabi_wrap_rmnet_core_nlmsg_new"]
    pub fn nlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_core_ns_to_ktime"]
    pub fn ns_to_ktime(ns: u64) -> i64;
    #[link_name = "__kabi_wrap_rmnet_core_page_ref_count"]
    pub fn page_ref_count(page: *const page) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_page_ref_inc"]
    pub fn page_ref_inc(page: *mut page);
    pub fn pcpu_alloc_noprof(size: u64, align: u64, reserved: bool, gfp: u32) -> *mut core::ffi::c_void;
    pub fn register_pm_notifier(nb: *mut notifier_block) -> i32;
    pub fn rmnet_ctl_get_stats(s: *mut u64, n: i32) -> i32;
    pub fn rmnet_ctl_if() -> *mut rmnet_ctl_client_if;
    #[link_name = "__kabi_wrap_rmnet_core_rmnet_frag_data_ptr"]
    pub fn rmnet_frag_data_ptr(frag_desc: *mut rmnet_frag_descriptor) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_core_rmnet_map_data_ptr"]
    pub fn rmnet_map_data_ptr(skb: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_rmnet_core_rmnet_map_get_cmd_start"]
    pub fn rmnet_map_get_cmd_start(skb: *mut sk_buff) -> *mut rmnet_map_control_command;
    #[link_name = "__kabi_wrap_rmnet_core_rmnet_map_get_csum_valid"]
    pub fn rmnet_map_get_csum_valid(skb: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_rmnet_map_get_next_hdr_type"]
    pub fn rmnet_map_get_next_hdr_type(skb: *mut sk_buff) -> u8;
    pub fn rmnet_mem_get_pages_entry(gfp_mask: u32, order: u32, code: *mut i32, pageorder: *mut i32, id: u32) -> *mut page;
    pub fn rmnet_mem_pb_ind();
    pub fn rmnet_mem_put_page_entry(page: *mut page);
    pub fn rtnl_is_locked() -> i32;
    pub fn rtnl_link_register(ops: *mut rtnl_link_ops) -> i32;
    pub fn rtnl_link_unregister(ops: *mut rtnl_link_ops);
    pub fn rtnl_trylock() -> i32;
    pub fn rtnl_unicast(skb: *mut sk_buff, net: *mut net, pid: u32) -> i32;
    pub fn rtnl_unlock();
    #[link_name = "__kabi_wrap_rmnet_core_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_rmnet_core_sk_pacing_shift_update"]
    pub fn sk_pacing_shift_update(sk: *mut sock, val: i32);
    pub fn synchronize_rcu();
    #[link_name = "__kabi_wrap_rmnet_core_task_pid_nr"]
    pub fn task_pid_nr(tsk: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_tcp_hdr"]
    pub fn tcp_hdr(skb: *const sk_buff) -> *mut tcphdr;
    #[link_name = "__kabi_wrap_rmnet_core_test_and_set_bit"]
    pub fn test_and_set_bit(nr: i64, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_timespec64_sub"]
    pub fn timespec64_sub(lhs: timespec64, rhs: timespec64) -> timespec64;
    pub fn try_module_get(module: *mut module) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_u64_stats_fetch_begin"]
    pub fn u64_stats_fetch_begin(syncp: *const u64_stats_sync) -> u32;
    #[link_name = "__kabi_wrap_rmnet_core_u64_stats_fetch_retry"]
    pub fn u64_stats_fetch_retry(syncp: *const u64_stats_sync, start: u32) -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_u64_stats_update_begin"]
    pub fn u64_stats_update_begin(syncp: *mut u64_stats_sync);
    #[link_name = "__kabi_wrap_rmnet_core_u64_stats_update_end"]
    pub fn u64_stats_update_end(syncp: *mut u64_stats_sync);
    #[link_name = "__kabi_wrap_rmnet_core_udp_hdr"]
    pub fn udp_hdr(skb: *const sk_buff) -> *mut udphdr;
    pub fn unregister_pm_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: qcom_ipc (7 symbols) ---
    pub fn qmi_add_lookup(qmi: *mut qmi_handle, service: u32, version: u32, instance: u32) -> i32;
    pub fn qmi_handle_init(qmi: *mut qmi_handle, max_msg_len: u64, ops: *const qmi_ops, handlers: *const qmi_msg_handler) -> i32;
    pub fn qmi_handle_release(qmi: *mut qmi_handle);
    pub fn qmi_send_request(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, txn: *mut qmi_txn, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    pub fn qmi_txn_cancel(txn: *mut qmi_txn);
    pub fn qmi_txn_init(qmi: *mut qmi_handle, txn: *mut qmi_txn, ei: *const qmi_elem_info, c_struct: *mut core::ffi::c_void) -> i32;
    pub fn qmi_txn_wait(txn: *mut qmi_txn, timeout: u64) -> i32;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (10 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_rmnet_core_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_rmnet_core_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_rmnet_core_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_rmnet_core_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    #[link_name = "__kabi_wrap_rmnet_core_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_core_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_core_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_rmnet_core_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (8 symbols) ---
    pub fn hrtimer_cancel(timer: *mut hrtimer) -> i32;
    pub fn hrtimer_setup(timer: *mut hrtimer, function: Option<unsafe extern "C" fn(*mut hrtimer) -> u32>, clock_id: i32, mode: u32);
    #[link_name = "__kabi_wrap_rmnet_core_hrtimer_start"]
    pub fn hrtimer_start(timer: *mut hrtimer, tim: i64, mode: u32);
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn timer_delete(timer: *mut timer_list) -> i32;
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_rmnet_core_rmnet_config_1();
    pub fn __kabi_asm_rmnet_core_rmnet_config_2();
    pub fn __kabi_asm_rmnet_core_rmnet_handlers_3();
    pub fn __kabi_asm_rmnet_core_rmnet_module_4(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_core_rmnet_module_5(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_core_rmnet_vnd_6(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_core_qmi_rmnet_7();
    pub fn __kabi_asm_rmnet_core_qmi_rmnet_8();
    pub fn __kabi_asm_rmnet_core_qmi_rmnet_9();
    pub fn __kabi_asm_rmnet_core_qmi_rmnet_10();
    pub fn __kabi_asm_rmnet_core_qmi_rmnet_11();
    pub fn __kabi_asm_rmnet_core_qmi_rmnet_12();
    pub fn __kabi_asm_rmnet_core_qmi_rmnet_13();
    pub fn __kabi_asm_rmnet_core_dfc_qmap_14(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_core_rmnet_ll_qmap_15();
    // --- external kernel globals ---
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __per_cpu_offset: [u64; 32];
    pub static mut __this_module: module;
    pub static mut init_net: net;
    pub static mut jiffies: u64;
    pub static mut memstart_addr: i64;
    pub static qmi_response_type_v01_ei: [qmi_elem_info; 0];
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
