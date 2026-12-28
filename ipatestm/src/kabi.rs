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

// Kernel ABI Surface Summary (95 total, 22 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 8 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 3 symbols
//   [mm        ] 7 symbols
//   [net       ] 4 symbols
//   [other     ] 55 symbols
//   [string    ] 5 symbols
//   [sync      ] 6 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (8 symbols) ---
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_alloc() -> *mut cdev;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    // --- subsystem: irq_work (4 symbols) ---
    #[link_name = "__kabi_wrap_ipatestm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_ipatestm_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    // --- subsystem: log (3 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (7 symbols) ---
    #[link_name = "__kabi_wrap_ipatestm__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipatestm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipatestm_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipatestm_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_ipatestm_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    pub fn krealloc_node_align_noprof(objp: *const core::ffi::c_void, new_size: u64, align: u64, flags: u32, nid: i32) -> *mut core::ffi::c_void;
    // --- subsystem: net (4 symbols) ---
    #[link_name = "__kabi_wrap_ipatestm_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_ipatestm_skb_end_pointer"]
    pub fn skb_end_pointer(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_ipatestm_skb_increase_gso_size"]
    pub fn skb_increase_gso_size(shinfo: *mut skb_shared_info, increment: u16);
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    // --- subsystem: other (55 symbols) ---
    #[link_name = "__kabi_wrap_ipatestm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn __compiletime_assert_921();
    #[link_name = "__kabi_wrap_ipatestm___kfifo_alloc"]
    pub fn __kfifo_alloc(fifo: *mut __kfifo, size: u32, esize: u64, gfp_mask: u32) -> i32;
    pub fn __kfifo_free(fifo: *mut __kfifo);
    pub fn __kfifo_from_user(fifo: *mut __kfifo, from: *const core::ffi::c_void, len: u64, copied: *mut u32) -> i32;
    pub fn __kfifo_from_user_r(fifo: *mut __kfifo, from: *const core::ffi::c_void, len: u64, copied: *mut u32, recsize: u64) -> i32;
    pub fn __kfifo_in(fifo: *mut __kfifo, buf: *const core::ffi::c_void, len: u32) -> u32;
    pub fn __kfifo_in_r(fifo: *mut __kfifo, buf: *const core::ffi::c_void, len: u32, recsize: u64) -> u32;
    #[link_name = "__kabi_wrap_ipatestm___kfifo_int_must_check_helper"]
    pub fn __kfifo_int_must_check_helper(val: i32) -> i32;
    pub fn __kfifo_len_r(fifo: *mut __kfifo, recsize: u64) -> u32;
    pub fn __kfifo_out(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32) -> u32;
    pub fn __kfifo_out_r(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32, recsize: u64) -> u32;
    pub fn __kfifo_to_user(fifo: *mut __kfifo, to: *mut core::ffi::c_void, len: u64, copied: *mut u32) -> i32;
    pub fn __kfifo_to_user_r(fifo: *mut __kfifo, to: *mut core::ffi::c_void, len: u64, copied: *mut u32, recsize: u64) -> i32;
    #[link_name = "__kabi_wrap_ipatestm___kfifo_uint_must_check_helper"]
    pub fn __kfifo_uint_must_check_helper(val: u32) -> u32;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_ipatestm_csum_and_copy_from_user"]
    pub fn csum_and_copy_from_user(src: *const core::ffi::c_void, dst: *mut core::ffi::c_void, len: i32) -> u32;
    pub fn gsi_alloc_channel(props: *mut gsi_chan_props, dev_hdl: u64, chan_hdl: *mut u64) -> i32;
    pub fn gsi_alloc_evt_ring(props: *mut gsi_evt_ring_props, dev_hdl: u64, evt_ring_hdl: *mut u64) -> i32;
    pub fn gsi_config_channel_mode(chan_hdl: u64, mode: u32) -> i32;
    pub fn gsi_dealloc_channel(chan_hdl: u64) -> i32;
    pub fn gsi_dealloc_evt_ring(evt_ring_hdl: u64) -> i32;
    pub fn gsi_poll_channel(chan_hdl: u64, notify: *mut gsi_chan_xfer_notify) -> i32;
    pub fn gsi_queue_xfer(chan_hdl: u64, num_xfers: u16, xfer: *mut gsi_xfer_elem, ring_db: bool) -> i32;
    pub fn gsi_reset_channel(chan_hdl: u64) -> i32;
    pub fn gsi_start_channel(chan_hdl: u64) -> i32;
    pub fn ipa3_add_hdr_hpc(hdrs: *mut ipa_ioc_add_hdr) -> i32;
    pub fn ipa3_cfg_ep_holb(clnt_hdl: u32, ipa_ep_cfg: *const ipa_ep_cfg_holb) -> i32;
    pub fn ipa3_get_pdev() -> *mut device;
    pub fn ipa3_get_rt_tbl(lookup: *mut ipa_ioc_get_rt_tbl) -> i32;
    pub fn ipa3_sys_setup(sys_in: *mut ipa_sys_connect_params, ipa_transport_hdl: *mut u64, ipa_pipe_num: *mut u32, clnt_hdl: *mut u32, en_status: bool) -> i32;
    pub fn ipa3_sys_teardown(clnt_hdl: u32) -> i32;
    pub fn ipa3_sys_update_gsi_hdls(clnt_hdl: u32, gsi_ch_hdl: u64, gsi_ev_hdl: u64) -> i32;
    pub fn ipa_add_hdr(hdrs: *mut ipa_ioc_add_hdr) -> i32;
    pub fn ipa_add_interrupt_handler(interrupt: u32, handler: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut core::ffi::c_void)>, deferred_flag: bool, private_data: *mut core::ffi::c_void) -> i32;
    pub fn ipa_add_rt_rule(rules: *mut ipa_ioc_add_rt_rule) -> i32;
    pub fn ipa_cfg_ep_ctrl(clnt_hdl: u32, ep_ctrl: *const ipa_ep_cfg_ctrl) -> i32;
    pub fn ipa_get_ep_mapping(client: u32) -> i32;
    pub fn ipa_get_gsi_ep_info(client: u32) -> *const ipa_gsi_ep_config;
    pub fn ipa_get_hw_type() -> u32;
    pub fn ipa_is_test_prod_flt_in_sram_internal(ip: u32) -> bool;
    pub fn ipa_put_rt_tbl(rt_tbl_hdl: u32) -> i32;
    pub fn ipa_register_intf(name: *const u8, tx: *const ipa_tx_intf, rx: *const ipa_rx_intf) -> i32;
    pub fn ipa_restore_suspend_handler() -> i32;
    pub fn ipa_set_aggr_mode(mode: u32) -> i32;
    pub fn ipa_set_pkt_init_ex_hdr_ofst(lookup: *mut ipa_pkt_init_ex_hdr_ofst_set, proc_ctx: bool) -> i32;
    pub fn ipa_set_qcncm_ndp_sig(sig: *mut u8) -> i32;
    pub fn ipa_set_single_ndp_per_mbim(enable: bool) -> i32;
    pub fn ipa_stop_gsi_channel(clnt_hdl: u32) -> i32;
    pub fn ipa_tx_dp(dst: u32, skb: *mut sk_buff, metadata: *mut ipa_tx_meta) -> i32;
    #[link_name = "__kabi_wrap_ipatestm_kstrtos32"]
    pub fn kstrtos32(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_ipatestm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_ipatestm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: string (5 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (6 symbols) ---
    #[link_name = "__kabi_wrap_ipatestm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn complete(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_ipatestm_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_ipatestm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_ipatestm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut ipa3_ctx: *mut ipa3_context;
}
