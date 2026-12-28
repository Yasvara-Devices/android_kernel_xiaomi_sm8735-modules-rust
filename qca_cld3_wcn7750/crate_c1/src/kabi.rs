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

// Kernel ABI Surface Summary (2137 total, 837 static-inline wrappers in kabi_glue.c, 3 asm helpers):
//   [driver    ] 11 symbols
//   [io        ] 2 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 15 symbols
//   [mm        ] 15 symbols
//   [net       ] 44 symbols
//   [other     ] 2002 symbols
//   [qcom_ipc  ] 3 symbols
//   [string    ] 8 symbols
//   [sync      ] 24 symbols
//   [time      ] 9 symbols

extern "C" {
    // --- subsystem: driver (11 symbols) ---
    pub fn debugfs_create_atomic_t(name: *const u8, mode: u16, parent: *mut dentry, value: *mut atomic_t);
    pub fn debugfs_create_blob(name: *const u8, mode: u16, parent: *mut dentry, blob: *mut debugfs_blob_wrapper) -> *mut dentry;
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u16(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u16);
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_u64(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    pub fn debugfs_create_u8(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u8);
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dev_alloc_skb"]
    pub fn dev_alloc_skb(length: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dev_consume_skb_any"]
    pub fn dev_consume_skb_any(skb: *mut sk_buff);
    // --- subsystem: io (2 symbols) ---
    pub fn memcpy_toio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    pub fn memset_io(addr: *mut core::ffi::c_void, val: i32, count: u64);
    // --- subsystem: irq_work (4 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_delayed_work(dwork: *mut delayed_work) -> bool;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    // --- subsystem: log (15 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn dump_stack();
    pub fn hex_dump_to_buffer(buf: *const core::ffi::c_void, len: u64, rowsize: i32, groupsize: i32, linebuf: *mut u8, linebuflen: u64, ascii: bool) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_seq_has_overflowed"]
    pub fn seq_has_overflowed(m: *mut seq_file) -> bool;
    pub fn seq_hex_dump(m: *mut seq_file, prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_open(arg0: *mut file, arg1: *const seq_operations) -> i32;
    pub fn seq_putc(m: *mut seq_file, c: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn seq_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn seq_vprintf(m: *mut seq_file, fmt: *const u8, args: __va_list);
    pub fn seq_write(seq: *mut seq_file, data: *const core::ffi::c_void, len: u64) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (15 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dma_mapping_error"]
    pub fn dma_mapping_error(dev: *mut device, dma_addr: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dma_sync_single_for_cpu"]
    pub fn dma_sync_single_for_cpu(dev: *mut device, addr: u64, size: u64, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dma_sync_single_for_device"]
    pub fn dma_sync_single_for_device(dev: *mut device, addr: u64, size: u64, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dma_unmap_single_attrs"]
    pub fn dma_unmap_single_attrs(dev: *mut device, addr: u64, size: u64, dir: u32, attrs: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    pub fn ksize(objp: *const core::ffi::c_void) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lowmem_page_address"]
    pub fn lowmem_page_address(page: *const page) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_put_page"]
    pub fn put_page(page: *mut page);
    pub fn vfree(addr: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_virt_to_head_page"]
    pub fn virt_to_head_page(x: *const core::ffi::c_void) -> *mut page;
    // --- subsystem: net (44 symbols) ---
    pub fn __netdev_alloc_skb(dev: *mut net_device, length: u32, gfp_mask: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___skb_frag_dma_map"]
    pub fn __skb_frag_dma_map(dev: *mut device, frag: *const skb_frag, offset: u64, size: u64, dir: u32) -> u64;
    pub fn alloc_netdev_mqs(sizeof_priv: i32, name: *const u8, name_assign_type: u8, setup: Option<unsafe extern "C" fn(*mut net_device)>, txqs: u32, rxqs: u32) -> *mut net_device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn build_skb(data: *mut core::ffi::c_void, frag_size: u32) -> *mut sk_buff;
    pub fn consume_skb(skb: *mut sk_buff);
    pub fn ether_setup(dev: *mut net_device);
    pub fn free_netdev(dev: *mut net_device);
    pub fn napi_build_skb(data: *mut core::ffi::c_void, frag_size: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    pub fn netif_carrier_off(dev: *mut net_device);
    pub fn netif_carrier_on(dev: *mut net_device);
    pub fn netif_receive_skb(skb: *mut sk_buff) -> i32;
    pub fn netif_rx(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_netif_tx_disable"]
    pub fn netif_tx_disable(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_netif_tx_start_all_queues"]
    pub fn netif_tx_start_all_queues(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_netif_wake_queue"]
    pub fn netif_wake_queue(dev: *mut net_device);
    pub fn register_netdev(dev: *mut net_device) -> i32;
    pub fn register_netdevice(dev: *mut net_device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_add_rx_frag"]
    pub fn skb_add_rx_frag(skb: *mut sk_buff, i: i32, page: *mut page, off: i32, size: i32, truesize: u32);
    pub fn skb_clone(skb: *mut sk_buff, priority: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_end_offset"]
    pub fn skb_end_offset(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_end_pointer"]
    pub fn skb_end_pointer(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_address_safe"]
    pub fn skb_frag_address_safe(frag: *const skb_frag) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_off"]
    pub fn skb_frag_off(frag: *const skb_frag) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_off_set"]
    pub fn skb_frag_off_set(frag: *mut skb_frag, offset: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_page"]
    pub fn skb_frag_page(frag: *const skb_frag) -> *mut page;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_ref"]
    pub fn skb_frag_ref(skb: *mut sk_buff, f: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_frag_size"]
    pub fn skb_frag_size(frag: *const skb_frag) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_get"]
    pub fn skb_get(skb: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_headlen"]
    pub fn skb_headlen(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_headroom"]
    pub fn skb_headroom(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_mac_header"]
    pub fn skb_mac_header(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_mark_for_recycle"]
    pub fn skb_mark_for_recycle(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_network_header"]
    pub fn skb_network_header(skb: *const sk_buff) -> *mut u8;
    pub fn skb_push(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_reserve"]
    pub fn skb_reserve(skb: *mut sk_buff, len: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_reset_tail_pointer"]
    pub fn skb_reset_tail_pointer(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_shared"]
    pub fn skb_shared(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_tailroom"]
    pub fn skb_tailroom(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skb_transport_header"]
    pub fn skb_transport_header(skb: *const sk_buff) -> *mut u8;
    pub fn skb_trim(skb: *mut sk_buff, len: u32);
    pub fn unregister_netdev(dev: *mut net_device);
    // --- subsystem: other (2002 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_GET_WMI_HDL_FROM_PDEV"]
    pub fn GET_WMI_HDL_FROM_PDEV(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_MAC_CONTEXT"]
    pub fn MAC_CONTEXT(handle: *mut opaque_mac_handle) -> *mut mac_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_MAC_HANDLE"]
    pub fn MAC_HANDLE(mac: *mut mac_context) -> *mut opaque_mac_handle;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __cds_get_context(module_id: u32, func: *const u8) -> *mut core::ffi::c_void;
    pub fn __cds_trigger_recovery(reason: u32, func: *const u8, line: u32);
    pub fn __compiletime_assert_1162();
    pub fn __compiletime_assert_1173();
    pub fn __compiletime_assert_1179();
    pub fn __compiletime_assert_1182();
    pub fn __compiletime_assert_1185();
    pub fn __compiletime_assert_1188();
    pub fn __compiletime_assert_1191();
    pub fn __compiletime_assert_1241();
    pub fn __compiletime_assert_1244();
    pub fn __compiletime_assert_1247();
    pub fn __compiletime_assert_1272();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___dsc_assert"]
    pub fn __dsc_assert(cond: bool, cond_str: *const u8, func: *const u8, line: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___ffs"]
    pub fn __ffs(word: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    pub fn __hdd_objmgr_get_vdev_by_user(link_info: *mut wlan_hdd_link_info, id: u32, func: *const u8) -> *mut wlan_objmgr_vdev;
    pub fn __hdd_objmgr_put_vdev_by_user(vdev: *mut wlan_objmgr_vdev, id: u32, func: *const u8);
    pub fn __hdd_validate_adapter(adapter: *mut hdd_adapter, func: *const u8) -> i32;
    pub fn __page_frag_cache_drain(page: *mut page, count: u32);
    pub fn __pm_relax(ws: *mut wakeup_source);
    pub fn __pm_stay_awake(ws: *mut wakeup_source);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_atomic_notifier_call"]
    pub fn __qdf_atomic_notifier_call(head: *mut atomic_notifier_head, v: u64, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_blocking_notfier_call"]
    pub fn __qdf_blocking_notfier_call(head: *mut blocking_notifier_head, v: u64, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_dma_dir_to_os"]
    pub fn __qdf_dma_dir_to_os(qdf_dir: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_iommu_domain_get_attr"]
    pub fn __qdf_iommu_domain_get_attr(domain: *mut iommu_domain, attr: u32, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_data"]
    pub fn __qdf_nbuf_data(skb: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_end_offset"]
    pub fn __qdf_nbuf_get_end_offset(nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_ext_list"]
    pub fn __qdf_nbuf_get_ext_list(head_buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_frag_addr"]
    pub fn __qdf_nbuf_get_frag_addr(nbuf: *mut sk_buff, idx: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_last_frag_list_nbuf"]
    pub fn __qdf_nbuf_get_last_frag_list_nbuf(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_get_nr_frags"]
    pub fn __qdf_nbuf_get_nr_frags(skb: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_has_fraglist"]
    pub fn __qdf_nbuf_has_fraglist(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_map_nbytes_single"]
    pub fn __qdf_nbuf_map_nbytes_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32, nbytes: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_trim_add_frag_size"]
    pub fn __qdf_nbuf_trim_add_frag_size(nbuf: *mut sk_buff, idx: u8, size: i32, truesize: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_nbuf_unmap_nbytes_single"]
    pub fn __qdf_nbuf_unmap_nbytes_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_record_nbuf_nbytes"]
    pub fn __qdf_record_nbuf_nbytes(nbytes: i32, dir: u32, is_mapped: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_register_atomic_notifier_chain"]
    pub fn __qdf_register_atomic_notifier_chain(head: *mut atomic_notifier_head, qnb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_register_blocking_notifier_chain"]
    pub fn __qdf_register_blocking_notifier_chain(head: *mut blocking_notifier_head, qnb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_talloc_fl"]
    pub fn __qdf_talloc_fl(parent: *const core::ffi::c_void, size: u64, func: *const u8, line: u16) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_test_bit"]
    pub fn __qdf_test_bit(nr: u32, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_tfree_fl"]
    pub fn __qdf_tfree_fl(ptr: *mut core::ffi::c_void, func: *const u8, line: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_generic_ip_pkt"]
    pub fn __qdf_trace_dp_rx_generic_ip_pkt(skb: *mut sk_buff, ip_proto: u8, ip_id: u16, trans_hdr_4_bytes: u32, latency: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_generic_ip_pkt_enabled"]
    pub fn __qdf_trace_dp_rx_generic_ip_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_pkt"]
    pub fn __qdf_trace_dp_rx_pkt(skb: *mut sk_buff, ether_type: u16, latency: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_pkt_enabled"]
    pub fn __qdf_trace_dp_rx_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_tcp_pkt"]
    pub fn __qdf_trace_dp_rx_tcp_pkt(skb: *mut sk_buff, tcp_seq_num: u32, tcp_ack_num: u32, srcport: u16, dstport: u16, latency: u64, status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_tcp_pkt_enabled"]
    pub fn __qdf_trace_dp_rx_tcp_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_udp_pkt"]
    pub fn __qdf_trace_dp_rx_udp_pkt(skb: *mut sk_buff, ip_id: u16, srcport: u16, dstport: u16, latency: u64, status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_udp_pkt_enabled"]
    pub fn __qdf_trace_dp_rx_udp_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_generic_ip_pkt"]
    pub fn __qdf_trace_dp_tx_comp_generic_ip_pkt(skb: *mut sk_buff, ip_proto: u8, ip_id: u16, trans_hdr_4_bytes: u32, latency: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_generic_ip_pkt_enabled"]
    pub fn __qdf_trace_dp_tx_comp_generic_ip_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_pkt"]
    pub fn __qdf_trace_dp_tx_comp_pkt(skb: *mut sk_buff, ether_type: u16, latency: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_pkt_enabled"]
    pub fn __qdf_trace_dp_tx_comp_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_tcp_pkt"]
    pub fn __qdf_trace_dp_tx_comp_tcp_pkt(skb: *mut sk_buff, tcp_seq_num: u32, tcp_ack_num: u32, srcport: u16, dstport: u16, latency: u64, status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_tcp_pkt_enabled"]
    pub fn __qdf_trace_dp_tx_comp_tcp_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_udp_pkt"]
    pub fn __qdf_trace_dp_tx_comp_udp_pkt(skb: *mut sk_buff, ip_id: u16, srcport: u16, dstport: u16, latency: u64, status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_udp_pkt_enabled"]
    pub fn __qdf_trace_dp_tx_comp_udp_pkt_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_noop"]
    pub fn __qdf_trace_noop(module: u32, format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_noop_ret"]
    pub fn __qdf_trace_noop_ret(module: u32, format: *const u8, ...) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_unregister_atomic_notifier_chain"]
    pub fn __qdf_unregister_atomic_notifier_chain(head: *mut atomic_notifier_head, qnb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___qdf_unregister_blocking_notifier_chain"]
    pub fn __qdf_unregister_blocking_notifier_chain(head: *mut blocking_notifier_head, qnb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___toupper"]
    pub fn __toupper(c: u8) -> u8;
    pub fn __wlan_hdd_validate_context(hdd_ctx: *mut hdd_context, func: *const u8) -> i32;
    pub fn __wlan_hdd_validate_vdev_id(vdev_id: u8, func: *const u8) -> i32;
    pub fn a_netbuf_pull(bufPtr: *mut core::ffi::c_void, len: i32) -> i32;
    pub fn a_netbuf_push(bufPtr: *mut core::ffi::c_void, len: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_aead_decrypt_assoc_req"]
    pub fn aead_decrypt_assoc_req(mac_ctx: *mut mac_context, session: *mut pe_session, assoc_req: *mut sDot11fAssocRequest, p_frame: *mut u8, n_frame: *mut u32, peer_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_aead_encrypt_assoc_rsp"]
    pub fn aead_encrypt_assoc_rsp(mac_ctx: *mut mac_context, pe_session: *mut pe_session, frame: *mut u8, payload: *mut u32, peer_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_aead_request_set_ad"]
    pub fn aead_request_set_ad(req: *mut aead_request, assoclen: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_aead_request_set_crypt"]
    pub fn aead_request_set_crypt(req: *mut aead_request, src: *mut scatterlist, dst: *mut scatterlist, cryptlen: u32, iv: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_aead_request_set_tfm"]
    pub fn aead_request_set_tfm(req: *mut aead_request, tfm: *mut crypto_aead);
    pub fn aes_encrypt(key: aes_encrypt_arg, out: *mut u8, r#in: *mut u8);
    pub fn aes_prepareenckey(key: *mut aes_enckey, in_key: *const u8, key_len: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_aes_zeroize_enckey"]
    pub fn aes_zeroize_enckey(key: *mut aes_enckey);
    pub fn ap_mlme_is_hidden_ssid_restart_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ap_mlme_set_hidden_ssid_restart_in_progress(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_arch_irqs_disabled_flags"]
    pub fn arch_irqs_disabled_flags(flags: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_arch_local_save_flags"]
    pub fn arch_local_save_flags() -> u64;
    pub fn audio_transport_switch_resp_tlv(wmi_hdl: *mut wmi_unified, req_type: u32, status: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_bmi_cleanup"]
    pub fn bmi_cleanup(scn: *mut ol_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_bmi_done"]
    pub fn bmi_done(ol_ctx: *mut ol_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_addba_requestprocess"]
    pub fn cdp_addba_requestprocess(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: u16, dialogtoken: u8, tid: u16, batimeout: u16, buffersize: u16, startseqnum: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_addba_resp_tx_completion"]
    pub fn cdp_addba_resp_tx_completion(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: u16, tid: u8, status: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_addba_responsesetup"]
    pub fn cdp_addba_responsesetup(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: u16, tid: u8, dialogtoken: *mut u8, statuscode: *mut u16, buffersize: *mut u16, batimeout: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_cfg_get_peer_unmap_conf_support"]
    pub fn cdp_cfg_get_peer_unmap_conf_support(soc: *mut cdp_soc_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_delba_process"]
    pub fn cdp_delba_process(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: u16, tid: i32, reasoncode: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_delba_tx_completion"]
    pub fn cdp_delba_tx_completion(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: u16, tid: u8, status: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_deregister_packetdump_cb"]
    pub fn cdp_deregister_packetdump_cb(soc: *mut cdp_soc_t, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_find_peer_exist"]
    pub fn cdp_find_peer_exist(soc: *mut cdp_soc_t, pdev_id: u8, peer_addr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_get_opmode"]
    pub fn cdp_get_opmode(soc: *mut cdp_soc_t, vdev_id: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_host_get_vdev_stats"]
    pub fn cdp_host_get_vdev_stats(soc: *mut cdp_soc_t, vdev_id: u8, buf: *mut cdp_vdev_stats, is_aggregate: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_attach"]
    pub fn cdp_mlo_dev_ctxt_attach(soc: *mut cdp_soc_t, vdev_id: u8, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_create"]
    pub fn cdp_mlo_dev_ctxt_create(soc: *mut cdp_soc_t, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_destroy"]
    pub fn cdp_mlo_dev_ctxt_destroy(soc: *mut cdp_soc_t, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_detach"]
    pub fn cdp_mlo_dev_ctxt_detach(soc: *mut cdp_soc_t, vdev_id: u8, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_peer_delete"]
    pub fn cdp_peer_delete(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, bitmap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_peer_delete_sync"]
    pub fn cdp_peer_delete_sync(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, delete_cb: Option<unsafe extern "C" fn(u8, u32, *mut u16) -> u32>, bitmap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_peer_teardown"]
    pub fn cdp_peer_teardown(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_register_packetdump_cb"]
    pub fn cdp_register_packetdump_cb(soc: *mut cdp_soc_t, pdev_id: u8, tx_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>, rx_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_set_peer_txq_flush_config"]
    pub fn cdp_set_peer_txq_flush_config(soc: *mut cdp_soc_t, vdev_id: u8, mac: *mut u8, ac: u8, tid: u32, policy: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_tid_update_ba_win_size"]
    pub fn cdp_tid_update_ba_win_size(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: u16, tid: u8, buffersize: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cdp_update_roaming_peer_in_vdev"]
    pub fn cdp_update_roaming_peer_in_vdev(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, auth_status: u32);
    pub fn cds_chan_to_freq(chan: u8) -> u32;
    pub fn cds_copy_hlp_info(input_dst_mac: *mut qdf_mac_addr, input_src_mac: *mut qdf_mac_addr, input_hlp_data_len: u16, input_hlp_data: *mut u8, output_dst_mac: *mut qdf_mac_addr, output_src_mac: *mut qdf_mac_addr, output_hlp_data_len: *mut u16, output_hlp_data: *mut u8);
    pub fn cds_flush_logs(is_fatal: u32, indicator: u32, reason_code: u32, dump_mac_trace: bool, recovery_needed: bool) -> u32;
    pub fn cds_get_and_reset_log_completion(is_fatal: *mut u32, indicator: *mut u32, reason_code: *mut u32, recovery_needed: *mut bool);
    pub fn cds_get_conparam() -> u32;
    pub fn cds_get_global_context() -> *mut core::ffi::c_void;
    pub fn cds_get_gmac_mmie_size() -> u8;
    pub fn cds_get_log_indicator() -> u32;
    pub fn cds_get_mmie_size() -> u8;
    pub fn cds_is_10_mhz_enabled() -> bool;
    pub fn cds_is_5_mhz_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cds_is_driver_recovering"]
    pub fn cds_is_driver_recovering() -> bool;
    pub fn cds_is_etsi_europe_country(country: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cds_is_load_or_unload_in_progress"]
    pub fn cds_is_load_or_unload_in_progress() -> bool;
    pub fn cds_is_multicast_logging() -> u8;
    pub fn cds_is_sub_20_mhz_enabled() -> bool;
    pub fn cds_is_wakelock_enabled() -> bool;
    pub fn cds_packet_alloc(size: u16, data: *mut *mut core::ffi::c_void, ppPacket: *mut *mut core::ffi::c_void) -> u32;
    pub fn cds_packet_free(pPacket: *mut core::ffi::c_void);
    pub fn cds_pkt_get_packet_length(pPacket: *mut cds_pkt_t, pPacketSize: *mut u16) -> u32;
    pub fn cds_pkt_return_packet(packet: *mut cds_pkt_t) -> u32;
    pub fn cds_set_multicast_logging(value: u8);
    pub fn cds_shutdown_notifier_register(cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> u32;
    pub fn cds_tdls_tx_rx_mgmt_event(event_id: u8, tx_rx: u8, r#type: u8, action_sub_type: u8, peer_mac: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_connect_bss"]
    pub fn cfg80211_connect_bss(dev: *mut net_device, bssid: *const u8, bss: *mut cfg80211_bss, req_ie: *const u8, req_ie_len: u64, resp_ie: *const u8, resp_ie_len: u64, status: i32, gfp: u32, timeout_reason: u32);
    pub fn cfg80211_connect_done(dev: *mut net_device, params: *mut cfg80211_connect_resp_params, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_connect_timeout"]
    pub fn cfg80211_connect_timeout(dev: *mut net_device, bssid: *const u8, req_ie: *const u8, req_ie_len: u64, gfp: u32, timeout_reason: u32);
    pub fn cfg80211_disconnected(dev: *mut net_device, reason: u16, ie: *const u8, ie_len: u64, locally_generated: bool, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_get_bss"]
    pub fn cfg80211_get_bss(wiphy: *mut wiphy, channel: *mut ieee80211_channel, bssid: *const u8, ssid: *const u8, ssid_len: u64, bss_type: u32, privacy: u32) -> *mut cfg80211_bss;
    pub fn cfg80211_inform_bss_frame_data(wiphy: *mut wiphy, data: *mut cfg80211_inform_bss, mgmt: *mut ieee80211_mgmt, len: u64, gfp: u32) -> *mut cfg80211_bss;
    pub fn cfg80211_pmksa_candidate_notify(dev: *mut net_device, index: i32, bssid: *const u8, preauth: bool, gfp: u32);
    pub fn cfg80211_put_bss(wiphy: *mut wiphy, bss: *mut cfg80211_bss);
    pub fn cfg80211_roamed(dev: *mut net_device, info: *mut cfg80211_roam_info, gfp: u32);
    pub fn cfg80211_scan_done(request: *mut cfg80211_scan_request, info: *mut cfg80211_scan_info);
    pub fn cfg80211_sched_scan_results(wiphy: *mut wiphy, reqid: u64);
    pub fn cfg80211_unlink_bss(wiphy: *mut wiphy, bss: *mut cfg80211_bss);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_vendor_cmd_alloc_reply_skb"]
    pub fn cfg80211_vendor_cmd_alloc_reply_skb(wiphy: *mut wiphy, approxlen: i32) -> *mut sk_buff;
    pub fn cfg80211_vendor_cmd_reply(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_vendor_event"]
    pub fn cfg80211_vendor_event(skb: *mut sk_buff, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_vendor_event_alloc"]
    pub fn cfg80211_vendor_event_alloc(wiphy: *mut wiphy, wdev: *mut wireless_dev, approxlen: i32, event_idx: i32, gfp: u32) -> *mut sk_buff;
    pub fn cfg_p2p_is_go_ignore_non_p2p_probe_req(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_p2p_is_roam_config_disabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_tdls_get_buffer_sta_enable(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_off_channel_enable(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_uapsd_mask(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn cfg_tdls_get_wmm_mode_enable(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ch_width_in_mhz"]
    pub fn ch_width_in_mhz(ch_width: u32) -> u16;
    pub fn cld80211_get_genl_family() -> *mut genl_family;
    pub fn cm_akm_roam_allowed(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn cm_diag_get_auth_enc_type_vdev_id(psoc: *mut wlan_objmgr_psoc, auth_type: *mut u8, ucast_cipher: *mut u8, mcast_cipher: *mut u8, vdev_id: u8);
    pub fn cm_ese_open_present(vdev: *mut wlan_objmgr_vdev, mlme_obj: *mut wlan_mlme_psoc_ext_obj, ese_version_present: bool) -> bool;
    pub fn cm_free_join_req(join_req: *mut cm_vdev_join_req);
    pub fn cm_get_rssi_snr_by_bssid(pdev: *mut wlan_objmgr_pdev, bssid: *mut qdf_mac_addr, rssi: *mut i8, snr: *mut i8) -> u32;
    pub fn cm_handle_disconnect_resp(msg: *mut scheduler_msg) -> u32;
    pub fn cm_is_ese_connection(vdev: *mut wlan_objmgr_vdev, ese_version_present: bool) -> bool;
    pub fn cm_is_fast_roam_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cm_is_open_mode"]
    pub fn cm_is_open_mode(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn cm_is_vdev_roaming(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn cm_is_vdevid_active(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn cm_is_vdevid_connected(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn cm_lookup_pmkid_using_bssid(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, pmk_cache: *mut wlan_crypto_pmksa) -> bool;
    pub fn cm_neighbor_roam_update_config(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, value: u8, reason: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cm_process_preauth_req"]
    pub fn cm_process_preauth_req(msg: *mut scheduler_msg) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cm_process_reassoc_req"]
    pub fn cm_process_reassoc_req(msg: *mut scheduler_msg) -> u32;
    pub fn cm_roam_beacon_loss_disconnect_event(psoc: *mut wlan_objmgr_psoc, bssid: qdf_mac_addr, vdev_id: u8) -> u32;
    pub fn cm_roam_control_restore_default_config(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn cm_roam_start_init_on_connect(pdev: *mut wlan_objmgr_pdev, vdev_id: u8);
    pub fn cm_send_sb_disconnect_req(msg: *mut scheduler_msg) -> u32;
    pub fn cm_stop_wait_for_key_timer(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn cm_update_pmk_cache_ft(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, pmk_cache: *mut wlan_crypto_pmksa);
    pub fn cm_update_session_assoc_ie(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, assoc_ie: *mut element_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cm_utf_attach"]
    pub fn cm_utf_attach(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cm_utf_detach"]
    pub fn cm_utf_detach(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_convert_cw"]
    pub fn convert_cw(cw: u16) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpuhp_remove_state"]
    pub fn cpuhp_remove_state(state: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpuhp_setup_state"]
    pub fn cpuhp_setup_state(state: i32, name: *const u8, startup: Option<unsafe extern "C" fn(u32) -> i32>, teardown: Option<unsafe extern "C" fn(u32) -> i32>) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumap_print_to_pagebuf"]
    pub fn cpumap_print_to_pagebuf(list: bool, buf: *mut u8, mask: *const cpumask) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_and"]
    pub fn cpumask_and(dstp: *mut cpumask, src1p: *const cpumask, src2p: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_andnot"]
    pub fn cpumask_andnot(dstp: *mut cpumask, src1p: *const cpumask, src2p: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_clear"]
    pub fn cpumask_clear(dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_clear_cpu"]
    pub fn cpumask_clear_cpu(cpu: i32, dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_copy"]
    pub fn cpumask_copy(dstp: *mut cpumask, srcp: *const cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_empty"]
    pub fn cpumask_empty(srcp: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_equal"]
    pub fn cpumask_equal(src1p: *const cpumask, src2p: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_first"]
    pub fn cpumask_first(srcp: *const cpumask) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_or"]
    pub fn cpumask_or(dstp: *mut cpumask, src1p: *const cpumask, src2p: *const cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_set_cpu"]
    pub fn cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_setall"]
    pub fn cpumask_setall(dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_test_cpu"]
    pub fn cpumask_test_cpu(cpu: i32, cpumask: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_cpumask_weight"]
    pub fn cpumask_weight(srcp: *const cpumask) -> u32;
    pub fn crypto_aead_encrypt(req: *mut aead_request) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_crypto_aead_reqsize"]
    pub fn crypto_aead_reqsize(tfm: *mut crypto_aead) -> u32;
    pub fn crypto_aead_setauthsize(tfm: *mut crypto_aead, authsize: u32) -> i32;
    pub fn crypto_aead_setkey(tfm: *mut crypto_aead, key: *const u8, keylen: u32) -> i32;
    pub fn crypto_alloc_aead(alg_name: *const u8, r#type: u32, mask: u32) -> *mut crypto_aead;
    pub fn crypto_alloc_shash(alg_name: *const u8, r#type: u32, mask: u32) -> *mut crypto_shash;
    pub fn crypto_alloc_skcipher(alg_name: *const u8, r#type: u32, mask: u32) -> *mut crypto_skcipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_crypto_free_aead"]
    pub fn crypto_free_aead(tfm: *mut crypto_aead);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_crypto_free_shash"]
    pub fn crypto_free_shash(tfm: *mut crypto_shash);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_crypto_free_skcipher"]
    pub fn crypto_free_skcipher(tfm: *mut crypto_skcipher);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_crypto_shash_final"]
    pub fn crypto_shash_final(desc: *mut shash_desc, out: *mut u8) -> i32;
    pub fn crypto_shash_init(desc: *mut shash_desc) -> i32;
    pub fn crypto_shash_setkey(tfm: *mut crypto_shash, key: *const u8, keylen: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_crypto_shash_update"]
    pub fn crypto_shash_update(desc: *mut shash_desc, data: *const u8, len: u32) -> i32;
    pub fn crypto_skcipher_decrypt(req: *mut skcipher_request) -> i32;
    pub fn crypto_skcipher_encrypt(req: *mut skcipher_request) -> i32;
    pub fn crypto_skcipher_setkey(tfm: *mut crypto_skcipher, key: *const u8, keylen: u32) -> i32;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn deregister_cld_cmd_cb(cmd_id: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_agile_sm_create"]
    pub fn dfs_agile_sm_create(dfs_soc_obj: *mut dfs_soc_priv_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_agile_sm_destroy"]
    pub fn dfs_agile_sm_destroy(dfs_soc_obj: *mut dfs_soc_priv_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_agile_soc_obj_init"]
    pub fn dfs_agile_soc_obj_init(dfs: *mut wlan_dfs, psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_allow_hw_pulses"]
    pub fn dfs_allow_hw_pulses(dfs: *mut wlan_dfs, allow_hw_pulses: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_bang_radar"]
    pub fn dfs_bang_radar(dfs: *mut wlan_dfs, indata: *mut core::ffi::c_void, insize: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_bwexpand_find_usr_cnf_chan"]
    pub fn dfs_bwexpand_find_usr_cnf_chan(dfs: *mut wlan_dfs) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_stop"]
    pub fn dfs_cac_stop(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_timer_attach"]
    pub fn dfs_cac_timer_attach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_timer_detach"]
    pub fn dfs_cac_timer_detach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_timer_reset"]
    pub fn dfs_cac_timer_reset(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_cac_valid_reset_for_freq"]
    pub fn dfs_cac_valid_reset_for_freq(dfs: *mut wlan_dfs, prevchan_freq: u16, prevchan_flags: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_cancel_cac_timer"]
    pub fn dfs_cancel_cac_timer(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_cancel_precac_timer"]
    pub fn dfs_cancel_precac_timer(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_clear_nolhistory"]
    pub fn dfs_clear_nolhistory(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_create_punc_sm"]
    pub fn dfs_create_punc_sm(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_deliver_cac_state_events"]
    pub fn dfs_deliver_cac_state_events(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_deliver_cac_state_events_for_prevchan"]
    pub fn dfs_deliver_cac_state_events_for_prevchan(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_destroy_punc_sm"]
    pub fn dfs_destroy_punc_sm(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_disable_radar_and_flush_pulses"]
    pub fn dfs_disable_radar_and_flush_pulses(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_false_radarfound_reset_vars"]
    pub fn dfs_false_radarfound_reset_vars(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_fetch_nol_ie_info"]
    pub fn dfs_fetch_nol_ie_info(dfs: *mut wlan_dfs, nol_ie_bandwidth: *mut u8, nol_ie_startfreq: *mut u16, nol_ie_bitmap: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_agile_detector_id"]
    pub fn dfs_get_agile_detector_id(dfs: *mut wlan_dfs) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_disable_radar_marking"]
    pub fn dfs_get_disable_radar_marking(dfs: *mut wlan_dfs) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_override_cac_timeout"]
    pub fn dfs_get_override_cac_timeout(dfs: *mut wlan_dfs, cac_timeout: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_override_precac_timeout"]
    pub fn dfs_get_override_precac_timeout(dfs: *mut wlan_dfs, precac_timeout: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_radars"]
    pub fn dfs_get_radars(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_rcsa_flags"]
    pub fn dfs_get_rcsa_flags(dfs: *mut wlan_dfs, is_rcsa_ie_sent: *mut bool, is_nol_ie_sent: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_thresholds"]
    pub fn dfs_get_thresholds(dfs: *mut wlan_dfs, param: *mut wlan_dfs_phyerr_param) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_handle_dfs_puncture_unpuncture"]
    pub fn dfs_handle_dfs_puncture_unpuncture(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_handle_nol_puncture"]
    pub fn dfs_handle_nol_puncture(dfs: *mut wlan_dfs, nolfreq: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_handle_radar_puncturing"]
    pub fn dfs_handle_radar_puncturing(dfs: *mut wlan_dfs, dfs_radar_bitmap: *mut u16, freq_list: *mut u16, num_channels: u8, is_ignore_radar_puncture: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_host_wait_timer_detach"]
    pub fn dfs_host_wait_timer_detach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_host_wait_timer_reset"]
    pub fn dfs_host_wait_timer_reset(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_init_chan_state_array"]
    pub fn dfs_init_chan_state_array(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_inject_synthetic_pulse_sequence"]
    pub fn dfs_inject_synthetic_pulse_sequence(dfs: *mut wlan_dfs, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_agile_precac_enabled"]
    pub fn dfs_is_agile_precac_enabled(dfs: *mut wlan_dfs) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_ap_cac_timer_running"]
    pub fn dfs_is_ap_cac_timer_running(dfs: *mut wlan_dfs) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_cac_required"]
    pub fn dfs_is_cac_required(dfs: *mut wlan_dfs, cur_chan: *mut dfs_channel, prev_chan: *mut dfs_channel, continue_current_cac: *mut bool, is_vap_restart: bool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_hw_mode_switch_in_progress"]
    pub fn dfs_is_hw_mode_switch_in_progress(dfs: *mut wlan_dfs) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_precac_done"]
    pub fn dfs_is_precac_done(dfs: *mut wlan_dfs, chan: *mut dfs_channel) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_precac_timer_running"]
    pub fn dfs_is_precac_timer_running(dfs: *mut wlan_dfs) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_radar_enabled"]
    pub fn dfs_is_radar_enabled(dfs: *mut wlan_dfs, ignore_dfs: *mut i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_attach"]
    pub fn dfs_main_attach(dfs: *mut wlan_dfs) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_detach"]
    pub fn dfs_main_detach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_timer_detach"]
    pub fn dfs_main_timer_detach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_main_timer_reset"]
    pub fn dfs_main_timer_reset(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_mark_precac_nol_for_freq"]
    pub fn dfs_mark_precac_nol_for_freq(dfs: *mut wlan_dfs, is_radar_found_on_secondary_seg: u8, detector_id: u8, freq: *mut u16, num_channels: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_mlme_acquire_radar_mode_switch_lock"]
    pub fn dfs_mlme_acquire_radar_mode_switch_lock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_mlme_release_radar_mode_switch_lock"]
    pub fn dfs_mlme_release_radar_mode_switch_lock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_override_cac_timeout"]
    pub fn dfs_override_cac_timeout(dfs: *mut wlan_dfs, cac_timeout: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_override_precac_timeout"]
    pub fn dfs_override_precac_timeout(dfs: *mut wlan_dfs, precac_timeout: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_postnol_attach"]
    pub fn dfs_postnol_attach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_print_precaclists"]
    pub fn dfs_print_precaclists(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_process_nol_ie_bitmap"]
    pub fn dfs_process_nol_ie_bitmap(dfs: *mut wlan_dfs, nol_ie_bandwidth: u8, nol_ie_startfreq: u16, nol_ie_bitmap: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_process_phyerr_filter_offload"]
    pub fn dfs_process_phyerr_filter_offload(dfs: *mut wlan_dfs, wlan_radar_event: *mut radar_event_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_process_radar_ind_on_agile_chan"]
    pub fn dfs_process_radar_ind_on_agile_chan(dfs: *mut wlan_dfs, radar_found: *mut radar_found_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_punc_sm_stop_all"]
    pub fn dfs_punc_sm_stop_all(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_puncture_cac_timer_detach"]
    pub fn dfs_puncture_cac_timer_detach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_radar_disable"]
    pub fn dfs_radar_disable(dfs: *mut wlan_dfs) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_radar_enable"]
    pub fn dfs_radar_enable(dfs: *mut wlan_dfs, no_cac: i32, opmode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_rcac_timer_deinit"]
    pub fn dfs_rcac_timer_deinit(dfs_soc_obj: *mut dfs_soc_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_rcac_timer_init"]
    pub fn dfs_rcac_timer_init(dfs_soc_obj: *mut dfs_soc_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_reset_precac_lists"]
    pub fn dfs_reset_precac_lists(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_reset_precaclists"]
    pub fn dfs_reset_precaclists(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_restart_rcac_on_nol_expiry"]
    pub fn dfs_restart_rcac_on_nol_expiry(dfs: *mut wlan_dfs) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_send_nol_ie_and_rcsa"]
    pub fn dfs_send_nol_ie_and_rcsa(dfs: *mut wlan_dfs, radar_found: *mut radar_found_info, nol_freq_list: *mut u16, num_channels: u8, wait_for_csa: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_set_precac_enable"]
    pub fn dfs_set_precac_enable(dfs: *mut wlan_dfs, precac_en: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_set_rcsa_flags"]
    pub fn dfs_set_rcsa_flags(dfs: *mut wlan_dfs, is_rcsa_ie_sent: bool, is_nol_ie_sent: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_set_thresholds"]
    pub fn dfs_set_thresholds(dfs: *mut wlan_dfs, threshtype: u32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_stacac_stop"]
    pub fn dfs_stacac_stop(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_start_cac_timer"]
    pub fn dfs_start_cac_timer(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_start_precac_timer_for_freq"]
    pub fn dfs_start_precac_timer_for_freq(dfs: *mut wlan_dfs, precac_chan_freq: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_switch_to_postnol_chan_if_nol_expired"]
    pub fn dfs_switch_to_postnol_chan_if_nol_expired(dfs: *mut wlan_dfs) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_translate_radar_params"]
    pub fn dfs_translate_radar_params(dfs: *mut wlan_dfs, radar_found: *mut radar_found_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_unmark_precac_nol_for_freq"]
    pub fn dfs_unmark_precac_nol_for_freq(dfs: *mut wlan_dfs, chan_freq: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_update_cac_elements"]
    pub fn dfs_update_cac_elements(dfs: *mut wlan_dfs, freq_list: *mut u16, num_chan: u8, dfs_chan: *mut dfs_channel, dfs_ev: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_attach"]
    pub fn dfs_zero_cac_attach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_detach"]
    pub fn dfs_zero_cac_detach(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_reset"]
    pub fn dfs_zero_cac_reset(dfs: *mut wlan_dfs);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_timer_detach"]
    pub fn dfs_zero_cac_timer_detach(dfs_soc_obj: *mut dfs_soc_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dfs_zero_cac_timer_init"]
    pub fn dfs_zero_cac_timer_init(dfs_soc_obj: *mut dfs_soc_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_dph_compare_mac_addr"]
    pub fn dph_compare_mac_addr(addr1: *mut u8, addr2: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_eth_hdr"]
    pub fn eth_hdr(skb: *const sk_buff) -> *mut ethhdr;
    pub fn eth_type_trans(skb: *mut sk_buff, dev: *mut net_device) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ether_addr_copy"]
    pub fn ether_addr_copy(dst: *mut u8, src: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ether_addr_equal"]
    pub fn ether_addr_equal(addr1: *const u8, addr2: *const u8) -> bool;
    pub fn extract_audio_transport_switch_req_event_tlv(wmi_handle: *mut wmi_unified, event: *mut u8, len: u32, req_type: *mut u32) -> u32;
    pub fn extract_oob_connect_response_event_tlv(wmi_handle: *mut wmi_unified, event: *mut u8, len: u32, response: *mut wmi_oob_connect_response_event) -> u32;
    pub fn firmware_request_nowarn(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_genlmsg_cancel"]
    pub fn genlmsg_cancel(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_genlmsg_multicast_netns"]
    pub fn genlmsg_multicast_netns(family: *const genl_family, net: *mut net, skb: *mut sk_buff, portid: u32, group: u32, flags: u32) -> i32;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_get_order"]
    pub fn get_order(size: u64) -> i32;
    pub fn get_random_bytes(buf: *mut core::ffi::c_void, len: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_get_task_struct"]
    pub fn get_task_struct(t: *mut task_struct) -> *mut task_struct;
    pub fn get_tsf_stats_for_csa_tlv(wmi_hdl: *mut wmi_unified, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_get_wmi_unified_hdl_from_pdev"]
    pub fn get_wmi_unified_hdl_from_pdev(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_get_wmi_unified_hdl_from_psoc"]
    pub fn get_wmi_unified_hdl_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    pub fn hdd_adapter_disable_all_links(adapter: *mut hdd_adapter, clear_macaddr: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_hdd_adapter_get_index_of_link_info"]
    pub fn hdd_adapter_get_index_of_link_info(link_info: *mut wlan_hdd_link_info) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_hdd_adapter_get_next_active_link_info"]
    pub fn hdd_adapter_get_next_active_link_info(adapter: *mut hdd_adapter, link_info: *mut *mut wlan_hdd_link_info);
    pub fn hdd_adapter_update_mlo_mgr_mac_addr(adapter: *mut hdd_adapter);
    pub fn hdd_cm_save_connected_links_info(self_mac: *mut qdf_mac_addr, bssid: *mut qdf_mac_addr, link_id: i32) -> u32;
    pub fn hdd_dynamic_mac_address_set(link_info: *mut wlan_hdd_link_info, mac_addr: qdf_mac_addr, mld_addr: qdf_mac_addr, update_self_peer: bool, skip_reattach: bool) -> i32;
    pub fn hdd_get_adapter_by_ifindex(hdd_ctx: *mut hdd_context, if_index: u32) -> *mut hdd_adapter;
    pub fn hdd_get_conparam() -> u32;
    pub fn hdd_get_link_info_by_vdev(hdd_ctx: *mut hdd_context, vdev_id: u32) -> *mut wlan_hdd_link_info;
    pub fn hdd_is_connection_in_progress(out_vdev_id: *mut u8, out_reason: *mut u32) -> bool;
    pub fn hdd_link_rej_mac_addr_update(ieee_rej_link_id: u8, ieee_acc_link_id: u8, vdev_id: u8) -> u32;
    pub fn hdd_link_switch_vdev_mac_addr_update(ieee_old_link_id: i32, ieee_new_link_id: i32, vdev_id: u8) -> u32;
    pub fn hdd_mlo_dev_t2lm_notify_link_update(vdev: *mut wlan_objmgr_vdev, t2lm: *mut wlan_t2lm_info) -> u32;
    pub fn hdd_napi_enabled(id: i32) -> i32;
    pub fn hdd_remove_vlp_depriority_channels(pdev: *mut wlan_objmgr_pdev, ch_freq_list: *mut u16, num_channels: *mut u32);
    pub fn hdd_roam_vdev_mac_addr_update(vdev: *mut wlan_objmgr_vdev, old_self_mac: *mut qdf_mac_addr, new_self_mac: *mut qdf_mac_addr) -> u32;
    pub fn hdd_sap_is_acs_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn hif_disable_isr(hif_hdl: *mut hif_opaque_softc);
    pub fn hif_get_target_info_handle(hif_ctx: *mut hif_opaque_softc) -> *mut hif_target_info;
    pub fn hif_pm_runtime_allow_suspend(lock: *mut hif_pm_runtime_lock) -> i32;
    pub fn hif_pm_runtime_prevent_suspend(lock: *mut hif_pm_runtime_lock) -> i32;
    pub fn hif_pm_runtime_prevent_suspend_sync(lock: *mut hif_pm_runtime_lock) -> i32;
    pub fn hif_reset_soc(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_rtpm_deregister(id: u32) -> u32;
    pub fn hif_rtpm_get(r#type: u8, id: u32) -> u32;
    pub fn hif_rtpm_put(r#type: u8, id: u32) -> u32;
    pub fn hif_rtpm_register(id: u32, hif_rtpm_cbk: Option<unsafe extern "C" fn()>) -> u32;
    pub fn hif_rtpm_sync_resume() -> u32;
    pub fn hif_runtime_lock_deinit(lock: *mut hif_pm_runtime_lock);
    pub fn hif_runtime_lock_init(lock: *mut qdf_runtime_lock, name: *const u8) -> i32;
    pub fn htc_connect_service(HTCHandle: *mut opaque_htc_handle, pConnectReq: *mut htc_service_connect_req, pConnectResp: *mut htc_service_connect_resp) -> u32;
    pub fn htc_create(ol_sc: *mut core::ffi::c_void, pInfo: *mut htc_init_info, osdev: *mut __qdf_device, con_mode: u32) -> *mut opaque_htc_handle;
    pub fn htc_destroy(HTCHandle: *mut opaque_htc_handle);
    pub fn htc_send_pkt(htc_handle: *mut opaque_htc_handle, htc_packet: *mut _HTC_PACKET) -> u32;
    pub fn htc_set_nodrop_pkt(HTCHandle: *mut opaque_htc_handle, isNodropPkt: bool);
    pub fn htc_start(HTCHandle: *mut opaque_htc_handle) -> u32;
    pub fn htc_stop(HTCHandle: *mut opaque_htc_handle);
    pub fn htc_wait_target(HTCHandle: *mut opaque_htc_handle) -> u32;
    pub fn idr_alloc(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_destroy(arg0: *mut idr);
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_idr_init"]
    pub fn idr_init(idr: *mut idr);
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ieee80211_get_DA"]
    pub fn ieee80211_get_DA(hdr: *mut ieee80211_hdr) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ieee80211_get_channel"]
    pub fn ieee80211_get_channel(wiphy: *mut wiphy, freq: i32) -> *mut ieee80211_channel;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ieee80211_get_radiotap_len"]
    pub fn ieee80211_get_radiotap_len(data: *const u8) -> u16;
    pub fn if_mgr_deliver_event(vdev: *mut wlan_objmgr_vdev, event: u32, event_data: *mut if_mgr_event_data) -> u32;
    pub fn if_mgr_is_beacon_interval_valid(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, candidate: *mut validate_bss_data) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ip6_flow_hdr"]
    pub fn ip6_flow_hdr(hdr: *mut ipv6hdr, tclass: u32, flowlabel: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ip6_flowinfo"]
    pub fn ip6_flowinfo(hdr: *const ipv6hdr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ip6_flowlabel"]
    pub fn ip6_flowlabel(hdr: *const ipv6hdr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ip6_tclass"]
    pub fn ip6_tclass(flowinfo: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ip_hdr"]
    pub fn ip_hdr(skb: *const sk_buff) -> *mut iphdr;
    pub fn ipv6_skip_exthdr(arg0: *const sk_buff, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_adaptive_11r_oui"]
    pub fn is_adaptive_11r_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_atheros_extcap_oui"]
    pub fn is_atheros_extcap_oui(frm: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_atheros_oui"]
    pub fn is_atheros_oui(frm: *const u8) -> bool;
    pub fn is_bigtk(keyix: u16) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_broadcast_ether_addr"]
    pub fn is_broadcast_ether_addr(addr: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_bwnss_oui"]
    pub fn is_bwnss_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_extender_oui"]
    pub fn is_extender_oui(frm: *mut u8) -> bool;
    pub fn is_gtk(keyix: u16) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_ht_cap"]
    pub fn is_ht_cap(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_ht_info"]
    pub fn is_ht_info(frm: *mut u8) -> bool;
    pub fn is_igtk(keyix: u16) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_interop_vht"]
    pub fn is_interop_vht(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_mbo_oce_oui"]
    pub fn is_mbo_oce_oui(frm: *const u8) -> bool;
    pub fn is_multi_link_roam(sync_ind: *mut roam_offload_synch_ind) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_multicast_ether_addr"]
    pub fn is_multicast_ether_addr(addr: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_noise_floor_invalid"]
    pub fn is_noise_floor_invalid(noise_floor: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_p2p_oui"]
    pub fn is_p2p_oui(frm: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_qca_son_oui"]
    pub fn is_qca_son_oui(frm: *mut u8, whc_subtype: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_qcn_oui"]
    pub fn is_qcn_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_sae_single_pmk_oui"]
    pub fn is_sae_single_pmk_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_sfa_oui"]
    pub fn is_sfa_oui(frm: *mut u8) -> bool;
    pub fn is_valid_keyix(keyix: u16) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_vendor_rsnxo_oui"]
    pub fn is_vendor_rsnxo_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_vendor_wifi6_rsno_oui"]
    pub fn is_vendor_wifi6_rsno_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_vendor_wifi7_rsno_oui"]
    pub fn is_vendor_wifi7_rsno_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_wcn_oui"]
    pub fn is_wcn_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_wme_info"]
    pub fn is_wme_info(frm: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_wme_param"]
    pub fn is_wme_param(frm: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_wpa_oui"]
    pub fn is_wpa_oui(frm: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_is_wps_oui"]
    pub fn is_wps_oui(frm: *const u8) -> bool;
    pub fn kthread_complete_and_exit(arg0: *mut completion, arg1: i64);
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_should_stop() -> bool;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_add_fils_data_to_auth_rsp_frame"]
    pub fn lim_add_fils_data_to_auth_rsp_frame(session: *mut pe_session, body: *mut u8, peer_mac_addr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_add_ft_sta_self"]
    pub fn lim_add_ft_sta_self(mac: *mut mac_context, assocId: u16, pe_session: *mut pe_session) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_admit_control_add_sta"]
    pub fn lim_admit_control_add_sta(mac: *mut mac_context, staAddr: *mut u8, alloc: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_connect_skip_join_for_gc"]
    pub fn lim_connect_skip_join_for_gc(pe_session: *mut pe_session) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_copy_u16"]
    pub fn lim_copy_u16(ptr: *mut u8, u16Val: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_copy_u16_be"]
    pub fn lim_copy_u16_be(ptr: *mut u8, u16_val: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_crc_update"]
    pub fn lim_crc_update(crc: u32, x: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_create_timers_host_roam"]
    pub fn lim_create_timers_host_roam(mac_ctx: *mut mac_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_deactivate_and_change_timer_host_roam"]
    pub fn lim_deactivate_and_change_timer_host_roam(mac_ctx: *mut mac_context, timer_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_deactivate_timers_host_roam"]
    pub fn lim_deactivate_timers_host_roam(mac_ctx: *mut mac_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_delete_timers_host_roam"]
    pub fn lim_delete_timers_host_roam(mac_ctx: *mut mac_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_ft_cleanup_pre_auth_info"]
    pub fn lim_ft_cleanup_pre_auth_info(mac: *mut mac_context, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_chan_switch_puncture"]
    pub fn lim_get_chan_switch_puncture(session: *mut pe_session) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_fils_info"]
    pub fn lim_get_fils_info(pe_session: *mut pe_session, peer_mac_addr: *mut u8) -> *mut pe_fils_session;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_ielen_from_bss_description"]
    pub fn lim_get_ielen_from_bss_description(pBssDescr: *mut bss_description) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_mgmt_staid"]
    pub fn lim_get_mgmt_staid(mac: *mut mac_context, staid: *mut u16, pe_session: *mut pe_session) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_phy_mode"]
    pub fn lim_get_phy_mode(mac: *mut mac_context, phyMode: *mut u32, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_punc_chan_bit_map"]
    pub fn lim_get_punc_chan_bit_map(session: *mut pe_session) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_rf_band"]
    pub fn lim_get_rf_band(chan_freq: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_rf_band_new"]
    pub fn lim_get_rf_band_new(mac: *mut mac_context, band: *mut u32, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_session_he_frag_cap"]
    pub fn lim_get_session_he_frag_cap(session: *mut pe_session) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_sme_state"]
    pub fn lim_get_sme_state(mac: *mut mac_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_u16"]
    pub fn lim_get_u16(ptr: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_u16_be"]
    pub fn lim_get_u16_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_get_u32"]
    pub fn lim_get_u32(ptr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_handle_add_bss_in_re_assoc_context"]
    pub fn lim_handle_add_bss_in_re_assoc_context(mac: *mut mac_context, sta: *mut sDphHashNode, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_handle_del_bss_in_re_assoc_context"]
    pub fn lim_handle_del_bss_in_re_assoc_context(mac: *mut mac_context, sta: *mut sDphHashNode, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_handle_ft_pre_auth_rsp"]
    pub fn lim_handle_ft_pre_auth_rsp(mac: *mut mac_context, status: u32, auth_rsp: *mut u8, auth_rsp_len: u16, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_increase_fils_sequence_number"]
    pub fn lim_increase_fils_sequence_number(session_entry: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_install_fils_key"]
    pub fn lim_install_fils_key(pe_session: *mut pe_session, mac_addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_add_sta_params_eht_capable"]
    pub fn lim_is_add_sta_params_eht_capable(add_sta_params: *mut tAddStaParams) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_fils_connection"]
    pub fn lim_is_fils_connection(pe_session: *mut pe_session) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_he_6ghz_band"]
    pub fn lim_is_he_6ghz_band(session: *mut pe_session) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_reassoc_in_progress"]
    pub fn lim_is_reassoc_in_progress(mac_ctx: *mut mac_context, pe_session: *mut pe_session) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_roam_synch_in_progress"]
    pub fn lim_is_roam_synch_in_progress(psoc: *mut wlan_objmgr_psoc, pe_session: *mut pe_session) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_session_eht_capable"]
    pub fn lim_is_session_eht_capable(session: *mut pe_session) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_session_he_capable"]
    pub fn lim_is_session_he_capable(session: *mut pe_session) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_sta_eht_capable"]
    pub fn lim_is_sta_eht_capable(sta_ds: *mut sDphHashNode) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_is_sta_he_capable"]
    pub fn lim_is_sta_he_capable(sta_ds: *mut sDphHashNode) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_passthrough_deinit_session"]
    pub fn lim_passthrough_deinit_session(mac_ptr: *mut mac_context, msg: *mut sir_delete_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_passthrough_init_session"]
    pub fn lim_passthrough_init_session(mac_ptr: *mut mac_context, msg: *mut sir_create_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_passthrough_peer_setup"]
    pub fn lim_passthrough_peer_setup(mac: *mut mac_context, msg: *mut sir_passthru_peer_setup_msg);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_passthru_add_sta_rsp"]
    pub fn lim_passthru_add_sta_rsp(mac_ctx: *mut mac_context, session: *mut pe_session, add_sta_rsp: *mut tAddStaParams);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_passthru_peer_del"]
    pub fn lim_passthru_peer_del(mac: *mut mac_context, msg: *mut sir_passthru_peer_del_msg);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_post_mlm_message"]
    pub fn lim_post_mlm_message(mac: *mut mac_context, msgType: u32, msg_buf: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_post_msg_to_process_deferred_queue"]
    pub fn lim_post_msg_to_process_deferred_queue(mac: *mut mac_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_post_reassoc_failure"]
    pub fn lim_post_reassoc_failure(mac_ctx: *mut mac_context, res_code: u32, prot_status: u16, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_post_sme_message"]
    pub fn lim_post_sme_message(mac: *mut mac_context, msgType: u32, msg_buf: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_process_ft_preauth_rsp_timeout"]
    pub fn lim_process_ft_preauth_rsp_timeout(mac: *mut mac_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_process_mlm_ft_reassoc_req"]
    pub fn lim_process_mlm_ft_reassoc_req(mac: *mut mac_context, reassoc_req: *mut sLimMlmReassocReq);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_process_mlm_reassoc_cnf"]
    pub fn lim_process_mlm_reassoc_cnf(mac_ctx: *mut mac_context, msg: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_process_mlm_reassoc_req"]
    pub fn lim_process_mlm_reassoc_req(mac_ctx: *mut mac_context, reassoc_req: *mut sLimMlmReassocReq);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_process_rx_scan_handler"]
    pub fn lim_process_rx_scan_handler(vdev: *mut wlan_objmgr_vdev, event: *mut scan_event, arg: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_process_sta_mlm_add_bss_rsp_ft"]
    pub fn lim_process_sta_mlm_add_bss_rsp_ft(mac: *mut mac_context, add_bss_rsp: *mut add_bss_rsp, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_restore_pre_reassoc_state"]
    pub fn lim_restore_pre_reassoc_state(mac_ctx: *mut mac_context, res_code: u32, prot_status: u16, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_select_cb_mode"]
    pub fn lim_select_cb_mode(sta: *mut sDphHashNode, pe_session: *mut pe_session, channel: u8, chan_bw: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_send_reassoc_req_mgmt_frame"]
    pub fn lim_send_reassoc_req_mgmt_frame(mac_ctx: *mut mac_context, reassoc_req: *mut sLimMlmReassocReq, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_send_retry_reassoc_req_frame"]
    pub fn lim_send_retry_reassoc_req_frame(mac: *mut mac_context, pMlmReassocReq: *mut sLimMlmReassocReq, pe_session: *mut pe_session);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_set_chan_switch_puncture"]
    pub fn lim_set_chan_switch_puncture(session: *mut pe_session, punct_bitmap: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_sta_reassoc_error_handler"]
    pub fn lim_sta_reassoc_error_handler(param: *mut reassoc_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_sys_process_mmh_msg_api"]
    pub fn lim_sys_process_mmh_msg_api(mac: *mut mac_context, msg: *mut scheduler_msg);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_truncate_ppet"]
    pub fn lim_truncate_ppet(ppet: *mut u8, max_len: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lim_verify_fils_params_assoc_req"]
    pub fn lim_verify_fils_params_assoc_req(mac_ctx: *mut mac_context, session_entry: *mut pe_session, assoc_req: *mut sSirAssocReq, peer_mac_addr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_list_cut_position"]
    pub fn list_cut_position(list: *mut list_head, head: *mut list_head, entry: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_list_splice_tail_init"]
    pub fn list_splice_tail_init(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_lmac_is_host_dfs_check_support_enabled"]
    pub fn lmac_is_host_dfs_check_support_enabled(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mgmt_txrx_frame_hex_dump(frame_data: *mut core::ffi::c_void, frame_len: i32, is_tx: bool);
    pub fn ml_is_nlink_service_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ml_peerlist_lock_acquire"]
    pub fn ml_peerlist_lock_acquire(ml_peerlist: *mut wlan_mlo_peer_list);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ml_peerlist_lock_release"]
    pub fn ml_peerlist_lock_release(ml_peerlist: *mut wlan_mlo_peer_list);
    pub fn ml_post_get_link_state_msg(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_add_twt_session(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8);
    pub fn mlme_clear_ext_opr_rate(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_clear_mcs_rate(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_free_aid(vdev: *mut wlan_objmgr_vdev, assoc_id: u16);
    pub fn mlme_free_sae_auth_retry(vdev: *mut wlan_objmgr_vdev);
    pub fn mlme_get_aid(vdev: *mut wlan_objmgr_vdev) -> u16;
    pub fn mlme_get_assoc_type(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_get_bigtk_support(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_get_bss_11be_allowed(psoc: *mut wlan_objmgr_psoc, bssid: *mut qdf_mac_addr, ie_data: *mut u8, ie_length: u32) -> bool;
    pub fn mlme_get_cac_required(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_get_dynamic_oce_flags(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    pub fn mlme_get_dynamic_vdev_config(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains;
    pub fn mlme_get_ext_opr_rate(vdev: *mut wlan_objmgr_vdev, dst: *mut u8, len: u64) -> u64;
    pub fn mlme_get_follow_ap_edca_flag(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_get_ini_vdev_config(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains;
    pub fn mlme_get_max_he_mcs_idx(mcs_ch_width: u32, hecap_rxmcsnssmap: *mut u16, hecap_txmcsnssmap: *mut u16) -> u8;
    pub fn mlme_get_max_vht_mcs_idx(rx_vht_mcs_map: u16, tx_vht_mcs_map: u16) -> u8;
    pub fn mlme_get_peer_mic_len(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, peer_mac: *mut u8, mic_len: *mut u8, mic_hdr_len: *mut u8) -> u32;
    pub fn mlme_get_peer_phymode(psoc: *mut wlan_objmgr_psoc, mac: *mut u8, peer_phymode: *mut u32) -> u32;
    pub fn mlme_get_psoc_ext_obj_fl(psoc: *mut wlan_objmgr_psoc, func: *const u8, line: u32) -> *mut wlan_mlme_psoc_ext_obj;
    pub fn mlme_get_reconn_after_assoc_timeout_flag(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlme_get_roam_state(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn mlme_get_sae_auth_retry(vdev: *mut wlan_objmgr_vdev) -> *mut sae_auth_retry;
    pub fn mlme_get_tdls_chan_switch_prohibited(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_get_user_ps(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlme_get_vdev_wifi_std(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_get_wep_key(vdev: *mut wlan_objmgr_vdev, wep_params: *mut wlan_mlme_wep_cfg, wep_keyid: u32, default_key: *mut u8, key_len: *mut u64) -> u32;
    pub fn mlme_init_all_peers_twt_context(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dialog_id: u8) -> u32;
    pub fn mlme_init_twt_context(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8) -> u32;
    pub fn mlme_is_chan_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_is_connection_fail(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_is_notify_co_located_ap_update_rnr(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_is_twt_notify_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> bool;
    pub fn mlme_max_chan_switch_is_set(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn mlme_sap_set_twt_all_peers_cmd_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dialog_id: u8, cmd: u32) -> u32;
    pub fn mlme_sap_twt_peer_is_cmd_in_progress(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8, cmd: u32) -> bool;
    pub fn mlme_set_assoc_type(vdev: *mut wlan_objmgr_vdev, assoc_type: u32) -> u32;
    pub fn mlme_set_best_6g_power_type(vdev: *mut wlan_objmgr_vdev, best_6g_power_type: u32);
    pub fn mlme_set_cac_required(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_chan_switch_in_progress(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_connection_fail(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_ext_opr_rate(vdev: *mut wlan_objmgr_vdev, src: *mut u8, len: u64) -> u32;
    pub fn mlme_set_follow_ap_edca_flag(vdev: *mut wlan_objmgr_vdev, flag: bool);
    pub fn mlme_set_is_mscs_req_sent(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_mbssid_info(vdev: *mut wlan_objmgr_vdev, mbssid_info: *mut scan_mbssid_info, freq: u32) -> u32;
    pub fn mlme_set_mcs_rate(vdev: *mut wlan_objmgr_vdev, src: *mut u8, len: u64) -> u32;
    pub fn mlme_set_notify_co_located_ap_update_rnr(vdev: *mut wlan_objmgr_vdev, upt_rnr: bool);
    pub fn mlme_set_opr_rate(vdev: *mut wlan_objmgr_vdev, src: *mut u8, len: u64) -> u32;
    pub fn mlme_set_osif_cm_cb(osif_cm_ops: Option<unsafe extern "C" fn() -> *mut mlme_cm_ops>);
    pub fn mlme_set_osif_vdev_mgr_cb(mlme_vdev_mgr_osif_ops: Option<unsafe extern "C" fn() -> *mut mlme_vdev_mgr_ops>);
    pub fn mlme_set_peer_assoc_rsp_ie(psoc: *mut wlan_objmgr_psoc, peer_addr: *mut u8, ie: *mut element_info);
    pub fn mlme_set_peer_disconnect_ies(vdev: *mut wlan_objmgr_vdev, ie: *mut element_info);
    pub fn mlme_set_reconn_after_assoc_timeout_flag(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, flag: bool);
    pub fn mlme_set_supplicant_disabled_roaming(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, val: bool);
    pub fn mlme_set_tdls_chan_switch_prohibited(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_tdls_prohibited(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_twt_command_in_progress(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8, cmd: u32) -> u32;
    pub fn mlme_set_user_ps(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ps_enable: bool) -> u32;
    pub fn mlme_set_vdev_start_failed(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_store_fw_scan_channels(psoc: *mut wlan_objmgr_psoc, chan_list: *mut sSirUpdateChan) -> u32;
    pub fn mlme_twt_any_peer_cmd_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dialog_id: u8, cmd: u32) -> bool;
    pub fn mlme_twt_is_command_in_progress(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8, cmd: u32, pactive_cmd: *mut u32) -> bool;
    pub fn mlme_twt_set_wait_for_notify(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, is_set: bool);
    pub fn mlme_update_freq_in_scan_start_req(vdev: *mut wlan_objmgr_vdev, req: *mut scan_start_request, scan_ch_width: u32, scan_freq: u32, cen320_freq: u32) -> u32;
    pub fn mlme_vdev_self_peer_create(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_vdev_self_peer_delete(self_peer_del_msg: *mut scheduler_msg) -> u32;
    pub fn mlo_ap_get_vdev_list(vdev: *mut wlan_objmgr_vdev, vdev_count: *mut u16, wlan_vdev_list: *mut *mut wlan_objmgr_vdev);
    pub fn mlo_check_if_all_links_up(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_check_if_all_vdev_up(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_connect(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_connect_req) -> u32;
    pub fn mlo_disconnect(vdev: *mut wlan_objmgr_vdev, source: u32, reason_code: u32, bssid: *mut qdf_mac_addr) -> u32;
    pub fn mlo_free_aid(vdev: *mut wlan_objmgr_vdev, assoc_id: u16) -> u32;
    pub fn mlo_get_aid(vdev: *mut wlan_objmgr_vdev) -> u16;
    pub fn mlo_get_assoc_rsp(vdev: *mut wlan_objmgr_vdev, assoc_rsp_frame: *mut element_info);
    pub fn mlo_get_link_mac_addr_from_reassoc_rsp(vdev: *mut wlan_objmgr_vdev, link_mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn mlo_get_link_state_register_resp_cb(vdev: *mut wlan_objmgr_vdev, req: *mut ml_link_state_cmd_info) -> u32;
    pub fn mlo_get_mlpeer(ml_dev: *mut wlan_mlo_dev_context, ml_addr: *const qdf_mac_addr) -> *mut wlan_mlo_peer_context;
    pub fn mlo_get_sta_link_mac_addr(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind, link_mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn mlo_get_tsf_sync_support() -> bool;
    pub fn mlo_get_vdev_by_link_id(vdev: *mut wlan_objmgr_vdev, link_id: u8, id: u32) -> *mut wlan_objmgr_vdev;
    pub fn mlo_is_any_link_disconnecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_is_mld_sta(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_is_sta_csa_param_handled(vdev: *mut wlan_objmgr_vdev, csa_param: *mut csa_offload_params) -> bool;
    pub fn mlo_is_sta_csa_synced(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: u8) -> bool;
    pub fn mlo_mgr_clear_ap_link_info(vdev: *mut wlan_objmgr_vdev, ap_link_addr: *mut qdf_mac_addr);
    pub fn mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: i32) -> *mut mlo_link_info;
    pub fn mlo_mgr_is_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_mgr_link_state_switch_info_handler(psoc: *mut wlan_objmgr_psoc, info: *mut mlo_link_switch_state_info) -> u32;
    pub fn mlo_mgr_link_switch_request_params(psoc: *mut wlan_objmgr_psoc, evt_params: *mut core::ffi::c_void) -> u32;
    pub fn mlo_mgr_osif_update_connect_info(vdev: *mut wlan_objmgr_vdev, link_id: i32);
    pub fn mlo_mgr_reset_ap_link_info(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_mgr_update_ap_link_info(vdev: *mut wlan_objmgr_vdev, link_id: u8, ap_link_addr: *mut u8, channel: wlan_channel);
    pub fn mlo_mgr_update_csa_link_info(pdev: *mut wlan_objmgr_pdev, mlo_dev_ctx: *mut wlan_mlo_dev_context, csa_param: *mut csa_offload_params, link_id: u8) -> bool;
    pub fn mlo_mgr_update_link_status_code(vdev: *mut wlan_objmgr_vdev, link_id: u8, status_code: u32);
    pub fn mlo_mgr_validate_connection_partner_links(vdev: *mut wlan_objmgr_vdev, partner_info: *mut mlo_partner_info);
    pub fn mlo_process_link_set_active_resp(psoc: *mut wlan_objmgr_psoc, event: *mut mlo_link_set_active_resp) -> u32;
    pub fn mlo_process_ml_reconfig_ie(vdev: *mut wlan_objmgr_vdev, scan_entry: *mut scan_cache_entry, ml_ie: *mut u8, ml_ie_len: u64, partner_info: *mut mlo_partner_info);
    pub fn mlo_release_vdev_ref(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_roam_copy_partner_info(partner_info: *mut mlo_partner_info, sync_ind: *mut roam_offload_synch_ind, skip_vdev_id: u8, fill_all_links: bool);
    pub fn mlo_roam_get_chan_freq(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind) -> u32;
    pub fn mlo_roam_get_link_id(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind) -> u32;
    pub fn mlo_roam_is_auth_status_connected(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlo_sta_csa_save_params(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: u8, csa_param: *mut csa_offload_params) -> u32;
    pub fn mlo_sta_get_vdev_list(vdev: *mut wlan_objmgr_vdev, vdev_count: *mut u16, wlan_vdev_list: *mut *mut wlan_objmgr_vdev);
    pub fn mlo_sta_handle_csa_standby_link(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: u8, csa_param: *mut csa_offload_params, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlo_sync_disconnect(vdev: *mut wlan_objmgr_vdev, source: u32, reason_code: u32, bssid: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_mlo_update_connected_links"]
    pub fn mlo_update_connected_links(vdev: *mut wlan_objmgr_vdev, value: u8);
    pub fn mlo_update_connected_links_bmap(mlo_dev_ctx: *mut wlan_mlo_dev_context, ml_parnter_info: mlo_partner_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_get_flag"]
    pub fn nla_get_flag(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_get_s32"]
    pub fn nla_get_s32(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u16"]
    pub fn nla_get_u16(nla: *const nlattr) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u64"]
    pub fn nla_get_u64(nla: *const nlattr) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_nest_end"]
    pub fn nla_nest_end(skb: *mut sk_buff, start: *mut nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_nest_start"]
    pub fn nla_nest_start(skb: *mut sk_buff, attrtype: i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_next"]
    pub fn nla_next(nla: *const nlattr, remaining: *mut i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_ok"]
    pub fn nla_ok(nla: *const nlattr, remaining: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_put_s8"]
    pub fn nla_put_s8(skb: *mut sk_buff, attrtype: i32, value: i8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u16"]
    pub fn nla_put_u16(skb: *mut sk_buff, attrtype: i32, value: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u64_64bit"]
    pub fn nla_put_u64_64bit(skb: *mut sk_buff, attrtype: i32, value: u64, padattr: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nla_type"]
    pub fn nla_type(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_data"]
    pub fn nlmsg_data(nlh: *const nlmsghdr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_free"]
    pub fn nlmsg_free(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_len"]
    pub fn nlmsg_len(nlh: *const nlmsghdr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_new"]
    pub fn nlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_nlmsg_put"]
    pub fn nlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, r#type: i32, payload: i32, flags: i32) -> *mut nlmsghdr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ol_target_failure"]
    pub fn ol_target_failure(instance: *mut core::ffi::c_void, status: u32);
    pub fn oob_connect_request_tlv(wmi_hdl: *mut wmi_unified, request: wmi_oob_connect_request) -> u32;
    pub fn os_if_fwol_disable_mdns_offload(psoc: *mut wlan_objmgr_psoc) -> i32;
    pub fn os_if_fwol_enable_mdns_offload(psoc: *mut wlan_objmgr_psoc, mdns_info: *mut mdns_config_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_osif_cm_perfd_set_cpufreq"]
    pub fn osif_cm_perfd_set_cpufreq(action: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_page_frag_alloc"]
    pub fn page_frag_alloc(nc: *mut page_frag_cache, fragsz: u32, gfp_mask: u32) -> *mut core::ffi::c_void;
    pub fn page_frag_free(addr: *mut core::ffi::c_void);
    pub fn page_pool_create(params: *const page_pool_params) -> *mut page_pool;
    pub fn page_pool_destroy(pool: *mut page_pool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_page_pool_dev_alloc_frag"]
    pub fn page_pool_dev_alloc_frag(pool: *mut page_pool, offset: *mut u32, size: u32) -> *mut page;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_page_pool_dev_alloc_pages"]
    pub fn page_pool_dev_alloc_pages(pool: *mut page_pool) -> *mut page;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_page_pool_get_dma_addr"]
    pub fn page_pool_get_dma_addr(page: *const page) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_page_pool_put_full_page"]
    pub fn page_pool_put_full_page(pool: *mut page_pool, page: *mut page, allow_direct: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pe_allocate_dph_node_array_buffer"]
    pub fn pe_allocate_dph_node_array_buffer() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pe_free_dph_node_array_buffer"]
    pub fn pe_free_dph_node_array_buffer();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pld_get_wlan_unsafe_channel"]
    pub fn pld_get_wlan_unsafe_channel(dev: *mut device, unsafe_ch_list: *mut u16, ch_count: *mut u16, buf_len: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pld_get_wlan_unsafe_channel_sap"]
    pub fn pld_get_wlan_unsafe_channel_sap(dev: *mut device, ch_avoid_ranges: *mut pld_ch_avoid_ind_type) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pld_nbuf_pre_alloc"]
    pub fn pld_nbuf_pre_alloc(size: u64) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pld_nbuf_pre_alloc_free"]
    pub fn pld_nbuf_pre_alloc_free(skb: *mut sk_buff) -> i32;
    pub fn pld_request_bus_bandwidth(dev: *mut device, bandwidth: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pld_wlan_get_dfs_nol"]
    pub fn pld_wlan_get_dfs_nol(dev: *mut device, info: *mut core::ffi::c_void, info_len: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_pld_wlan_set_dfs_nol"]
    pub fn pld_wlan_set_dfs_nol(dev: *mut device, info: *mut core::ffi::c_void, info_len: u16) -> i32;
    pub fn pm_system_wakeup();
    pub fn pm_wakeup_ws_event(ws: *mut wakeup_source, msec: u32, hard: bool);
    pub fn pmo_register_resume_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn pmo_register_suspend_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn pmo_unregister_resume_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32;
    pub fn pmo_unregister_suspend_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32;
    pub fn policy_mgr_2_freq_always_on_same_mac(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_activate_mlo_links(psoc: *mut wlan_objmgr_psoc, session_id: u8, num_links: u8, active_link_addr: *mut qdf_mac_addr);
    pub fn policy_mgr_activate_mlo_links_nlink(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, num_links: u8, active_link_addr: *mut qdf_mac_addr);
    pub fn policy_mgr_allow_concurrency(psoc: *mut wlan_objmgr_psoc, mode: u32, ch_freq: u32, bw: u32, ext_flags: u32, vdev_id: u8) -> bool;
    pub fn policy_mgr_allow_concurrency_sta_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, mode: u32, csa_freq: u32, new_ch_width: u32) -> bool;
    pub fn policy_mgr_ap_csa_end(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, failed: bool, update_target: bool);
    pub fn policy_mgr_are_2_freq_on_same_mac(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_change_sap_channel_with_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ch_freq: u32, ch_width: u32, forced: bool) -> u32;
    pub fn policy_mgr_check_and_set_hw_mode_for_channel_switch(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ch_freq: u32, reason: u32) -> u32;
    pub fn policy_mgr_check_concurrent_intf_and_restart_sap(psoc: *mut wlan_objmgr_psoc, is_acs_mode: bool);
    pub fn policy_mgr_check_n_start_opportunistic_timer(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_check_scc_channel(psoc: *mut wlan_objmgr_psoc, intf_ch_freq: *mut u32, sap_ch_freq: u32, vdev_id: u8, cc_mode: u8);
    pub fn policy_mgr_concurrent_beaconing_sessions_running(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_concurrent_open_sessions_running(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_current_concurrency_is_mcc(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_disallow_mcc(psoc: *mut wlan_objmgr_psoc, ch_freq: u32) -> bool;
    pub fn policy_mgr_fetch_existing_con_info(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, freq: u32, mode: *mut u32, existing_con_freq: *mut u32, existing_ch_width: *mut u32) -> u8;
    pub fn policy_mgr_filter_passive_ch(pdev: *mut wlan_objmgr_pdev, ch_freq_list: *mut u32, ch_cnt: *mut u32) -> u32;
    pub fn policy_mgr_get_alternate_channel_for_sap(psoc: *mut wlan_objmgr_psoc, sap_vdev_id: u8, sap_ch_freq: u32, pref_band: u32) -> u32;
    pub fn policy_mgr_get_ap_6ghz_capable(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, conn_flag: *mut u32) -> bool;
    pub fn policy_mgr_get_beaconing_mode_count(psoc: *mut wlan_objmgr_psoc, list: *mut u32) -> u32;
    pub fn policy_mgr_get_can_skip_radar_event(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_get_ch_width(bw: u32) -> u32;
    pub fn policy_mgr_get_chan_by_session_id(psoc: *mut wlan_objmgr_psoc, session_id: u8, ch_freq: *mut u32) -> u32;
    pub fn policy_mgr_get_channel(psoc: *mut wlan_objmgr_psoc, mode: u32, vdev_id: *mut u32) -> u32;
    pub fn policy_mgr_get_conc_vdev_on_same_mac(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, mac_id: u8) -> u32;
    pub fn policy_mgr_get_concurrency_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_connection_count(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_dfs_beaconing_session_id(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_dfs_master_dynamic_enabled(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_get_hw_mode_change_from_hw_mode_index(psoc: *mut wlan_objmgr_psoc, hw_mode_index: u32) -> u32;
    pub fn policy_mgr_get_ll_ht_sap_freq(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_ll_lt_sap_freq(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_mac_id_by_session_id(psoc: *mut wlan_objmgr_psoc, session_id: u8, mac_id: *mut u8) -> u32;
    pub fn policy_mgr_get_mcc_adaptive_sch(psoc: *mut wlan_objmgr_psoc, enable_mcc_adaptive_sch: *mut bool) -> u32;
    pub fn policy_mgr_get_mode_specific_conn_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8, mode: u32) -> u32;
    pub fn policy_mgr_get_pcl(psoc: *mut wlan_objmgr_psoc, mode: u32, pcl_channels: *mut u32, len: *mut u32, pcl_weight: *mut u8, weight_len: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_pcl_for_scc_in_same_mode(psoc: *mut wlan_objmgr_psoc, mode: u32, pcl_ch: *mut u32, len: *mut u32, pcl_weight: *mut u8, weight_len: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_pcl_for_vdev_id(psoc: *mut wlan_objmgr_psoc, mode: u32, pcl_ch: *mut u32, len: *mut u32, pcl_weight: *mut u8, weight_len: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_sap_force_20mhz_for_country_id(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, freq: u32) -> bool;
    pub fn policy_mgr_get_sap_mandatory_channel(psoc: *mut wlan_objmgr_psoc, sap_ch_freq: u32, intf_ch_freq: *mut u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_sap_mode_count(psoc: *mut wlan_objmgr_psoc, list: *mut u32) -> u32;
    pub fn policy_mgr_get_sap_mode_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8) -> u32;
    pub fn policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc: *mut wlan_objmgr_psoc, sta_sap_scc_on_dfs_chnl: *mut u8) -> u32;
    pub fn policy_mgr_get_valid_chans(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, list_len: *mut u32) -> u32;
    pub fn policy_mgr_get_valid_chans_from_range(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, ch_cnt: *mut u32, mode: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_go_scc_enforced(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_handle_go_sap_fav_channel(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, sap_ch_freq: u32, intf_ch_freq: *mut u32) -> u32;
    pub fn policy_mgr_hw_mode_transition_cb(old_hw_mode_index: u32, new_hw_mode_index: u32, num_vdev_mac_entries: u32, vdev_mac_map: *mut policy_mgr_vdev_mac_map, num_mac_freq: u32, mac_freq_range: *mut policy_mgr_pdev_mac_freq_map, context: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_is_any_mode_active_on_band_along_with_session(psoc: *mut wlan_objmgr_psoc, session_id: u8, band: u32) -> bool;
    pub fn policy_mgr_is_beaconing_mode(mode: u32) -> bool;
    pub fn policy_mgr_is_chan_ok_for_dnbs(psoc: *mut wlan_objmgr_psoc, ch_freq: u32, ok: *mut bool) -> u32;
    pub fn policy_mgr_is_conn_lead_to_dbs_sbs(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, freq: u32) -> bool;
    pub fn policy_mgr_is_current_hwmode_dbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_current_hwmode_sbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_dbs_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_dbs_scan_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_force_scc(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_go_scc_strict(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_dbs_2x2_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_dbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_emlsr_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_sbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_interband_mcc_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_mcc_in_24G(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_ml_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_is_safe_channel(psoc: *mut wlan_objmgr_psoc, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_sap_allowed_on_dfs_freq(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_sap_freq_allowed(psoc: *mut wlan_objmgr_psoc, opmode: u32, sap_freq: u32) -> bool;
    pub fn policy_mgr_is_sap_go_interface_allowed_on_indoor(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_sap_go_on_2g(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sap_override_dfs_required(pdev: *mut wlan_objmgr_pdev, chan_freq: u32, ch_width: u32, acs_start_freq: u32, acs_end_freq: u32, puncture_enable: bool, con_vdev_id: *mut u32, con_ch_freq: *mut u32) -> bool;
    pub fn policy_mgr_is_scan_simultaneous_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_set_link_in_progress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_connected_2g(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_present_on_freq(psoc: *mut wlan_objmgr_psoc, vdev_id: *mut u8, ch_freq: u32, ch_width: *mut u32) -> bool;
    pub fn policy_mgr_is_sta_sap_scc(psoc: *mut wlan_objmgr_psoc, sap_freq: u32, check_for_inactive_links: bool) -> bool;
    pub fn policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_vdev_ll_lt_sap(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> bool;
    pub fn policy_mgr_mode_get_macid_by_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> u32;
    pub fn policy_mgr_mode_specific_connection_count(psoc: *mut wlan_objmgr_psoc, mode: u32, list: *mut u32) -> u32;
    pub fn policy_mgr_mode_specific_vdev_id(psoc: *mut wlan_objmgr_psoc, mode: u32) -> u32;
    pub fn policy_mgr_need_opportunistic_upgrade(psoc: *mut wlan_objmgr_psoc, reason: *mut u32) -> u32;
    pub fn policy_mgr_process_forcescc_for_go(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ch_freq: u32, ch_width: u32, mode: u32);
    pub fn policy_mgr_qdf_opmode_to_pm_con_mode(psoc: *mut wlan_objmgr_psoc, device_mode: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_register_conc_cb(psoc: *mut wlan_objmgr_psoc, conc_cbacks: *mut policy_mgr_conc_cbacks) -> u32;
    pub fn policy_mgr_register_sme_cb(psoc: *mut wlan_objmgr_psoc, sme_cbacks: *mut policy_mgr_sme_cbacks) -> u32;
    pub fn policy_mgr_reset_chan_switch_complete_evt(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_reset_connection_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_reset_hw_mode_change(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_reset_sap_mandatory_channels(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_restart_opportunistic_timer(psoc: *mut wlan_objmgr_psoc, check_state: bool) -> u32;
    pub fn policy_mgr_restrict_sap_on_unsafe_chan(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_scan_trim_5g_chnls_for_dfs_ap(psoc: *mut wlan_objmgr_psoc, freq: *mut u32) -> bool;
    pub fn policy_mgr_scan_trim_chnls_for_connected_ap(pdev: *mut wlan_objmgr_pdev) -> u16;
    pub fn policy_mgr_set_ap_6ghz_capable(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, set: bool, ap_6ghz_capable: u32);
    pub fn policy_mgr_set_connection_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_set_dynamic_mcc_adaptive_sch(psoc: *mut wlan_objmgr_psoc, dynamic_mcc_adaptive_sched: bool) -> u32;
    pub fn policy_mgr_set_hw_mode_change_in_progress(psoc: *mut wlan_objmgr_psoc, value: u32);
    pub fn policy_mgr_set_pcl_for_existing_combo(psoc: *mut wlan_objmgr_psoc, mode: u32, vdev_id: u8);
    pub fn policy_mgr_sr_same_mac_conc_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_sta_sap_dfs_enforce_scc(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn policy_mgr_sta_sap_scc_on_lte_coex_chan(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_update_and_wait_for_connection_update(psoc: *mut wlan_objmgr_psoc, session_id: u8, ch_freq: u32, reason: u32) -> u32;
    pub fn policy_mgr_update_connection_info(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> u32;
    pub fn policy_mgr_update_indoor_concurrency(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, discon_freq: u32, r#type: u32) -> bool;
    pub fn policy_mgr_valid_sap_conc_channel_check(psoc: *mut wlan_objmgr_psoc, con_ch_freq: *mut u32, sap_ch_freq: u32, sap_vdev_id: u8, ch_params: *mut ch_params) -> u32;
    pub fn policy_mgr_validate_dbs_switch(psoc: *mut wlan_objmgr_psoc, action: u32) -> u32;
    pub fn policy_mgr_vdev_is_force_inactive(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_will_freq_lead_to_mcc(psoc: *mut wlan_objmgr_psoc, freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_populate_dot11f_fils_params_assoc_rsp"]
    pub fn populate_dot11f_fils_params_assoc_rsp(mac_ctx: *mut mac_context, frm: *mut sDot11fAssocResponse, pe_session: *mut pe_session, peer_mac_addr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_preempt_count"]
    pub fn preempt_count() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ptr_ring_empty"]
    pub fn ptr_ring_empty(r: *mut ptr_ring) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ptr_ring_full_bh"]
    pub fn ptr_ring_full_bh(r: *mut ptr_ring) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_put_unaligned_le16"]
    pub fn put_unaligned_le16(val: u16, p: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_put_unaligned_le32"]
    pub fn put_unaligned_le32(val: u32, p: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_put_unaligned_le64"]
    pub fn put_unaligned_le64(val: u64, p: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_add"]
    pub fn qdf_atomic_add(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_clear_bit"]
    pub fn qdf_atomic_clear_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_dec"]
    pub fn qdf_atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_dec_and_test"]
    pub fn qdf_atomic_dec_and_test(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_inc"]
    pub fn qdf_atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_inc_return"]
    pub fn qdf_atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_init"]
    pub fn qdf_atomic_init(v: *mut atomic_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_read"]
    pub fn qdf_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_set"]
    pub fn qdf_atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_set_bit"]
    pub fn qdf_atomic_set_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_sub"]
    pub fn qdf_atomic_sub(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_test_and_clear_bit"]
    pub fn qdf_atomic_test_and_clear_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_test_bit"]
    pub fn qdf_atomic_test_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_copy_macaddr"]
    pub fn qdf_copy_macaddr(dst_addr: *mut qdf_mac_addr, src_addr: *const qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_create_work"]
    pub fn qdf_create_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_destroy_work"]
    pub fn qdf_destroy_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_dma_get_sgtable_dma_addr"]
    pub fn qdf_dma_get_sgtable_dma_addr(sgt: *mut sg_table);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_do_div"]
    pub fn qdf_do_div(dividend: u64, divisor: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_do_div_rem"]
    pub fn qdf_do_div_rem(dividend: u64, divisor: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_flush_work"]
    pub fn qdf_flush_work(work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_cache_drain"]
    pub fn qdf_frag_cache_drain(pf_cache: *mut page_frag_cache);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_count_inc"]
    pub fn qdf_frag_count_inc(value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_debug_exit"]
    pub fn qdf_frag_debug_exit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_debug_init"]
    pub fn qdf_frag_debug_init();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_bootbased_boottime_ns"]
    pub fn qdf_get_bootbased_boottime_ns() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_log_timestamp"]
    pub fn qdf_get_log_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_monotonic_boottime"]
    pub fn qdf_get_monotonic_boottime() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_random_bytes"]
    pub fn qdf_get_random_bytes(buf: *mut core::ffi::c_void, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_system_timestamp"]
    pub fn qdf_get_system_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_cancel"]
    pub fn qdf_hrtimer_cancel(timer: *mut __qdf_hrtimer_data_internal_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_init"]
    pub fn qdf_hrtimer_init(timer: *mut __qdf_hrtimer_data_internal_t, callback: Option<unsafe extern "C" fn(*mut __qdf_hrtimer_data_internal_t) -> u32>, clock: u32, mode: u32, ctx: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_kill"]
    pub fn qdf_hrtimer_kill(timer: *mut __qdf_hrtimer_data_internal_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_hrtimer_start"]
    pub fn qdf_hrtimer_start(timer: *mut __qdf_hrtimer_data_internal_t, interval: i64, mode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_broadcast"]
    pub fn qdf_is_macaddr_broadcast(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_equal"]
    pub fn qdf_is_macaddr_equal(mac_addr1: *const qdf_mac_addr, mac_addr2: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_group"]
    pub fn qdf_is_macaddr_group(mac_addr: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_zero"]
    pub fn qdf_is_macaddr_zero(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_space"]
    pub fn qdf_is_space(c: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_get"]
    pub fn qdf_ktime_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_get_real_ns"]
    pub fn qdf_ktime_get_real_ns() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_real_get"]
    pub fn qdf_ktime_real_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_to_us"]
    pub fn qdf_ktime_to_us(ktime: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_list_create"]
    pub fn qdf_list_create(list: *mut qdf_list_s, max_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_list_destroy"]
    pub fn qdf_list_destroy(list: *mut qdf_list_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_list_size"]
    pub fn qdf_list_size(list: *mut qdf_list_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_dma_get_sgtable"]
    pub fn qdf_mem_dma_get_sgtable(dev: *mut device, sgt: *mut core::ffi::c_void, cpu_addr: *mut core::ffi::c_void, dma_addr: u64, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_get_dma_addr"]
    pub fn qdf_mem_get_dma_addr(osdev: *mut __qdf_device, mem_info: *mut __qdf_shared_mem_info) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_get_dma_addr_ptr"]
    pub fn qdf_mem_get_dma_addr_ptr(osdev: *mut __qdf_device, mem_info: *mut __qdf_shared_mem_info) -> *mut u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_get_dma_size"]
    pub fn qdf_mem_get_dma_size(osdev: *mut __qdf_device, mem_info: *mut __qdf_shared_mem_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_paddr_from_dmaaddr"]
    pub fn qdf_mem_paddr_from_dmaaddr(osdev: *mut __qdf_device, dma_addr: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_set_dma_pa"]
    pub fn qdf_mem_set_dma_pa(osdev: *mut __qdf_device, mem_info: *mut __qdf_shared_mem_info, dma_pa: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_set_dma_size"]
    pub fn qdf_mem_set_dma_size(osdev: *mut __qdf_device, mem_info: *mut __qdf_shared_mem_info, mem_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_zero"]
    pub fn qdf_mem_zero(ptr: *mut core::ffi::c_void, num_bytes: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_minidump_log"]
    pub fn qdf_minidump_log(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_minidump_remove"]
    pub fn qdf_minidump_remove(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_module_param_file_free"]
    pub fn qdf_module_param_file_free(file_buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_module_param_file_read"]
    pub fn qdf_module_param_file_read(path: *const u8, out_buf: *mut *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_mtrace"]
    pub fn qdf_mtrace(src_module: u32, dst_module: u32, message_id: u16, vdev_id: u8, data: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_add_rx_frag"]
    pub fn qdf_nbuf_add_rx_frag(buf: *mut core::ffi::c_void, nbuf: *mut sk_buff, offset: i32, frag_len: i32, truesize: u32, take_frag_ref: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_alloc_fl"]
    pub fn qdf_nbuf_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, prio: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_append_ext_list"]
    pub fn qdf_nbuf_append_ext_list(head_buf: *mut sk_buff, ext_list: *mut sk_buff, ext_len: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_clone"]
    pub fn qdf_nbuf_clone(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_copy"]
    pub fn qdf_nbuf_copy(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_count_dec"]
    pub fn qdf_nbuf_count_dec(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_count_inc"]
    pub fn qdf_nbuf_count_inc(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_data"]
    pub fn qdf_nbuf_data(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_frag_count_dec"]
    pub fn qdf_nbuf_frag_count_dec(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_frag_count_inc"]
    pub fn qdf_nbuf_frag_count_inc(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_free"]
    pub fn qdf_nbuf_free(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_allocsize"]
    pub fn qdf_nbuf_get_allocsize(nbuf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_data_len"]
    pub fn qdf_nbuf_get_data_len(nbuf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_dev_scratch"]
    pub fn qdf_nbuf_get_dev_scratch(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_frag_size_by_idx"]
    pub fn qdf_nbuf_get_frag_size_by_idx(nbuf: *mut sk_buff, idx: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_nr_frags"]
    pub fn qdf_nbuf_get_nr_frags(nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_timedelta_us"]
    pub fn qdf_nbuf_get_timedelta_us(skb: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_users"]
    pub fn qdf_nbuf_get_users(nbuf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_dev_scratch_supported"]
    pub fn qdf_nbuf_is_dev_scratch_supported() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_arp_pkt"]
    pub fn qdf_nbuf_is_ipv4_arp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_dhcp_pkt"]
    pub fn qdf_nbuf_is_ipv4_dhcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_eapol_pkt"]
    pub fn qdf_nbuf_is_ipv4_eapol_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_tcp_pkt"]
    pub fn qdf_nbuf_is_ipv4_tcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv4_wapi_pkt"]
    pub fn qdf_nbuf_is_ipv4_wapi_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_ipv6_tcp_pkt"]
    pub fn qdf_nbuf_is_ipv6_tcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_nonlinear"]
    pub fn qdf_nbuf_is_nonlinear(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_len"]
    pub fn qdf_nbuf_len(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_next"]
    pub fn qdf_nbuf_next(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_page_frag_alloc_fl"]
    pub fn qdf_nbuf_page_frag_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, pf_cache: *mut page_frag_cache, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_push_head"]
    pub fn qdf_nbuf_push_head(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_put_tail"]
    pub fn qdf_nbuf_put_tail(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_add"]
    pub fn qdf_nbuf_queue_add(head: *mut __qdf_nbuf_qhead, buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_init"]
    pub fn qdf_nbuf_queue_init(head: *mut __qdf_nbuf_qhead);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_insert_head"]
    pub fn qdf_nbuf_queue_insert_head(head: *mut __qdf_nbuf_qhead, buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_len"]
    pub fn qdf_nbuf_queue_len(head: *mut __qdf_nbuf_qhead) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_remove"]
    pub fn qdf_nbuf_queue_remove(head: *mut __qdf_nbuf_qhead) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_reset"]
    pub fn qdf_nbuf_reset(buf: *mut sk_buff, reserve: i32, align: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_set_dev_scratch"]
    pub fn qdf_nbuf_set_dev_scratch(buf: *mut sk_buff, value: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_set_len"]
    pub fn qdf_nbuf_set_len(buf: *mut sk_buff, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_set_next"]
    pub fn qdf_nbuf_set_next(this_buf: *mut sk_buff, next_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_set_protocol"]
    pub fn qdf_nbuf_set_protocol(buf: *mut sk_buff, proto: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_tx_free"]
    pub fn qdf_nbuf_tx_free(buf_list: *mut sk_buff, tx_err: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_acquire_skb"]
    pub fn qdf_net_buf_debug_acquire_skb(net_buf: *mut sk_buff, func_name: *const u8, line_num: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_exit"]
    pub fn qdf_net_buf_debug_exit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_init"]
    pub fn qdf_net_buf_debug_init();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_release_skb"]
    pub fn qdf_net_buf_debug_release_skb(net_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_update_node"]
    pub fn qdf_net_buf_debug_update_node(net_buf: *mut sk_buff, func_name: *const u8, line_num: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_update_net_device_dev_addr"]
    pub fn qdf_net_update_net_device_dev_addr(ndev: *mut net_device, src_addr: *const core::ffi::c_void, len: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_page_pool_alloc_frag"]
    pub fn qdf_page_pool_alloc_frag(pp: *mut page_pool, offset: *mut u32, size: u64) -> *mut page;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_page_pool_put_page"]
    pub fn qdf_page_pool_put_page(pp: *mut page_pool, page: *mut page, direct_recycle: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_sched_work"]
    pub fn qdf_sched_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_set_macaddr_broadcast"]
    pub fn qdf_set_macaddr_broadcast(mac_addr: *mut qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_skip_dma_map_unmap"]
    pub fn qdf_skip_dma_map_unmap(osdev: *mut __qdf_device, nbuf: *mut sk_buff, dir: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_lock"]
    pub fn qdf_spin_lock(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_lock_bh"]
    pub fn qdf_spin_lock_bh(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_lock_irqsave"]
    pub fn qdf_spin_lock_irqsave(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_unlock"]
    pub fn qdf_spin_unlock(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_unlock_bh"]
    pub fn qdf_spin_unlock_bh(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_unlock_irqrestore"]
    pub fn qdf_spin_unlock_irqrestore(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spinlock_create"]
    pub fn qdf_spinlock_create(lock: *mut qdf_spinlock, func: *const u8, line: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_spinlock_destroy"]
    pub fn qdf_spinlock_destroy(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_cmp"]
    pub fn qdf_str_cmp(str1: *const u8, str2: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_eq"]
    pub fn qdf_str_eq(left: *const u8, right: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_lcopy"]
    pub fn qdf_str_lcopy(dest: *mut u8, src: *const u8, dest_size: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_left_trim"]
    pub fn qdf_str_left_trim(str: *const u8) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_len"]
    pub fn qdf_str_len(str: *const u8) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_nlen"]
    pub fn qdf_str_nlen(str: *const u8, limit: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_trim"]
    pub fn qdf_str_trim(str: *mut u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_system_ticks"]
    pub fn qdf_system_ticks() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_system_ticks_to_msecs"]
    pub fn qdf_system_ticks_to_msecs(clock_ticks: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_system_time_before"]
    pub fn qdf_system_time_before(a: u64, b: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_time_ms_to_ktime"]
    pub fn qdf_time_ms_to_ktime(ms: u64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_delete"]
    pub fn qdf_timer_delete(timer: *mut timer_list) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_delete_sync"]
    pub fn qdf_timer_delete_sync(timer: *mut timer_list) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_free"]
    pub fn qdf_timer_free(timer: *mut __qdf_timer_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_init"]
    pub fn qdf_timer_init(hdl: *mut core::ffi::c_void, timer: *mut __qdf_timer_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, r#type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_mod"]
    pub fn qdf_timer_mod(timer: *mut __qdf_timer_t, msec: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_start"]
    pub fn qdf_timer_start(timer: *mut __qdf_timer_t, msec: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_stop"]
    pub fn qdf_timer_stop(timer: *mut __qdf_timer_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_sync_cancel"]
    pub fn qdf_timer_sync_cancel(timer: *mut __qdf_timer_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_trace"]
    pub fn qdf_trace(module: u8, code: u16, session: u16, data: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_tso_seg_dbg_record"]
    pub fn qdf_tso_seg_dbg_record(tsoseg: *mut qdf_tso_seg_elem_t, id: i16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_vprint"]
    pub fn qdf_vprint(fmt: *const u8, args: __va_list);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_qdf_zero_macaddr"]
    pub fn qdf_zero_macaddr(mac_addr: *mut qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_refcount_inc"]
    pub fn refcount_inc(r: *mut refcount_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_refcount_read"]
    pub fn refcount_read(r: *const refcount_struct) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_refcount_set"]
    pub fn refcount_set(r: *mut refcount_struct, n: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_reg_is_chan_enum_invalid"]
    pub fn reg_is_chan_enum_invalid(chan_enum: u32) -> bool;
    pub fn register_cld_cmd_cb(cmd_id: u8, cb: Option<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>, cb_ctx: *mut core::ffi::c_void) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn rtc_time64_to_tm(time: i64, tm: *mut rtc_time);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sap_get_mac_context"]
    pub fn sap_get_mac_context() -> *mut mac_context;
    pub fn schedule();
    pub fn schedule_timeout_interruptible(timeout: i64) -> i64;
    pub fn scheduler_get_queue_size(qid: u32, size: *mut u32) -> u32;
    pub fn scheduler_post_message_debug(src_id: u32, dest_id: u32, que_id: u32, msg: *mut scheduler_msg, line: i32, func: *const u8) -> u32;
    pub fn scheduler_post_msg_by_priority(qid: u32, msg: *mut scheduler_msg, is_high_priority: bool) -> u32;
    pub fn scm_add_channel_flags(vdev: *mut wlan_objmgr_vdev, chan_list: *mut chan_list, num_chan: *mut u8, is_colocated_6ghz_scan_enabled: bool, is_pno_scan: bool);
    pub fn scm_add_rnr_info(pdev: *mut wlan_objmgr_pdev, req: *mut scan_start_request);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_scm_duration_init"]
    pub fn scm_duration_init(scan: *mut wlan_scan_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_scm_event_duration_end"]
    pub fn scm_event_duration_end(scan: *mut wlan_scan_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_scm_event_duration_start"]
    pub fn scm_event_duration_start(scan: *mut wlan_scan_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_scm_listener_cb_exe_dur_end"]
    pub fn scm_listener_cb_exe_dur_end(scan: *mut wlan_scan_obj, index: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_scm_listener_cb_exe_dur_start"]
    pub fn scm_listener_cb_exe_dur_start(scan: *mut wlan_scan_obj, index: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_scm_listener_duration_init"]
    pub fn scm_listener_duration_init(scan: *mut wlan_scan_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_scm_to_post_scan_duration_set"]
    pub fn scm_to_post_scan_duration_set(scan: *mut wlan_scan_obj);
    pub fn scm_update_6ghz_channel_list(req: *mut scan_start_request, scan_obj: *mut wlan_scan_obj);
    pub fn set_cpus_allowed_ptr(p: *mut task_struct, new_mask: *const cpumask) -> i32;
    pub fn set_user_nice(p: *mut task_struct, nice: i64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_set_wake_up_idle"]
    pub fn set_wake_up_idle(wake_up_idle: bool);
    pub fn sg_init_one(arg0: *mut scatterlist, arg1: *const core::ffi::c_void, arg2: u32);
    pub fn sg_init_table(arg0: *mut scatterlist, arg1: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sg_set_buf"]
    pub fn sg_set_buf(sg: *mut scatterlist, buf: *const core::ffi::c_void, buflen: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_signal_pending"]
    pub fn signal_pending(p: *mut task_struct) -> i32;
    pub fn simple_write_to_buffer(to: *mut core::ffi::c_void, available: u64, ppos: *mut i64, from: *const core::ffi::c_void, count: u64) -> i64;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sir_compare_mac_addr"]
    pub fn sir_compare_mac_addr(addr1: *mut u8, addr2: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sir_copy_mac_addr"]
    pub fn sir_copy_mac_addr(to: *mut u8, from: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sir_read_u16"]
    pub fn sir_read_u16(ptr: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sir_read_u32"]
    pub fn sir_read_u32(ptr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sir_swap_u16if_needed"]
    pub fn sir_swap_u16if_needed(val: u16) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sir_swap_u32if_needed"]
    pub fn sir_swap_u32if_needed(val: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_sk_fullsock"]
    pub fn sk_fullsock(sk: *const sock) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skcipher_request_alloc_noprof"]
    pub fn skcipher_request_alloc_noprof(tfm: *mut crypto_skcipher, gfp: u32) -> *mut skcipher_request;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skcipher_request_free"]
    pub fn skcipher_request_free(req: *mut skcipher_request);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_skcipher_request_set_crypt"]
    pub fn skcipher_request_set_crypt(req: *mut skcipher_request, src: *mut scatterlist, dst: *mut scatterlist, cryptlen: u32, iv: *mut core::ffi::c_void);
    pub fn sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    pub fn spectral_register_legacy_cb(psoc: *mut wlan_objmgr_psoc, legacy_cbacks: *mut spectral_legacy_cbacks) -> u32;
    pub fn sprint_symbol(buffer: *mut u8, address: u64) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn stack_trace_print(trace: *const u64, nr_entries: u32, spaces: i32);
    pub fn stack_trace_save_tsk(task: *mut task_struct, store: *mut u64, size: u32, skipnr: u32) -> u32;
    pub fn target_if_dbam_process_event(psoc: *mut wlan_objmgr_psoc, resp: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_if_dfs_get_caps"]
    pub fn target_if_dfs_get_caps(pdev: *mut wlan_objmgr_pdev, dfs_caps: *mut wlan_dfs_caps) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_if_dfs_get_rx_ops"]
    pub fn target_if_dfs_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_dfs_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_if_dfs_reg_phyerr_events"]
    pub fn target_if_dfs_reg_phyerr_events(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn target_if_get_psoc_from_scn_hdl(scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc;
    pub fn target_if_vdev_mgr_send_fd_tmpl(vdev: *mut wlan_objmgr_vdev, param: *mut fils_discovery_tmpl_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_psoc_get_sap_coex_fixed_chan_cap"]
    pub fn target_psoc_get_sap_coex_fixed_chan_cap(psoc_info: *mut target_psoc_info) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_psoc_get_target_type"]
    pub fn target_psoc_get_target_type(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_send_agile_ch_cfg_cmd"]
    pub fn target_send_agile_ch_cfg_cmd(pdev: *mut wlan_objmgr_pdev, adfs_param: *mut dfs_agile_cac_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_send_ocac_abort_cmd"]
    pub fn target_send_ocac_abort_cmd(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_send_subchan_marking_pdev_param"]
    pub fn target_send_subchan_marking_pdev_param(pdev: *mut wlan_objmgr_pdev, subchanmark: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_target_send_usenol_pdev_param"]
    pub fn target_send_usenol_pdev_param(pdev: *mut wlan_objmgr_pdev, usenol: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tcp_hdr"]
    pub fn tcp_hdr(skb: *const sk_buff) -> *mut tcphdr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tcp_hdrlen"]
    pub fn tcp_hdrlen(skb: *const sk_buff) -> u32;
    pub fn tdls_is_6g_freq_allowed(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn tgt_cfr_aoa_for_rcc_support_set(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    pub fn tgt_cfr_capture_count_support_set(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    pub fn tgt_cfr_info_send(pdev: *mut wlan_objmgr_pdev, head: *mut core::ffi::c_void, hlen: u64, data: *mut core::ffi::c_void, dlen: u64, tail: *mut core::ffi::c_void, tlen: u64) -> u32;
    pub fn tgt_cfr_mo_marking_support_set(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    pub fn tgt_cfr_support_set(psoc: *mut wlan_objmgr_psoc, value: u32);
    pub fn tgt_cp_stats_register_rx_ops(rx_ops: *mut wlan_lmac_if_rx_ops);
    pub fn tgt_cp_stats_twt_get_session_evt_handler(psoc: *mut wlan_objmgr_psoc, twt_params: *mut twt_session_stats_info) -> u32;
    pub fn tgt_dcs_process_event(psoc: *mut wlan_objmgr_psoc, event: *mut wlan_host_dcs_event) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_complete_deferred_tasks"]
    pub fn tgt_dfs_complete_deferred_tasks(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_deinit_tmp_psoc_nol"]
    pub fn tgt_dfs_deinit_tmp_psoc_nol(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_enable_stadfs"]
    pub fn tgt_dfs_enable_stadfs(pdev: *mut wlan_objmgr_pdev, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_init_tmp_psoc_nol"]
    pub fn tgt_dfs_init_tmp_psoc_nol(pdev: *mut wlan_objmgr_pdev, num_radios: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_is_stadfs_enabled"]
    pub fn tgt_dfs_is_stadfs_enabled(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_process_phyerr"]
    pub fn tgt_dfs_process_phyerr(pdev: *mut wlan_objmgr_pdev, buf: *mut core::ffi::c_void, datalen: u16, r_rssi: u8, r_ext_rssi: u8, r_rs_tstamp: u32, r_fulltsf: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_reinit_nol_from_psoc_copy"]
    pub fn tgt_dfs_reinit_nol_from_psoc_copy(pdev: *mut wlan_objmgr_pdev, pdev_id: u8, low_5ghz_freq: u16, high_5ghz_freq: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_reinit_precac_lists"]
    pub fn tgt_dfs_reinit_precac_lists(src_pdev: *mut wlan_objmgr_pdev, dest_pdev: *mut wlan_objmgr_pdev, low_5g_freq: u16, high_5g_freq: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_reset_spoof_test"]
    pub fn tgt_dfs_reset_spoof_test(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_save_dfs_nol_in_psoc"]
    pub fn tgt_dfs_save_dfs_nol_in_psoc(pdev: *mut wlan_objmgr_pdev, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_send_subchan_marking"]
    pub fn tgt_dfs_send_subchan_marking(pdev: *mut wlan_objmgr_pdev, subchanmark: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_send_usenol_pdev_param"]
    pub fn tgt_dfs_send_usenol_pdev_param(pdev: *mut wlan_objmgr_pdev, usenol: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_tgt_dfs_set_fw_adfs_support"]
    pub fn tgt_dfs_set_fw_adfs_support(pdev: *mut wlan_objmgr_pdev, fw_adfs_support_160: bool, fw_adfs_support_non_160: bool, fw_adfs_support_320: bool);
    pub fn tgt_mgmt_txrx_get_free_desc_pool_count(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn tgt_mgmt_txrx_get_nbuf_from_desc_id(pdev: *mut wlan_objmgr_pdev, desc_id: u32) -> *mut sk_buff;
    pub fn tgt_mgmt_txrx_get_peer_from_desc_id(pdev: *mut wlan_objmgr_pdev, desc_id: u32) -> *mut wlan_objmgr_peer;
    pub fn tgt_mgmt_txrx_get_vdev_id_from_desc_id(pdev: *mut wlan_objmgr_pdev, desc_id: u32) -> u8;
    pub fn tgt_mgmt_txrx_rx_frame_entry(pdev: *mut wlan_objmgr_pdev, buf: *mut sk_buff, mgmt_rx_params: *mut mgmt_rx_event_params) -> u32;
    pub fn tgt_mgmt_txrx_rx_frame_handler(psoc: *mut wlan_objmgr_psoc, buf: *mut sk_buff, mgmt_rx_params: *mut mgmt_rx_event_params) -> u32;
    pub fn tgt_mgmt_txrx_tx_completion_handler(pdev: *mut wlan_objmgr_pdev, desc_id: u32, status: u32, tx_compl_params: *mut core::ffi::c_void) -> u32;
    pub fn tgt_p2p_add_mac_addr_status_event_cb(psoc: *mut wlan_objmgr_psoc, event_info: *mut p2p_set_mac_filter_evt) -> u32;
    pub fn tgt_p2p_ap_assist_dfs_group_bmiss_ev_handler(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn tgt_p2p_lo_event_cb(psoc: *mut wlan_objmgr_psoc, event_info: *mut p2p_lo_event) -> u32;
    pub fn tgt_p2p_mcc_quota_event_cb(psoc: *mut wlan_objmgr_psoc, event_info: *mut mcc_quota_info) -> u32;
    pub fn tgt_p2p_noa_event_cb(psoc: *mut wlan_objmgr_psoc, event_info: *mut p2p_noa_info) -> u32;
    pub fn tgt_reg_get_both_psd_eirp_preferred_support(psoc: *mut wlan_objmgr_psoc, reg_is_both_psd_eirp_support: *mut bool) -> u32;
    pub fn tgt_reg_ignore_fw_reg_offload_ind(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn tgt_reg_process_11d_new_country(psoc: *mut wlan_objmgr_psoc, reg_11d_new_cc: *mut reg_11d_new_country) -> u32;
    pub fn tgt_reg_process_ch_avoid_event(psoc: *mut wlan_objmgr_psoc, ch_avoid_evnt: *mut ch_avoid_ind_type) -> u32;
    pub fn tgt_reg_process_master_chan_list(reg_info: *mut cur_regulatory_info) -> u32;
    pub fn tgt_reg_process_master_chan_list_ext(reg_info: *mut cur_regulatory_info) -> u32;
    pub fn tgt_reg_process_r2p_table_update_response(psoc: *mut wlan_objmgr_psoc, pdev_id: u32) -> u32;
    pub fn tgt_reg_set_11d_offloaded(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn tgt_reg_set_5dot9_ghz_supported(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn tgt_reg_set_6ghz_supported(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn tgt_reg_set_both_psd_eirp_preferred_support(psoc: *mut wlan_objmgr_psoc, reg_is_both_psd_eirp_support: bool) -> u32;
    pub fn tgt_reg_set_disable_upper_6g_edge_ch_supp(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn tgt_reg_set_ext_tpc_supported(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn tgt_reg_set_lower_6g_edge_ch_supp(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn tgt_reg_set_regdb_offloaded(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn tgt_tdls_add_peer_rsp(pmsg: *mut scheduler_msg) -> u32;
    pub fn tgt_tdls_del_peer_rsp(pmsg: *mut scheduler_msg) -> u32;
    pub fn tgt_tdls_delete_all_peers_indication(psoc: *mut wlan_objmgr_psoc, session_id: u32);
    pub fn tgt_tdls_event_handler(psoc: *mut wlan_objmgr_psoc, info: *mut tdls_event_info) -> u32;
    pub fn tgt_tdls_peers_deleted_notification(psoc: *mut wlan_objmgr_psoc, session_id: u32);
    pub fn tgt_tdls_send_mgmt_rsp(pmsg: *mut scheduler_msg) -> u32;
    pub fn tgt_tdls_send_mgmt_tx_completion(pmsg: *mut scheduler_msg) -> u32;
    pub fn tgt_twt_register_rx_ops(rx_ops: *mut wlan_lmac_if_rx_ops);
    pub fn tgt_vdev_mgr_register_rx_ops(rx_ops: *mut wlan_lmac_if_rx_ops);
    pub fn ttlm_sm_deliver_event(ml_peer: *mut wlan_mlo_peer_context, event: u32, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn u_mac_post_ctrl_msg(pSirGlobal: *mut core::ffi::c_void, pMb: *mut sSirMbMsg) -> u32;
    pub fn ucfg_cm_free_connect_req(req: *mut wlan_cm_connect_req);
    pub fn ucfg_cm_handle_legacy_conn_fail(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_cm_is_link_switch_connect_resp(resp: *mut wlan_cm_connect_resp) -> bool;
    pub fn ucfg_cm_is_link_switch_disconnect_resp(resp: *mut wlan_cm_discon_rsp) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_cm_reason_code_to_str"]
    pub fn ucfg_cm_reason_code_to_str(reason: u32) -> *const u8;
    pub fn ucfg_coex_psoc_get_btc_chain_mode(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_cp_stats_cstats_send_buffer_to_user(r#type: u32) -> i32;
    pub fn ucfg_crypto_set_key_req(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_crypto_key, key_type: u32) -> u32;
    pub fn ucfg_dcs_trigger_dcs(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, vdev_id: u8, dcs_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_allow_hw_pulses"]
    pub fn ucfg_dfs_allow_hw_pulses(pdev: *mut wlan_objmgr_pdev, allow_hw_pulses: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_get_override_status_timeout"]
    pub fn ucfg_dfs_get_override_status_timeout(pdev: *mut wlan_objmgr_pdev, status_timeout: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_is_hw_pulses_allowed"]
    pub fn ucfg_dfs_is_hw_pulses_allowed(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_reset_agile_config"]
    pub fn ucfg_dfs_reset_agile_config(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_dfs_set_override_status_timeout"]
    pub fn ucfg_dfs_set_override_status_timeout(pdev: *mut wlan_objmgr_pdev, status_timeout: i32) -> u32;
    pub fn ucfg_fwol_get_enable_fw_module_log_level(psoc: *mut wlan_objmgr_psoc, enable_fw_module_log_level: *mut *mut u8, enable_fw_module_log_level_num: *mut u8) -> u32;
    pub fn ucfg_fwol_get_thermal_temp(psoc: *mut wlan_objmgr_psoc, thermal_info: *mut wlan_fwol_thermal_temp) -> u32;
    pub fn ucfg_fwol_wow_get_enable_fw_module_log_level(psoc: *mut wlan_objmgr_psoc, enable_fw_wow_module_log_level: *mut *mut u8, enable_fw_wow_module_log_level_num: *mut u8) -> u32;
    pub fn ucfg_green_ap_get_debug_prints(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn ucfg_green_ap_get_ps_config(pdev: *mut wlan_objmgr_pdev, ps_enable: *mut u8) -> u32;
    pub fn ucfg_green_ap_set_ps_config(pdev: *mut wlan_objmgr_pdev, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_if_mgr_deliver_event"]
    pub fn ucfg_if_mgr_deliver_event(vdev: *mut wlan_objmgr_vdev, event: u32, event_data: *mut if_mgr_event_data) -> u32;
    pub fn ucfg_is_nan_allowed_on_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn ucfg_mc_cp_stats_get_channel_status(pdev: *mut wlan_objmgr_pdev, chan_freq: u32) -> *mut channel_status;
    pub fn ucfg_mc_cp_stats_send_stats_request(vdev: *mut wlan_objmgr_vdev, r#type: u32, info: *mut request_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_cfg_get_vht_tx_bfee_ant_supp"]
    pub fn ucfg_mlme_cfg_get_vht_tx_bfee_ant_supp(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_early_terminate_status"]
    pub fn ucfg_mlme_get_acs_early_terminate_status(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_linear_bss_status"]
    pub fn ucfg_mlme_get_acs_linear_bss_status(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_linear_rssi_status"]
    pub fn ucfg_mlme_get_acs_linear_rssi_status(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_rssi_threshold_score"]
    pub fn ucfg_mlme_get_acs_rssi_threshold_score(psoc: *mut wlan_objmgr_psoc, value: *mut i16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_same_chan_weight_rand_status"]
    pub fn ucfg_mlme_get_acs_same_chan_weight_rand_status(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_wifi_non_wifi_load_status"]
    pub fn ucfg_mlme_get_acs_wifi_non_wifi_load_status(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_auto_channel_weight"]
    pub fn ucfg_mlme_get_auto_channel_weight(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn ucfg_mlme_get_bss_color_collision_det_support(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_mlme_get_channel_bonding_24ghz(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_get_channel_bonding_5ghz(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_fils_enabled_info"]
    pub fn ucfg_mlme_get_fils_enabled_info(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_indoor_channel_support(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_ml_link_control_mode(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_pref_chan_location"]
    pub fn ucfg_mlme_get_pref_chan_location(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn ucfg_mlme_get_roaming_offload(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_sap_chan_switch_rate_enabled"]
    pub fn ucfg_mlme_get_sap_chan_switch_rate_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_sap_channel_switch_mode"]
    pub fn ucfg_mlme_get_sap_channel_switch_mode(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_sap_chn_switch_bcn_count"]
    pub fn ucfg_mlme_get_sap_chn_switch_bcn_count(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_sap_reduces_beacon_interval"]
    pub fn ucfg_mlme_get_sap_reduces_beacon_interval(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    pub fn ucfg_mlme_get_sap_tx_leakage_threshold(psoc: *mut wlan_objmgr_psoc, sap_tx_leakage_threshold: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_user_mcc_quota_percentage"]
    pub fn ucfg_mlme_get_user_mcc_quota_percentage(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_vht_for_24ghz"]
    pub fn ucfg_mlme_get_vht_for_24ghz(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_wmm_mode"]
    pub fn ucfg_mlme_get_wmm_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_wmm_uapsd_mask"]
    pub fn ucfg_mlme_get_wmm_uapsd_mask(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_init_twt_context"]
    pub fn ucfg_mlme_init_twt_context(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8) -> u32;
    pub fn ucfg_mlme_is_chan_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_is_twt_setup_done"]
    pub fn ucfg_mlme_is_twt_setup_done(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8) -> bool;
    pub fn ucfg_mlme_set_bss_color_collision_det_sta(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlme_set_channel_bonding_24ghz(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    pub fn ucfg_mlme_set_channel_bonding_5ghz(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_set_enable_bcast_probe_rsp"]
    pub fn ucfg_mlme_set_enable_bcast_probe_rsp(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlme_set_ml_link_control_mode(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_set_twt_session_state"]
    pub fn ucfg_mlme_set_twt_session_state(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8, state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_set_twt_setup_done"]
    pub fn ucfg_mlme_set_twt_setup_done(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8, is_set: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_set_user_mcc_quota"]
    pub fn ucfg_mlme_set_user_mcc_quota(psoc: *mut wlan_objmgr_psoc, quota: *mut wlan_user_mcc_quota) -> u32;
    pub fn ucfg_mlo_get_assoc_link_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    pub fn ucfg_nan_datapath_event_handler(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, r#type: u32, msg: *mut core::ffi::c_void);
    pub fn ucfg_nan_is_beamforming_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_register_lim_callbacks(psoc: *mut wlan_objmgr_psoc, cb_obj: *mut nan_callbacks) -> i32;
    pub fn ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_p2p_register_callbacks(soc: *mut wlan_objmgr_psoc, cb_obj: *mut p2p_protocol_callbacks) -> u32;
    pub fn ucfg_p2p_register_mcc_quota_event_os_if_cb(psoc: *mut wlan_objmgr_psoc, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_vdev, *mut mcc_quota_info) -> u32>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_pkt_capture_get_mode"]
    pub fn ucfg_pkt_capture_get_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_pkt_capture_get_pktcap_mode"]
    pub fn ucfg_pkt_capture_get_pktcap_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_pkt_capture_record_channel"]
    pub fn ucfg_pkt_capture_record_channel(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_pmo_disable_wakeup_event(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, wow_event: u32);
    pub fn ucfg_pmo_tgt_psoc_get_runtime_pm_in_progress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_policy_mgr_clear_ml_links_settings_in_fw(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_policy_mgr_get_mcc_adaptive_sch(psoc: *mut wlan_objmgr_psoc, mcc_adaptive_sch: *mut bool) -> u32;
    pub fn ucfg_policy_mgr_get_mcc_scc_switch(psoc: *mut wlan_objmgr_psoc, mcc_scc_switch: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_set_dynamic_mcc_adaptive_sch(psoc: *mut wlan_objmgr_psoc, dynamic_mcc_adaptive_sch: bool) -> u32;
    pub fn ucfg_policy_mgr_update_active_mlo_num_links(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, force_active_cnt: u8) -> u32;
    pub fn ucfg_policy_mgr_update_mlo_links_based_on_linkid(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, num_links: u8, link_id_list: *mut u8, config_state_list: *mut u32) -> u32;
    pub fn ucfg_psoc_mlme_get_11be_capab(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_reg_ch_avoid_ext(psoc: *mut wlan_objmgr_psoc, ch_avoid: *mut ch_avoid_ind_type);
    pub fn ucfg_reg_enable_dfs_channels(pdev: *mut wlan_objmgr_pdev, dfs_enable: bool) -> u32;
    pub fn ucfg_reg_get_band(pdev: *mut wlan_objmgr_pdev, band_bitmap: *mut u32) -> u32;
    pub fn ucfg_reg_get_cc_and_src(psoc: *mut wlan_objmgr_psoc, alpha2: *mut u8) -> u32;
    pub fn ucfg_reg_get_en_chan_144(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn ucfg_reg_get_hal_reg_cap(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_psoc_host_hal_reg_capabilities_ext;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_reg_get_unii_5g_bitmap"]
    pub fn ucfg_reg_get_unii_5g_bitmap(pdev: *mut wlan_objmgr_pdev, bitmap: *mut u8) -> u32;
    pub fn ucfg_reg_modify_chan_144(pdev: *mut wlan_objmgr_pdev, enable_ch_144: bool) -> u32;
    pub fn ucfg_reg_program_default_cc(pdev: *mut wlan_objmgr_pdev, regdmn: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_cancel"]
    pub fn ucfg_scan_cancel(req: *mut scan_cancel_request) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_cfg_honour_nl_scan_policy_flags"]
    pub fn ucfg_scan_cfg_honour_nl_scan_policy_flags(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_get_scan_id"]
    pub fn ucfg_scan_get_scan_id(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_init_default_params"]
    pub fn ucfg_scan_init_default_params(vdev: *mut wlan_objmgr_vdev, req: *mut scan_start_request) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_register_requester"]
    pub fn ucfg_scan_register_requester(psoc: *mut wlan_objmgr_psoc, module_name: *mut u8, event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_start"]
    pub fn ucfg_scan_start(req: *mut scan_start_request) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_scan_unregister_requester"]
    pub fn ucfg_scan_unregister_requester(psoc: *mut wlan_objmgr_psoc, requester: u16);
    pub fn ucfg_twt_cfg_get_requestor(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_twt_cfg_get_responder(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_vdev_mgr_cdp_vdev_attach(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_wifi_pos_get_ftm_cap(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ucfg_wifi_pos_is_ltf_keyseed_required_for_peer"]
    pub fn ucfg_wifi_pos_is_ltf_keyseed_required_for_peer(peer: *mut wlan_objmgr_peer) -> bool;
    pub fn ucfg_wifi_pos_set_ftm_cap(psoc: *mut wlan_objmgr_psoc, val: u32);
    pub fn umac_send_mb_message_to_mac(msg: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_usecs_to_jiffies"]
    pub fn usecs_to_jiffies(u: u32) -> u64;
    pub fn util_find_mlie(buf: *mut u8, buflen: u64, mlieseq: *mut *mut u8, mlieseqlen: *mut u64) -> u32;
    pub fn util_gen_link_assoc_req(frame: *mut u8, frame_len: u64, isreassoc: bool, link_id: u8, link_addr: qdf_mac_addr, link_frame: *mut u8, link_frame_maxsize: u64, link_frame_len: *mut u64) -> u32;
    pub fn util_gen_link_assoc_rsp(frame: *mut u8, frame_len: u64, isreassoc: bool, link_id: u8, link_addr: qdf_mac_addr, link_frame: *mut u8, link_frame_maxsize: u64, link_frame_len: *mut u64) -> u32;
    pub fn util_gen_link_probe_rsp(frame: *mut u8, frame_len: u64, link_id: u8, link_addr: qdf_mac_addr, link_frame: *mut u8, link_frame_maxsize: u64, link_frame_len: *mut u64) -> u32;
    pub fn util_get_bvmlie_bssparamchangecnt(mlieseq: *mut u8, mlieseqlen: u64, bssparamchangecntfound: *mut bool, bssparamchangecnt: *mut u8) -> u32;
    pub fn util_get_bvmlie_eml_cap(mlieseq: *mut u8, mlieseqlen: u64, eml_cap_found: *mut bool, eml_cap: *mut u16) -> u32;
    pub fn util_get_bvmlie_ext_mld_cap_op_info(mlie_seq: *mut u8, mlie_seqlen: u64, ext_mld_cap_found: *mut bool, ext_mld_cap: *mut u16) -> u32;
    pub fn util_get_bvmlie_mldcap(mlieseq: *mut u8, mlieseqlen: u64, mldcapfound: *mut bool, mldcap: *mut u16) -> u32;
    pub fn util_get_bvmlie_mldmacaddr(mlieseq: *mut u8, mlieseqlen: u64, mldmacaddr: *mut qdf_mac_addr) -> u32;
    pub fn util_get_bvmlie_msd_cap(mlieseq: *mut u8, mlieseqlen: u64, msd_cap_found: *mut bool, msd_cap: *mut u16) -> u32;
    pub fn util_get_bvmlie_persta_partner_info(mlieseq: *mut u8, mlieseqlen: u64, partner_info: *mut mlo_partner_info, subtype: u8) -> u32;
    pub fn util_get_bvmlie_primary_linkid(mlieseq: *mut u8, mlieseqlen: u64, linkidfound: *mut bool, linkid: *mut u8) -> u32;
    pub fn util_get_mlie_common_info_len(mlieseq: *mut u8, mlieseqlen: u64, commoninfo_len: *mut u8) -> u32;
    pub fn util_get_mlie_variant(mlieseq: *mut u8, mlieseqlen: u64, variant: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_is_bss_type_match"]
    pub fn util_is_bss_type_match(bss_type: u32, cap: wlan_capability) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_is_bssid_match"]
    pub fn util_is_bssid_match(bssid1: *mut qdf_mac_addr, bssid2: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_is_ssid_match"]
    pub fn util_is_ssid_match(ssid1: *mut wlan_ssid, ssid2: *mut wlan_ssid) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_mdie_match"]
    pub fn util_mdie_match(mobility_domain: u16, mdie: *mut rsn_mdie) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_add_hidden_ssid"]
    pub fn util_scan_add_hidden_ssid(pdev: *mut wlan_objmgr_pdev, bcnbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_copy_cache_entry"]
    pub fn util_scan_copy_cache_entry(scan_entry: *mut scan_cache_entry) -> *mut scan_cache_entry;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_adaptive_11r"]
    pub fn util_scan_entry_adaptive_11r(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_age"]
    pub fn util_scan_entry_age(scan_entry: *mut scan_cache_entry) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_bv_ml_ie"]
    pub fn util_scan_entry_bv_ml_ie(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_channel"]
    pub fn util_scan_entry_channel(scan_entry: *mut scan_cache_entry) -> *mut channel_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_channel_frequency"]
    pub fn util_scan_entry_channel_frequency(scan_entry: *mut scan_cache_entry) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_country"]
    pub fn util_scan_entry_country(scan_entry: *mut scan_cache_entry) -> *mut wlan_country_ie;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ds_param"]
    pub fn util_scan_entry_ds_param(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ehtcap"]
    pub fn util_scan_entry_ehtcap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ehtop"]
    pub fn util_scan_entry_ehtop(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_esp_info"]
    pub fn util_scan_entry_esp_info(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_frame_len"]
    pub fn util_scan_entry_frame_len(scan_entry: *mut scan_cache_entry) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_frame_ptr"]
    pub fn util_scan_entry_frame_ptr(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_hecap"]
    pub fn util_scan_entry_hecap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_heop"]
    pub fn util_scan_entry_heop(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_htcap"]
    pub fn util_scan_entry_htcap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_htinfo"]
    pub fn util_scan_entry_htinfo(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ie_data"]
    pub fn util_scan_entry_ie_data(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ie_len"]
    pub fn util_scan_entry_ie_len(scan_entry: *mut scan_cache_entry) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_is_hidden_ap"]
    pub fn util_scan_entry_is_hidden_ap(scan_entry: *mut scan_cache_entry) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_mbo_oce"]
    pub fn util_scan_entry_mbo_oce(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_mdie"]
    pub fn util_scan_entry_mdie(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_mldaddr"]
    pub fn util_scan_entry_mldaddr(scan_entry: *mut scan_cache_entry) -> *mut qdf_mac_addr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_phymode"]
    pub fn util_scan_entry_phymode(scan_entry: *mut scan_cache_entry) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_qbssload"]
    pub fn util_scan_entry_qbssload(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rates"]
    pub fn util_scan_entry_rates(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_reset_11be_caps"]
    pub fn util_scan_entry_reset_11be_caps(scan_entry: *mut scan_cache_entry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rsn"]
    pub fn util_scan_entry_rsn(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rsnxe"]
    pub fn util_scan_entry_rsnxe(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rsnxo"]
    pub fn util_scan_entry_rsnxo(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_self_linkid"]
    pub fn util_scan_entry_self_linkid(scan_entry: *mut scan_cache_entry) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ssid"]
    pub fn util_scan_entry_ssid(scan_entry: *mut scan_cache_entry) -> *mut wlan_ssid;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_vhtcap"]
    pub fn util_scan_entry_vhtcap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_vhtop"]
    pub fn util_scan_entry_vhtop(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wapi"]
    pub fn util_scan_entry_wapi(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wifi6_rsno"]
    pub fn util_scan_entry_wifi6_rsno(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wifi7_rsno"]
    pub fn util_scan_entry_wifi7_rsno(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wpa"]
    pub fn util_scan_entry_wpa(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_xrates"]
    pub fn util_scan_entry_xrates(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_free_cache_entry"]
    pub fn util_scan_free_cache_entry(scan_entry: *mut scan_cache_entry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_get_ml_info"]
    pub fn util_scan_get_ml_info(scan_params: *mut scan_cache_entry, log_str: *mut u8, str_len: u32, len: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_util_scan_is_null_ssid"]
    pub fn util_scan_is_null_ssid(ssid: *mut wlan_ssid) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_utils_dfs_agile_sm_deliver_evt"]
    pub fn utils_dfs_agile_sm_deliver_evt(pdev: *mut wlan_objmgr_pdev, event: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_utils_dfs_get_disable_radar_marking"]
    pub fn utils_dfs_get_disable_radar_marking(pdev: *mut wlan_objmgr_pdev, disable_radar_marking: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_utils_is_dfs_chan_for_freq"]
    pub fn utils_is_dfs_chan_for_freq(pdev: *mut wlan_objmgr_pdev, chan_freq: u32) -> bool;
    pub fn vdev_mgr_configure_fd_for_sap(mlme_obj: *mut vdev_mlme_obj) -> u32;
    pub fn vdev_mgr_peer_delete_all_send(mlme_obj: *mut vdev_mlme_obj) -> u32;
    pub fn vdev_mgr_start_send(mlme_obj: *mut vdev_mlme_obj, restart: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_vlan_get_protocol"]
    pub fn vlan_get_protocol(skb: *const sk_buff) -> u16;
    pub fn vscnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn vsnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    pub fn walt_get_cpus_taken() -> cpumask;
    pub fn wcnss_check_pool_lists();
    pub fn wcnss_prealloc_get(size: u64) -> *mut core::ffi::c_void;
    pub fn wcnss_prealloc_put(ptr: *mut core::ffi::c_void) -> i32;
    pub fn wifi_pos_cleanup_pasn_peers(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wifi_pos_get_pasn_peer_count(vdev: *mut wlan_objmgr_vdev) -> u8;
    pub fn wifi_pos_handle_ranging_peer_create(psoc: *mut wlan_objmgr_psoc, req: *mut wlan_pasn_request, vdev_id: u8, total_entries: u8) -> u32;
    pub fn wifi_pos_handle_ranging_peer_create_rsp(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, peer_mac: *mut qdf_mac_addr, peer_create_status: u8) -> u32;
    pub fn wifi_pos_handle_ranging_peer_delete(psoc: *mut wlan_objmgr_psoc, req: *mut wlan_pasn_request, vdev_id: u8, total_entries: u8) -> u32;
    pub fn wifi_pos_register_rx_ops(rx_ops: *mut wlan_lmac_if_rx_ops);
    pub fn wifi_pos_send_pasn_auth_status(psoc: *mut wlan_objmgr_psoc, data: *mut wlan_pasn_auth_status) -> u32;
    pub fn wifi_pos_send_pasn_peer_deauth(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wifi_pos_set_delete_all_peer_in_progress(vdev: *mut wlan_objmgr_vdev, flag: bool);
    pub fn wifi_pos_vdev_delete_all_ranging_peers_rsp(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wiphy_dev"]
    pub fn wiphy_dev(wiphy: *mut wiphy) -> *mut device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wiphy_ext_feature_set"]
    pub fn wiphy_ext_feature_set(wiphy: *mut wiphy, ftidx: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wiphy_priv"]
    pub fn wiphy_priv(wiphy: *mut wiphy) -> *mut core::ffi::c_void;
    pub fn wlan_action_oui_search(psoc: *mut wlan_objmgr_psoc, attr: *mut action_oui_search_attr, action_id: u32) -> bool;
    pub fn wlan_add_supported_5ghz_channels(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev, chan_list: *mut u8, num_chnl: *mut u8, supp_chan_ie: bool);
    pub fn wlan_add_supported_6ghz_channels(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev, chan_list: *mut u8, num_chnl: *mut u8, supp_chan_ie: bool);
    pub fn wlan_cdp_set_peer_freq(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut u8, freq: u32, vdev_id: u8);
    pub fn wlan_cfg80211_get_nl80211_chwidth(phy_chwidth: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_parse"]
    pub fn wlan_cfg80211_nla_parse(tb: *mut *mut nlattr, maxtype: i32, head: *const nlattr, len: i32, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_parse_nested"]
    pub fn wlan_cfg80211_nla_parse_nested(tb: *mut *mut nlattr, maxtype: i32, nla: *const nlattr, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_put_u64"]
    pub fn wlan_cfg80211_nla_put_u64(skb: *mut sk_buff, attrtype: i32, value: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_strscpy"]
    pub fn wlan_cfg80211_nla_strscpy(dst: *mut u8, nla: *const nlattr, dstsize: u64) -> i64;
    pub fn wlan_cfg80211_set_feature(feature_flags: *mut u8, feature: u8);
    pub fn wlan_cfg80211_tdls_is_fw_wideband_capable(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_6ghz_allowed_for_akm(psoc: *mut wlan_objmgr_psoc, key_mgmt: u32, rsn_caps: u16, rsnxe: *const u8, sae_pwe: u8, is_wps: bool) -> bool;
    pub fn wlan_cm_add_all_link_probe_rsp_to_scan_db(psoc: *mut wlan_objmgr_psoc, candidate: *mut roam_scan_candidate_frame) -> u32;
    pub fn wlan_cm_append_assoc_ies(rso_mode_cfg: *mut wlan_roam_scan_offload_params, ie_id: u8, ie_len: u8, ie_data: *const u8);
    pub fn wlan_cm_bss_peer_create_rsp(vdev: *mut wlan_objmgr_vdev, status: u32, peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_cm_connect_resp_fill_mld_addr_from_cm_id(vdev: *mut wlan_objmgr_vdev, cm_id: u32, rsp: *mut wlan_cm_connect_resp);
    pub fn wlan_cm_connect_resp_fill_mld_addr_from_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, entry: *mut scan_cache_entry, rsp: *mut wlan_cm_connect_resp);
    pub fn wlan_cm_disable_rso(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, requestor: u32, reason: u8) -> u32;
    pub fn wlan_cm_enable_rso(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, requestor: u32, reason: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_cm_flush_roam_channel_list"]
    pub fn wlan_cm_flush_roam_channel_list(channel_info: *mut rso_chan_info);
    pub fn wlan_cm_free_connect_rsp(rsp: *mut cm_vdev_join_rsp);
    pub fn wlan_cm_free_roam_synch_frame_ind(rso_cfg: *mut rso_config) -> u32;
    pub fn wlan_cm_fw_to_host_phymode(phymode: u32) -> u32;
    pub fn wlan_cm_get_assoc_btm_cap(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_get_check_6ghz_security(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_cm_get_check_assoc_disallowed(psoc: *mut wlan_objmgr_psoc, value: *mut bool);
    pub fn wlan_cm_get_country_code(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, cc: *mut u8) -> u32;
    pub fn wlan_cm_get_curr_candidate_entry(vdev: *mut wlan_objmgr_vdev, cm_id: u32) -> *mut scan_cache_entry;
    pub fn wlan_cm_get_ese_assoc(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_cm_get_force_20mhz_in_24ghz(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_get_psk_pmk(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, psk_pmk: *mut u8, pmk_len: *mut u8);
    pub fn wlan_cm_get_roam_offload_ssid(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ssid: *mut u8, len: *mut u8);
    pub fn wlan_cm_get_rso_config_fl(vdev: *mut wlan_objmgr_vdev, func: *const u8, line: u32) -> *mut rso_config;
    pub fn wlan_cm_get_rso_user_config_fl(vdev: *mut wlan_objmgr_vdev, func: *const u8, line: u32) -> *mut rso_user_config;
    pub fn wlan_cm_get_standard_6ghz_conn_policy(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_cm_handle_hw_mode_change_resp(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, cm_id: u32, status: u32) -> u32;
    pub fn wlan_cm_handle_sta_sta_roaming_enablement(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn wlan_cm_host_roam_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_init_occupied_ch_freq_list(pdev: *mut wlan_objmgr_pdev, psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_cm_is_auth_type_11r"]
    pub fn wlan_cm_is_auth_type_11r(mlme_obj: *mut wlan_mlme_psoc_ext_obj, vdev: *mut wlan_objmgr_vdev, mdie_present: bool) -> bool;
    pub fn wlan_cm_is_eht_allowed_for_current_security(psoc: *mut wlan_objmgr_psoc, entry: *mut scan_cache_entry, is_mlo_connect: bool) -> bool;
    pub fn wlan_cm_is_mbo_ap_without_pmf(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_is_roam_sync_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_is_sae_auth_addr_conversion_required(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_self_mld_roam_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_cm_is_vdev_active(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_connected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_connecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_disconnected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_disconnecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_cm_is_vdev_roam_reassoc_state"]
    pub fn wlan_cm_is_vdev_roam_reassoc_state(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_roam_started(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_roaming(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_roam_btm_block_event(vdev_id: u8, token: u8, reason: u32) -> u32;
    pub fn wlan_cm_roam_cfg_get_value(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_cfg_type: u32, dst_config: *mut cm_roam_values_copy) -> u32;
    pub fn wlan_cm_roam_cfg_set_value(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_cfg_type: u32, src_config: *mut cm_roam_values_copy) -> u32;
    pub fn wlan_cm_roam_invoke(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, bssid: *mut qdf_mac_addr, chan_freq: u32, source: u32) -> u32;
    pub fn wlan_cm_roam_state_change(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, requested_state: u32, reason: u8) -> u32;
    pub fn wlan_cm_roaming_get_peer_link_addr(vdev: *mut wlan_objmgr_vdev) -> *mut qdf_mac_addr;
    pub fn wlan_cm_roaming_get_peer_mld_addr(vdev: *mut wlan_objmgr_vdev) -> *mut qdf_mac_addr;
    pub fn wlan_cm_roaming_in_progress(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_cm_send_connect_rsp(msg: *mut scheduler_msg) -> u32;
    pub fn wlan_cm_set_assoc_btm_cap(vdev: *mut wlan_objmgr_vdev, val: bool);
    pub fn wlan_cm_set_check_6ghz_security(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn wlan_cm_set_check_assoc_disallowed(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn wlan_cm_set_country_code(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, cc: *mut u8);
    pub fn wlan_cm_set_disable_hi_rssi(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, value: bool);
    pub fn wlan_cm_set_ese_assoc(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, value: bool);
    pub fn wlan_cm_set_force_20mhz_in_24ghz(vdev: *mut wlan_objmgr_vdev, is_40mhz_cap: bool);
    pub fn wlan_cm_set_psk_pmk(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, psk_pmk: *mut u8, pmk_len: u8);
    pub fn wlan_cm_sta_set_chan_param(vdev: *mut wlan_objmgr_vdev, ch_freq: u32, ori_bw: u32, ori_punc: u16, ccfs0: u8, ccfs1: u8, chan_param: *mut ch_params) -> u32;
    pub fn wlan_cm_sta_update_bw_puncture(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut u8, ori_punc: u16, ori_bw: u32, ccfs0: u8, ccfs1: u8, new_bw: u32) -> u32;
    pub fn wlan_cm_update_fils_ft(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, fils_ft: *mut u8, fils_ft_len: u8) -> u32;
    pub fn wlan_cm_update_mlme_fils_info(vdev: *mut wlan_objmgr_vdev, src_fils_info: *mut wlan_fils_con_info) -> u32;
    pub fn wlan_connectivity_connecting_event(vdev: *mut wlan_objmgr_vdev, con_req: *mut wlan_cm_connect_req);
    pub fn wlan_connectivity_mgmt_event(psoc: *mut wlan_objmgr_psoc, mac_hdr: *mut wlan_frame_hdr, vdev_id: u8, status_code: u16, tx_status: u32, peer_rssi: i8, auth_algo: u8, auth_type: u8, auth_seq: u8, aid: u16, tag: u32);
    pub fn wlan_connectivity_sta_info_event(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, is_roam: bool);
    pub fn wlan_connectivity_t2lm_req_resp_event(vdev: *mut wlan_objmgr_vdev, token: u8, t2lm_status: u32, tx_status: u32, freq: u32, is_rx: bool, subtype: u8);
    pub fn wlan_connectivity_t2lm_status_event(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_construct_shortssid(ssid: *mut u8, ssid_len: u8) -> u32;
    pub fn wlan_convert_freq_to_diag_band(ch_freq: u16) -> u32;
    pub fn wlan_cp_stats_cstats_write_to_buff(r#type: u32, to_be_sent: *mut core::ffi::c_void, plen: u32);
    pub fn wlan_cp_stats_get_rx_clear_count(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, req_freq: u32) -> u8;
    pub fn wlan_cp_stats_infra_cp_deregister_resp_cb(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_cp_stats_infra_cp_get_context(psoc: *mut wlan_objmgr_psoc, resp_cb: *mut Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>, context: *mut *mut core::ffi::c_void) -> u32;
    pub fn wlan_cp_stats_infra_cp_register_resp_cb(psoc: *mut wlan_objmgr_psoc, req: *mut infra_cp_stats_cmd_info) -> u32;
    pub fn wlan_cp_stats_send_infra_cp_req(psoc: *mut wlan_objmgr_psoc, req: *mut infra_cp_stats_cmd_info) -> u32;
    pub fn wlan_cp_stats_update_chan_info(psoc: *mut wlan_objmgr_psoc, ev_channel_stat: *mut channel_status, vdev_id: u8);
    pub fn wlan_crypto_aquire_lock();
    pub fn wlan_crypto_build_rsnie_with_pmksa(vdev: *mut wlan_objmgr_vdev, iebuf: *mut u8, pmksa: *mut wlan_crypto_pmksa) -> *mut u8;
    pub fn wlan_crypto_build_wapiie(vdev: *mut wlan_objmgr_vdev, iebuf: *mut u8) -> *mut u8;
    pub fn wlan_crypto_build_wpaie(vdev: *mut wlan_objmgr_vdev, iebuf: *mut u8) -> *mut u8;
    pub fn wlan_crypto_check_rsn_match(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ie_ptr: *mut u8, ie_len: u16, peer_crypto_params: *mut wlan_crypto_params) -> bool;
    pub fn wlan_crypto_check_wpa_match(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ie_ptr: *mut u8, ie_len: u16, peer_crypto_params: *mut wlan_crypto_params) -> bool;
    pub fn wlan_crypto_create_fils_rik(rrk: *mut u8, rrk_len: u8, rik: *mut u8, rik_len: *mut u32) -> u32;
    pub fn wlan_crypto_default_key(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8, key_idx: u8, unicast: bool) -> u32;
    pub fn wlan_crypto_free_key(crypto_key: *mut wlan_crypto_keys);
    pub fn wlan_crypto_get_cipher(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, pairwise: bool, key_index: u8) -> u32;
    pub fn wlan_crypto_get_default_key_idx(vdev: *mut wlan_objmgr_vdev, igtk: bool) -> i8;
    pub fn wlan_crypto_get_fils_pmksa(vdev: *mut wlan_objmgr_vdev, cache_id: *mut u8, ssid: *mut u8, ssid_len: u8) -> *mut wlan_crypto_pmksa;
    pub fn wlan_crypto_get_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_index: u8) -> *mut wlan_crypto_key;
    pub fn wlan_crypto_get_ml_sta_link_key(psoc: *mut wlan_objmgr_psoc, key_index: u8, link_addr: *mut qdf_mac_addr, link_id: u8) -> *mut wlan_crypto_key;
    pub fn wlan_crypto_get_param(vdev: *mut wlan_objmgr_vdev, param: u32) -> i32;
    pub fn wlan_crypto_get_peer_pmksa(vdev: *mut wlan_objmgr_vdev, pmksa: *mut wlan_crypto_pmksa) -> *mut wlan_crypto_pmksa;
    pub fn wlan_crypto_get_pmksa(vdev: *mut wlan_objmgr_vdev, bssid: *mut qdf_mac_addr) -> *mut wlan_crypto_pmksa;
    pub fn wlan_crypto_get_secure_akm_available(akm: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_crypto_is_data_protected"]
    pub fn wlan_crypto_is_data_protected(data: *const core::ffi::c_void) -> bool;
    pub fn wlan_crypto_is_mmie_valid(vdev: *mut wlan_objmgr_vdev, frm: *mut u8, efrm: *mut u8) -> bool;
    pub fn wlan_crypto_parse_rsnxe_ie(rsnxe_ie: *const u8, cap_len: *mut u8) -> *const u8;
    pub fn wlan_crypto_register_crypto_rx_ops(crypto_rx_ops: *mut wlan_lmac_if_crypto_rx_ops) -> u32;
    pub fn wlan_crypto_release_lock();
    pub fn wlan_crypto_rsnie_check(crypto_params: *mut wlan_crypto_params, frm: *const u8) -> u32;
    pub fn wlan_crypto_save_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_index: u8, crypto_key: *mut wlan_crypto_key) -> u32;
    pub fn wlan_crypto_save_ml_sta_key(psoc: *mut wlan_objmgr_psoc, key_index: u8, crypto_key: *mut wlan_crypto_key, link_addr: *mut qdf_mac_addr, link_id: u8) -> u32;
    pub fn wlan_crypto_set_ltf_keyseed(psoc: *mut wlan_objmgr_psoc, data: *mut wlan_crypto_ltf_keyseed_data) -> u32;
    pub fn wlan_crypto_set_vdev_param(vdev: *mut wlan_objmgr_vdev, param: u32, value: u32) -> u32;
    pub fn wlan_crypto_validate_key_params(cipher: u32, key_index: u8, key_len: u8, seq_len: u8) -> u32;
    pub fn wlan_crypto_vdev_get_crypto_params(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_crypto_params;
    pub fn wlan_crypto_vdev_has_mgmtcipher(vdev: *mut wlan_objmgr_vdev, mgmtcipher: u32) -> bool;
    pub fn wlan_crypto_vdev_is_pmf_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_crypto_wapiie_check(crypto_params: *mut wlan_crypto_params, frm: *const u8) -> u32;
    pub fn wlan_crypto_wpaie_check(crypto_params: *mut wlan_crypto_params, frm: *const u8) -> u32;
    pub fn wlan_dcs_start_dcs(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, vdev_id: u8, dcs_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dfs_dfsparam_to_ioctlparam"]
    pub fn wlan_dfs_dfsparam_to_ioctlparam(src: *mut wlan_dfs_phyerr_param, dst: *mut dfs_ioctl_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dlm_add_bssid_to_reject_list"]
    pub fn wlan_dlm_add_bssid_to_reject_list(pdev: *mut wlan_objmgr_pdev, ap_info: *mut reject_ap_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dlm_get_max_allowed_11be_failure"]
    pub fn wlan_dlm_get_max_allowed_11be_failure(pdev: *mut wlan_objmgr_pdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dlm_get_rssi_denylist_threshold"]
    pub fn wlan_dlm_get_rssi_denylist_threshold(pdev: *mut wlan_objmgr_pdev) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_handle_bss_start"]
    pub fn wlan_dnw_handle_bss_start(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, is_success: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_handle_bss_stop"]
    pub fn wlan_dnw_handle_bss_stop(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_handle_radar_found"]
    pub fn wlan_dnw_handle_radar_found(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_set_info"]
    pub fn wlan_dnw_set_info(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, chan_freq: u32, ch_width: u8, cac_duration: u32, ignore_cac: bool, request_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32) -> u32>, ctx: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_update_bandwidth"]
    pub fn wlan_dnw_update_bandwidth(vdev: *mut wlan_objmgr_vdev, ch_width: u32) -> u32;
    pub fn wlan_drop_mgmt_frame_on_link_removal(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_epcs_deliver_event(vdev: *mut wlan_objmgr_vdev, peer: *mut wlan_objmgr_peer, event: u32, event_data: *mut core::ffi::c_void, len: u32) -> u32;
    pub fn wlan_epcs_get_config(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_extscan_global_deinit"]
    pub fn wlan_extscan_global_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_extscan_global_init"]
    pub fn wlan_extscan_global_init(psoc: *mut wlan_objmgr_psoc, scan_obj: *mut wlan_scan_obj) -> u32;
    pub fn wlan_find_peer_and_get_mac_and_mld_addr(psoc: *mut wlan_objmgr_psoc, peer_mac_info: *mut peer_mac_addresses) -> u32;
    pub fn wlan_ftm_process_utf_event(pdev: *mut wlan_objmgr_pdev, event_buf: *mut u8, len: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_get_adaptive_11r_enabled"]
    pub fn wlan_get_adaptive_11r_enabled(lfr_cfg: *mut wlan_mlme_lfr_cfg) -> bool;
    pub fn wlan_get_cfg_max_tx_power(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev, ch_freq: u32) -> i8;
    pub fn wlan_get_chan_by_bssid_from_rnr(vdev: *mut wlan_objmgr_vdev, cm_id: u32, link_addr: *mut qdf_mac_addr, chan: *mut u8, op_class: *mut u8) -> u32;
    pub fn wlan_get_chan_by_link_id_from_rnr(vdev: *mut wlan_objmgr_vdev, cm_id: u32, link_id: u8, chan: *mut u8, op_class: *mut u8) -> u32;
    pub fn wlan_get_connected_vdev_by_bssid(pdev: *mut wlan_objmgr_pdev, bssid: *mut u8, vdev_id: *mut u8) -> bool;
    pub fn wlan_get_crypto_params_from_rsn_ie(crypto_params: *mut wlan_crypto_params, ie_ptr: *const u8, ie_len: u16) -> u32;
    pub fn wlan_get_ext_ie_ptr_from_ext_id(oui: *const u8, oui_size: u8, ie: *const u8, ie_len: u16) -> *const u8;
    pub fn wlan_get_ie_ptr_from_eid(eid: u8, ie: *const u8, ie_len: i32) -> *const u8;
    pub fn wlan_get_ll_lt_sap_restart_freq(pdev: *mut wlan_objmgr_pdev, chan_freq: u32, vdev_id: u8, csa_reason: *mut u32) -> u32;
    pub fn wlan_get_op_chan_freq_info_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, op_freq: *mut u32, freq_seg_0: *mut u32, ch_width: *mut u32) -> u32;
    pub fn wlan_get_operation_chan_freq(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_get_operation_chan_freq_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_get_opmode_from_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_get_pdev_status(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_get_rsn_data_from_ie_ptr(ie_ptr: *const u8, ie_len: i32) -> *const u8;
    pub fn wlan_get_tpc_update_required_for_sta(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_get_vdev_crypto_obj"]
    pub fn wlan_get_vdev_crypto_obj(vdev: *mut wlan_objmgr_vdev) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_get_vdev_scan_obj"]
    pub fn wlan_get_vdev_scan_obj(vdev: *mut wlan_objmgr_vdev) -> *mut scan_vdev_obj;
    pub fn wlan_get_vdev_status(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_get_vendor_ie_ptr_from_oui(oui: *const u8, oui_size: u8, ie: *const u8, ie_len: u16) -> *const u8;
    pub fn wlan_green_ap_is_ps_enabled(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_green_ap_suspend_handle(pdev: *mut wlan_objmgr_pdev);
    pub fn wlan_handle_ml_link_state_info_event(psoc: *mut wlan_objmgr_psoc, event: *mut ml_link_state_info_event) -> u32;
    pub fn wlan_hdd_get_link_info_from_objmgr(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_hdd_link_info;
    pub fn wlan_hdd_ml_sap_get_peer(vdev: *mut wlan_objmgr_vdev, peer_mld: *const u8) -> *mut wlan_objmgr_peer;
    pub fn wlan_hdd_mlo_copy_partner_addr_from_mlie(vdev: *mut wlan_objmgr_vdev, partner_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_hdd_send_mcc_vdev_quota(adapter: *mut hdd_adapter, set_value: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_is_dnw_in_progress"]
    pub fn wlan_is_dnw_in_progress(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_is_open_wep_cipher(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_is_tdls_session_present(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_is_valid_dnw"]
    pub fn wlan_is_valid_dnw(pdev: *mut wlan_objmgr_pdev, ch_freq: u32, old_ch_width: u32, new_ch_width: u32) -> bool;
    pub fn wlan_is_vdev_id_up(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_ll_lt_sap_get_mcs(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, mcs_set: *mut u8);
    pub fn wlan_ll_lt_sap_override_freq(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, chan_freq: u32) -> u32;
    pub fn wlan_ll_sap_get_cu_for_freq(pdev: *mut wlan_objmgr_pdev, ch_freq: u32) -> u32;
    pub fn wlan_ll_sap_get_target_tsf(vdev: *mut wlan_objmgr_vdev, get_tsf: u32) -> u64;
    pub fn wlan_ll_sap_get_tsf_stats_before_csa(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_ll_sap_get_valid_freq_for_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, curr_freq: u32, csa_src: u32) -> u32;
    pub fn wlan_ll_sap_is_bearer_switch_req_on_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_ll_sap_reset_target_tsf_before_csa(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_ll_sap_set_cur_freq_unused_cu(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, unused_cu: u32) -> u32;
    pub fn wlan_mgmt_is_rmf_mgmt_action_frame(action_category: u8) -> bool;
    pub fn wlan_mgmt_txrx_deregister_rx_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, frm_cb_info: *mut mgmt_txrx_mgmt_frame_cb_info, num_entries: u8) -> u32;
    pub fn wlan_mgmt_txrx_register_rx_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, frm_cb_info: *mut mgmt_txrx_mgmt_frame_cb_info, num_entries: u8) -> u32;
    pub fn wlan_mlme_check_chan_param_has_dfs(pdev: *mut wlan_objmgr_pdev, ch_params: *mut ch_params, chan_freq: u32) -> bool;
    pub fn wlan_mlme_clear_sae_single_pmk_info(vdev: *mut wlan_objmgr_vdev, pmk_recv: *mut mlme_pmk_info);
    pub fn wlan_mlme_convert_eht_op_bw_to_phy_ch_width(channel_width: u8) -> u32;
    pub fn wlan_mlme_convert_he_6ghz_op_bw_to_phy_ch_width(channel_width: u8, chan_id: u8, ccfs0: u8, ccfs1: u8) -> u32;
    pub fn wlan_mlme_convert_phy_ch_width_to_eht_op_bw(ch_width: u32) -> u8;
    pub fn wlan_mlme_defer_pmk_set_in_roaming(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, set_pmk_pending: bool);
    pub fn wlan_mlme_disable_fd_in_6ghz_band(vdev: *mut wlan_objmgr_vdev, disable_fd: bool);
    pub fn wlan_mlme_get_24_chan_bonding_mode(psoc: *mut wlan_objmgr_psoc, chan_bonding: *mut i32);
    pub fn wlan_mlme_get_6g_ap_power_type(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_mlme_get_ap_oper_ch_width(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_mlme_get_ap_policy(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_mlme_get_ap_protection_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    pub fn wlan_mlme_get_band_capability(psoc: *mut wlan_objmgr_psoc, band_capability: *mut u32) -> u32;
    pub fn wlan_mlme_get_bssid_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_mlme_get_bw_no_punct(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, bss_chan: *mut wlan_channel, new_ch_width: *mut u32) -> u32;
    pub fn wlan_mlme_get_cfg_str(dst: *mut u8, cfg_str: *mut mlme_cfg_str, len: *mut u64) -> u32;
    pub fn wlan_mlme_get_ch_width_from_phymode(phy_mode: u32) -> u32;
    pub fn wlan_mlme_get_channel_bonding_5ghz(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn wlan_mlme_get_edca_params(edca_params: *mut wlan_mlme_edca_params, data: *mut u8, edca_ac: u32) -> u32;
    pub fn wlan_mlme_get_eht_disable_punct_in_us_lpi(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_get_eml_params(psoc: *mut wlan_objmgr_psoc, cap: *mut wlan_mlo_eml_cap);
    pub fn wlan_mlme_get_emlsr_mode_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_enable_deauth_to_disassoc_map(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_epcs_capability(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_get_mac_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, self_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_mlme_get_manufacture_product_name(psoc: *mut wlan_objmgr_psoc, pbuf: *mut u8, plen: *mut u32) -> u32;
    pub fn wlan_mlme_get_manufacture_product_version(psoc: *mut wlan_objmgr_psoc, pbuf: *mut u8, plen: *mut u32) -> u32;
    pub fn wlan_mlme_get_manufacturer_name(psoc: *mut wlan_objmgr_psoc, pbuf: *mut u8, plen: *mut u32) -> u32;
    pub fn wlan_mlme_get_max_bw() -> u32;
    pub fn wlan_mlme_get_max_curr_bw(pdev: *mut wlan_objmgr_pdev, curr_op_freq: u32, chan_bw: u32) -> u32;
    pub fn wlan_mlme_get_max_peer_ch_width(psoc: *mut wlan_objmgr_psoc, mac: *mut u8) -> u32;
    pub fn wlan_mlme_get_mcc_duty_cycle_percentage(pdev: *mut wlan_objmgr_pdev) -> i32;
    pub fn wlan_mlme_get_mgmt_6ghz_rate_support(psoc: *mut wlan_objmgr_psoc, enable_he_mcs0_for_6ghz_mgmt: *mut bool) -> u32;
    pub fn wlan_mlme_get_mlo_prefer_percentage(psoc: *mut wlan_objmgr_psoc, mlo_prefer_percentage: *mut i8);
    pub fn wlan_mlme_get_model_name(psoc: *mut wlan_objmgr_psoc, pbuf: *mut u8, plen: *mut u32) -> u32;
    pub fn wlan_mlme_get_model_number(psoc: *mut wlan_objmgr_psoc, pbuf: *mut u8, plen: *mut u32) -> u32;
    pub fn wlan_mlme_get_p2p_device_mac_addr(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn wlan_mlme_get_peer_indicated_ch_width(psoc: *mut wlan_objmgr_psoc, data: *mut peer_oper_mode_event) -> u32;
    pub fn wlan_mlme_get_rf_mode_force_pwr_type(psoc: *mut wlan_objmgr_psoc, value: *mut i8) -> u32;
    pub fn wlan_mlme_get_sae_auth_retry_count(psoc: *mut wlan_objmgr_psoc, retry_count: *mut u8) -> u32;
    pub fn wlan_mlme_get_sae_roam_auth_retry_count(psoc: *mut wlan_objmgr_psoc, retry_count: *mut u8) -> u32;
    pub fn wlan_mlme_get_sap_dfs_puncture(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_get_sap_emlsr_mode_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_sap_psd_for_20mhz(vdev: *mut wlan_objmgr_vdev) -> u8;
    pub fn wlan_mlme_get_sr_enable_modes(psoc: *mut wlan_objmgr_psoc, val: *mut u8);
    pub fn wlan_mlme_get_srd_master_mode_for_vdev(psoc: *mut wlan_objmgr_psoc, vdev_opmode: u32, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_sta_mlo_conn_max_num(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_mlme_get_sta_mlo_simultaneous_links(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_mlme_get_sta_same_link_mld_addr(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_get_t2lm_negotiation_supported(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlme_get_vendor_vht_for_24ghz(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_vht_enable_tx_bf(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_vht_for_24ghz(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_wmm_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn wlan_mlme_get_wmm_uapsd_mask(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn wlan_mlme_get_wps_uuid(wps_params: *mut wlan_mlme_wps_params, data: *mut u8);
    pub fn wlan_mlme_is_ap_prot_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_is_aux_emlsr_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_is_aux_scan_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_is_bcn_prot_disabled_for_sap(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_is_bmps_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_is_fd_disabled_in_6ghz_band(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_mlme_is_sae_single_pmk_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_is_sap_uapsd_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_send_ch_width_update_with_notify(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, vdev_id: u8, ch_width: u32) -> u32;
    pub fn wlan_mlme_send_csa_event_status_ind(vdev: *mut wlan_objmgr_vdev, csa_status: u8) -> u32;
    pub fn wlan_mlme_set_ap_nss(vdev: *mut wlan_objmgr_vdev, ap_nss: u8);
    pub fn wlan_mlme_set_ap_oper_ch_width(vdev: *mut wlan_objmgr_vdev, ch_width: u32) -> u32;
    pub fn wlan_mlme_set_ba_2k_jump_iot_ap(vdev: *mut wlan_objmgr_vdev, found: bool) -> u32;
    pub fn wlan_mlme_set_btm_abridge_flag(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn wlan_mlme_set_edca_pifs_param(ep: *mut wlan_edca_pifs_param_ie, r#type: u32);
    pub fn wlan_mlme_set_eht_mld_id(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn wlan_mlme_set_frag_threshold(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    pub fn wlan_mlme_set_rts_threshold(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    pub fn wlan_mlme_set_sae_single_pmk_bss_cap(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, val: bool);
    pub fn wlan_mlme_set_sap_psd_for_20mhz(vdev: *mut wlan_objmgr_vdev, psd_power: u8) -> u32;
    pub fn wlan_mlme_set_sta_mlo_conn_band_bmp(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn wlan_mlme_set_sta_mlo_conn_max_num(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn wlan_mlme_set_sta_mlo_simultaneous_links(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn wlan_mlme_set_user_set_link_num(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn wlan_mlme_skip_tpe(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_update_bw_no_punct(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn wlan_mlme_update_oce_flags(pdev: *mut wlan_objmgr_pdev);
    pub fn wlan_mlo_add_t2lm_ie(frm: *mut u8, t2lm: *mut wlan_t2lm_onging_negotiation_info, vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    pub fn wlan_mlo_get_assoc_link_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    pub fn wlan_mlo_get_cu_bpcc(vdev: *mut wlan_objmgr_vdev, link_id: u8, bpcc: *mut u8) -> u32;
    pub fn wlan_mlo_get_mld_ctx_by_mldaddr(mldaddr: *mut qdf_mac_addr) -> *mut wlan_mlo_dev_context;
    pub fn wlan_mlo_get_mlpeer_by_aid(ml_dev: *mut wlan_mlo_dev_context, assoc_id: u16) -> *mut wlan_mlo_peer_context;
    pub fn wlan_mlo_get_tdls_link_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    pub fn wlan_mlo_is_csa_allow(vdev: *mut wlan_objmgr_vdev, csa_freq: u16) -> bool;
    pub fn wlan_mlo_link_disable_request_handler(psoc: *mut wlan_objmgr_psoc, evt_params: *mut core::ffi::c_void) -> u32;
    pub fn wlan_mlo_link_peer_attach(ml_peer: *mut wlan_mlo_peer_context, peer: *mut wlan_objmgr_peer, frm_buf: *mut sk_buff) -> u32;
    pub fn wlan_mlo_link_peer_delete(peer: *mut wlan_objmgr_peer) -> u32;
    pub fn wlan_mlo_mgr_register_osif_ext_ops(mlo_ctx: *mut mlo_mgr_context, ops: *mut mlo_osif_ext_ops) -> u32;
    pub fn wlan_mlo_mgr_unregister_osif_ext_ops(mlo_ctx: *mut mlo_mgr_context) -> u32;
    pub fn wlan_mlo_mgr_update_mld_addr(old_mac: *mut qdf_mac_addr, new_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_mlo_parse_t2lm_info(ie: *mut u8, t2lm: *mut wlan_t2lm_info) -> u32;
    pub fn wlan_mlo_partner_peer_create_failed_notify(ml_peer: *mut wlan_mlo_peer_context);
    pub fn wlan_mlo_partner_peer_disconnect_notify(src_peer: *mut wlan_objmgr_peer);
    pub fn wlan_mlo_peer_create(vdev: *mut wlan_objmgr_vdev, link_peer: *mut wlan_objmgr_peer, ml_info: *mut mlo_partner_info, frm_buf: *mut sk_buff, aid: u16) -> u32;
    pub fn wlan_mlo_peer_get_assoc_peer(ml_peer: *mut wlan_mlo_peer_context) -> *mut wlan_objmgr_peer;
    pub fn wlan_mlo_peer_is_disconnect_progress(ml_peer: *mut wlan_mlo_peer_context) -> u32;
    pub fn wlan_mlo_send_vdev_pause(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, session_id: u16, vdev_pause_dur: u16);
    pub fn wlan_mlo_set_cu_bpcc(vdev: *mut wlan_objmgr_vdev, link_id: u8, bpcc: u8) -> u32;
    pub fn wlan_mlo_update_action_frame_to_user(vdev: *mut wlan_objmgr_vdev, frame: *mut u8, frame_len: u32);
    pub fn wlan_mlo_vdev_tid_to_link_map_event(psoc: *mut wlan_objmgr_psoc, event: *mut mlo_vdev_host_tid_to_link_map_resp) -> u32;
    pub fn wlan_nan_get_vdev_id_from_bssid(pdev: *mut wlan_objmgr_pdev, bssid: *mut u8, dbg_id: u32) -> u8;
    pub fn wlan_nan_is_eht_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_is_sta_sap_nan_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_sap_override_freq(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, chan_freq: u32) -> u32;
    pub fn wlan_ndi_add_pasn_peer_to_nan(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_objmgr_get_mlo_ctx() -> *mut mlo_mgr_context;
    pub fn wlan_objmgr_get_pdev_by_id(psoc: *mut wlan_objmgr_psoc, id: u8, dbg_id: u32) -> *mut wlan_objmgr_pdev;
    pub fn wlan_objmgr_get_peer_by_mac(psoc: *mut wlan_objmgr_psoc, macaddr: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_peer_by_mac_n_vdev(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, bssid: *mut u8, macaddr: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_vdev_by_id_from_pdev(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_id_from_psoc(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_id_from_psoc_no_state(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_macaddr_from_pdev(pdev: *mut wlan_objmgr_pdev, macaddr: *const u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_macaddr_from_psoc(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, macaddr: *const u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_iterate_obj_list(psoc: *mut wlan_objmgr_psoc, obj_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, lock_free_op: u8, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_attach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_detach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_pdev_get_comp_private_obj(pdev: *mut wlan_objmgr_pdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_pdev_get_first_vdev(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_objmgr_pdev_get_pdev_id"]
    pub fn wlan_objmgr_pdev_get_pdev_id(pdev: *mut wlan_objmgr_pdev) -> u8;
    pub fn wlan_objmgr_pdev_get_roam_vdev(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_pdev_iterate_obj_list(pdev: *mut wlan_objmgr_pdev, obj_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, lock_free_op: u8, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_release_ref(pdev: *mut wlan_objmgr_pdev, id: u32);
    pub fn wlan_objmgr_pdev_try_get_ref(pdev: *mut wlan_objmgr_pdev, id: u32) -> u32;
    pub fn wlan_objmgr_peer_get_comp_private_obj(peer: *mut wlan_objmgr_peer, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_peer_release_ref(peer: *mut wlan_objmgr_peer, id: u32);
    pub fn wlan_objmgr_psoc_component_obj_attach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_psoc_component_obj_detach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_psoc_get_comp_private_obj(psoc: *mut wlan_objmgr_psoc, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_psoc_release_ref(psoc: *mut wlan_objmgr_psoc, id: u32);
    pub fn wlan_objmgr_psoc_try_get_ref(psoc: *mut wlan_objmgr_psoc, id: u32) -> u32;
    pub fn wlan_objmgr_register_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_attach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_detach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_find_peer_by_mac(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_vdev_get_comp_private_obj(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_vdev_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_obj_create(pdev: *mut wlan_objmgr_pdev, params: *mut wlan_vdev_create_params) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_vdev_obj_delete(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_objmgr_vdev_release_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_try_get_bsspeer(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_vdev_try_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32) -> u32;
    pub fn wlan_p2p_check_oui_and_force_1x1(assoc_ie: *mut u8, assoc_ie_len: u32) -> bool;
    pub fn wlan_p2p_extract_ap_assist_dfs_params(vdev: *mut wlan_objmgr_vdev, ie: *const u8, ie_len: u16, is_connected: bool, freq: u32, is_self: bool) -> u32;
    pub fn wlan_p2p_get_ap_assist_dfs_params(vdev: *mut wlan_objmgr_vdev, is_dfs_owner: *mut bool, is_valid_ap_assist: *mut bool, is_usr_restrict_csa: *mut bool, ap_bssid: *mut qdf_mac_addr, opclass: *mut u8, chan: *mut u8) -> u32;
    pub fn wlan_p2p_is_action_frame_of_p2p_type(data_buf: *mut u8, length: u32) -> bool;
    pub fn wlan_p2p_is_vdev_wfd_r2_mode(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_p2p_parse_assoc_ie_for_device_info(assoc_ie: *const u8, assoc_ie_len: u32) -> *const u8;
    pub fn wlan_p2p_validate_ap_assist_dfs_group(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_ospriv"]
    pub fn wlan_pdev_get_ospriv(pdev: *mut wlan_objmgr_pdev) -> *mut pdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_pdev_scan_ev_handlers"]
    pub fn wlan_pdev_get_pdev_scan_ev_handlers(pdev: *mut wlan_objmgr_pdev) -> *mut pdev_scan_ev_handler;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_psoc"]
    pub fn wlan_pdev_get_psoc(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_scan_db"]
    pub fn wlan_pdev_get_scan_db(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev) -> *mut scan_dbs;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_scan_obj"]
    pub fn wlan_pdev_get_scan_obj(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_scan_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_obj_lock"]
    pub fn wlan_pdev_obj_lock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_obj_unlock"]
    pub fn wlan_pdev_obj_unlock(pdev: *mut wlan_objmgr_pdev);
    pub fn wlan_pdev_peek_active_first_vdev(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_vdev_list_peek_head"]
    pub fn wlan_pdev_vdev_list_peek_head(vdev_list: *mut qdf_list_s) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdevid_get_scan_db"]
    pub fn wlan_pdevid_get_scan_db(psoc: *mut wlan_objmgr_psoc, pdev_id: u8) -> *mut scan_dbs;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_get_macaddr"]
    pub fn wlan_peer_get_macaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_get_peer_type"]
    pub fn wlan_peer_get_peer_type(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_get_vdev"]
    pub fn wlan_peer_get_vdev(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_vdev;
    pub fn wlan_peer_is_key_installed(psoc: *mut wlan_objmgr_psoc, peer_mac_addr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_mlme_flag_ext_get"]
    pub fn wlan_peer_mlme_flag_ext_get(peer: *mut wlan_objmgr_peer, flag: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_mlme_get_mldaddr"]
    pub fn wlan_peer_mlme_get_mldaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_mlme_is_assoc_peer"]
    pub fn wlan_peer_mlme_is_assoc_peer(peer: *mut wlan_objmgr_peer) -> bool;
    pub fn wlan_peer_set_key_install_flag(psoc: *mut wlan_objmgr_psoc, peer_mac_addr: *mut u8, is_key_installed: bool);
    pub fn wlan_peer_update_macaddr(peer: *mut wlan_objmgr_peer, new_macaddr: *mut u8) -> u32;
    pub fn wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_pre_cac_complete_get(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_pre_cac_complete_set(vdev: *mut wlan_objmgr_vdev, status: bool);
    pub fn wlan_pre_cac_get_freq_before_pre_cac(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_pre_cac_get_status(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_pre_cac_handle_cac_end(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_pre_cac_handle_radar_ind(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_pre_cac_set_freq_before_pre_cac(vdev: *mut wlan_objmgr_vdev, freq: u32);
    pub fn wlan_pre_cac_set_status(vdev: *mut wlan_objmgr_vdev, status: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_dp_handle"]
    pub fn wlan_psoc_get_dp_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_lmac_if_rxops"]
    pub fn wlan_psoc_get_lmac_if_rxops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_lmac_if_txops"]
    pub fn wlan_psoc_get_lmac_if_txops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_scan_obj_fl"]
    pub fn wlan_psoc_get_scan_obj_fl(psoc: *mut wlan_objmgr_psoc, func: *const u8, line: u32) -> *mut wlan_scan_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_tgt_if_handle"]
    pub fn wlan_psoc_get_tgt_if_handle(psoc: *mut wlan_objmgr_psoc) -> *mut target_psoc_info;
    pub fn wlan_psoc_mlme_get_11be_capab(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_psoc_mlme_get_ext_hdl(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_mlme_psoc_ext_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_nif_fw_ext_cap_get"]
    pub fn wlan_psoc_nif_fw_ext_cap_get(psoc: *mut wlan_objmgr_psoc, ext_cap: u32) -> u8;
    pub fn wlan_psoc_set_phy_config(psoc: *mut wlan_objmgr_psoc, phy_config: *mut psoc_phy_config);
    pub fn wlan_reg_11d_enabled_on_host(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_apply_puncture(pdev: *mut wlan_objmgr_pdev, puncture_bitmap: u16, freq: u32, bw: u32, cen320_freq: u32) -> u32;
    pub fn wlan_reg_ch_num(ch_enum: u32) -> u8;
    pub fn wlan_reg_ch_to_freq(ch_enum: u32) -> u32;
    pub fn wlan_reg_chan_band_to_freq(pdev: *mut wlan_objmgr_pdev, chan: u8, band_mask: u8) -> u32;
    pub fn wlan_reg_chan_has_dfs_attribute_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_chan_opclass_to_freq(chan: u8, op_class: u8, global_tbl_lookup: bool) -> u16;
    pub fn wlan_reg_chan_opclass_to_freq_auto(chan: u8, op_class: u8, global_tbl_lookup: bool) -> u32;
    pub fn wlan_reg_chan_opclass_to_freq_prefer_global(pdev: *mut wlan_objmgr_pdev, country: *const u8, chan_num: u8, opclass: u8) -> u32;
    pub fn wlan_reg_check_if_6g_pwr_type_supp_for_chan(pdev: *mut wlan_objmgr_pdev, ap_pwr_type: u32, chan_idx: u32) -> u32;
    pub fn wlan_reg_compute_6g_center_freq_from_cfi(ieee_6g_cfi: u8) -> u32;
    pub fn wlan_reg_conv_6g_ap_type_to_supported_6g_pwr_types(ap_pwr_type: u32) -> i32;
    pub fn wlan_reg_country_chan_opclass_to_freq(pdev: *mut wlan_objmgr_pdev, country: *mut u8, chan: u8, op_class: u8, strict: bool) -> u32;
    pub fn wlan_reg_decide_6ghz_power_within_bw_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32, bw: u32, is_psd: *mut bool, min_tx_power: *mut u16, min_psd_eirp: *mut i16, power_type: *mut u32, pwr_mode: i32, input_punc_bitmap: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_disable_chan_coex"]
    pub fn wlan_reg_disable_chan_coex(pdev: *mut wlan_objmgr_pdev, unii_5g_bitmap: u8) -> u32;
    pub fn wlan_reg_display_super_chan_list(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_dmn_get_chanwidth_from_opclass(country: *mut u8, channel: u8, opclass: u8) -> u16;
    pub fn wlan_reg_dmn_get_chanwidth_from_opclass_auto(country: *mut u8, channel: u8, opclass: u8) -> u16;
    pub fn wlan_reg_dmn_get_curr_opclasses(num_classes: *mut u8, class: *mut u8) -> u16;
    pub fn wlan_reg_dmn_get_opclass_from_channel(country: *mut u8, channel: u8, offset: u8) -> u16;
    pub fn wlan_reg_dmn_set_curr_opclasses(num_classes: u8, class: *mut u8) -> u16;
    pub fn wlan_reg_eirp_2_psd(pdev: *mut wlan_objmgr_pdev, ch_bw: u16, eirp: i16, psd: *mut i16) -> u32;
    pub fn wlan_reg_extract_puncture_by_bw(ori_bw: u32, ori_puncture_bitmap: u16, freq: u32, cen320_freq: u32, new_bw: u32, new_puncture_bitmap: *mut u16) -> u32;
    pub fn wlan_reg_find_chwidth_from_bw(bw: u16) -> u32;
    pub fn wlan_reg_freq_to_band(freq: u32) -> u32;
    pub fn wlan_reg_freq_to_chan(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_freq_to_chan_op_class(pdev: *mut wlan_objmgr_pdev, freq: u32, global_tbl_lookup: bool, behav_limit: u16, op_class: *mut u8, chan_num: *mut u8);
    pub fn wlan_reg_freq_width_to_chan_op_class(pdev: *mut wlan_objmgr_pdev, freq: u32, chan_width: u16, global_tbl_lookup: bool, behav_limit: u16, op_class: *mut u8, chan_num: *mut u8);
    pub fn wlan_reg_get_320_bonded_chan_array(pdev: *mut wlan_objmgr_pdev, freq: u32, band_center_320: u32, bonded_chan_ptr: *mut *const bonded_channel_freq) -> u8;
    pub fn wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u16, bw: u32, bonded_chan_ptr_ptr: *mut *const bonded_channel_freq, in_6g_pwr_mode: i32, input_puncture_bitmap: u16) -> u32;
    pub fn wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, ch_params: *mut ch_params, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_6g_chan_ap_power(pdev: *mut wlan_objmgr_pdev, chan_freq: u32, is_psd: *mut bool, tx_power: *mut i16, eirp_psd_power: *mut i16) -> u32;
    pub fn wlan_reg_get_band_cap_from_op_class(country: *const u8, num_of_opclass: u8, opclass: *const u8) -> u8;
    pub fn wlan_reg_get_best_6g_power_type(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev, pwr_type_6g: *mut u32, ap_pwr_type: u32, chan_freq: u32, rf_mode_force_pwr_type: i8) -> u32;
    pub fn wlan_reg_get_bonded_chan_entry(freq: u32, chwidth: u32, cen320_freq: u32) -> *const bonded_channel_freq;
    pub fn wlan_reg_get_bonded_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, bw: u32, sec_freq: u32, in_6g_pwr_mode: i32) -> u32;
    pub fn wlan_reg_get_bw_value(bw: u32) -> u16;
    pub fn wlan_reg_get_cc_and_src(psoc: *mut wlan_objmgr_psoc, alpha: *mut u8) -> u32;
    pub fn wlan_reg_get_chan_enum_for_freq(freq: u32) -> u32;
    pub fn wlan_reg_get_chan_pwr_attr_from_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32, is_psd: *mut bool, tx_power: *mut u16, psd_eirp: *mut u16, flags: *mut u32) -> u32;
    pub fn wlan_reg_get_channel_list_with_power_for_freq(pdev: *mut wlan_objmgr_pdev, ch_list: *mut channel_power, num_chan: *mut u8) -> u32;
    pub fn wlan_reg_get_channel_reg_power_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_get_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_channel_state_from_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u32;
    pub fn wlan_reg_get_client_power_for_6ghz_ap(pdev: *mut wlan_objmgr_pdev, client_type: u32, chan_freq: u32, is_psd: *mut bool, tx_power: *mut i16, eirp_psd_power: *mut i16) -> u32;
    pub fn wlan_reg_get_client_power_for_connecting_ap(pdev: *mut wlan_objmgr_pdev, ap_type: u32, chan_freq: u32, is_psd: bool, tx_power: *mut i16, eirp_psd_power: *mut i16) -> u32;
    pub fn wlan_reg_get_country_max_allowed_bw(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_get_cur_6g_ap_pwr_type(pdev: *mut wlan_objmgr_pdev, reg_cur_6g_ap_pwr_type: *mut u32) -> u32;
    pub fn wlan_reg_get_cur_6g_client_type(pdev: *mut wlan_objmgr_pdev, reg_cur_6g_client_mobility_type: *mut u32) -> u32;
    pub fn wlan_reg_get_curr_regdomain(pdev: *mut wlan_objmgr_pdev, cur_regdmn: *mut cur_regdmn_info) -> u32;
    pub fn wlan_reg_get_current_chan_list(pdev: *mut wlan_objmgr_pdev, chan_list: *mut regulatory_channel) -> u32;
    pub fn wlan_reg_get_dfs_region(pdev: *mut wlan_objmgr_pdev, dfs_reg: *mut u32) -> u32;
    pub fn wlan_reg_get_domain_from_country_code(reg_domain_ptr: *mut u32, country_alpha2: *const u8, source: u32) -> u32;
    pub fn wlan_reg_get_fcc_constraint(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_get_freq_range(pdev: *mut wlan_objmgr_pdev, low_2g: *mut u32, high_2g: *mut u32, low_5g: *mut u32, high_5g: *mut u32) -> u32;
    pub fn wlan_reg_get_input_punc_bitmap(ch_params: *mut ch_params) -> u16;
    pub fn wlan_reg_get_keep_6ghz_sta_cli_connection(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_get_max_chwidth(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u16;
    pub fn wlan_reg_get_min_max_bw_for_chan_index(pdev: *mut wlan_objmgr_pdev, chan_idx: u32, min_bw: *mut u16, max_bw: *mut u16) -> u32;
    pub fn wlan_reg_get_next_lower_bandwidth(ch_width: u32) -> u32;
    pub fn wlan_reg_get_num_rules_of_ap_pwr_type(pdev: *mut wlan_objmgr_pdev, ap_pwr_type: u32) -> u8;
    pub fn wlan_reg_get_op_class_width(pdev: *mut wlan_objmgr_pdev, op_class: u8, global_tbl_lookup: bool) -> u16;
    pub fn wlan_reg_get_opclass_from_freq_width(country: *mut u8, freq: u32, ch_width: u16, behav_limit: u16) -> u8;
    pub fn wlan_reg_get_reg_punc_bitmap(ch_params: *mut ch_params) -> u16;
    pub fn wlan_reg_get_secondary_band_channel_list(pdev: *mut wlan_objmgr_pdev, band_mask: u8, channel_list: *mut regulatory_channel) -> u16;
    pub fn wlan_reg_get_thresh_priority_freq(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_reg_tx_ops;
    pub fn wlan_reg_is_11d_offloaded(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_24ghz_ch_freq(freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_is_49ghz_freq"]
    pub fn wlan_reg_is_49ghz_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_5dot9_ghz_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_5ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_6g_psd_power(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_is_6ghz_band_set(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_is_6ghz_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_op_class(pdev: *mut wlan_objmgr_pdev, op_class: u8) -> bool;
    pub fn wlan_reg_is_6ghz_psc_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_dfs_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_dfs_in_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_disable_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_disable_in_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_dsrc_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_enable_in_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_etsi_srd_chan_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_ext_tpc_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_freq_enabled(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_freq_in_country_opclass(pdev: *mut wlan_objmgr_pdev, country: *mut u8, op_class: u8, chan_freq: u32) -> bool;
    pub fn wlan_reg_is_freq_indoor(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_passive_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_passive_or_disable_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_punc_bitmap_valid(bw: u32, puncture_bitmap: u16) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_is_range_only6g"]
    pub fn wlan_reg_is_range_only6g(low_freq: u32, high_freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_is_range_overlap_6g"]
    pub fn wlan_reg_is_range_overlap_6g(low_freq: u32, high_freq: u32) -> bool;
    pub fn wlan_reg_is_same_band_freqs(freq1: u32, freq2: u32) -> bool;
    pub fn wlan_reg_is_us(country: *mut u8) -> bool;
    pub fn wlan_reg_is_vlp_depriority_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_world(country: *mut u8) -> bool;
    pub fn wlan_reg_legacy_chan_to_freq(pdev: *mut wlan_objmgr_pdev, chan_num: u8) -> u32;
    pub fn wlan_reg_max_24ghz_chan_freq() -> u32;
    pub fn wlan_reg_max_5ghz_chan_freq() -> u32;
    pub fn wlan_reg_max_6ghz_chan_freq() -> u16;
    pub fn wlan_reg_min_24ghz_chan_freq() -> u32;
    pub fn wlan_reg_min_6ghz_chan_freq() -> u16;
    pub fn wlan_reg_modify_pdev_chan_range(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_read_current_country(psoc: *mut wlan_objmgr_psoc, country: *mut u8) -> u32;
    pub fn wlan_reg_recompute_current_chan_list(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_register_ctry_change_callback(psoc: *mut wlan_objmgr_psoc, cbk: *mut core::ffi::c_void);
    pub fn wlan_reg_register_is_chan_connected_callback(psoc: *mut wlan_objmgr_psoc, cbk: *mut core::ffi::c_void);
    pub fn wlan_reg_remove_puncture(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_set_11d_country(pdev: *mut wlan_objmgr_pdev, country: *mut u8) -> u32;
    pub fn wlan_reg_set_channel_params_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, sec_ch_2g_freq: u32, ch_params: *mut ch_params, in_6g_pwr_mode: i32);
    pub fn wlan_reg_set_create_punc_bitmap(ch_params: *mut ch_params, is_create_punc_bitmap: bool);
    pub fn wlan_reg_set_input_punc_bitmap(ch_params: *mut ch_params, punc_bitmap: u16);
    pub fn wlan_reg_set_non_eht_ch_params(ch_params: *mut ch_params, val: bool);
    pub fn wlan_reg_unregister_ctry_change_callback(psoc: *mut wlan_objmgr_psoc, cbk: *mut core::ffi::c_void);
    pub fn wlan_reg_unregister_is_chan_connected_callback(psoc: *mut wlan_objmgr_psoc, cbk: *mut core::ffi::c_void);
    pub fn wlan_reg_update_nol_ch_for_freq(pdev: *mut wlan_objmgr_pdev, chan_freq_list: *mut u16, num_ch: u8, nol_ch: bool);
    pub fn wlan_reg_update_nol_history_ch_for_freq(pdev: *mut wlan_objmgr_pdev, ch_list: *mut u16, num_ch: u8, nol_history_ch: bool);
    pub fn wlan_reg_update_pdev_wireless_modes(pdev: *mut wlan_objmgr_pdev, wireless_modes: u64) -> u32;
    pub fn wlan_register_t2lm_link_update_notify_handler(handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>, mldev: *mut wlan_mlo_dev_context) -> i32;
    pub fn wlan_roam_is_channel_valid(reg: *mut wlan_mlme_reg, chan_freq: u32) -> bool;
    pub fn wlan_roam_update_cfg(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, reason: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_entries_contain_cmn_akm"]
    pub fn wlan_scan_entries_contain_cmn_akm(entry1: *mut scan_cache_entry, entry2: *mut scan_cache_entry) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_get_cached_scan_report_fw_cap"]
    pub fn wlan_scan_get_cached_scan_report_fw_cap(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_get_result"]
    pub fn wlan_scan_get_result(pdev: *mut wlan_objmgr_pdev, filter: *mut scan_filter) -> *mut qdf_list_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_psoc_get_def_params"]
    pub fn wlan_scan_psoc_get_def_params(psoc: *mut wlan_objmgr_psoc) -> *mut scan_default_params;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_psoc_set_disable"]
    pub fn wlan_scan_psoc_set_disable(psoc: *mut wlan_objmgr_psoc, reason: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_psoc_set_enable"]
    pub fn wlan_scan_psoc_set_enable(psoc: *mut wlan_objmgr_psoc, reason: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_purge_results"]
    pub fn wlan_scan_purge_results(scan_list: *mut qdf_list_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_request_cached_scan_report"]
    pub fn wlan_scan_request_cached_scan_report(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_vdev_get_pdev_id"]
    pub fn wlan_scan_vdev_get_pdev_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    pub fn wlan_send_peer_level_tid_to_link_mapping(vdev: *mut wlan_objmgr_vdev, peer: *mut wlan_objmgr_peer) -> u32;
    pub fn wlan_ser_is_non_scan_cmd_type_in_vdev_queue(vdev: *mut wlan_objmgr_vdev, cmd_type: u32) -> bool;
    pub fn wlan_ser_vdev_queue_disable(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_serialization_cancel_request(req: *mut wlan_serialization_queued_cmd_info) -> u32;
    pub fn wlan_serialization_deregister_comp_info_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, cmd_type: u32) -> u32;
    pub fn wlan_serialization_get_active_cmd(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, cmd_type: u32) -> *mut core::ffi::c_void;
    pub fn wlan_serialization_get_pending_list_count(psoc: *mut wlan_objmgr_psoc, is_cmd_from_pending_scan_queue: u8) -> u32;
    pub fn wlan_serialization_get_pending_list_next_node_using_psoc(psoc: *mut wlan_objmgr_psoc, prev_cmd: *mut wlan_serialization_command, is_cmd_for_pending_scan_queue: u8) -> *mut wlan_serialization_command;
    pub fn wlan_serialization_get_scan_cmd_using_scan_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, scan_id: u16, is_scan_cmd_from_active_queue: u8) -> *mut wlan_serialization_command;
    pub fn wlan_serialization_is_cmd_present_in_active_queue(psoc: *mut wlan_objmgr_psoc, cmd: *mut wlan_serialization_command) -> bool;
    pub fn wlan_serialization_is_cmd_present_in_pending_queue(psoc: *mut wlan_objmgr_psoc, cmd: *mut wlan_serialization_command) -> bool;
    pub fn wlan_serialization_peek_head_active_cmd_using_psoc(psoc: *mut wlan_objmgr_psoc, is_cmd_from_active_scan_queue: u8) -> *mut wlan_serialization_command;
    pub fn wlan_serialization_peek_head_pending_cmd_using_psoc(psoc: *mut wlan_objmgr_psoc, is_cmd_from_pending_scan_queue: u8) -> *mut wlan_serialization_command;
    pub fn wlan_serialization_purge_all_cmd_by_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8);
    pub fn wlan_serialization_purge_all_pdev_cmd(pdev: *mut wlan_objmgr_pdev);
    pub fn wlan_serialization_register_apply_rules_cb(psoc: *mut wlan_objmgr_psoc, cmd_type: u32, cb: Option<unsafe extern "C" fn(*mut wlan_serialization_rules_info, u8) -> bool>) -> u32;
    pub fn wlan_serialization_register_comp_info_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, cmd_type: u32, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>) -> u32;
    pub fn wlan_serialization_remove_cmd(cmd_info: *mut wlan_serialization_queued_cmd_info);
    pub fn wlan_serialization_request(cmd: *mut wlan_serialization_command) -> u32;
    pub fn wlan_set_peer_twt_capabilities(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, peer_cap: u8) -> u32;
    pub fn wlan_set_sap_user_config_freq(vdev: *mut wlan_objmgr_vdev, freq: u32) -> u32;
    pub fn wlan_set_tpc_update_required_for_sta(vdev: *mut wlan_objmgr_vdev, value: bool) -> u32;
    pub fn wlan_set_vdev_crypto_params_from_ie(vdev: *mut wlan_objmgr_vdev, ie_ptr: *mut u8, ie_len: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_anqp_frame"]
    pub fn wlan_son_anqp_frame(vdev: *mut wlan_objmgr_vdev, subtype: i32, frame: *mut u8, frame_len: u16, action_hdr: *mut core::ffi::c_void, macaddr: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_deliver_opmode"]
    pub fn wlan_son_deliver_opmode(vdev: *mut wlan_objmgr_vdev, bw: u8, nss: u8, addr: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_deliver_rrm_rpt"]
    pub fn wlan_son_deliver_rrm_rpt(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut u8, frm: *mut u8, flen: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_deliver_smps"]
    pub fn wlan_son_deliver_smps(vdev: *mut wlan_objmgr_vdev, is_static: u8, addr: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_ind_assoc_req_frm"]
    pub fn wlan_son_ind_assoc_req_frm(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8, is_reassoc: bool, frame: *mut u8, frame_len: u16, status: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_peer_is_kickout_allow"]
    pub fn wlan_son_peer_is_kickout_allow(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8) -> bool;
    pub fn wlan_spatial_reuse_config_set(vdev: *mut wlan_objmgr_vdev, sr_ctrl: u8, non_srg_max_pd_offset: u8) -> u32;
    pub fn wlan_spatial_reuse_osif_event(vdev: *mut wlan_objmgr_vdev, sr_osif_oper: u32, sr_osif_rc: u32);
    pub fn wlan_sr_setup_req(vdev: *mut wlan_objmgr_vdev, pdev: *mut wlan_objmgr_pdev, is_sr_enable: bool, srg_pd_threshold: i32, non_srg_pd_threshold: i32) -> u32;
    pub fn wlan_strip_ie(addn_ie: *mut u8, addn_ielen: *mut u16, eid: u8, size_of_len_field: u32, oui: *mut u8, oui_length: u8, extracted_ie: *mut u8, eid_max_len: u32) -> u32;
    pub fn wlan_t2lm_deliver_event(vdev: *mut wlan_objmgr_vdev, peer: *mut wlan_objmgr_peer, event: u32, event_data: *mut core::ffi::c_void, frame_len: u32, dialog_token: *mut u8) -> u32;
    pub fn wlan_tdls_increment_discovery_attempts(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, peer_addr: *mut u8);
    pub fn wlan_tdls_is_addba_request_allowed(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr) -> bool;
    pub fn wlan_tdls_notify_sta_disconnect(vdev_id: u8, lfr_roam: bool, user_disconnect: bool, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_tdls_register_lim_callbacks(psoc: *mut wlan_objmgr_psoc, cbs: *mut tdls_callbacks);
    pub fn wlan_tdls_teardown_links(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_tdls_update_peer_kickout_count(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8) -> u32;
    pub fn wlan_twt_cfg_get_req_flag(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_cfg_get_res_flag(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_cfg_get_support_in_11n(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_cfg_get_support_requestor(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_get_bcast_requestor_cfg(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_get_bcast_responder_cfg(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_get_requestor_cfg(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_get_responder_cfg(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_twt_get_rtwt_support(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn wlan_unregister_t2lm_link_update_notify_handler(mldev: *mut wlan_mlo_dev_context, index: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_update_mlo_reject_ap_info"]
    pub fn wlan_update_mlo_reject_ap_info(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ap_info: *mut reject_ap_info);
    pub fn wlan_update_t2lm_mapping(vdev: *mut wlan_objmgr_vdev, rx_t2lm: *mut wlan_t2lm_context, tsf: u64) -> u32;
    pub fn wlan_util_get_peer_count_for_mode(pdev: *mut wlan_objmgr_pdev, mode: u32) -> u16;
    pub fn wlan_util_vdev_mgr_compute_max_channel_switch_time(vdev: *mut wlan_objmgr_vdev, max_chan_switch_time: *mut u32) -> u32;
    pub fn wlan_util_vdev_mgr_get_cac_timeout_for_vdev(vdev: *mut wlan_objmgr_vdev) -> i32;
    pub fn wlan_util_vdev_mgr_set_cac_timeout_for_vdev(vdev: *mut wlan_objmgr_vdev, new_chan_cac_ms: u32);
    pub fn wlan_utils_get_vdev_remaining_channel_switch_time(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_chan_config_valid(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_get_active_channel(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_get_bss_peer_mac(vdev: *mut wlan_objmgr_vdev, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_vdev_get_bss_peer_mld_mac(vdev: *mut wlan_objmgr_vdev, mld_mac: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_bsspeer"]
    pub fn wlan_vdev_get_bsspeer(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_def_scan_params"]
    pub fn wlan_vdev_get_def_scan_params(vdev: *mut wlan_objmgr_vdev) -> *mut scan_default_params;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_id"]
    pub fn wlan_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_link_id"]
    pub fn wlan_vdev_get_link_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_mlo_dev_ctx"]
    pub fn wlan_vdev_get_mlo_dev_ctx(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlo_dev_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_next_vdev_of_pdev"]
    pub fn wlan_vdev_get_next_vdev_of_pdev(vdev_list: *mut qdf_list_s, vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_ospriv"]
    pub fn wlan_vdev_get_ospriv(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_pdev"]
    pub fn wlan_vdev_get_pdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_pdev_scan_ev_handlers"]
    pub fn wlan_vdev_get_pdev_scan_ev_handlers(vdev: *mut wlan_objmgr_vdev) -> *mut pdev_scan_ev_handler;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_peer_count"]
    pub fn wlan_vdev_get_peer_count(vdev: *mut wlan_objmgr_vdev) -> u16;
    pub fn wlan_vdev_get_peer_sta_count(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_psoc"]
    pub fn wlan_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_rsno_gen_supported"]
    pub fn wlan_vdev_get_rsno_gen_supported(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_scan_obj"]
    pub fn wlan_vdev_get_scan_obj(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_scan_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_tdls_vdev_obj"]
    pub fn wlan_vdev_get_tdls_vdev_obj(vdev: *mut wlan_objmgr_vdev) -> *mut tdls_vdev_priv_obj;
    pub fn wlan_vdev_id_is_11n_allowed(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_vdev_id_is_open_cipher(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_vdev_is_dfs_cac_wait(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_restart_progress(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_up(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_up_active_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_cap_clear"]
    pub fn wlan_vdev_mlme_cap_clear(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_cap_get"]
    pub fn wlan_vdev_mlme_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_cap_set"]
    pub fn wlan_vdev_mlme_cap_set(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_bss_chan"]
    pub fn wlan_vdev_mlme_get_bss_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_cmpt_obj(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_mlme_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_current_non_srg_pd_threshold"]
    pub fn wlan_vdev_mlme_get_current_non_srg_pd_threshold(vdev: *mut wlan_objmgr_vdev, non_srg_pd_threshold: *mut i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_current_srg_pd_threshold"]
    pub fn wlan_vdev_mlme_get_current_srg_pd_threshold(vdev: *mut wlan_objmgr_vdev, srg_pd_threshold: *mut i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_des_chan"]
    pub fn wlan_vdev_mlme_get_des_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_ext_hdl(vdev: *mut wlan_objmgr_vdev) -> *mut mlme_legacy_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_he_spr_enabled"]
    pub fn wlan_vdev_mlme_get_he_spr_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_get_is_mlo_link(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_linkaddr"]
    pub fn wlan_vdev_mlme_get_linkaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_macaddr"]
    pub fn wlan_vdev_mlme_get_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_mldaddr"]
    pub fn wlan_vdev_mlme_get_mldaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_non_srg_pd_offset"]
    pub fn wlan_vdev_mlme_get_non_srg_pd_offset(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_opmode"]
    pub fn wlan_vdev_mlme_get_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_pd_threshold_present"]
    pub fn wlan_vdev_mlme_get_pd_threshold_present(vdev: *mut wlan_objmgr_vdev, is_pd_threshold_present: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_sr_ctrl"]
    pub fn wlan_vdev_mlme_get_sr_ctrl(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_srg_pd_offset"]
    pub fn wlan_vdev_mlme_get_srg_pd_offset(vdev: *mut wlan_objmgr_vdev, srg_max_pd_offset: *mut u8, srg_min_pd_offset: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_ssid"]
    pub fn wlan_vdev_mlme_get_ssid(vdev: *mut wlan_objmgr_vdev, ssid: *mut u8, ssid_len: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_state"]
    pub fn wlan_vdev_mlme_get_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_substate"]
    pub fn wlan_vdev_mlme_get_substate(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_is_active(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_is_csa_restart(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_is_init_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_mlo_ap"]
    pub fn wlan_vdev_mlme_is_mlo_ap(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_mlo_link_vdev"]
    pub fn wlan_vdev_mlme_is_mlo_link_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_is_mlo_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_sap_go_move_before_sta"]
    pub fn wlan_vdev_mlme_is_sap_go_move_before_sta(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_notify_set_mac_addr_response(vdev: *mut wlan_objmgr_vdev, resp_status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_op_flags_set"]
    pub fn wlan_vdev_mlme_op_flags_set(vdev: *mut wlan_objmgr_vdev, flag: u32);
    pub fn wlan_vdev_mlme_send_set_mac_addr(mac_addr: qdf_mac_addr, mld_addr: qdf_mac_addr, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_ser_remove_request(vdev: *mut wlan_objmgr_vdev, cmd_id: u32, cmd_type: u32);
    pub fn wlan_vdev_mlme_ser_start_bss(cmd: *mut wlan_serialization_command) -> u32;
    pub fn wlan_vdev_mlme_ser_stop_bss(cmd: *mut wlan_serialization_command) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_current_non_srg_pd_threshold"]
    pub fn wlan_vdev_mlme_set_current_non_srg_pd_threshold(vdev: *mut wlan_objmgr_vdev, non_srg_pd_threshold: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_current_srg_pd_threshold"]
    pub fn wlan_vdev_mlme_set_current_srg_pd_threshold(vdev: *mut wlan_objmgr_vdev, srg_pd_threshold: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_he_mcs_12_13_map"]
    pub fn wlan_vdev_mlme_set_he_mcs_12_13_map(vdev: *mut wlan_objmgr_vdev, he_mcs_12_13_map: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_linkaddr"]
    pub fn wlan_vdev_mlme_set_linkaddr(vdev: *mut wlan_objmgr_vdev, linkaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_macaddr"]
    pub fn wlan_vdev_mlme_set_macaddr(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_mldaddr"]
    pub fn wlan_vdev_mlme_set_mldaddr(vdev: *mut wlan_objmgr_vdev, mldaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_non_srg_pd_offset"]
    pub fn wlan_vdev_mlme_set_non_srg_pd_offset(vdev: *mut wlan_objmgr_vdev, non_srg_pd_max_offset: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_nss"]
    pub fn wlan_vdev_mlme_set_nss(vdev: *mut wlan_objmgr_vdev, nss: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_sap_go_move_before_sta"]
    pub fn wlan_vdev_mlme_set_sap_go_move_before_sta(vdev: *mut wlan_objmgr_vdev, sap_go_moved_before_sta: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_sr_ctrl"]
    pub fn wlan_vdev_mlme_set_sr_ctrl(vdev: *mut wlan_objmgr_vdev, sr_ctrl: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_sr_disable_due_conc"]
    pub fn wlan_vdev_mlme_set_sr_disable_due_conc(vdev: *mut wlan_objmgr_vdev, he_spr_disabled_due_conc: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_srg_bss_color_bit_map"]
    pub fn wlan_vdev_mlme_set_srg_bss_color_bit_map(vdev: *mut wlan_objmgr_vdev, srg_bss_color: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_srg_partial_bssid_bit_map"]
    pub fn wlan_vdev_mlme_set_srg_partial_bssid_bit_map(vdev: *mut wlan_objmgr_vdev, srg_partial_bssid: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_srg_pd_offset"]
    pub fn wlan_vdev_mlme_set_srg_pd_offset(vdev: *mut wlan_objmgr_vdev, srg_max_pd_offset: u8, srg_min_pd_offset: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_ssid"]
    pub fn wlan_vdev_mlme_set_ssid(vdev: *mut wlan_objmgr_vdev, ssid: *const u8, ssid_len: u8) -> u32;
    pub fn wlan_vdev_mlme_sm_deliver_evt(vdev: *mut wlan_objmgr_vdev, event: u32, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_obj_lock"]
    pub fn wlan_vdev_obj_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_obj_unlock"]
    pub fn wlan_vdev_obj_unlock(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_vdev_set_dot11mode(mac_mlme_cfg: *mut wlan_mlme_cfg, device_mode: u32, vdev_mlme: *mut vdev_mlme_obj);
    pub fn wlan_wifi_pos_pasn_peer_delete_all(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wma_add_bss_peer_sta(vdev_id: u8, bssid: *mut u8, is_resp_required: bool, mld_mac: *mut u8, is_assoc_peer: bool) -> u32;
    pub fn wma_allow_suspend_after_obss_color_change(vdev: *mut wlan_objmgr_vdev);
    pub fn wma_chan_phy_mode(freq: u32, chan_width: u32, dot11_mode: u8) -> u32;
    pub fn wma_cleanup_vdev(vdev: *mut wlan_objmgr_vdev);
    pub fn wma_cli_set2_command(vdev_id: i32, param_id: i32, sval1: u32, sval2: u32, vpdev: i32) -> i32;
    pub fn wma_cli_set_command(vdev_id: i32, param_id: i32, sval: u32, vpdev: i32) -> i32;
    pub fn wma_config_bmiss_bcnt_params(vdev_id: u32, first_cnt: u32, final_cnt: u32) -> u32;
    pub fn wma_configure_smps_params(vdev_id: u32, param_id: u32, param_val: u32) -> u32;
    pub fn wma_de_register_mgmt_frm_client() -> u32;
    pub fn wma_delete_all_pasn_peers(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wma_deregister_packetdump_callback();
    pub fn wma_disable_sta_ps_mode(ps_req: *mut sDisablePsParams);
    pub fn wma_disable_uapsd_per_ac(wma_handle: *mut t_wma_handle, vdev_id: u32, ac: u32) -> u32;
    pub fn wma_ds_peek_rx_packet_info(pkt: *mut cds_pkt_t, pkt_meta: *mut *mut core::ffi::c_void) -> u32;
    pub fn wma_enable_sta_ps_mode(ps_req: *mut sEnablePsParams);
    pub fn wma_fips_request(handle: *mut core::ffi::c_void, param: *mut fips_params, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)>, context: *mut core::ffi::c_void) -> u32;
    pub fn wma_form_rx_packet(buf: *mut sk_buff, mgmt_rx_params: *mut mgmt_rx_event_params, rx_pkt: *mut cds_pkt_t) -> i32;
    pub fn wma_form_unit_test_cmd_and_send(vdev_id: u32, module_id: u32, arg_count: u32, arg: *mut u32) -> u32;
    pub fn wma_get_chain_rssi(wma_handle: *mut t_wma_handle, req_params: *mut get_chain_rssi_req_params) -> u32;
    pub fn wma_get_eht_ch_width() -> u32;
    pub fn wma_get_fw_state(wma_handle: *mut t_wma_handle) -> u32;
    pub fn wma_get_fw_wlan_feat_caps(feature: u32) -> bool;
    pub fn wma_get_link_speed(handle: *mut core::ffi::c_void, pLinkSpeed: *mut link_speed_info) -> u32;
    pub fn wma_get_mcs_idx(raw_rate: u16, rate_flags: u32, is_he_mcs_12_13_supported: bool, nss: *mut u8, dcm: *mut u8, guard_interval: *mut u32, mcs_rate_flag: *mut u32) -> u8;
    pub fn wma_get_rx_retry_cnt(mac: *mut mac_context, vdev_id: u8, mac_addr: *mut u8);
    pub fn wma_get_sar_limit(handle: *mut core::ffi::c_void, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)>, context: *mut core::ffi::c_void) -> u32;
    pub fn wma_get_snr(psnr_req: *mut sAniGetSnrReq) -> u32;
    pub fn wma_get_vht_ch_width() -> u32;
    pub fn wma_handle_channel_switch_resp(wma: *mut t_wma_handle, rsp: *mut vdev_start_response) -> u32;
    pub fn wma_ht40_stop_obss_scan(wma: *mut t_wma_handle, vdev_id: i32) -> u32;
    pub fn wma_is_both_psd_eirp_support_present_for_sp(param: *mut reg_tpc_power_info, value: *mut bool);
    pub fn wma_is_csa_offload_enabled() -> bool;
    pub fn wma_is_mbssid_enabled() -> bool;
    pub fn wma_is_rx_ldpc_supported_for_channel(ch_freq: u32) -> bool;
    pub fn wma_is_vdev_up(vdev_id: u8) -> bool;
    pub fn wma_p2p_self_peer_remove(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wma_peer_tbl_trans_add_entry(peer: *mut wlan_objmgr_peer, is_create: bool, peer_info: *mut cdp_peer_setup_info);
    pub fn wma_peer_unmap_conf_cb(vdev_id: u8, peer_id_cnt: u32, peer_id_list: *mut u16) -> u32;
    pub fn wma_post_chan_switch_setup(vdev_id: u8) -> u32;
    pub fn wma_post_ctrl_msg(mac: *mut mac_context, pMsg: *mut scheduler_msg) -> u32;
    pub fn wma_post_vdev_create_setup(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wma_post_vdev_start_setup(vdev_id: u8) -> u32;
    pub fn wma_pre_assoc_req(add_bss: *mut bss_params) -> u32;
    pub fn wma_pre_chan_switch_setup(vdev_id: u8) -> u32;
    pub fn wma_pre_vdev_start_setup(vdev_id: u8, add_bss: *mut bss_params) -> u32;
    pub fn wma_prevent_suspend_on_obss_color_collision(vdev: *mut wlan_objmgr_vdev);
    pub fn wma_process_fw_test_cmd(handle: *mut core::ffi::c_void, wma_fwtest: *mut set_fwtest_params) -> u32;
    pub fn wma_register_mgmt_frm_client() -> u32;
    pub fn wma_register_packetdump_callback(tx_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>, rx_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>);
    pub fn wma_register_roaming_callbacks(csr_roam_auth_event_handle_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, qdf_mac_addr, u32) -> u32>, pe_roam_synch_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, *mut roam_offload_synch_ind, u16, u32) -> u32>, pe_disconnect_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, *mut u8, u16, u16) -> u32>, pe_roam_set_ie_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, u16, u32) -> u32>) -> u32;
    pub fn wma_remove_bss_peer_before_join(wma: *mut t_wma_handle, vdev_id: u8, cm_join_req: *mut core::ffi::c_void) -> u32;
    pub fn wma_remove_bss_peer_on_failure(wma: *mut t_wma_handle, vdev_id: u8);
    pub fn wma_send_add_bss_resp(wma: *mut t_wma_handle, vdev_id: u8, status: u32);
    pub fn wma_send_ani_level_request(wma_handle: *mut t_wma_handle, freqs: *mut u32, num_freqs: u8) -> u32;
    pub fn wma_send_apf_enable_cmd(handle: *mut core::ffi::c_void, vdev_id: u8, apf_enable: bool) -> u32;
    pub fn wma_send_apf_read_work_memory_cmd(handle: *mut core::ffi::c_void, read_params: *mut wmi_apf_read_memory_params) -> u32;
    pub fn wma_send_apf_write_work_memory_cmd(handle: *mut core::ffi::c_void, write_params: *mut wmi_apf_write_memory_params) -> u32;
    pub fn wma_send_coex_config_cmd(wma_handle: *mut core::ffi::c_void, coex_cfg_params: *mut coex_config_params) -> u32;
    pub fn wma_send_multi_pdev_vdev_set_params(param_type: u32, dev_id: u8, param: *mut dev_set_param, n_params: u8) -> u32;
    pub fn wma_send_peer_assoc_req(add_bss: *mut bss_params) -> u32;
    pub fn wma_send_peer_phy_mode(bssId: *mut u8, vdev_id: u8, phy_mode: u32);
    pub fn wma_send_vdev_stop(vdev_id: u8) -> u32;
    pub fn wma_set_apf_instructions(wma: *mut t_wma_handle, apf_set_offload: *mut sir_apf_set_offload) -> u32;
    pub fn wma_set_cts2self_for_p2p_go(wma_handle: *mut core::ffi::c_void, cts2self_for_p2p_go: u32) -> u32;
    pub fn wma_set_eht_txbf_params(vdev_id: u8, su_bfer: bool, su_bfee: bool, mu_bfer: bool);
    pub fn wma_set_he_txbf_params(vdev_id: u8, su_bfer: bool, su_bfee: bool, mu_bfer: bool);
    pub fn wma_set_htconfig(vdev_id: u8, ht_capab: u16, value: i32) -> u32;
    pub fn wma_set_idle_ps_config(wma_ptr: *mut core::ffi::c_void, idle_ps: u32) -> u32;
    pub fn wma_set_peer_param(wma_ctx: *mut core::ffi::c_void, peer_addr: *mut u8, param_id: u32, param_value: u32, vdev_id: u32) -> u32;
    pub fn wma_set_rx_blocksize(wma_handle: *mut t_wma_handle, peer_rx_blocksize: *mut sir_peer_set_rx_blocksize) -> u32;
    pub fn wma_set_rx_reorder_timeout_val(wma_handle: *mut t_wma_handle, reorder_timeout: *mut sir_set_rx_reorder_timeout_val) -> u32;
    pub fn wma_set_sar_limit(handle: *mut core::ffi::c_void, sar_limit_params: *mut sar_limit_cmd_params) -> u32;
    pub fn wma_set_tx_power_per_mcs(handle: *mut core::ffi::c_void, txpower_adjust_params: *mut tx_power_per_mcs_rate) -> u32;
    pub fn wma_set_vc_mode_config(wma_handle: *mut core::ffi::c_void, vc_bitmap: u32) -> u32;
    pub fn wma_set_vdev_bw(vdev_id: u8, bw: u8) -> u32;
    pub fn wma_set_vdev_sw_retry_th(vdev_id: u8, sw_retry_count: u8, retry_type: u32) -> u32;
    pub fn wma_set_wlm_latency_level(wma_ptr: *mut core::ffi::c_void, latency_params: *mut wlm_latency_level_param) -> u32;
    pub fn wma_start_oem_data_cmd(wma_handle: *mut t_wma_handle, oem_data: *mut oem_data) -> u32;
    pub fn wma_store_pdev(wma_ctx: *mut core::ffi::c_void, pdev: *mut wlan_objmgr_pdev);
    pub fn wma_trigger_uapsd_params(wma_handle: *mut t_wma_handle, vdev_id: u32, trigger_uapsd_params: *mut wma_trigger_uapsd_params) -> u32;
    pub fn wma_twt_process_add_dialog(wma_handle: *mut t_wma_handle, params: *mut wmi_twt_add_dialog_param) -> u32;
    pub fn wma_twt_process_del_dialog(wma_handle: *mut t_wma_handle, params: *mut wmi_twt_del_dialog_param) -> u32;
    pub fn wma_tx_abort(vdev_id: u8);
    pub fn wma_tx_packet(wma_context: *mut core::ffi::c_void, tx_frame: *mut core::ffi::c_void, frmLen: u16, frmType: u32, txDir: u32, tid: u8, tx_frm_download_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>, pData: *mut core::ffi::c_void, tx_frm_ota_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>, tx_flag: u8, vdev_id: u8, tdls_flag: bool, channel_freq: u16, rid: u32, peer_rssi: i8, action: u16) -> u32;
    pub fn wma_unified_radio_tx_mem_free(handle: *mut core::ffi::c_void) -> i32;
    pub fn wma_update_he_ops_ie(wma: *mut t_wma_handle, vdev_id: u8, he_op: *mut sDot11fIEhe_op) -> u32;
    pub fn wma_update_sta_inactivity_timeout(wma: *mut t_wma_handle, sta_inactivity_timer: *mut sme_sta_inactivity_timeout);
    pub fn wma_update_vdev_eht_ops(eht_ops: *mut u32, eht_op: *mut sDot11fIEeht_op);
    pub fn wma_update_vdev_he_ops(he_ops: *mut u32, he_op: *mut sDot11fIEhe_op);
    pub fn wma_validate_txrx_chain_mask(id: u32, value: u32) -> u32;
    pub fn wma_vdev_nss_chain_params_send(vdev_id: u8, user_cfg: *mut wlan_mlme_nss_chains) -> u32;
    pub fn wma_vdev_pre_start(vdev_id: u8, restart: bool) -> u32;
    pub fn wma_vdev_self_peer_create(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn wma_vdev_set_data_tx_callback(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wma_vdev_set_listen_interval(vdev_id: u8, val: u8);
    pub fn wmi_buf_alloc_fl(wmi_handle: *mut wmi_unified, len: u32, func: *const u8, line: u32) -> *mut sk_buff;
    pub fn wmi_buf_free(net_buf: *mut sk_buff);
    pub fn wmi_convert_pdev_id_host_to_target(wmi_handle: *mut wmi_unified, host_pdev_id: u32, target_pdev_id: *mut u32) -> u32;
    pub fn wmi_extract_dfs_cac_complete_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, vdev_id: *mut u32, len: u32) -> u32;
    pub fn wmi_extract_dfs_radar_detection_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, radar_found: *mut radar_found_info, len: u32) -> u32;
    pub fn wmi_extract_wlan_radar_event_info(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, wlan_radar_event: *mut radar_event_info, len: u32) -> u32;
    pub fn wmi_get_max_msg_len(wmi_handle: *mut wmi_unified) -> u16;
    pub fn wmi_host_to_fw_phymode(host_phymode: u32) -> u32;
    pub fn wmi_mtrace(message_id: u32, vdev_id: u16, data: u32);
    pub fn wmi_service_enabled(wmi_handle: *mut wmi_unified, service_id: u32) -> bool;
    pub fn wmi_unified_cmd_send_fl(wmi_handle: *mut wmi_unified, buf: *mut sk_buff, len: u32, cmd_id: u32, func: *const u8, line: u32) -> u32;
    pub fn wmi_unified_dfs_phyerr_filter_offload_en_cmd(wmi_handle: *mut wmi_unified, dfs_phyerr_filter_offload: bool) -> u32;
    pub fn wmi_unified_dfs_phyerr_offload_dis_cmd(wmi_handle: *mut wmi_unified, pdev_id: u32) -> u32;
    pub fn wmi_unified_dfs_phyerr_offload_en_cmd(wmi_handle: *mut wmi_unified, pdev_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_wmi_unified_extract_ml_roam_info"]
    pub fn wmi_unified_extract_ml_roam_info(wmi: *mut wmi_unified, event: *mut core::ffi::c_void, dst: *mut roam_frame_info, timestamp: u64, idx: u8) -> u32;
    pub fn wmi_unified_extract_roam_11kv_stats(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, dst: *mut wmi_neighbor_report_data, idx: u8, rpt_idx: u8) -> u32;
    pub fn wmi_unified_extract_roam_result_stats(wmi: *mut wmi_unified, buf: *mut core::ffi::c_void, dst: *mut wmi_roam_result, idx: u8) -> u32;
    pub fn wmi_unified_extract_roam_scan_stats(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, dst: *mut wmi_roam_scan_data, idx: u8, chan_idx: u8, ap_idx: u8) -> u32;
    pub fn wmi_unified_extract_roam_trigger_stats(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, trig: *mut wmi_roam_trigger_info, idx: u8, btm_idx: u8) -> u32;
    pub fn wmi_unified_register_event(wmi_handle: *mut wmi_unified, event_id: u32, handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>) -> u32;
    pub fn wmi_unified_unit_test_cmd(wmi_handle: *mut wmi_unified, wmi_utest: *mut wmi_unit_test_cmd) -> u32;
    // --- subsystem: qcom_ipc (3 symbols) ---
    pub fn qcom_va_md_add_region(entry: *mut va_md_entry) -> i32;
    pub fn qcom_va_md_register(name: *const u8, nb: *mut notifier_block) -> i32;
    pub fn qcom_va_md_unregister(name: *const u8, nb: *mut notifier_block) -> i32;
    // --- subsystem: string (8 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memmove(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strpbrk(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (24 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn atomic_notifier_chain_register(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn atomic_notifier_chain_unregister(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_spin_is_locked"]
    pub fn spin_is_locked(lock: *mut spinlock) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (9 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ktime_get_boottime"]
    pub fn ktime_get_boottime() -> i64;
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_ktime_to_ns"]
    pub fn ktime_to_ns(kt: i64) -> i64;
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn msleep(msecs: u32);
    pub fn msleep_interruptible(msecs: u32) -> u64;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_udelay"]
    pub fn udelay(usec: u64);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_qca_cld3_wcn7750_c1_sme_1();
    pub fn __kabi_asm_qca_cld3_wcn7750_c1_sme_2();
    pub fn __kabi_asm_qca_cld3_wcn7750_c1_qdf_lock_3();
    // --- external kernel globals ---
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __this_module: module;
    pub static _ctype: [u8; 0];
    pub static mut init_net: net;
    pub static mut jiffies: u64;
    pub static mut panic_notifier_list: atomic_notifier_head;
    pub static param_ops_bool: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
    pub static mut sys_tz: timezone;
}
