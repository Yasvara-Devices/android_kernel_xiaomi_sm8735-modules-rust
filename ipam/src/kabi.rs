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

// Kernel ABI Surface Summary (504 total, 180 static-inline wrappers in kabi_glue.c, 225 asm helpers):
//   [driver    ] 28 symbols
//   [io        ] 8 symbols
//   [irq_work  ] 20 symbols
//   [log       ] 4 symbols
//   [mm        ] 26 symbols
//   [net       ] 62 symbols
//   [of        ] 18 symbols
//   [other     ] 250 symbols
//   [power_clk ] 8 symbols
//   [qcom_ipc  ] 23 symbols
//   [string    ] 14 symbols
//   [sync      ] 34 symbols
//   [time      ] 7 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (28 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u16(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u16);
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_u8(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u8);
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_ipam_dev_addr_set"]
    pub fn dev_addr_set(dev: *mut net_device, addr: *const u8);
    #[link_name = "__kabi_wrap_ipam_dev_is_dma_coherent"]
    pub fn dev_is_dma_coherent(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_ipam_dev_kfree_skb_any"]
    pub fn dev_kfree_skb_any(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_dev_net"]
    pub fn dev_net(dev: *const net_device) -> *mut net;
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_add(dev: *mut device) -> i32;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_del(dev: *mut device);
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn device_initialize(dev: *mut device);
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn platform_get_irq_byname(arg0: *mut platform_device, arg1: *const u8) -> i32;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    pub fn put_device(dev: *mut device);
    // --- subsystem: io (8 symbols) ---
    pub fn __ioremap_prot(phys: u64, size: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    pub fn iounmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_ipam_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    pub fn memunmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_ipam_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_ipam_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (20 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_ipam___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work(dwork: *mut delayed_work) -> bool;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_ipam_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    #[link_name = "__kabi_wrap_ipam_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_ipam_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_ipam_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_ipam_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_ipam_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    pub fn tasklet_init(t: *mut tasklet_struct, func: Option<unsafe extern "C" fn(u64)>, data: u64);
    pub fn tasklet_kill(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_ipam_tasklet_schedule"]
    pub fn tasklet_schedule(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_ipam_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (26 symbols) ---
    pub fn __free_pages(page: *mut page, order: u32);
    #[link_name = "__kabi_wrap_ipam___kmem_cache_create"]
    pub fn __kmem_cache_create(name: *const u8, size: u32, align: u32, flags: u32, ctor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>) -> *mut kmem_cache;
    #[link_name = "__kabi_wrap_ipam__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_map_page_attrs(dev: *mut device, page: *mut page, offset: u64, size: u64, dir: u32, attrs: u64) -> u64;
    #[link_name = "__kabi_wrap_ipam_dma_mapping_error"]
    pub fn dma_mapping_error(dev: *mut device, dma_addr: u64) -> i32;
    pub fn dma_mmap_attrs(dev: *mut device, vma: *mut vm_area_struct, cpu_addr: *mut core::ffi::c_void, dma_addr: u64, size: u64, attrs: u64) -> i32;
    pub fn dma_set_coherent_mask(dev: *mut device, mask: u64) -> i32;
    pub fn dma_set_mask(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_ipam_dma_set_mask_and_coherent"]
    pub fn dma_set_mask_and_coherent(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_ipam_dma_sync_single_for_cpu"]
    pub fn dma_sync_single_for_cpu(dev: *mut device, addr: u64, size: u64, dir: u32);
    #[link_name = "__kabi_wrap_ipam_dma_sync_single_for_device"]
    pub fn dma_sync_single_for_device(dev: *mut device, addr: u64, size: u64, dir: u32);
    pub fn dma_unmap_page_attrs(dev: *mut device, addr: u64, size: u64, dir: u32, attrs: u64);
    #[link_name = "__kabi_wrap_ipam_dma_unmap_single_attrs"]
    pub fn dma_unmap_single_attrs(dev: *mut device, addr: u64, size: u64, dir: u32, attrs: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_ipam_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    pub fn kmem_cache_alloc_noprof(cachep: *mut kmem_cache, flags: u32) -> *mut core::ffi::c_void;
    pub fn kmem_cache_destroy(s: *mut kmem_cache);
    pub fn kmem_cache_free(s: *mut kmem_cache, objp: *mut core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    pub fn vm_iomap_memory(vma: *mut vm_area_struct, start: u64, len: u64) -> i32;
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: net (62 symbols) ---
    #[link_name = "__kabi_wrap_ipam___dev_alloc_pages_noprof"]
    pub fn __dev_alloc_pages_noprof(gfp_mask: u32, order: u32) -> *mut page;
    #[link_name = "__kabi_wrap_ipam___dev_alloc_skb"]
    pub fn __dev_alloc_skb(length: u32, gfp_mask: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_ipam___netif_tx_lock_bh"]
    pub fn __netif_tx_lock_bh(txq: *mut netdev_queue);
    #[link_name = "__kabi_wrap_ipam___netif_tx_unlock_bh"]
    pub fn __netif_tx_unlock_bh(txq: *mut netdev_queue);
    #[link_name = "__kabi_wrap_ipam___skb_frag_dma_map"]
    pub fn __skb_frag_dma_map(dev: *mut device, frag: *const skb_frag, offset: u64, size: u64, dir: u32) -> u64;
    pub fn alloc_netdev_dummy(sizeof_priv: i32) -> *mut net_device;
    pub fn alloc_netdev_mqs(sizeof_priv: i32, name: *const u8, name_assign_type: u8, setup: Option<unsafe extern "C" fn(*mut net_device)>, txqs: u32, rxqs: u32) -> *mut net_device;
    #[link_name = "__kabi_wrap_ipam_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn ether_setup(dev: *mut net_device);
    pub fn free_netdev(dev: *mut net_device);
    #[link_name = "__kabi_wrap_ipam_napi_complete"]
    pub fn napi_complete(n: *mut napi_struct) -> bool;
    pub fn napi_disable(n: *mut napi_struct);
    pub fn napi_enable(n: *mut napi_struct);
    #[link_name = "__kabi_wrap_ipam_napi_schedule"]
    pub fn napi_schedule(n: *mut napi_struct) -> bool;
    #[link_name = "__kabi_wrap_ipam_netdev_get_tx_queue"]
    pub fn netdev_get_tx_queue(dev: *const net_device, index: u32) -> *mut netdev_queue;
    #[link_name = "__kabi_wrap_ipam_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    pub fn netif_carrier_off(dev: *mut net_device);
    #[link_name = "__kabi_wrap_ipam_netif_carrier_ok"]
    pub fn netif_carrier_ok(dev: *const net_device) -> bool;
    pub fn netif_carrier_on(dev: *mut net_device);
    pub fn netif_device_attach(dev: *mut net_device);
    pub fn netif_device_detach(dev: *mut net_device);
    #[link_name = "__kabi_wrap_ipam_netif_napi_add"]
    pub fn netif_napi_add(dev: *mut net_device, napi: *mut napi_struct, poll: Option<unsafe extern "C" fn(*mut napi_struct, i32) -> i32>);
    #[link_name = "__kabi_wrap_ipam_netif_napi_add_tx_weight"]
    pub fn netif_napi_add_tx_weight(dev: *mut net_device, napi: *mut napi_struct, poll: Option<unsafe extern "C" fn(*mut napi_struct, i32) -> i32>, weight: i32);
    #[link_name = "__kabi_wrap_ipam_netif_napi_del"]
    pub fn netif_napi_del(napi: *mut napi_struct);
    #[link_name = "__kabi_wrap_ipam_netif_queue_stopped"]
    pub fn netif_queue_stopped(dev: *const net_device) -> bool;
    pub fn netif_receive_skb(skb: *mut sk_buff) -> i32;
    pub fn netif_rx(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_ipam_netif_start_queue"]
    pub fn netif_start_queue(dev: *mut net_device);
    #[link_name = "__kabi_wrap_ipam_netif_stop_queue"]
    pub fn netif_stop_queue(dev: *mut net_device);
    #[link_name = "__kabi_wrap_ipam_netif_trans_update"]
    pub fn netif_trans_update(dev: *mut net_device);
    #[link_name = "__kabi_wrap_ipam_netif_wake_queue"]
    pub fn netif_wake_queue(dev: *mut net_device);
    pub fn register_netdev(dev: *mut net_device) -> i32;
    #[link_name = "__kabi_wrap_ipam_skb_add_rx_frag"]
    pub fn skb_add_rx_frag(skb: *mut sk_buff, i: i32, page: *mut page, off: i32, size: i32, truesize: u32);
    pub fn skb_clone(skb: *mut sk_buff, priority: u32) -> *mut sk_buff;
    pub fn skb_copy(skb: *const sk_buff, priority: u32) -> *mut sk_buff;
    pub fn skb_copy_expand(skb: *const sk_buff, newheadroom: i32, newtailroom: i32, priority: u32) -> *mut sk_buff;
    pub fn skb_dequeue(list: *mut sk_buff_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_ipam_skb_end_pointer"]
    pub fn skb_end_pointer(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_ipam_skb_frag_size"]
    pub fn skb_frag_size(frag: *const skb_frag) -> u32;
    #[link_name = "__kabi_wrap_ipam_skb_headlen"]
    pub fn skb_headlen(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_ipam_skb_headroom"]
    pub fn skb_headroom(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_ipam_skb_is_gso"]
    pub fn skb_is_gso(skb: *const sk_buff) -> bool;
    #[link_name = "__kabi_wrap_ipam_skb_linearize"]
    pub fn skb_linearize(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_ipam_skb_network_header"]
    pub fn skb_network_header(skb: *const sk_buff) -> *mut u8;
    pub fn skb_pull(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    pub fn skb_push(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_skb_put_data"]
    pub fn skb_put_data(skb: *mut sk_buff, data: *const core::ffi::c_void, len: u32) -> *mut core::ffi::c_void;
    pub fn skb_queue_head(list: *mut sk_buff_head, newsk: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_skb_queue_head_init"]
    pub fn skb_queue_head_init(list: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_ipam_skb_queue_len"]
    pub fn skb_queue_len(list_: *const sk_buff_head) -> u32;
    pub fn skb_queue_tail(list: *mut sk_buff_head, newsk: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_skb_record_rx_queue"]
    pub fn skb_record_rx_queue(skb: *mut sk_buff, rx_queue: u16);
    #[link_name = "__kabi_wrap_ipam_skb_reserve"]
    pub fn skb_reserve(skb: *mut sk_buff, len: i32);
    #[link_name = "__kabi_wrap_ipam_skb_reset_mac_header"]
    pub fn skb_reset_mac_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_skb_reset_network_header"]
    pub fn skb_reset_network_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_skb_reset_tail_pointer"]
    pub fn skb_reset_tail_pointer(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_skb_reset_transport_header"]
    pub fn skb_reset_transport_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_ipam_skb_set_mac_header"]
    pub fn skb_set_mac_header(skb: *mut sk_buff, offset: i32);
    #[link_name = "__kabi_wrap_ipam_skb_set_tail_pointer"]
    pub fn skb_set_tail_pointer(skb: *mut sk_buff, offset: i32);
    pub fn skb_trim(skb: *mut sk_buff, len: u32);
    pub fn unregister_netdev(dev: *mut net_device);
    // --- subsystem: of (18 symbols) ---
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_irq_get_byname(dev: *mut device_node, name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_ipam_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    pub fn of_property_count_elems_of_size(np: *const device_node, propname: *const u8, elem_size: i32) -> i32;
    #[link_name = "__kabi_wrap_ipam_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_match_string(np: *const device_node, propname: *const u8, string: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_ipam_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_ipam_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_ipam_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_ipam_of_property_read_u8"]
    pub fn of_property_read_u8(np: *const device_node, propname: *const u8, out_value: *mut u8) -> i32;
    // --- subsystem: other (250 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_ipam_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __compiletime_assert_1006();
    pub fn __compiletime_assert_1009();
    pub fn __compiletime_assert_1017();
    pub fn __compiletime_assert_1020();
    pub fn __compiletime_assert_1023();
    pub fn __compiletime_assert_1026();
    pub fn __compiletime_assert_1029();
    pub fn __compiletime_assert_1032();
    pub fn __compiletime_assert_1035();
    pub fn __compiletime_assert_1038();
    pub fn __compiletime_assert_1041();
    pub fn __compiletime_assert_1044();
    pub fn __compiletime_assert_1051();
    pub fn __compiletime_assert_1083();
    pub fn __compiletime_assert_1089();
    pub fn __compiletime_assert_921();
    pub fn __compiletime_assert_923();
    pub fn __compiletime_assert_924();
    pub fn __compiletime_assert_925();
    pub fn __compiletime_assert_926();
    pub fn __compiletime_assert_927();
    pub fn __compiletime_assert_929();
    pub fn __compiletime_assert_933();
    pub fn __compiletime_assert_936();
    pub fn __compiletime_assert_939();
    pub fn __compiletime_assert_940();
    pub fn __compiletime_assert_943();
    pub fn __compiletime_assert_984();
    pub fn __compiletime_assert_987();
    #[link_name = "__kabi_wrap_ipam___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_ipam___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_ipam___hash_init"]
    pub fn __hash_init(ht: *mut hlist_head, sz: u32);
    #[link_name = "__kabi_wrap_ipam___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_ipam___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    pub fn __pci_register_driver(arg0: *mut pci_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn __pm_relax(ws: *mut wakeup_source);
    pub fn __pm_stay_awake(ws: *mut wakeup_source);
    #[link_name = "__kabi_wrap_ipam___roundup_pow_of_two"]
    pub fn __roundup_pow_of_two(n: u64) -> u64;
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_ipam_act_read"]
    pub fn act_read(addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_ipam_act_write"]
    pub fn act_write(addr: *mut core::ffi::c_void, val: u32);
    #[link_name = "__kabi_wrap_ipam_alloc_and_init"]
    pub fn alloc_and_init(size: u32, init_val: u32) -> *mut core::ffi::c_void;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    pub fn alloc_etherdev_mqs(sizeof_priv: i32, txqs: u32, rxqs: u32) -> *mut net_device;
    pub fn blocking_notifier_call_chain(nh: *mut blocking_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn blocking_notifier_chain_register(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn blocking_notifier_chain_unregister(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_ipam_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_ipam_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn csum_ipv6_magic(saddr: *const in6_addr, daddr: *const in6_addr, len: u32, proto: u8, sum: u32) -> u16;
    #[link_name = "__kabi_wrap_ipam_csum_tcpudp_magic"]
    pub fn csum_tcpudp_magic(saddr: u32, daddr: u32, len: u32, proto: u8, sum: u32) -> u16;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_ipam_ecm_ipa_cleanup"]
    pub fn ecm_ipa_cleanup(r#priv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_ipam_ecm_ipa_connect"]
    pub fn ecm_ipa_connect(usb_to_ipa_hdl: u32, ipa_to_usb_hdl: u32, r#priv: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_ipam_ecm_ipa_disconnect"]
    pub fn ecm_ipa_disconnect(r#priv: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_ipam_ecm_ipa_init"]
    pub fn ecm_ipa_init(params: *mut ecm_ipa_params) -> i32;
    pub fn eth_mac_addr(dev: *mut net_device, p: *mut core::ffi::c_void) -> i32;
    pub fn eth_type_trans(skb: *mut sk_buff, dev: *mut net_device) -> u16;
    #[link_name = "__kabi_wrap_ipam_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_ipam_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_ipam_get_order"]
    pub fn get_order(size: u64) -> i32;
    pub fn get_random_bytes(buf: *mut core::ffi::c_void, len: u64);
    pub fn gsi_alloc_channel(props: *mut gsi_chan_props, dev_hdl: u64, chan_hdl: *mut u64) -> i32;
    pub fn gsi_alloc_channel_ee(chan_idx: u32, ee: u32, code: *mut i32) -> i32;
    pub fn gsi_alloc_evt_ring(props: *mut gsi_evt_ring_props, dev_hdl: u64, evt_ring_hdl: *mut u64) -> i32;
    pub fn gsi_config_channel_mode(chan_hdl: u64, mode: u32) -> i32;
    pub fn gsi_configure_regs(per_base_addr: u64, ver: u32) -> i32;
    pub fn gsi_dealloc_channel(chan_hdl: u64) -> i32;
    pub fn gsi_dealloc_evt_ring(evt_ring_hdl: u64) -> i32;
    pub fn gsi_deregister_device(dev_hdl: u64, force: bool) -> i32;
    pub fn gsi_enable_flow_control_ee(chan_idx: u32, ee: u32, code: *mut i32) -> i32;
    pub fn gsi_enable_fw(gsi_base_addr: u64, gsi_size: u32, ver: u32) -> i32;
    pub fn gsi_flow_control_ee(chan_idx: u32, ep_id: i32, ee: u32, enable: bool, prmy_scnd_fc: bool, code: *mut i32) -> i32;
    pub fn gsi_get_chan_poll_mode(chan_hdl: i32) -> i32;
    pub fn gsi_get_chan_props_db_in_bytes(chan_hdl: i32) -> u8;
    pub fn gsi_get_chan_prot_type(chan_hdl: i32) -> u32;
    pub fn gsi_get_chan_state(chan_hdl: i32) -> u32;
    pub fn gsi_get_chan_stop_stm(chan_id: i32, ee: i32) -> u32;
    pub fn gsi_get_drop_stats(ep_id: u64, scratch_id: i32, chan_hdl: u64) -> i32;
    pub fn gsi_get_evt_ring_len(evt_hdl: i32) -> u32;
    pub fn gsi_get_evt_ring_re_size(evt_hdl: i32) -> u32;
    pub fn gsi_get_evt_ring_rp(evt_hdl: i32) -> u64;
    pub fn gsi_get_inst_ram_offset_and_size(base_offset: *mut u64, size: *mut u64, ver: u32);
    pub fn gsi_get_outstanding_buffers(ep_idx: i32) -> u32;
    pub fn gsi_get_peripheral_ee() -> i32;
    pub fn gsi_get_refetch_reg(chan_hdl: u64, is_rp: bool) -> i32;
    pub fn gsi_get_ring_len(chan_hdl: i32) -> u32;
    pub fn gsi_get_wp(chan_hdl: u64) -> i32;
    pub fn gsi_halt_channel_ee(chan_idx: u32, ee: u32, code: *mut i32) -> i32;
    pub fn gsi_is_channel_empty(chan_hdl: u64, is_empty: *mut bool) -> i32;
    pub fn gsi_is_teth_channel_empty(chan_hdl: u64, is_empty: *mut bool) -> i32;
    pub fn gsi_map_base(gsi_base_addr: u64, gsi_size: u32, ver: u32) -> i32;
    pub fn gsi_map_virtual_ch_to_per_ep(ee: u32, chan_num: u32, per_ep_index: u32) -> i32;
    pub fn gsi_ntn3_client_stats_get(ep_id: u32, scratch_id: i32, chan_hdl: u32) -> i32;
    pub fn gsi_pending_irq_type() -> i32;
    pub fn gsi_poll_channel(chan_hdl: u64, notify: *mut gsi_chan_xfer_notify) -> i32;
    pub fn gsi_poll_n_channel(chan_hdl: u64, notify: *mut gsi_chan_xfer_notify, expected_num: i32, actual_num: *mut i32) -> i32;
    pub fn gsi_query_channel_db_addr(chan_hdl: u64, db_addr_wp_lsb: *mut u32, db_addr_wp_msb: *mut u32) -> i32;
    pub fn gsi_query_channel_info(chan_hdl: u64, info: *mut gsi_chan_info) -> i32;
    pub fn gsi_query_device_msi_addr(addr: *mut u64) -> i32;
    pub fn gsi_query_evt_ring_db_addr(evt_ring_hdl: u64, db_addr_wp_lsb: *mut u32, db_addr_wp_msb: *mut u32) -> i32;
    pub fn gsi_query_flow_control_state_ee(chan_idx: u32, ee: u32, prmy_scnd_fc: bool, code: *mut i32) -> i32;
    pub fn gsi_query_msi_addr(chan_hdl: u64, addr: *mut u64) -> i32;
    pub fn gsi_queue_xfer(chan_hdl: u64, num_xfers: u16, xfer: *mut gsi_xfer_elem, ring_db: bool) -> i32;
    pub fn gsi_read_chan_ring_bp(chan_hdl: i32) -> u64;
    pub fn gsi_read_chan_ring_rp(chan_id: i32, ee: i32) -> u64;
    pub fn gsi_read_chan_ring_wp(chan_id: i32, ee: i32) -> u64;
    pub fn gsi_read_channel_scratch(chan_hdl: u64, val: *mut gsi_channel_scratch) -> i32;
    pub fn gsi_read_event_ring_bp(evt_hdl: i32) -> u64;
    pub fn gsi_read_event_ring_wp(evtr_id: i32, ee: i32) -> u64;
    pub fn gsi_read_wdi3_channel_scratch2_reg(chan_hdl: u64, val: *mut gsi_wdi3_channel_scratch2_reg) -> i32;
    pub fn gsi_register_device(props: *mut gsi_per_props, dev_hdl: *mut u64) -> i32;
    pub fn gsi_reset_channel(chan_hdl: u64) -> i32;
    pub fn gsi_reset_evt_ring(evt_ring_hdl: u64) -> i32;
    pub fn gsi_ring_ch_ring_db(chan_hdl: u64, value: u64) -> i32;
    pub fn gsi_ring_evt_doorbell_polling_mode(chan_hdl: u64);
    pub fn gsi_ring_evt_ring_db(evt_ring_hdl: u64, value: u64) -> i32;
    pub fn gsi_start_channel(chan_hdl: u64) -> i32;
    pub fn gsi_status_enabled() -> bool;
    pub fn gsi_stop_channel(chan_hdl: u64) -> i32;
    pub fn gsi_unmap_base() -> i32;
    pub fn gsi_update_almst_empty_thrshold(chan_hdl: u64, threshold: u16);
    pub fn gsi_update_mhi_channel_scratch(chan_hdl: u64, mscr: gsi_mhi_channel_scratch) -> i32;
    pub fn gsi_wdi3_write_evt_ring_db(chan_hdl: u64, db_addr_low: u32, db_addr_high: u32);
    pub fn gsi_write_channel_scratch(chan_hdl: u64, val: gsi_channel_scratch) -> i32;
    pub fn gsi_write_channel_scratch2_reg(chan_hdl: u64, val: gsi_wdi2_channel_scratch2_reg) -> i32;
    pub fn gsi_write_channel_scratch3_reg(chan_hdl: u64, val: gsi_wdi_channel_scratch3_reg) -> i32;
    pub fn gsi_write_device_scratch(dev_hdl: u64, val: *mut gsi_device_scratch) -> i32;
    pub fn gsi_write_evt_ring_scratch(evt_ring_hdl: u64, val: gsi_evt_scratch) -> i32;
    pub fn gsi_write_wdi3_channel_scratch2_reg(chan_hdl: u64, val: gsi_wdi3_channel_scratch2_reg) -> i32;
    #[link_name = "__kabi_wrap_ipam_hweight_long"]
    pub fn hweight_long(w: u64) -> u64;
    pub fn idr_alloc(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_destroy(arg0: *mut idr);
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    pub fn idr_get_next(arg0: *mut idr, nextid: *mut i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_idr_init"]
    pub fn idr_init(idr: *mut idr);
    pub fn idr_preload(gfp_mask: u32);
    #[link_name = "__kabi_wrap_ipam_idr_preload_end"]
    pub fn idr_preload_end();
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_imp_handle_allocate_channel_req"]
    pub fn imp_handle_allocate_channel_req(req: *mut ipa_mhi_alloc_channel_req_msg_v01) -> *mut ipa_mhi_alloc_channel_resp_msg_v01;
    #[link_name = "__kabi_wrap_ipam_imp_handle_modem_ready"]
    pub fn imp_handle_modem_ready();
    #[link_name = "__kabi_wrap_ipam_imp_handle_modem_shutdown"]
    pub fn imp_handle_modem_shutdown();
    #[link_name = "__kabi_wrap_ipam_imp_handle_vote_req"]
    pub fn imp_handle_vote_req(vote: bool) -> *mut ipa_mhi_clk_vote_resp_msg_v01;
    #[link_name = "__kabi_wrap_ipam_init_page_count"]
    pub fn init_page_count(page: *mut page);
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_ipam_ip_fast_csum"]
    pub fn ip_fast_csum(iph: *const core::ffi::c_void, ihl: u32) -> u16;
    #[link_name = "__kabi_wrap_ipam_ip_hdr"]
    pub fn ip_hdr(skb: *const sk_buff) -> *mut iphdr;
    #[link_name = "__kabi_wrap_ipam_ipa3_get_mhip_gsi_stats"]
    pub fn ipa3_get_mhip_gsi_stats(stats: *mut ipa_uc_dbg_ring_stats) -> i32;
    #[link_name = "__kabi_wrap_ipam_ipa3_is_mhip_offload_enabled"]
    pub fn ipa3_is_mhip_offload_enabled() -> i32;
    #[link_name = "__kabi_wrap_ipam_ipa3_mpm_enable_adpl_over_odl"]
    pub fn ipa3_mpm_enable_adpl_over_odl(enable: bool) -> i32;
    #[link_name = "__kabi_wrap_ipam_ipa_mpm_init"]
    pub fn ipa_mpm_init() -> i32;
    #[link_name = "__kabi_wrap_ipam_ipa_mpm_mhip_xdci_pipe_disable"]
    pub fn ipa_mpm_mhip_xdci_pipe_disable(xdci_teth_prot: u32) -> i32;
    #[link_name = "__kabi_wrap_ipam_ipa_mpm_mhip_xdci_pipe_enable"]
    pub fn ipa_mpm_mhip_xdci_pipe_enable(prot: u32) -> i32;
    #[link_name = "__kabi_wrap_ipam_ipa_mpm_notify_wan_state"]
    pub fn ipa_mpm_notify_wan_state(state: *mut wan_ioctl_notify_wan_state) -> i32;
    #[link_name = "__kabi_wrap_ipam_ipa_mpm_panic_handler"]
    pub fn ipa_mpm_panic_handler(buf: *mut u8, size: i32) -> i32;
    pub fn ipa_ready_callback(ops: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_ipam_ipa_ut_module_init"]
    pub fn ipa_ut_module_init() -> i32;
    #[link_name = "__kabi_wrap_ipam_ipahal_destroy_imm_cmd"]
    pub fn ipahal_destroy_imm_cmd(pyld: *mut ipahal_imm_cmd_pyld);
    #[link_name = "__kabi_wrap_ipam_ipahal_destroy_stats_init_pyld"]
    pub fn ipahal_destroy_stats_init_pyld(pyld: *mut ipahal_stats_init_pyld);
    #[link_name = "__kabi_wrap_ipam_ipahal_get_reg_n_ofst"]
    pub fn ipahal_get_reg_n_ofst(reg: u32, n: u32) -> u32;
    #[link_name = "__kabi_wrap_ipam_ipahal_get_reg_ofst"]
    pub fn ipahal_get_reg_ofst(reg: u32) -> u32;
    #[link_name = "__kabi_wrap_ipam_ipahal_qmap_ntoh"]
    pub fn ipahal_qmap_ntoh(src_data_from_packet: *const core::ffi::c_void, dst_result: *mut qmap_hdr_u);
    #[link_name = "__kabi_wrap_ipam_ipahal_read_reg"]
    pub fn ipahal_read_reg(reg: u32) -> u32;
    #[link_name = "__kabi_wrap_ipam_ipahal_read_reg_fields"]
    pub fn ipahal_read_reg_fields(reg: u32, fields: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_ipam_ipahal_read_reg_nk"]
    pub fn ipahal_read_reg_nk(reg: u32, n: u32, k: u32) -> u32;
    #[link_name = "__kabi_wrap_ipam_ipahal_write_reg"]
    pub fn ipahal_write_reg(reg: u32, val: u32);
    #[link_name = "__kabi_wrap_ipam_ipahal_write_reg_fields"]
    pub fn ipahal_write_reg_fields(reg: u32, fields: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_ipam_ipahal_write_reg_n"]
    pub fn ipahal_write_reg_n(reg: u32, n: u32, val: u32);
    #[link_name = "__kabi_wrap_ipam_ipahal_write_reg_nk"]
    pub fn ipahal_write_reg_nk(reg: u32, n: u32, k: u32, val: u32);
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_extract(ilctxt: *mut core::ffi::c_void, buff: *mut u8, size: i32) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    pub fn ipv6_ext_hdr(nexthdr: u8) -> bool;
    #[link_name = "__kabi_wrap_ipam_is_valid_ether_addr"]
    pub fn is_valid_ether_addr(addr: *const u8) -> bool;
    pub fn kernel_connect(sock: *mut socket, addr: *mut sockaddr_unsized, addrlen: i32, flags: i32) -> i32;
    pub fn kmsg_dump_get_buffer(iter: *mut kmsg_dump_iter, syslog: bool, buf: *mut u8, size: u64, len_out: *mut u64) -> bool;
    pub fn kmsg_dump_rewind(iter: *mut kmsg_dump_iter);
    pub fn kobject_uevent_env(kobj: *mut kobject, action: u32, envp: *mut *mut u8) -> i32;
    pub fn kstrtos8_from_user(s: *const u8, count: u64, base: u32, res: *mut i8) -> i32;
    pub fn kstrtou16(s: *const u8, base: u32, res: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_ipam_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_ipam_kstrtou32_from_user"]
    pub fn kstrtou32_from_user(s: *const u8, count: u64, base: u32, res: *mut u32) -> i32;
    pub fn kstrtou8(s: *const u8, base: u32, res: *mut u8) -> i32;
    pub fn kstrtou8_from_user(s: *const u8, count: u64, base: u32, res: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_ipam_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_ipam_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_ipam_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_ipam_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_ipam_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_ipam_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_ipam_list_is_singular"]
    pub fn list_is_singular(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_ipam_list_move"]
    pub fn list_move(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_ipam_list_splice"]
    pub fn list_splice(list: *const list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_ipam_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_ipam_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_ipam_nop_read"]
    pub fn nop_read(addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_ipam_nop_write"]
    pub fn nop_write(addr: *mut core::ffi::c_void, val: u32);
    pub fn ns_capable(ns: *mut user_namespace, cap: i32) -> bool;
    #[link_name = "__kabi_wrap_ipam_page_ref_count"]
    pub fn page_ref_count(page: *const page) -> i32;
    #[link_name = "__kabi_wrap_ipam_page_ref_dec"]
    pub fn page_ref_dec(page: *mut page);
    #[link_name = "__kabi_wrap_ipam_page_ref_inc"]
    pub fn page_ref_inc(page: *mut page);
    pub fn pci_clear_master(dev: *mut pci_dev);
    pub fn pci_disable_device(dev: *mut pci_dev);
    pub fn pci_enable_device(dev: *mut pci_dev) -> i32;
    pub fn pci_release_region(arg0: *mut pci_dev, arg1: i32);
    pub fn pci_request_region(arg0: *mut pci_dev, arg1: i32, arg2: *const u8) -> i32;
    pub fn pci_set_master(dev: *mut pci_dev);
    pub fn pci_unregister_driver(dev: *mut pci_driver);
    #[link_name = "__kabi_wrap_ipam_phys_to_virt"]
    pub fn phys_to_virt(x: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipam_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    #[link_name = "__kabi_wrap_ipam_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn qcom_iommu_get_mappings_configuration(domain: *mut iommu_domain) -> i32;
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    pub fn qcom_scm_get_sec_dump_state(dump_state: *mut u32) -> i32;
    pub fn qcom_scm_mem_protect_region_id(paddr: u64, size: u64) -> i32;
    pub fn qcom_scm_pas_auth_and_reset(peripheral: u32) -> i32;
    pub fn qcom_unregister_ssr_notifier(notify: *mut core::ffi::c_void, nb: *mut notifier_block) -> i32;
    pub fn raw_notifier_call_chain(nh: *mut raw_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn raw_notifier_chain_register(nh: *mut raw_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn raw_notifier_chain_unregister(nh: *mut raw_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn register_pm_notifier(nb: *mut notifier_block) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_ipam_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn rmnet_mem_get_pages_entry(gfp_mask: u32, order: u32, code: *mut i32, pageorder: *mut i32, id: u32) -> *mut page;
    pub fn rmnet_mem_get_pool_size(order: u32) -> i32;
    pub fn rmnet_mem_register_notifier(nb: *mut notifier_block) -> i32;
    pub fn rmnet_mem_unregister_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_ipam_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn sg_alloc_table(arg0: *mut sg_table, arg1: u32, arg2: u32) -> i32;
    pub fn sg_free_table(arg0: *mut sg_table);
    #[link_name = "__kabi_wrap_ipam_sg_next"]
    pub fn sg_next(sg: *mut scatterlist) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_ipam_sg_page"]
    pub fn sg_page(sg: *mut scatterlist) -> *mut page;
    #[link_name = "__kabi_wrap_ipam_signal_pending"]
    pub fn signal_pending(p: *mut task_struct) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn unregister_pm_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_ipam_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: power_clk (8 symbols) ---
    #[link_name = "__kabi_wrap_ipam_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_enable(clk: *mut clk) -> i32;
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn clk_prepare(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    // --- subsystem: qcom_ipc (23 symbols) ---
    pub fn dump_enabled() -> bool;
    pub fn mbox_free_channel(chan: *mut mbox_chan);
    pub fn mbox_request_channel(cl: *mut mbox_client, index: i32) -> *mut mbox_chan;
    pub fn mbox_send_message(chan: *mut mbox_chan, mssg: *mut core::ffi::c_void) -> i32;
    pub fn qcom_elf_dump(segs: *mut list_head, dev: *mut device, class: u8) -> i32;
    pub fn qcom_mdt_load(dev: *mut device, fw: *const firmware, fw_name: *const u8, pas_id: i32, mem_region: *mut core::ffi::c_void, mem_phys: u64, mem_size: u64, reloc_base: *mut u64) -> i32;
    pub fn qcom_smem_alloc(host: u32, item: u32, size: u64) -> i32;
    pub fn qcom_smem_get(host: u32, item: u32, size: *mut u64) -> *mut core::ffi::c_void;
    pub fn qcom_smem_state_get(dev: *mut device, con_id: *const u8, bit: *mut u32) -> *mut qcom_smem_state;
    pub fn qcom_smem_state_update_bits(state: *mut qcom_smem_state, mask: u32, value: u32) -> i32;
    pub fn qcom_smem_virt_to_phys(p: *mut core::ffi::c_void) -> u64;
    pub fn qcom_va_md_add_region(entry: *mut va_md_entry) -> i32;
    pub fn qcom_va_md_register(name: *const u8, nb: *mut notifier_block) -> i32;
    pub fn qmi_add_lookup(qmi: *mut qmi_handle, service: u32, version: u32, instance: u32) -> i32;
    pub fn qmi_add_server(qmi: *mut qmi_handle, service: u32, version: u32, instance: u32) -> i32;
    pub fn qmi_handle_init(qmi: *mut qmi_handle, max_msg_len: u64, ops: *const qmi_ops, handlers: *const qmi_msg_handler) -> i32;
    pub fn qmi_handle_release(qmi: *mut qmi_handle);
    pub fn qmi_send_indication(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    pub fn qmi_send_request(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, txn: *mut qmi_txn, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    pub fn qmi_send_response(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, txn: *mut qmi_txn, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    pub fn qmi_txn_cancel(txn: *mut qmi_txn);
    pub fn qmi_txn_init(qmi: *mut qmi_handle, txn: *mut qmi_txn, ei: *const qmi_elem_info, c_struct: *mut core::ffi::c_void) -> i32;
    pub fn qmi_txn_wait(txn: *mut qmi_txn, timeout: u64) -> i32;
    // --- subsystem: string (14 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memdup_user(arg0: *const core::ffi::c_void, arg1: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcasecmp(s1: *const u8, s2: *const u8) -> i32;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strrchr(arg0: *const u8, c: i32) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    pub fn vmemdup_user(arg0: *const core::ffi::c_void, arg1: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (34 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_ipam___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn add_wait_queue(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    #[link_name = "__kabi_wrap_ipam_atomic_add_unless"]
    pub fn atomic_add_unless(v: *mut atomic_t, a: i32, u: i32) -> bool;
    #[link_name = "__kabi_wrap_ipam_atomic_cmpxchg"]
    pub fn atomic_cmpxchg(v: *mut atomic_t, old: i32, new: i32) -> i32;
    #[link_name = "__kabi_wrap_ipam_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_ipam_atomic_dec_return"]
    pub fn atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_ipam_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_ipam_atomic_inc_not_zero"]
    pub fn atomic_inc_not_zero(v: *mut atomic_t) -> bool;
    pub fn atomic_notifier_chain_register(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn atomic_notifier_chain_unregister(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_ipam_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_ipam_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_ipam_atomic_sub"]
    pub fn atomic_sub(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_ipam_atomic_sub_return"]
    pub fn atomic_sub_return(i: i32, v: *mut atomic_t) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    #[link_name = "__kabi_wrap_ipam_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_ipam_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    pub fn remove_wait_queue(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    #[link_name = "__kabi_wrap_ipam_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_ipam_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_ipam_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_ipam_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_ipam_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_ipam_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    pub fn wait_woken(wq_entry: *mut wait_queue_entry, mode: u32, timeout: i64) -> i64;
    pub fn woken_wake_function(wq_entry: *mut wait_queue_entry, mode: u32, sync: i32, key: *mut core::ffi::c_void) -> i32;
    // --- subsystem: time (7 symbols) ---
    pub fn hrtimer_setup(timer: *mut hrtimer, function: Option<unsafe extern "C" fn(*mut hrtimer) -> u32>, clock_id: i32, mode: u32);
    #[link_name = "__kabi_wrap_ipam_hrtimer_start"]
    pub fn hrtimer_start(timer: *mut hrtimer, tim: i64, mode: u32);
    pub fn hrtimer_try_to_cancel(timer: *mut hrtimer) -> i32;
    #[link_name = "__kabi_wrap_ipam_ktime_set"]
    pub fn ktime_set(secs: i64, nsecs: u64) -> i64;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_ipam_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_ipam_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_ipam_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_ipam_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_ipam_ipa_rm_1();
    pub fn __kabi_asm_ipam_ipa_rm_2();
    pub fn __kabi_asm_ipam_ipa_3();
    pub fn __kabi_asm_ipam_ipa_4();
    pub fn __kabi_asm_ipam_ipa_5();
    pub fn __kabi_asm_ipam_ipa_6();
    pub fn __kabi_asm_ipam_ipa_7();
    pub fn __kabi_asm_ipam_ipa_8();
    pub fn __kabi_asm_ipam_ipa_9();
    pub fn __kabi_asm_ipam_ipa_10();
    pub fn __kabi_asm_ipam_ipa_11();
    pub fn __kabi_asm_ipam_ipa_12();
    pub fn __kabi_asm_ipam_ipa_13();
    pub fn __kabi_asm_ipam_ipa_14();
    pub fn __kabi_asm_ipam_ipa_15();
    pub fn __kabi_asm_ipam_ipa_16();
    pub fn __kabi_asm_ipam_ipa_17();
    pub fn __kabi_asm_ipam_ipa_18();
    pub fn __kabi_asm_ipam_ipa_flt_19();
    pub fn __kabi_asm_ipam_ipa_rt_20();
    pub fn __kabi_asm_ipam_ipa_rt_21();
    pub fn __kabi_asm_ipam_ipa_dp_22();
    pub fn __kabi_asm_ipam_ipa_dp_23();
    pub fn __kabi_asm_ipam_ipa_dp_24();
    pub fn __kabi_asm_ipam_ipa_dp_25();
    pub fn __kabi_asm_ipam_ipa_dp_26();
    pub fn __kabi_asm_ipam_ipa_dp_27();
    pub fn __kabi_asm_ipam_ipa_dp_28();
    pub fn __kabi_asm_ipam_ipa_dp_29();
    pub fn __kabi_asm_ipam_ipa_dp_30();
    pub fn __kabi_asm_ipam_ipa_dp_31();
    pub fn __kabi_asm_ipam_ipa_dp_32();
    pub fn __kabi_asm_ipam_ipa_dp_33();
    pub fn __kabi_asm_ipam_ipa_dp_34();
    pub fn __kabi_asm_ipam_ipa_dp_35();
    pub fn __kabi_asm_ipam_ipa_dp_36();
    pub fn __kabi_asm_ipam_ipa_dp_37();
    pub fn __kabi_asm_ipam_ipa_dp_38();
    pub fn __kabi_asm_ipam_ipa_dp_39();
    pub fn __kabi_asm_ipam_ipa_dp_40();
    pub fn __kabi_asm_ipam_ipa_dp_41();
    pub fn __kabi_asm_ipam_ipa_dp_42();
    pub fn __kabi_asm_ipam_ipa_dp_43();
    pub fn __kabi_asm_ipam_ipa_dp_44();
    pub fn __kabi_asm_ipam_ipa_dp_45();
    pub fn __kabi_asm_ipam_ipa_dp_46();
    pub fn __kabi_asm_ipam_ipa_dp_47();
    pub fn __kabi_asm_ipam_ipa_dp_48();
    pub fn __kabi_asm_ipam_ipa_dp_49();
    pub fn __kabi_asm_ipam_ipa_dp_50();
    pub fn __kabi_asm_ipam_ipa_dp_51();
    pub fn __kabi_asm_ipam_ipa_dp_52();
    pub fn __kabi_asm_ipam_ipa_dp_53();
    pub fn __kabi_asm_ipam_ipa_dp_54();
    pub fn __kabi_asm_ipam_ipa_dp_55();
    pub fn __kabi_asm_ipam_ipa_dp_56();
    pub fn __kabi_asm_ipam_ipa_client_57();
    pub fn __kabi_asm_ipam_ipa_client_58();
    pub fn __kabi_asm_ipam_ipa_client_59();
    pub fn __kabi_asm_ipam_ipa_client_60();
    pub fn __kabi_asm_ipam_ipa_utils_61();
    pub fn __kabi_asm_ipam_ipa_utils_62();
    pub fn __kabi_asm_ipam_ipa_utils_63();
    pub fn __kabi_asm_ipam_ipa_utils_64();
    pub fn __kabi_asm_ipam_ipa_utils_65();
    pub fn __kabi_asm_ipam_ipa_utils_66();
    pub fn __kabi_asm_ipam_ipa_utils_67();
    pub fn __kabi_asm_ipam_ipa_utils_68();
    pub fn __kabi_asm_ipam_ipa_utils_69();
    pub fn __kabi_asm_ipam_ipa_utils_70();
    pub fn __kabi_asm_ipam_ipa_utils_71();
    pub fn __kabi_asm_ipam_ipa_utils_72();
    pub fn __kabi_asm_ipam_teth_bridge_73();
    pub fn __kabi_asm_ipam_ipa_interrupts_74();
    pub fn __kabi_asm_ipam_ipa_interrupts_75();
    pub fn __kabi_asm_ipam_ipa_interrupts_76();
    pub fn __kabi_asm_ipam_ipa_interrupts_77();
    pub fn __kabi_asm_ipam_ipa_uc_78();
    pub fn __kabi_asm_ipam_ipa_uc_79();
    pub fn __kabi_asm_ipam_ipa_uc_80();
    pub fn __kabi_asm_ipam_ipa_uc_81();
    pub fn __kabi_asm_ipam_ipa_uc_wdi_82();
    pub fn __kabi_asm_ipam_ipa_uc_wdi_83();
    pub fn __kabi_asm_ipam_ipa_uc_wdi_84();
    pub fn __kabi_asm_ipam_ipa_uc_wdi_85();
    pub fn __kabi_asm_ipam_ipa_uc_wdi_86();
    pub fn __kabi_asm_ipam_ipa_mhi_87();
    pub fn __kabi_asm_ipam_ipa_pm_88();
    pub fn __kabi_asm_ipam_ipa_pm_89();
    pub fn __kabi_asm_ipam_ipa_pm_90();
    pub fn __kabi_asm_ipam_ipa_wdi3_i_91();
    pub fn __kabi_asm_ipam_ipa_wdi3_i_92();
    pub fn __kabi_asm_ipam_ipa_wdi3_i_93();
    pub fn __kabi_asm_ipam_ipa_wdi3_i_94();
    pub fn __kabi_asm_ipam_ipa_wigig_i_95();
    pub fn __kabi_asm_ipam_ipa_wigig_i_96();
    pub fn __kabi_asm_ipam_ipa_wigig_i_97();
    pub fn __kabi_asm_ipam_ipa_wigig_i_98();
    pub fn __kabi_asm_ipam_ipa_wigig_i_99();
    pub fn __kabi_asm_ipam_ipa_wigig_i_100();
    pub fn __kabi_asm_ipam_ipa_wigig_i_101();
    pub fn __kabi_asm_ipam_ipa_wigig_i_102();
    pub fn __kabi_asm_ipam_ipahal_103();
    pub fn __kabi_asm_ipam_ipahal_104();
    pub fn __kabi_asm_ipam_ipahal_105();
    pub fn __kabi_asm_ipam_ipahal_106();
    pub fn __kabi_asm_ipam_ipahal_107();
    pub fn __kabi_asm_ipam_ipahal_108();
    pub fn __kabi_asm_ipam_ipahal_109();
    pub fn __kabi_asm_ipam_ipahal_110();
    pub fn __kabi_asm_ipam_ipahal_111();
    pub fn __kabi_asm_ipam_ipahal_112();
    pub fn __kabi_asm_ipam_ipahal_113();
    pub fn __kabi_asm_ipam_ipahal_114();
    pub fn __kabi_asm_ipam_ipahal_115();
    pub fn __kabi_asm_ipam_ipahal_116();
    pub fn __kabi_asm_ipam_ipahal_117();
    pub fn __kabi_asm_ipam_ipahal_118();
    pub fn __kabi_asm_ipam_ipahal_119();
    pub fn __kabi_asm_ipam_ipahal_120();
    pub fn __kabi_asm_ipam_ipahal_121();
    pub fn __kabi_asm_ipam_ipahal_122();
    pub fn __kabi_asm_ipam_ipahal_123();
    pub fn __kabi_asm_ipam_ipahal_124();
    pub fn __kabi_asm_ipam_ipahal_125();
    pub fn __kabi_asm_ipam_ipahal_126();
    pub fn __kabi_asm_ipam_ipahal_127();
    pub fn __kabi_asm_ipam_ipahal_128();
    pub fn __kabi_asm_ipam_ipahal_129();
    pub fn __kabi_asm_ipam_ipahal_130();
    pub fn __kabi_asm_ipam_ipahal_131();
    pub fn __kabi_asm_ipam_ipahal_132();
    pub fn __kabi_asm_ipam_ipahal_133();
    pub fn __kabi_asm_ipam_ipahal_134();
    pub fn __kabi_asm_ipam_ipahal_135();
    pub fn __kabi_asm_ipam_ipahal_136();
    pub fn __kabi_asm_ipam_ipahal_reg_137();
    pub fn __kabi_asm_ipam_ipahal_reg_138();
    pub fn __kabi_asm_ipam_ipahal_reg_139();
    pub fn __kabi_asm_ipam_ipahal_reg_140();
    pub fn __kabi_asm_ipam_ipahal_reg_141();
    pub fn __kabi_asm_ipam_ipahal_reg_142();
    pub fn __kabi_asm_ipam_ipahal_reg_143();
    pub fn __kabi_asm_ipam_ipahal_reg_144();
    pub fn __kabi_asm_ipam_ipahal_reg_145();
    pub fn __kabi_asm_ipam_ipahal_reg_146();
    pub fn __kabi_asm_ipam_ipahal_reg_147();
    pub fn __kabi_asm_ipam_ipahal_reg_148();
    pub fn __kabi_asm_ipam_ipahal_reg_149();
    pub fn __kabi_asm_ipam_ipahal_reg_150();
    pub fn __kabi_asm_ipam_ipahal_reg_151();
    pub fn __kabi_asm_ipam_ipahal_reg_152();
    pub fn __kabi_asm_ipam_ipahal_reg_153();
    pub fn __kabi_asm_ipam_ipahal_reg_154();
    pub fn __kabi_asm_ipam_ipahal_reg_155();
    pub fn __kabi_asm_ipam_ipahal_reg_156();
    pub fn __kabi_asm_ipam_ipahal_reg_157();
    pub fn __kabi_asm_ipam_ipahal_reg_158();
    pub fn __kabi_asm_ipam_ipahal_reg_159();
    pub fn __kabi_asm_ipam_ipahal_reg_160();
    pub fn __kabi_asm_ipam_ipahal_reg_161();
    pub fn __kabi_asm_ipam_ipahal_reg_162();
    pub fn __kabi_asm_ipam_ipahal_fltrt_163();
    pub fn __kabi_asm_ipam_ipahal_fltrt_164();
    pub fn __kabi_asm_ipam_ipahal_fltrt_165();
    pub fn __kabi_asm_ipam_ipahal_fltrt_166();
    pub fn __kabi_asm_ipam_ipahal_fltrt_167();
    pub fn __kabi_asm_ipam_ipahal_fltrt_168();
    pub fn __kabi_asm_ipam_ipahal_fltrt_169();
    pub fn __kabi_asm_ipam_ipahal_fltrt_170();
    pub fn __kabi_asm_ipam_ipahal_fltrt_171();
    pub fn __kabi_asm_ipam_ipahal_fltrt_172();
    pub fn __kabi_asm_ipam_ipahal_fltrt_173();
    pub fn __kabi_asm_ipam_ipahal_fltrt_174();
    pub fn __kabi_asm_ipam_ipahal_fltrt_175();
    pub fn __kabi_asm_ipam_ipahal_fltrt_176();
    pub fn __kabi_asm_ipam_ipahal_fltrt_177();
    pub fn __kabi_asm_ipam_ipahal_fltrt_178();
    pub fn __kabi_asm_ipam_ipahal_fltrt_179();
    pub fn __kabi_asm_ipam_ipahal_fltrt_180();
    pub fn __kabi_asm_ipam_ipahal_fltrt_181();
    pub fn __kabi_asm_ipam_ipahal_fltrt_182();
    pub fn __kabi_asm_ipam_ipahal_fltrt_183();
    pub fn __kabi_asm_ipam_ipahal_fltrt_184();
    pub fn __kabi_asm_ipam_ipahal_fltrt_185();
    pub fn __kabi_asm_ipam_ipahal_fltrt_186();
    pub fn __kabi_asm_ipam_ipahal_hw_stats_187();
    pub fn __kabi_asm_ipam_ipahal_hw_stats_188();
    pub fn __kabi_asm_ipam_ipahal_hw_stats_189();
    pub fn __kabi_asm_ipam_ipahal_hw_stats_190();
    pub fn __kabi_asm_ipam_ipahal_hw_stats_191();
    pub fn __kabi_asm_ipam_ipahal_hw_stats_192();
    pub fn __kabi_asm_ipam_ipahal_hw_stats_193();
    pub fn __kabi_asm_ipam_ipahal_nat_194();
    pub fn __kabi_asm_ipam_ipahal_nat_195();
    pub fn __kabi_asm_ipam_ipahal_nat_196();
    pub fn __kabi_asm_ipam_ipahal_nat_197();
    pub fn __kabi_asm_ipam_ipahal_nat_198();
    pub fn __kabi_asm_ipam_ipahal_nat_199();
    pub fn __kabi_asm_ipam_ipahal_nat_200();
    pub fn __kabi_asm_ipam_ipahal_nat_201();
    pub fn __kabi_asm_ipam_ipahal_nat_202();
    pub fn __kabi_asm_ipam_ipahal_nat_203();
    pub fn __kabi_asm_ipam_ipahal_nat_204();
    pub fn __kabi_asm_ipam_ipahal_nat_205();
    pub fn __kabi_asm_ipam_ipahal_nat_206();
    pub fn __kabi_asm_ipam_ipahal_nat_207();
    pub fn __kabi_asm_ipam_ipahal_nat_208();
    pub fn __kabi_asm_ipam_ipahal_nat_209();
    pub fn __kabi_asm_ipam_ipa_qmi_service_210();
    pub fn __kabi_asm_ipam_ipa_usb_211();
    pub fn __kabi_asm_ipam_ipa_usb_212();
    pub fn __kabi_asm_ipam_ipa_gsb_213();
    pub fn __kabi_asm_ipam_ipa_gsb_214();
    pub fn __kabi_asm_ipam_ipa_gsb_215();
    pub fn __kabi_asm_ipam_ipa_gsb_216();
    pub fn __kabi_asm_ipam_ipa_gsb_217();
    pub fn __kabi_asm_ipam_ipa_wigig_218();
    pub fn __kabi_asm_ipam_ipa_wigig_219();
    pub fn __kabi_asm_ipam_ipa_wigig_220();
    pub fn __kabi_asm_ipam_ipa_wigig_221();
    pub fn __kabi_asm_ipam_ipa_mhi_client_222();
    pub fn __kabi_asm_ipam_ipa_mhi_client_223();
    pub fn __kabi_asm_ipam_ipa_mhi_client_224();
    pub fn __kabi_asm_ipam_rndis_ipa_225();
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static _ctype: [u8; 0];
    pub static mut arm64_use_ng_mappings: bool;
    pub static mut gsi_ctx: *mut gsi_ctx;
    pub static mut jiffies: u64;
    pub static mut memstart_addr: i64;
    pub static mut nr_cpu_ids: u32;
    pub static mut panic_notifier_list: atomic_notifier_head;
    pub static param_ops_uint: kernel_param_ops;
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
