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

// Kernel ABI Surface Summary (1223 total, 677 static-inline wrappers in kabi_glue.c, 7 asm helpers):
//   [driver    ] 2 symbols
//   [io        ] 2 symbols
//   [irq_work  ] 9 symbols
//   [log       ] 7 symbols
//   [mm        ] 1 symbols
//   [net       ] 13 symbols
//   [other     ] 1153 symbols
//   [power_clk ] 8 symbols
//   [qcom_ipc  ] 8 symbols
//   [string    ] 7 symbols
//   [sync      ] 10 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (2 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_sysfs_remove_file"]
    pub fn sysfs_remove_file(kobj: *mut kobject, attr: *const attribute);
    // --- subsystem: io (2 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (9 symbols) ---
    pub fn disable_irq(irq: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_tasklet_disable"]
    pub fn tasklet_disable(t: *mut tasklet_struct);
    pub fn tasklet_init(t: *mut tasklet_struct, func: Option<unsafe extern "C" fn(u64)>, data: u64);
    pub fn tasklet_kill(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_tasklet_schedule"]
    pub fn tasklet_schedule(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_this_cpu_ksoftirqd"]
    pub fn this_cpu_ksoftirqd() -> *mut task_struct;
    // --- subsystem: log (7 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn dump_stack();
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn seq_vprintf(m: *mut seq_file, fmt: *const u8, args: __va_list);
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: net (13 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_napi_complete"]
    pub fn napi_complete(n: *mut napi_struct) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_napi_gro_receive"]
    pub fn napi_gro_receive(napi: *mut napi_struct, skb: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_napi_schedule"]
    pub fn napi_schedule(n: *mut napi_struct) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_netdev_get_tx_queue"]
    pub fn netdev_get_tx_queue(dev: *const net_device, index: u32) -> *mut netdev_queue;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_netif_carrier_ok"]
    pub fn netif_carrier_ok(dev: *const net_device) -> bool;
    pub fn netif_receive_skb(skb: *mut sk_buff) -> i32;
    pub fn netif_receive_skb_list(head: *mut list_head);
    pub fn netif_rx(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_netif_tx_queue_stopped"]
    pub fn netif_tx_queue_stopped(dev_queue: *const netdev_queue) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_skb_get_hash"]
    pub fn skb_get_hash(skb: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_skb_reset_mac_header"]
    pub fn skb_reset_mac_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_skb_set_hash"]
    pub fn skb_set_hash(skb: *mut sk_buff, hash: u32, r#type: u32);
    // --- subsystem: other (1153 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_GET_WMI_HDL_FROM_PDEV"]
    pub fn GET_WMI_HDL_FROM_PDEV(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___arch_hweight32"]
    pub fn __arch_hweight32(w: u32) -> u32;
    pub fn __cds_get_context(module_id: u32, func: *const u8) -> *mut core::ffi::c_void;
    pub fn __compiletime_assert_1182();
    pub fn __compiletime_assert_1185();
    pub fn __compiletime_assert_1187();
    pub fn __compiletime_assert_1189();
    pub fn __compiletime_assert_1191();
    pub fn __compiletime_assert_1192();
    pub fn __compiletime_assert_1193();
    pub fn __compiletime_assert_1194();
    pub fn __compiletime_assert_1195();
    pub fn __compiletime_assert_1196();
    pub fn __compiletime_assert_1197();
    pub fn __compiletime_assert_1199();
    pub fn __compiletime_assert_1201();
    pub fn __compiletime_assert_1203();
    pub fn __compiletime_assert_1205();
    pub fn __compiletime_assert_1206();
    pub fn __compiletime_assert_1207();
    pub fn __compiletime_assert_1209();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    pub fn __hdd_objmgr_get_vdev_by_user(link_info: *mut wlan_hdd_link_info, id: u32, func: *const u8) -> *mut wlan_objmgr_vdev;
    pub fn __hdd_objmgr_put_vdev_by_user(vdev: *mut wlan_objmgr_vdev, id: u32, func: *const u8);
    pub fn __hdd_validate_adapter(adapter: *mut hdd_adapter, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_enabled"]
    pub fn __hif_rtpm_enabled(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_get"]
    pub fn __hif_rtpm_get(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_get_noresume"]
    pub fn __hif_rtpm_get_noresume(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_get_sync"]
    pub fn __hif_rtpm_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_mark_last_busy"]
    pub fn __hif_rtpm_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_put_auto"]
    pub fn __hif_rtpm_put_auto(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_put_noidle"]
    pub fn __hif_rtpm_put_noidle(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_put_sync_suspend"]
    pub fn __hif_rtpm_put_sync_suspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_request_resume"]
    pub fn __hif_rtpm_request_resume(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_resume"]
    pub fn __hif_rtpm_resume(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_set_autosuspend_delay"]
    pub fn __hif_rtpm_set_autosuspend_delay(dev: *mut device, delay: i32);
    pub fn __osif_psoc_sync_op_start(dev: *mut device, out_psoc_sync: *mut *mut osif_psoc_sync, func: *const u8) -> i32;
    pub fn __osif_psoc_sync_op_stop(psoc_sync: *mut osif_psoc_sync, func: *const u8);
    pub fn __osif_vdev_sync_op_start(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, func: *const u8) -> i32;
    pub fn __osif_vdev_sync_op_stop(vdev_sync: *mut osif_vdev_sync, func: *const u8);
    pub fn __osif_vdev_sync_trans_start(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    pub fn __osif_vdev_sync_trans_start_wait(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___qdf_clear_bit"]
    pub fn __qdf_clear_bit(nr: u32, addr: *mut u64);
    pub fn __qdf_mem_alloc_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, paddr: *mut u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_free(ptr: *mut core::ffi::c_void);
    pub fn __qdf_mem_free_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, vaddr: *mut core::ffi::c_void, paddr: u64, memctx: u64);
    pub fn __qdf_mem_malloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_valloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_vfree(ptr: *mut core::ffi::c_void);
    pub fn __qdf_op_protect(out_sync: *mut *mut qdf_op_sync, func: *const u8) -> i32;
    pub fn __qdf_op_unprotect(sync: *mut qdf_op_sync, func: *const u8);
    pub fn __qdf_periodic_work_create(pwork: *mut qdf_periodic_work, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, context: *mut core::ffi::c_void, func: *const u8, line: u32) -> u32;
    pub fn __qdf_periodic_work_destroy(pwork: *mut qdf_periodic_work, func: *const u8, line: u32);
    pub fn __qdf_runtime_lock_init(lock: *mut qdf_runtime_lock, name: *const u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___qdf_set_bit"]
    pub fn __qdf_set_bit(nr: u32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___qdf_test_and_clear_bit"]
    pub fn __qdf_test_and_clear_bit(nr: u32, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___qdf_test_bit"]
    pub fn __qdf_test_bit(nr: u32, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___qdf_trace_noop"]
    pub fn __qdf_trace_noop(module: u32, format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___qdf_trace_noop_ret"]
    pub fn __qdf_trace_noop_ret(module: u32, format: *const u8, ...) -> bool;
    pub fn __qdf_trigger_self_recovery(psoc: *mut core::ffi::c_void, reason: u32, func: *const u8, line: u32);
    pub fn __qdf_wake_lock_create(lock: *mut qdf_wake_lock, name: *const u8, func: *const u8, line: u32) -> u32;
    pub fn __qdf_wake_lock_destroy(lock: *mut qdf_wake_lock, func: *const u8, line: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5___wlan_dp_update_peer_map_unmap_version"]
    pub fn __wlan_dp_update_peer_map_unmap_version(version: *mut u8);
    pub fn __wlan_hdd_validate_context(hdd_ctx: *mut hdd_context, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_buffers_replenish_on_demand"]
    pub fn cdp_buffers_replenish_on_demand(soc: *mut cdp_soc_t, num_buffers: u32, pdev_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_bus_resume"]
    pub fn cdp_bus_resume(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_bus_suspend"]
    pub fn cdp_bus_suspend(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_calculate_per_ring_pkt_avg"]
    pub fn cdp_calculate_per_ring_pkt_avg(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_cfg_get"]
    pub fn cdp_cfg_get(soc: *mut cdp_soc_t, cfg: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_display_stats"]
    pub fn cdp_display_stats(soc: *mut cdp_soc_t, value: u16, level: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_display_txrx_hw_info"]
    pub fn cdp_display_txrx_hw_info(soc: *mut cdp_soc_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_dump_flow_pool_info"]
    pub fn cdp_dump_flow_pool_info(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_bus_lvl_high"]
    pub fn cdp_get_bus_lvl_high(soc: *mut cdp_soc_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_ext_grp_id_from_reo_num"]
    pub fn cdp_get_ext_grp_id_from_reo_num(soc: *mut cdp_soc_t, reo_num: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_fst_cem_base"]
    pub fn cdp_get_fst_cem_base(soc: *mut cdp_soc_t, size: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_intra_bss_fwd_pkts_count"]
    pub fn cdp_get_intra_bss_fwd_pkts_count(soc: *mut cdp_soc_t, vdev_id: u8, fwd_tx_packets: *mut u64, fwd_rx_packets: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_num_buff_descs_info"]
    pub fn cdp_get_num_buff_descs_info(soc: *mut cdp_soc_t, req_rx_buff_descs: *mut u64, in_use_rx_buff_descs: *mut u64, pdev_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_num_rx_contexts"]
    pub fn cdp_get_num_rx_contexts(soc: *mut cdp_soc_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_os_rx_handles_from_vdev"]
    pub fn cdp_get_os_rx_handles_from_vdev(soc: *mut cdp_soc_t, vdev_id: u8, stack_fn_p: *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>, osif_handle_p: *mut *mut ol_osif_vdev_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_peer_id"]
    pub fn cdp_get_peer_id(soc: *mut cdp_soc_t, vdev_id: u8, mac: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_per_ring_pkt_avg"]
    pub fn cdp_get_per_ring_pkt_avg(soc: *mut cdp_soc_t, pkt_avg_cnt: *mut u32, total_avg_pkt_cnt: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_tx_ack_stats"]
    pub fn cdp_get_tx_ack_stats(soc: *mut cdp_soc_t, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_tx_rings_grp_bitmap"]
    pub fn cdp_get_tx_rings_grp_bitmap(soc: *mut cdp_soc_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_host_get_peer_stats"]
    pub fn cdp_host_get_peer_stats(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, peer_stats: *mut cdp_peer_stats) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_host_get_per_link_peer_stats"]
    pub fn cdp_host_get_per_link_peer_stats(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, peer_stats: *mut cdp_peer_stats, peer_type: u32, num_link: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_host_get_vdev_stats"]
    pub fn cdp_host_get_vdev_stats(soc: *mut cdp_soc_t, vdev_id: u8, buf: *mut cdp_vdev_stats, is_aggregate: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_attach"]
    pub fn cdp_pdev_attach(soc: *mut cdp_soc_t, params: *mut cdp_pdev_attach_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_attach_target"]
    pub fn cdp_pdev_attach_target(soc: *mut cdp_soc_t, pdev_id: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_detach"]
    pub fn cdp_pdev_detach(soc: *mut cdp_soc_t, pdev_id: u8, force: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_reset_bundle_require_flag"]
    pub fn cdp_pdev_reset_bundle_require_flag(soc: *mut cdp_soc_t, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_reset_driver_del_ack"]
    pub fn cdp_pdev_reset_driver_del_ack(psoc: *mut core::ffi::c_void, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_peer_get_info_by_peer_addr"]
    pub fn cdp_peer_get_info_by_peer_addr(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: u8, param: *mut cdp_peer_output_param);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_post_data_stall_event"]
    pub fn cdp_post_data_stall_event(soc: *mut cdp_soc_t, indicator: u32, data_stall_type: u32, pdev_id: u32, vdev_id_bitmap: u32, recovery_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_register_rx_mic_error_ind_handler"]
    pub fn cdp_register_rx_mic_error_ind_handler(soc: *mut cdp_soc_t, rx_mic_cb: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, u8, *mut cdp_rx_mic_err_info)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_register_rx_offld_flush_cb"]
    pub fn cdp_register_rx_offld_flush_cb(soc: *mut cdp_soc_t, rx_ol_flush_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_register_rx_refill_thread_sched_handler"]
    pub fn cdp_register_rx_refill_thread_sched_handler(soc: *mut cdp_soc_t, rx_sched_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_runtime_resume"]
    pub fn cdp_runtime_resume(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_runtime_suspend"]
    pub fn cdp_runtime_suspend(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_bus_vote_lvl_high"]
    pub fn cdp_set_bus_vote_lvl_high(soc: *mut cdp_soc_t, high: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_req_buff_descs"]
    pub fn cdp_set_req_buff_descs(soc: *mut cdp_soc_t, req_rx_buff_descs: u64, pdev_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_rtpm_tput_policy_requirement"]
    pub fn cdp_set_rtpm_tput_policy_requirement(soc: *mut cdp_soc_t, is_high_tput: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_tx_pause"]
    pub fn cdp_set_tx_pause(soc: *mut cdp_soc_t, flag: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_attach"]
    pub fn cdp_soc_attach(devid: u16, hif_handle: *mut hif_opaque_softc, psoc: *mut cdp_ctrl_objmgr_psoc, htc_handle: *mut opaque_htc_handle, qdf_dev: *mut __qdf_device, dp_ol_if_ops: *mut ol_if_ops) -> *mut cdp_soc_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_attach_target"]
    pub fn cdp_soc_attach_target(soc: *mut cdp_soc_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_deinit"]
    pub fn cdp_soc_deinit(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_detach"]
    pub fn cdp_soc_detach(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_get_dp_txrx_handle"]
    pub fn cdp_soc_get_dp_txrx_handle(soc: *mut cdp_soc_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_init"]
    pub fn cdp_soc_init(soc: *mut cdp_soc_t, devid: u16, hif_handle: *mut core::ffi::c_void, psoc: *mut cdp_ctrl_objmgr_psoc, htc_handle: *mut opaque_htc_handle, qdf_dev: *mut __qdf_device, dp_ol_if_ops: *mut ol_if_ops) -> *mut cdp_soc_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_set_dp_txrx_handle"]
    pub fn cdp_soc_set_dp_txrx_handle(soc: *mut cdp_soc_t, dp_handle: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_t_to_dp_soc"]
    pub fn cdp_soc_t_to_dp_soc(psoc: *mut cdp_soc_t) -> *mut dp_soc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_fisa_config"]
    pub fn cdp_txrx_fisa_config(soc: *mut cdp_soc_t, pdev_id: u8, config_id: u32, cfg: *mut cdp_fisa_config) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_get_pdev_param"]
    pub fn cdp_txrx_get_pdev_param(soc: *mut cdp_soc_t, pdev_id: u8, r#type: u32, value: *mut cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_get_peer_param"]
    pub fn cdp_txrx_get_peer_param(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, r#type: u32, val: *mut cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_get_psoc_param"]
    pub fn cdp_txrx_get_psoc_param(soc: *mut cdp_soc_t, r#type: u32, val: *mut cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_pdev_param"]
    pub fn cdp_txrx_set_pdev_param(soc: *mut cdp_soc_t, pdev_id: u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_peer_param"]
    pub fn cdp_txrx_set_peer_param(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_psoc_param"]
    pub fn cdp_txrx_set_psoc_param(soc: *mut cdp_soc_t, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_vdev_param"]
    pub fn cdp_txrx_set_vdev_param(soc: *mut cdp_soc_t, vdev_id: u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_update_config_parameters"]
    pub fn cdp_update_config_parameters(soc: *mut cdp_soc_t, cfg: *mut cdp_config_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cdp_vdev_register"]
    pub fn cdp_vdev_register(soc: *mut cdp_soc_t, vdev_id: u8, osif_vdev: *mut ol_osif_vdev_t, txrx_ops: *mut ol_txrx_ops) -> *mut cdp_vdev;
    pub fn cds_get_conparam() -> u32;
    pub fn cds_get_driver_state() -> u32;
    pub fn cds_get_ini_config() -> *mut cds_config_info;
    pub fn cds_get_radio_index() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_host_diag_log_work"]
    pub fn cds_host_diag_log_work(lock: *mut qdf_wake_lock, msec: u32, reason: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_is_driver_in_bad_state"]
    pub fn cds_is_driver_in_bad_state() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_is_driver_recovering"]
    pub fn cds_is_driver_recovering() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_is_driver_transitioning"]
    pub fn cds_is_driver_transitioning() -> bool;
    pub fn cds_is_fw_down() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_is_load_or_unload_in_progress"]
    pub fn cds_is_load_or_unload_in_progress() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_is_packet_log_enabled"]
    pub fn cds_is_packet_log_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_sched_handle_rx_thread_affinity_req"]
    pub fn cds_sched_handle_rx_thread_affinity_req(high_throughput: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_sched_handle_throughput_req"]
    pub fn cds_sched_handle_throughput_req(high_tput_required: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_set_rx_thread_cpu_mask"]
    pub fn cds_set_rx_thread_cpu_mask(cpu_affinity_mask: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cds_set_rx_thread_ul_cpu_mask"]
    pub fn cds_set_rx_thread_ul_cpu_mask(cpu_affinity_mask: u8);
    pub fn ce_batch_send(ce_tx_hdl: *mut CE_handle, msdu: *mut sk_buff, transfer_id: u32, len: u32, sendhead: u32) -> *mut sk_buff;
    pub fn ce_check_rx_pending(CE_state: *mut CE_state) -> bool;
    pub fn ce_per_engine_service(scn: *mut hif_softc, CE_id: u32) -> i32;
    pub fn ce_send_single(ce_tx_hdl: *mut CE_handle, msdu: *mut sk_buff, transfer_id: u32, len: u32) -> u32;
    pub fn ce_srng_based(scn: *mut hif_softc) -> bool;
    pub fn ce_update_tx_ring(ce_tx_hdl: *mut CE_handle, num_htt_cmpls: u32);
    pub fn cfg80211_michael_mic_failure(dev: *mut net_device, addr: *const u8, key_type: u32, key_id: i32, tsc: *const u8, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cfg80211_vendor_cmd_alloc_reply_skb"]
    pub fn cfg80211_vendor_cmd_alloc_reply_skb(wiphy: *mut wiphy, approxlen: i32) -> *mut sk_buff;
    pub fn cfg80211_vendor_cmd_reply(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cfg80211_vendor_event"]
    pub fn cfg80211_vendor_event(skb: *mut sk_buff, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cfg80211_vendor_event_alloc"]
    pub fn cfg80211_vendor_event_alloc(wiphy: *mut wiphy, wdev: *mut wireless_dev, approxlen: i32, event_idx: i32, gfp: u32) -> *mut sk_buff;
    pub fn cfg_psoc_get_values(psoc: *mut wlan_objmgr_psoc) -> *mut cfg_values;
    pub fn cpufreq_quick_get_max(cpu: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cpumask_copy"]
    pub fn cpumask_copy(dstp: *mut cpumask, srcp: *const cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cpumask_test_cpu"]
    pub fn cpumask_test_cpu(cpu: i32, cpumask: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_cpumask_weight"]
    pub fn cpumask_weight(srcp: *const cpumask) -> u32;
    pub fn default_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dl_list_insert_head"]
    pub fn dl_list_insert_head(pList: *mut _DL_LIST, pAdd: *mut _DL_LIST) -> *mut _DL_LIST;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dl_list_insert_tail"]
    pub fn dl_list_insert_tail(pList: *mut _DL_LIST, pAdd: *mut _DL_LIST) -> *mut _DL_LIST;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dl_list_remove"]
    pub fn dl_list_remove(pDel: *mut _DL_LIST) -> *mut _DL_LIST;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dl_list_transfer_items_to_head"]
    pub fn dl_list_transfer_items_to_head(pDest: *mut _DL_LIST, pSrc: *mut _DL_LIST);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dl_list_transfer_items_to_tail"]
    pub fn dl_list_transfer_items_to_tail(pDest: *mut _DL_LIST, pSrc: *mut _DL_LIST);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_add_latency_critical_client"]
    pub fn dp_add_latency_critical_client(vdev: *mut wlan_objmgr_vdev, phymode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_clear_haps_stats"]
    pub fn dp_clear_haps_stats(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_clear_net_dev_stats"]
    pub fn dp_clear_net_dev_stats(dp_intf: *mut wlan_dp_intf);
    pub fn dp_context_alloc_mem(soc: *mut dp_soc, ctxt_type: u32, ctxt_size: u64) -> *mut core::ffi::c_void;
    pub fn dp_context_free_mem(soc: *mut dp_soc, ctxt_type: u32, vaddr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_del_latency_critical_client"]
    pub fn dp_del_latency_critical_client(vdev: *mut wlan_objmgr_vdev, phymode: u32);
    pub fn dp_destroy_direct_link_refill_ring(soc_hdl: *mut cdp_soc_t, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_fim_parse_skb_flow_info"]
    pub fn dp_fim_parse_skb_flow_info(skb: *mut sk_buff, flow: *mut flow_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_fisa_rx_add_tcp_flow_to_fst"]
    pub fn dp_fisa_rx_add_tcp_flow_to_fst(dp_ctx: *mut wlan_dp_psoc_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_flow_priortization_deinit"]
    pub fn dp_flow_priortization_deinit(dp_intf: *mut wlan_dp_intf);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_flow_priortization_init"]
    pub fn dp_flow_priortization_init(dp_intf: *mut wlan_dp_intf);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_arp_request_ctx"]
    pub fn dp_get_arp_request_ctx(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_bus_bw_high_threshold"]
    pub fn dp_get_bus_bw_high_threshold(dp_ctx: *mut wlan_dp_psoc_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_current_throughput_level"]
    pub fn dp_get_current_throughput_level(dp_ctx: *mut wlan_dp_psoc_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_hlp_peer_state"]
    pub fn dp_get_hlp_peer_state(dp_intf: *mut wlan_dp_intf, addr: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_net_dev_stats"]
    pub fn dp_get_net_dev_stats(dp_intf: *mut wlan_dp_intf, stats: *mut net_device_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_pdev_from_soc_pdev_id_wifi3"]
    pub fn dp_get_pdev_from_soc_pdev_id_wifi3(soc: *mut dp_soc, pdev_id: u8) -> *mut dp_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_peer_priv_obj"]
    pub fn dp_get_peer_priv_obj(peer: *mut wlan_objmgr_peer) -> *mut wlan_dp_peer_priv_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_svc_ctx"]
    pub fn dp_get_svc_ctx() -> *mut dp_svc_ctx;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_tx_resource"]
    pub fn dp_get_tx_resource(dp_link: *mut wlan_dp_link, mac_addr: *mut qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_get_vdev_priv_obj"]
    pub fn dp_get_vdev_priv_obj(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_dp_link;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_hal_srng_try_access_start"]
    pub fn dp_hal_srng_try_access_start(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, timeout_ns: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_haps_init"]
    pub fn dp_haps_init(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_haps_set_fail_safe_timeout"]
    pub fn dp_haps_set_fail_safe_timeout(dp_intf: *mut wlan_dp_intf, is_default: bool, timeout: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_intf_get_rx_ops"]
    pub fn dp_intf_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_dp_psoc_nb_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_intf_get_tx_ops"]
    pub fn dp_intf_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_dp_psoc_sb_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_is_fisa_in_cmem"]
    pub fn dp_is_fisa_in_cmem(dp_ctx: *mut wlan_dp_psoc_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_is_low_tput_gro_enable"]
    pub fn dp_is_low_tput_gro_enable(dp_ctx: *mut wlan_dp_psoc_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_lro_set_reset"]
    pub fn dp_lro_set_reset(dp_intf: *mut wlan_dp_intf, enable_flag: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_nbuf_nontso_linearize"]
    pub fn dp_nbuf_nontso_linearize(nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_nbuf_orphan"]
    pub fn dp_nbuf_orphan(dp_intf: *mut wlan_dp_intf, nbuf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_pdev_to_cdp_pdev"]
    pub fn dp_pdev_to_cdp_pdev(pdev: *mut dp_pdev) -> *mut cdp_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_display"]
    pub fn dp_periodic_sta_stats_display(dp_ctx: *mut wlan_dp_psoc_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_init"]
    pub fn dp_periodic_sta_stats_init(dp_intf: *mut wlan_dp_intf);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_mutex_create"]
    pub fn dp_periodic_sta_stats_mutex_create(dp_intf: *mut wlan_dp_intf);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_mutex_destroy"]
    pub fn dp_periodic_sta_stats_mutex_destroy(dp_intf: *mut wlan_dp_intf);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_start"]
    pub fn dp_periodic_sta_stats_start(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_stop"]
    pub fn dp_periodic_sta_stats_stop(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_print_haps_stats"]
    pub fn dp_print_haps_stats(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_psoc_get_priv"]
    pub fn dp_psoc_get_priv(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_dp_psoc_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_enqueue_pkt"]
    pub fn dp_rx_enqueue_pkt(soc: *mut cdp_soc_t, nbuf_list: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_get_napi_context"]
    pub fn dp_rx_get_napi_context(soc: *mut cdp_soc_t, rx_ctx_id: u8) -> *mut napi_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_get_rx_bm_id"]
    pub fn dp_rx_get_rx_bm_id(soc: *mut dp_soc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_gro_flush_ind"]
    pub fn dp_rx_gro_flush_ind(soc: *mut cdp_soc_t, rx_ctx_id: i32, flush_code: u32) -> u32;
    pub fn dp_rx_handle_buf_pool_audio_smmu_mapping(soc: *mut dp_soc, pdev_id: u8, create: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_pkt_da_check"]
    pub fn dp_rx_pkt_da_check(dp_intf: *mut wlan_dp_intf, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_pkt_tracepoints_enabled"]
    pub fn dp_rx_pkt_tracepoints_enabled() -> bool;
    pub fn dp_rx_refill_buff_pool_enqueue(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_thread_get_txrx_handle"]
    pub fn dp_rx_thread_get_txrx_handle(rx_tm_handle_cmn: *mut dp_rx_tm_handle_cmn) -> *mut dp_txrx_handle_cmn;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_set_current_throughput_level"]
    pub fn dp_set_current_throughput_level(psoc: *mut wlan_objmgr_psoc, next_vote_level: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_set_high_bus_bw_request"]
    pub fn dp_set_high_bus_bw_request(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, high_bus_bw: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_set_peer_search_idx"]
    pub fn dp_set_peer_search_idx(nbuf: *mut sk_buff, peer_info: *mut cdp_peer_output_param);
    pub fn dp_setup_direct_link_refill_ring(soc_hdl: *mut cdp_soc_t, pdev_id: u8) -> *mut dp_srng;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_softap_handle_hlp"]
    pub fn dp_softap_handle_hlp(dp_intf: *mut wlan_dp_intf, addr: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_softap_hlp_deinit"]
    pub fn dp_softap_hlp_deinit(dp_intf: *mut wlan_dp_intf);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_softap_hlp_init"]
    pub fn dp_softap_hlp_init(dp_intf: *mut wlan_dp_intf);
    pub fn dp_srng_get_str_from_hal_ring_type(ring_type: u32) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_start_xmit_passthru"]
    pub fn dp_start_xmit_passthru(dp_link: *mut wlan_dp_link, nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_stc_get_timestamp"]
    pub fn dp_stc_get_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_dec_policy_ref_cnt_by_id"]
    pub fn dp_svc_dec_policy_ref_cnt_by_id(svc_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_get_app_ind_default_dscp_by_id"]
    pub fn dp_svc_get_app_ind_default_dscp_by_id(svc_id: u8, app_ind_default_dscp: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_get_app_ind_special_dscp_by_id"]
    pub fn dp_svc_get_app_ind_special_dscp_by_id(svc_id: u8, app_ind_special_dscp: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_get_buffer_latency_tolerance_by_id"]
    pub fn dp_svc_get_buffer_latency_tolerance_by_id(svc_id: u8, buffer_latency_tolerance: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_inc_policy_ref_cnt_by_id"]
    pub fn dp_svc_inc_policy_ref_cnt_by_id(svc_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_swlm_tcl_reset_session_data"]
    pub fn dp_swlm_tcl_reset_session_data(soc: *mut dp_soc, ring_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_ext_dump_stats"]
    pub fn dp_txrx_ext_dump_stats(soc: *mut cdp_soc_t, stats_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_flush_pkts_by_vdev_id"]
    pub fn dp_txrx_flush_pkts_by_vdev_id(soc: *mut cdp_soc_t, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_get_cmn_hdl_frm_ext_hdl"]
    pub fn dp_txrx_get_cmn_hdl_frm_ext_hdl(dp_ext_hdl: *mut dp_txrx_handle) -> *mut dp_txrx_handle_cmn;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_get_soc_from_ext_handle"]
    pub fn dp_txrx_get_soc_from_ext_handle(txrx_cmn_hdl: *mut dp_txrx_handle_cmn) -> *mut cdp_soc_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_resume"]
    pub fn dp_txrx_resume(soc: *mut cdp_soc_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_set_cpu_mask"]
    pub fn dp_txrx_set_cpu_mask(soc: *mut cdp_soc_t, new_mask: *mut cpumask) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_txrx_suspend"]
    pub fn dp_txrx_suspend(soc: *mut cdp_soc_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_vdev_get_ref_by_id"]
    pub fn dp_vdev_get_ref_by_id(soc: *mut dp_soc, vdev_id: u8, mod_id: u32) -> *mut dp_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_vdev_haps_attach"]
    pub fn dp_vdev_haps_attach(psoc: *mut cdp_soc, dp_intf: *mut wlan_dp_intf, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_vdev_haps_detach"]
    pub fn dp_vdev_haps_detach(dp_intf: *mut wlan_dp_intf);
    pub fn dp_vdev_unref_delete(soc: *mut dp_soc, vdev: *mut dp_vdev, mod_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_dp_wfds_is_nmi_adsp_crash"]
    pub fn dp_wfds_is_nmi_adsp_crash(dl_wfds: *mut dp_direct_link_wfds_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_get_wmi_unified_hdl_from_psoc"]
    pub fn get_wmi_unified_hdl_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    pub fn hal_attach(hif_handle: *mut hif_opaque_softc, qdf_dev: *mut __qdf_device) -> *mut core::ffi::c_void;
    pub fn hal_detach(hal_soc: *mut core::ffi::c_void);
    pub fn hal_get_meminfo(hal_soc_hdl: *mut hal_soc_handle, mem: *mut hal_mem_info);
    pub fn hal_get_reg_write_pending_work(hal_soc: *mut core::ffi::c_void) -> i32;
    pub fn hal_get_srng_params(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, ring_params: *mut hal_srng_params);
    pub fn hal_get_target_type(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    pub fn hal_rx_dump_cmem_fse(hal_soc_hdl: *mut hal_soc_handle, fse_offset: u32, index: i32);
    pub fn hal_rx_dump_fse_table(fst: *mut hal_rx_fst);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_dump_pkt_tlvs"]
    pub fn hal_rx_dump_pkt_tlvs(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, dbg_level: u8);
    pub fn hal_rx_flow_cmem_update_reo_dst_ind(hal_soc_hdl: *mut hal_soc_handle, cmem_ba: u32, flow_idx: u32, reo_dest_ind: u8);
    pub fn hal_rx_flow_delete_cmem_fse(hal_soc_hdl: *mut hal_soc_handle, cmem_ba: u32, table_offset: u32) -> u32;
    pub fn hal_rx_flow_get_cmem_fse_timestamp(hal_soc_hdl: *mut hal_soc_handle, fse_offset: u32) -> u32;
    pub fn hal_rx_flow_setup_cmem_fse(hal_soc_hdl: *mut hal_soc_handle, cmem_ba: u32, table_offset: u32, flow: *mut hal_rx_flow) -> u32;
    pub fn hal_rx_flow_setup_fse(hal_soc_hdl: *mut hal_soc_handle, fst: *mut hal_rx_fst, table_offset: u32, flow: *mut hal_rx_flow) -> *mut core::ffi::c_void;
    pub fn hal_rx_fst_attach(hal_soc_hdl: *mut hal_soc_handle, qdf_dev: *mut __qdf_device, hal_fst_base_paddr: *mut u64, max_entries: u16, max_search: u16, hash_key: *mut u8, fst_cmem_base: u64) -> *mut hal_rx_fst;
    pub fn hal_rx_fst_detach(hal_soc_hdl: *mut hal_soc_handle, rx_fst: *mut hal_rx_fst, qdf_dev: *mut __qdf_device, fst_cmem_base: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_fisa_cumulative_ip_length"]
    pub fn hal_rx_get_fisa_cumulative_ip_length(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_fisa_flow_agg_continuation"]
    pub fn hal_rx_get_fisa_flow_agg_continuation(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_fisa_flow_agg_count"]
    pub fn hal_rx_get_fisa_flow_agg_count(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_l3_l4_offsets"]
    pub fn hal_rx_get_l3_l4_offsets(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, l3_hdr_offset: *mut u32, l4_hdr_offset: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_get_proto_params"]
    pub fn hal_rx_get_proto_params(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, proto_params: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_cce_match_get"]
    pub fn hal_rx_msdu_cce_match_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_end_l3_hdr_padding_get"]
    pub fn hal_rx_msdu_end_l3_hdr_padding_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_fse_metadata_get"]
    pub fn hal_rx_msdu_fse_metadata_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_get_flow_params"]
    pub fn hal_rx_msdu_get_flow_params(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, flow_invalid: *mut bool, flow_timeout: *mut bool, flow_index: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_get_reo_destination_indication"]
    pub fn hal_rx_msdu_get_reo_destination_indication(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, reo_destination_indication: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_msdu_start_msdu_len_get"]
    pub fn hal_rx_msdu_start_msdu_len_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_rx_tlv_csum_err_get"]
    pub fn hal_rx_tlv_csum_err_get(hal_soc_hdl: *mut hal_soc_handle, rx_tlv_hdr: *mut u8, ip_csum_err: *mut u32, tcp_udp_csum_err: *mut u32, ip_frag: *mut u32);
    pub fn hal_set_init_phase(soc: *mut hal_soc_handle, init_phase: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_access_end"]
    pub fn hal_srng_access_end(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_access_end_reap"]
    pub fn hal_srng_access_end_reap(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_get_hp_addr"]
    pub fn hal_srng_get_hp_addr(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_get_tp_addr"]
    pub fn hal_srng_get_tp_addr(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_inc_flush_cnt"]
    pub fn hal_srng_inc_flush_cnt(hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_set_event"]
    pub fn hal_srng_set_event(hal_ring_hdl: *mut hal_ring_handle, event: i32);
    pub fn hdd_get_conparam() -> u32;
    pub fn hdd_sysfs_validate_and_copy_buf(dest_buf: *mut u8, dest_buf_size: u64, source_buf: *const u8, source_buf_size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hdd_wlan_nla_put_u64"]
    pub fn hdd_wlan_nla_put_u64(skb: *mut sk_buff, attrtype: i32, value: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_ahb_get_context_size"]
    pub fn hif_ahb_get_context_size() -> i32;
    pub fn hif_allow_link_low_power_states(hif: *mut hif_opaque_softc);
    pub fn hif_ce_desc_history_log_register(scn: *mut hif_softc);
    pub fn hif_ce_desc_history_log_unregister();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_core_ctl_set_boost"]
    pub fn hif_core_ctl_set_boost(boost: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_desc_history_log_register"]
    pub fn hif_desc_history_log_register();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_desc_history_log_unregister"]
    pub fn hif_desc_history_log_unregister();
    pub fn hif_detach_htc(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_diag_read_access(hif_ctx: *mut hif_opaque_softc, address: u32, data: *mut u32) -> u32;
    pub fn hif_diag_read_mem(hif_ctx: *mut hif_opaque_softc, address: u32, data: *mut u8, nbytes: i32) -> u32;
    pub fn hif_diag_write_access(hif_ctx: *mut hif_opaque_softc, address: u32, data: u32) -> u32;
    pub fn hif_diag_write_mem(hif_ctx: *mut hif_opaque_softc, address: u32, data: *mut u8, nbytes: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_exec_get_napi"]
    pub fn hif_exec_get_napi(ctx: *mut hif_exec_context) -> *mut hif_napi_exec_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_exec_get_tasklet"]
    pub fn hif_exec_get_tasklet(ctx: *mut hif_exec_context) -> *mut hif_tasklet_exec_context;
    pub fn hif_flush_surprise_remove(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_force_wake_release(hif_handle: *mut hif_opaque_softc) -> i32;
    pub fn hif_force_wake_request(hif_handle: *mut hif_opaque_softc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_get_ce_handle"]
    pub fn hif_get_ce_handle(hif_ctx: *mut hif_opaque_softc, ret: i32) -> *mut core::ffi::c_void;
    pub fn hif_get_default_pipe(hif_hdl: *mut hif_opaque_softc, ULPipe: *mut u8, DLPipe: *mut u8);
    pub fn hif_get_direct_link_ce_dest_srng_buffers(scn: *mut hif_opaque_softc, dma_addr: *mut *mut u64, buf_size: *mut u32) -> u16;
    pub fn hif_get_direct_link_ce_srng_info(scn: *mut hif_opaque_softc, info: *mut hif_direct_link_ce_info, max_ce_info_len: u8) -> u32;
    pub fn hif_get_free_queue_number(hif_ctx: *mut hif_opaque_softc, pipe: u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_get_hal_handle"]
    pub fn hif_get_hal_handle(hif_hdl: *mut hif_opaque_softc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_get_log_timestamp"]
    pub fn hif_get_log_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_get_num_active_oom_work"]
    pub fn hif_get_num_active_oom_work(scn: *mut hif_softc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_get_num_active_tasklets"]
    pub fn hif_get_num_active_tasklets(scn: *mut hif_softc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_get_perf_cluster_bitmap"]
    pub fn hif_get_perf_cluster_bitmap() -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_ahb_ops"]
    pub fn hif_initialize_ahb_ops(bus_ops: *mut hif_bus_ops) -> u32;
    pub fn hif_initialize_ipci_ops(hif_sc: *mut hif_softc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_pci_ops"]
    pub fn hif_initialize_pci_ops(hif_sc: *mut hif_softc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_sdio_ops"]
    pub fn hif_initialize_sdio_ops(hif_sc: *mut hif_softc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_snoc_ops"]
    pub fn hif_initialize_snoc_ops(hif_sc: *mut hif_bus_ops) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_usb_ops"]
    pub fn hif_initialize_usb_ops(bus_ops: *mut hif_bus_ops) -> u32;
    pub fn hif_ipci_get_context_size() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_irq_affinity_remove"]
    pub fn hif_irq_affinity_remove(os_irq: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_irq_set_affinity_hint"]
    pub fn hif_irq_set_affinity_hint(irq_num: i32, cpu_mask: *mut cpumask) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_is_ut_suspended"]
    pub fn hif_is_ut_suspended(scn: *mut hif_softc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_latency_detect_credit_record_time"]
    pub fn hif_latency_detect_credit_record_time(r#type: u32, hif_ctx: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_latency_detect_timer_start"]
    pub fn hif_latency_detect_timer_start(hif_ctx: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_latency_detect_timer_stop"]
    pub fn hif_latency_detect_timer_stop(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_log_ce_info(scn: *mut hif_softc, data: *mut u8, offset: *mut u32);
    pub fn hif_map_service_to_pipe(hif_hdl: *mut hif_opaque_softc, svc_id: u16, ul_pipe: *mut u8, dl_pipe: *mut u8, ul_is_polled: *mut i32, dl_is_polled: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_napi_core_ctl_set_boost"]
    pub fn hif_napi_core_ctl_set_boost(boost: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_pci_get_context_size"]
    pub fn hif_pci_get_context_size() -> i32;
    pub fn hif_post_init(hif_ctx: *mut hif_opaque_softc, unused: *mut core::ffi::c_void, callbacks: *mut hif_msg_callbacks);
    pub fn hif_prevent_link_low_power_states(hif: *mut hif_opaque_softc) -> i32;
    pub fn hif_record_ce_desc_event(scn: *mut hif_softc, ce_id: i32, r#type: u32, descriptor: *mut ce_desc, memory: *mut core::ffi::c_void, index: i32, len: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_record_event"]
    pub fn hif_record_event(hif_ctx: *mut hif_opaque_softc, intr_grp_id: u8, hal_ring_id: u8, hp: u32, tp: u32, r#type: u32);
    pub fn hif_schedule_ce_tasklet(hif_ctx: *mut hif_opaque_softc, pipe: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_sdio_get_context_size"]
    pub fn hif_sdio_get_context_size() -> i32;
    pub fn hif_send_complete_check(hif_ctx: *mut hif_opaque_softc, pipe: u8, force: i32);
    pub fn hif_send_head(hif_ctx: *mut hif_opaque_softc, pipe: u8, transfer_id: u32, nbytes: u32, nbuf: *mut sk_buff, data_attr: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_set_enable_detection"]
    pub fn hif_set_enable_detection(hif_ctx: *mut hif_opaque_softc, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_set_event_hist_mask"]
    pub fn hif_set_event_hist_mask(hif_handle: *mut hif_opaque_softc);
    pub fn hif_set_irq_config_by_ceid(scn: *mut hif_opaque_softc, ce_id: u8, addr: u64, data: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_snoc_get_context_size"]
    pub fn hif_snoc_get_context_size() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_softc_to_hif_opaque_softc"]
    pub fn hif_softc_to_hif_opaque_softc(hif_handle: *mut hif_softc) -> *mut hif_opaque_softc;
    pub fn hif_start(hif_ctx: *mut hif_opaque_softc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_system_pm_set_state_on"]
    pub fn hif_system_pm_set_state_on(hif: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_system_pm_set_state_suspending"]
    pub fn hif_system_pm_set_state_suspending(hif: *mut hif_opaque_softc);
    pub fn hif_trigger_dump(hif_ctx: *mut hif_opaque_softc, cmd_id: u8, start: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_uninit_rri_on_ddr"]
    pub fn hif_uninit_rri_on_ddr(scn: *mut hif_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_usb_get_context_size"]
    pub fn hif_usb_get_context_size() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_usb_get_hw_info"]
    pub fn hif_usb_get_hw_info(scn: *mut hif_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_usb_ramdump_handler"]
    pub fn hif_usb_ramdump_handler(scn: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_ut_fw_resume"]
    pub fn hif_ut_fw_resume(scn: *mut hif_softc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hif_ut_suspend_init"]
    pub fn hif_ut_suspend_init(scn: *mut hif_softc);
    pub fn hif_wlan_disable(scn: *mut hif_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hlist_add_head_rcu"]
    pub fn hlist_add_head_rcu(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_hlist_del_rcu"]
    pub fn hlist_del_rcu(n: *mut hlist_node);
    pub fn host_diag_event_report_payload(event_Id: u16, length: u16, pPayload: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_htc_credit_exchange_type_str"]
    pub fn htc_credit_exchange_type_str(r#type: u32) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_htc_get_pkt_at_head"]
    pub fn htc_get_pkt_at_head(queue: *mut _HTC_PACKET_QUEUE) -> *mut _HTC_PACKET;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_htc_packet_dequeue"]
    pub fn htc_packet_dequeue(queue: *mut _HTC_PACKET_QUEUE) -> *mut _HTC_PACKET;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_htc_packet_set_magic_cookie"]
    pub fn htc_packet_set_magic_cookie(htc_pkt: *mut _HTC_PACKET, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_htc_send_complete_check"]
    pub fn htc_send_complete_check(pEndpoint: *mut _HTC_ENDPOINT, force: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_htc_send_complete_poll_timer_start"]
    pub fn htc_send_complete_poll_timer_start(pEndpoint: *mut _HTC_ENDPOINT);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_htc_send_complete_poll_timer_stop"]
    pub fn htc_send_complete_poll_timer_stop(pEndpoint: *mut _HTC_ENDPOINT);
    pub fn if_mgr_deliver_event(vdev: *mut wlan_objmgr_vdev, event: u32, event_data: *mut if_mgr_event_data) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_interop_issues_ap_get_psoc_priv_obj"]
    pub fn interop_issues_ap_get_psoc_priv_obj(psoc: *mut wlan_objmgr_psoc) -> *mut interop_issues_ap_psoc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_interop_issues_ap_psoc_get_cbs"]
    pub fn interop_issues_ap_psoc_get_cbs(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_interop_issues_ap_callbacks;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ip_fast_csum"]
    pub fn ip_fast_csum(iph: *const core::ffi::c_void, ihl: u32) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_is_broadcast_ether_addr"]
    pub fn is_broadcast_ether_addr(addr: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_is_multicast_ether_addr"]
    pub fn is_multicast_ether_addr(addr: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_kasan_check_write"]
    pub fn kasan_check_write(p: *const core::ffi::c_void, size: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_kcpustat_cpu_fetch"]
    pub fn kcpustat_cpu_fetch(dst: *mut kernel_cpustat, cpu: i32);
    pub fn kernel_connect(sock: *mut socket, addr: *mut sockaddr_unsized, addrlen: i32, flags: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    pub fn lmac_get_htc_hdl(psoc: *mut wlan_objmgr_psoc) -> *mut opaque_htc_handle;
    pub fn lmac_get_pdev_wmi_handle(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_local_bh_disable"]
    pub fn local_bh_disable();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_local_bh_enable"]
    pub fn local_bh_enable();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_lockdep_rtnl_is_held"]
    pub fn lockdep_rtnl_is_held() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_lockdep_tcf_chain_is_locked"]
    pub fn lockdep_tcf_chain_is_locked(chain: *mut tcf_chain) -> bool;
    pub fn mlme_get_user_ps(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlme_set_osif_twt_cb(osif_twt_ops: Option<unsafe extern "C" fn() -> *mut mlme_twt_ops>);
    pub fn mlme_twt_osif_ack_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_ack_complete_event_param, context: *mut core::ffi::c_void) -> u32;
    pub fn mlme_twt_osif_disable_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_disable_complete_event_param, context: *mut core::ffi::c_void) -> u32;
    pub fn mlme_twt_osif_enable_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_enable_complete_event_param, context: *mut core::ffi::c_void) -> u32;
    pub fn mlme_twt_osif_notify_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_notify_event_param) -> u32;
    pub fn mlme_twt_osif_nudge_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_nudge_dialog_complete_event_param) -> u32;
    pub fn mlme_twt_osif_pause_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_pause_dialog_complete_event_param) -> u32;
    pub fn mlme_twt_osif_resume_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_resume_dialog_complete_event_param) -> u32;
    pub fn mlme_twt_osif_setup_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_add_dialog_complete_event, renego: bool) -> u32;
    pub fn mlme_twt_osif_teardown_complete_ind(psoc: *mut wlan_objmgr_psoc, event: *mut twt_del_dialog_complete_event_param) -> u32;
    pub fn mlme_twt_vdev_create_notification(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_twt_vdev_destroy_notification(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nan_get_peer_priv_obj"]
    pub fn nan_get_peer_priv_obj(peer: *mut wlan_objmgr_peer) -> *mut nan_peer_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nan_get_psoc_priv_obj"]
    pub fn nan_get_psoc_priv_obj(psoc: *mut wlan_objmgr_psoc) -> *mut nan_psoc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nan_get_vdev_priv_obj"]
    pub fn nan_get_vdev_priv_obj(vdev: *mut wlan_objmgr_vdev) -> *mut nan_vdev_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nan_psoc_get_rx_ops"]
    pub fn nan_psoc_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_nan_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_napi_gro_flush"]
    pub fn napi_gro_flush(napi: *mut napi_struct, flush_old: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_get_flag"]
    pub fn nla_get_flag(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_get_in6_addr"]
    pub fn nla_get_in6_addr(nla: *const nlattr) -> in6_addr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_get_s32"]
    pub fn nla_get_s32(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_get_u16"]
    pub fn nla_get_u16(nla: *const nlattr) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_get_u64"]
    pub fn nla_get_u64(nla: *const nlattr) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_nest_end"]
    pub fn nla_nest_end(skb: *mut sk_buff, start: *mut nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_nest_start"]
    pub fn nla_nest_start(skb: *mut sk_buff, attrtype: i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_next"]
    pub fn nla_next(nla: *const nlattr, remaining: *mut i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_ok"]
    pub fn nla_ok(nla: *const nlattr, remaining: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_put_flag"]
    pub fn nla_put_flag(skb: *mut sk_buff, attrtype: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_put_in6_addr"]
    pub fn nla_put_in6_addr(skb: *mut sk_buff, attrtype: i32, addr: *const in6_addr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_put_u16"]
    pub fn nla_put_u16(skb: *mut sk_buff, attrtype: i32, value: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_num_possible_cpus"]
    pub fn num_possible_cpus() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_osif_dp_lro_rx"]
    pub fn osif_dp_lro_rx(dev: *mut net_device, nbuf: *mut sk_buff) -> u32;
    pub fn osif_request_alloc(params: *const osif_request_params) -> *mut osif_request;
    pub fn osif_request_complete(request: *mut osif_request);
    pub fn osif_request_cookie(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_get(cookie: *mut core::ffi::c_void) -> *mut osif_request;
    pub fn osif_request_priv(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_put(request: *mut osif_request);
    pub fn osif_request_wait_for_response(request: *mut osif_request) -> i32;
    pub fn osif_twt_requestor_disable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_disable_param) -> i32;
    pub fn osif_twt_requestor_enable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_enable_param) -> i32;
    pub fn osif_twt_responder_disable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_disable_param) -> i32;
    pub fn osif_twt_responder_enable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_enable_param) -> i32;
    pub fn osif_vdev_sync_trans_stop(vdev_sync: *mut osif_vdev_sync);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pfrm_disable_irq"]
    pub fn pfrm_disable_irq(dev: *mut device, irq: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pfrm_enable_irq"]
    pub fn pfrm_enable_irq(dev: *mut device, irq: i32);
    pub fn pld_athdiag_read(dev: *mut device, offset: u32, memtype: u32, datalen: u32, output: *mut u8) -> i32;
    pub fn pld_athdiag_write(dev: *mut device, offset: u32, memtype: u32, datalen: u32, input: *mut u8) -> i32;
    pub fn pld_audio_is_direct_link_supported(dev: *mut device) -> bool;
    pub fn pld_audio_smmu_map(dev: *mut device, paddr: u64, iova: u64, size: u64) -> i32;
    pub fn pld_audio_smmu_unmap(dev: *mut device, iova: u64, size: u64);
    pub fn pld_bus_width_type_to_str(level: u32) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pld_get_cpumask_for_wlan_rx_interrupts"]
    pub fn pld_get_cpumask_for_wlan_rx_interrupts(dev: *mut device, cpumask: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pld_get_cpumask_for_wlan_tx_comp_interrupts"]
    pub fn pld_get_cpumask_for_wlan_tx_comp_interrupts(dev: *mut device, cpumask: *mut u32);
    pub fn pld_get_direct_link_sid(dev: *mut device, sid: *mut u16) -> i32;
    pub fn pld_get_fw_lpass_shared_mem(dev: *mut device, iova: *mut u64, size: *mut u64) -> i32;
    pub fn pld_get_irq(dev: *mut device, ce_id: i32) -> i32;
    pub fn pld_get_pci_slot(dev: *mut device) -> i32;
    pub fn pld_get_soc_info(dev: *mut device, info: *mut pld_soc_info) -> i32;
    pub fn pld_is_audio_shared_iommu_group(dev: *mut device) -> bool;
    pub fn pld_is_direct_link_supported(dev: *mut device) -> bool;
    pub fn pld_is_one_msi(dev: *mut device) -> bool;
    pub fn pld_is_pci_ep_awake(dev: *mut device) -> i32;
    pub fn pld_request_bus_bandwidth(dev: *mut device, bandwidth: i32) -> i32;
    pub fn pld_smmu_map(dev: *mut device, paddr: u64, iova_addr: *mut u32, size: u64) -> i32;
    pub fn pld_smmu_unmap(dev: *mut device, iova_addr: u32, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pm_suspend_ignore_children"]
    pub fn pm_suspend_ignore_children(dev: *mut device, enable: bool);
    pub fn pmo_register_resume_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn pmo_register_suspend_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn pmo_unregister_resume_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32;
    pub fn pmo_unregister_suspend_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32;
    pub fn policy_mgr_allow_concurrency(psoc: *mut wlan_objmgr_psoc, mode: u32, ch_freq: u32, bw: u32, ext_flags: u32, vdev_id: u8) -> bool;
    pub fn policy_mgr_check_and_stop_opportunistic_timer(psoc: *mut wlan_objmgr_psoc, id: u8);
    pub fn policy_mgr_check_n_start_opportunistic_timer(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_current_concurrency_is_mcc(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_current_concurrency_is_scc(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_decr_session_set_pcl(psoc: *mut wlan_objmgr_psoc, mode: u32, session_id: u8);
    pub fn policy_mgr_get_conc_ext_flags(vdev: *mut wlan_objmgr_vdev, force_mlo: bool) -> u32;
    pub fn policy_mgr_get_conc_vdev_on_same_mac(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, mac_id: u8) -> u32;
    pub fn policy_mgr_get_connection_count(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_mac_id_by_session_id(psoc: *mut wlan_objmgr_psoc, session_id: u8, mac_id: *mut u8) -> u32;
    pub fn policy_mgr_get_mode_specific_conn_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8, mode: u32) -> u32;
    pub fn policy_mgr_get_pcl_for_vdev_id(psoc: *mut wlan_objmgr_psoc, mode: u32, pcl_ch: *mut u32, len: *mut u32, pcl_weight: *mut u8, weight_len: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_sap_mode_count(psoc: *mut wlan_objmgr_psoc, list: *mut u32) -> u32;
    pub fn policy_mgr_get_sap_mode_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8) -> u32;
    pub fn policy_mgr_incr_active_session(psoc: *mut wlan_objmgr_psoc, mode: u32, session_id: u8, update_flow_pool_map: bool);
    pub fn policy_mgr_is_current_hwmode_dbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_dbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_mode_change_in_progress(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_is_mlo_in_mode_emlsr(psoc: *mut wlan_objmgr_psoc, mlo_vdev_lst: *mut u8, num_mlo: *mut u8) -> bool;
    pub fn policy_mgr_is_mlo_sta_present(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_non_ml_sta_present(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_scc_with_this_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_is_sta_mon_concurrency(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_vdev_ll_lt_sap(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> bool;
    pub fn policy_mgr_mode_get_macid_by_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> u32;
    pub fn policy_mgr_mode_specific_connection_count(psoc: *mut wlan_objmgr_psoc, mode: u32, list: *mut u32) -> u32;
    pub fn policy_mgr_mode_specific_get_channel(psoc: *mut wlan_objmgr_psoc, mode: u32) -> u32;
    pub fn policy_mgr_mode_specific_vdev_id(psoc: *mut wlan_objmgr_psoc, mode: u32) -> u32;
    pub fn policy_mgr_nan_sap_post_disable_conc_check(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_nan_sap_pre_enable_conc_check(psoc: *mut wlan_objmgr_psoc, mode: u32, ch_freq: u32) -> bool;
    pub fn policy_mgr_process_force_scc_for_nan(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_qdf_opmode_to_pm_con_mode(psoc: *mut wlan_objmgr_psoc, device_mode: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_sr_same_mac_conc_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_stop_opportunistic_timer(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_update_and_wait_for_connection_update(psoc: *mut wlan_objmgr_psoc, session_id: u8, ch_freq: u32, reason: u32) -> u32;
    pub fn policy_mgr_update_connection_info(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> u32;
    pub fn policy_mgr_vdev_is_force_inactive(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_wait_for_connection_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_wait_for_set_link_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    pub fn qcom_unregister_ssr_notifier(notify: *mut core::ffi::c_void, nb: *mut notifier_block) -> i32;
    pub fn qdf_aligned_mem_alloc_consistent_fl(osdev: *mut __qdf_device, size: *mut u32, vaddr_unaligned: *mut *mut core::ffi::c_void, paddr_unaligned: *mut u64, paddr_aligned: *mut u64, align: u32, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_alloc_high_prior_ordered_workqueue"]
    pub fn qdf_alloc_high_prior_ordered_workqueue(name: *mut u8) -> *mut workqueue_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_alloc_unbound_workqueue"]
    pub fn qdf_alloc_unbound_workqueue(name: *mut u8) -> *mut workqueue_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_clear_bit"]
    pub fn qdf_atomic_clear_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_dec"]
    pub fn qdf_atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_dec_return"]
    pub fn qdf_atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_inc"]
    pub fn qdf_atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_inc_not_zero"]
    pub fn qdf_atomic_inc_not_zero(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_inc_return"]
    pub fn qdf_atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_init"]
    pub fn qdf_atomic_init(v: *mut atomic_t) -> u32;
    pub fn qdf_atomic_notfier_call(head: *mut atomic_notifier_head, v: u64, data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_read"]
    pub fn qdf_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_set"]
    pub fn qdf_atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_set_bit"]
    pub fn qdf_atomic_set_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_test_and_clear_bit"]
    pub fn qdf_atomic_test_and_clear_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_test_and_set_bit"]
    pub fn qdf_atomic_test_and_set_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_test_bit"]
    pub fn qdf_atomic_test_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_call_rcu"]
    pub fn qdf_call_rcu(head: *mut callback_head, func: Option<unsafe extern "C" fn(*mut callback_head)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_cancel_work"]
    pub fn qdf_cancel_work(work: *mut __qdf_work_t) -> bool;
    pub fn qdf_check_state_before_panic(func: *const u8, line: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_copy_macaddr"]
    pub fn qdf_copy_macaddr(dst_addr: *mut qdf_mac_addr, src_addr: *const qdf_mac_addr);
    pub fn qdf_cpuhp_register(out_handler: *mut *mut qdf_cpuhp_handler, context: *mut core::ffi::c_void, up_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>, down_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>) -> u32;
    pub fn qdf_cpuhp_unregister(out_handler: *mut *mut qdf_cpuhp_handler);
    pub fn qdf_cpumask_and(dstp: *mut cpumask, src1p: *const cpumask, src2p: *const cpumask) -> bool;
    pub fn qdf_cpumask_andnot(dstp: *mut cpumask, src1p: *const cpumask, src2p: *const cpumask) -> bool;
    pub fn qdf_cpumask_clear(dstp: *mut cpumask);
    pub fn qdf_cpumask_clear_cpu(cpu: u32, dstp: *mut cpumask);
    pub fn qdf_cpumask_complement(dstp: *mut cpumask, srcp: *const cpumask);
    pub fn qdf_cpumask_copy(dstp: *mut cpumask, srcp: *const cpumask);
    pub fn qdf_cpumask_empty(srcp: *const cpumask) -> bool;
    pub fn qdf_cpumask_equal(src1p: *const cpumask, src2p: *const cpumask) -> bool;
    pub fn qdf_cpumask_first(cpu_mask: *mut cpumask) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_cpumask_intersects"]
    pub fn qdf_cpumask_intersects(srcp1: *mut cpumask, srcp2: *const cpumask) -> i32;
    pub fn qdf_cpumask_or(dstp: *mut cpumask, src1p: *mut cpumask, src2p: *mut cpumask);
    pub fn qdf_cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    pub fn qdf_cpumask_test_cpu(cpu: u32, cpu_mask: *mut cpumask) -> i32;
    pub fn qdf_cpumask_weight(cpu_mask: *mut cpumask) -> u32;
    pub fn qdf_create_thread(thread_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, thread_name: *mut u8) -> *mut task_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_create_work"]
    pub fn qdf_create_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_csum_tcpudp_magic"]
    pub fn qdf_csum_tcpudp_magic(ip_saddr: u32, ip_daddr: u32, adj_ip_len: u16, ip_proto: u8, sum: u32) -> u16;
    pub fn qdf_debugfs_create_entry(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn qdf_debugfs_remove_file(d: *mut dentry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_destroy_work"]
    pub fn qdf_destroy_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_destroy_workqueue"]
    pub fn qdf_destroy_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_dev_modify_irq_status"]
    pub fn qdf_dev_modify_irq_status(irnum: u32, cmask: u64, smask: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_dev_set_irq_affinity"]
    pub fn qdf_dev_set_irq_affinity(irnum: u32, cpmask: *mut qdf_cpu_mask) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_disable_work"]
    pub fn qdf_disable_work(work: *mut __qdf_work_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_do_div"]
    pub fn qdf_do_div(dividend: u64, divisor: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_apply_tput_policy"]
    pub fn qdf_dp_trace_apply_tput_policy(is_data_traffic: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_data_pkt"]
    pub fn qdf_dp_trace_data_pkt(nbuf: *mut sk_buff, pdev_id: u8, code: u32, msdu_id: u16, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_dump_stats"]
    pub fn qdf_dp_trace_dump_stats();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_log_pkt"]
    pub fn qdf_dp_trace_log_pkt(vdev_id: u8, skb: *mut sk_buff, dir: u32, pdev_id: u8, op_mode: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_set_track"]
    pub fn qdf_dp_trace_set_track(nbuf: *mut sk_buff, dir: u32);
    pub fn qdf_event_create(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_destroy(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_reset(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set(event: *mut qdf_evt) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_flush_work"]
    pub fn qdf_flush_work(work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_flush_workqueue"]
    pub fn qdf_flush_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_cpu"]
    pub fn qdf_get_cpu() -> i32;
    pub fn qdf_get_current_comm() -> *const u8;
    pub fn qdf_get_current_pid() -> i32;
    pub fn qdf_get_current_task() -> *mut task_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_log_timestamp"]
    pub fn qdf_get_log_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_log_timestamp_usecs"]
    pub fn qdf_get_log_timestamp_usecs() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_pwr2"]
    pub fn qdf_get_pwr2(value: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_random_bytes"]
    pub fn qdf_get_random_bytes(buf: *mut core::ffi::c_void, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_smp_processor_id"]
    pub fn qdf_get_smp_processor_id() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_system_timestamp"]
    pub fn qdf_get_system_timestamp() -> u64;
    pub fn qdf_get_time_of_the_day_us() -> u64;
    pub fn qdf_hang_event_register_notifier(nb: *mut qdf_notif_block) -> u32;
    pub fn qdf_hang_event_unregister_notifier(nb: *mut qdf_notif_block) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_callback_running"]
    pub fn qdf_hrtimer_callback_running(timer: *mut __qdf_hrtimer_data_internal_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_cancel"]
    pub fn qdf_hrtimer_cancel(timer: *mut __qdf_hrtimer_data_internal_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_forward"]
    pub fn qdf_hrtimer_forward(timer: *mut __qdf_hrtimer_data_internal_t, now: i64, interval: i64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_get_remaining"]
    pub fn qdf_hrtimer_get_remaining(timer: *mut __qdf_hrtimer_data_internal_t) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_init"]
    pub fn qdf_hrtimer_init(timer: *mut __qdf_hrtimer_data_internal_t, callback: Option<unsafe extern "C" fn(*mut __qdf_hrtimer_data_internal_t) -> u32>, clock: u32, mode: u32, ctx: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_is_queued"]
    pub fn qdf_hrtimer_is_queued(timer: *mut __qdf_hrtimer_data_internal_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_kill"]
    pub fn qdf_hrtimer_kill(timer: *mut __qdf_hrtimer_data_internal_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_start"]
    pub fn qdf_hrtimer_start(timer: *mut __qdf_hrtimer_data_internal_t, interval: i64, mode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_in_atomic"]
    pub fn qdf_in_atomic() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_init_list_head"]
    pub fn qdf_init_list_head(list_head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_ip_fast_csum"]
    pub fn qdf_ip_fast_csum(iph_head: *mut qdf_net_iphdr_t, ip_hl: u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_is_macaddr_broadcast"]
    pub fn qdf_is_macaddr_broadcast(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_is_macaddr_equal"]
    pub fn qdf_is_macaddr_equal(mac_addr1: *const qdf_mac_addr, mac_addr2: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_is_macaddr_zero"]
    pub fn qdf_is_macaddr_zero(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_ktime_get"]
    pub fn qdf_ktime_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_ktime_to_ms"]
    pub fn qdf_ktime_to_ms(ktime: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_list_create"]
    pub fn qdf_list_create(list: *mut qdf_list_s, max_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_list_destroy"]
    pub fn qdf_list_destroy(list: *mut qdf_list_s);
    pub fn qdf_list_empty(list: *mut qdf_list_s) -> bool;
    pub fn qdf_list_insert_back(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_before(list: *mut qdf_list_s, new_node: *mut list_head, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_front(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_join(list1: *mut qdf_list_s, list2: *mut qdf_list_s) -> u32;
    pub fn qdf_list_peek_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_peek_next(list: *mut qdf_list_s, node: *mut list_head, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_node(list: *mut qdf_list_s, node_to_remove: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_list_size"]
    pub fn qdf_list_size(list: *mut qdf_list_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_local_bh_disable"]
    pub fn qdf_local_bh_disable();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_local_bh_enable"]
    pub fn qdf_local_bh_enable();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_lockdep_is_held"]
    pub fn qdf_lockdep_is_held(lock: *mut qdf_spinlock) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_log_timestamp_to_secs"]
    pub fn qdf_log_timestamp_to_secs(time: u64, secs: *mut u64, usecs: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_log_timestamp_to_usecs"]
    pub fn qdf_log_timestamp_to_usecs(time: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_lro_deinit"]
    pub fn qdf_lro_deinit(lro_ctx: *mut qdf_lro_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_lro_init"]
    pub fn qdf_lro_init() -> *mut qdf_lro_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_mdelay"]
    pub fn qdf_mdelay(msecs: i32);
    pub fn qdf_mem_cmp(left: *const core::ffi::c_void, right: *const core::ffi::c_void, size: u64) -> i32;
    pub fn qdf_mem_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_multi_pages_alloc(osdev: *mut __qdf_device, pages: *mut qdf_mem_multi_page_t, element_size: u64, element_num: u32, memctxt: u64, cacheable: bool);
    pub fn qdf_mem_multi_pages_free(osdev: *mut __qdf_device, pages: *mut qdf_mem_multi_page_t, memctxt: u64, cacheable: bool);
    pub fn qdf_mem_multi_pages_zero(pages: *mut qdf_mem_multi_page_t, cacheable: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_mem_paddr_from_dmaaddr"]
    pub fn qdf_mem_paddr_from_dmaaddr(osdev: *mut __qdf_device, dma_addr: u64) -> u64;
    pub fn qdf_mem_set(ptr: *mut core::ffi::c_void, num_bytes: u32, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_mem_zero"]
    pub fn qdf_mem_zero(ptr: *mut core::ffi::c_void, num_bytes: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_minidump_log"]
    pub fn qdf_minidump_log(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_minidump_remove"]
    pub fn qdf_minidump_remove(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    pub fn qdf_mutex_acquire(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_create(lock: *mut qdf_lock_s, func: *const u8, line: i32) -> u32;
    pub fn qdf_mutex_destroy(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_release(lock: *mut qdf_lock_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_napi_disable"]
    pub fn qdf_napi_disable(napi: *mut napi_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_napi_enable"]
    pub fn qdf_napi_enable(napi: *mut napi_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_alloc_fl"]
    pub fn qdf_nbuf_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, prio: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_append_ext_list"]
    pub fn qdf_nbuf_append_ext_list(head_buf: *mut sk_buff, ext_list: *mut sk_buff, ext_len: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_cb_update_vdev_id"]
    pub fn qdf_nbuf_cb_update_vdev_id(skb: *mut sk_buff, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data"]
    pub fn qdf_nbuf_data(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_ipv4_tos"]
    pub fn qdf_nbuf_data_get_ipv4_tos(data: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_ipv6_tc"]
    pub fn qdf_nbuf_data_get_ipv6_tc(data: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_tcp_dst_port"]
    pub fn qdf_nbuf_data_get_tcp_dst_port(buf: *mut sk_buff) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_tcp_src_port"]
    pub fn qdf_nbuf_data_get_tcp_src_port(buf: *mut sk_buff) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_arp_req"]
    pub fn qdf_nbuf_data_is_arp_req(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_arp_rsp"]
    pub fn qdf_nbuf_data_is_arp_rsp(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_dns_query"]
    pub fn qdf_nbuf_data_is_dns_query(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_dns_response"]
    pub fn qdf_nbuf_data_is_dns_response(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_icmpv4_req"]
    pub fn qdf_nbuf_data_is_icmpv4_req(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_icmpv4_rsp"]
    pub fn qdf_nbuf_data_is_icmpv4_rsp(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv4_dhcp_pkt"]
    pub fn qdf_nbuf_data_is_ipv4_dhcp_pkt(data: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv4_mcast_pkt"]
    pub fn qdf_nbuf_data_is_ipv4_mcast_pkt(data: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv4_pkt"]
    pub fn qdf_nbuf_data_is_ipv4_pkt(data: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv6_mcast_pkt"]
    pub fn qdf_nbuf_data_is_ipv6_mcast_pkt(data: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv6_pkt"]
    pub fn qdf_nbuf_data_is_ipv6_pkt(data: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_tcp_ack"]
    pub fn qdf_nbuf_data_is_tcp_ack(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_tcp_syn"]
    pub fn qdf_nbuf_data_is_tcp_syn(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_tcp_syn_ack"]
    pub fn qdf_nbuf_data_is_tcp_syn_ack(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_set_ipv4_tos"]
    pub fn qdf_nbuf_data_set_ipv4_tos(data: *mut u8, tos: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_set_ipv6_tc"]
    pub fn qdf_nbuf_data_set_ipv6_tc(data: *mut u8, tc: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_dev_kfree"]
    pub fn qdf_nbuf_dev_kfree(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_free"]
    pub fn qdf_nbuf_free(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_arp_src_ip"]
    pub fn qdf_nbuf_get_arp_src_ip(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_arp_tgt_ip"]
    pub fn qdf_nbuf_get_arp_tgt_ip(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_dhcp_subtype"]
    pub fn qdf_nbuf_get_dhcp_subtype(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_dns_domain_name"]
    pub fn qdf_nbuf_get_dns_domain_name(buf: *mut sk_buff, len: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_eapol_subtype"]
    pub fn qdf_nbuf_get_eapol_subtype(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_ext_list"]
    pub fn qdf_nbuf_get_ext_list(head_buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_frag_vaddr"]
    pub fn qdf_nbuf_get_frag_vaddr(buf: *mut sk_buff, frag_num: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_gso_segs"]
    pub fn qdf_nbuf_get_gso_segs(nbuf: *mut sk_buff) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmp_subtype"]
    pub fn qdf_nbuf_get_icmp_subtype(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmpv4_src_ip"]
    pub fn qdf_nbuf_get_icmpv4_src_ip(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmpv4_tgt_ip"]
    pub fn qdf_nbuf_get_icmpv4_tgt_ip(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmpv6_subtype"]
    pub fn qdf_nbuf_get_icmpv6_subtype(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_num_frags"]
    pub fn qdf_nbuf_get_num_frags(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_only_data_len"]
    pub fn qdf_nbuf_get_only_data_len(nbuf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_protocol"]
    pub fn qdf_nbuf_get_protocol(skb: *mut sk_buff) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_rx_reo_dest_ind_or_sw_excpt"]
    pub fn qdf_nbuf_get_rx_reo_dest_ind_or_sw_excpt(buf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_shinfo"]
    pub fn qdf_nbuf_get_shinfo(head_buf: *mut sk_buff) -> *mut skb_shared_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_tso_num_seg"]
    pub fn qdf_nbuf_get_tso_num_seg(nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_head"]
    pub fn qdf_nbuf_head(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_headroom"]
    pub fn qdf_nbuf_headroom(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_ipa_owned_get"]
    pub fn qdf_nbuf_ipa_owned_get(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_arp_local"]
    pub fn qdf_nbuf_is_arp_local(buf: *mut sk_buff, local_ip: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_da_mcbc"]
    pub fn qdf_nbuf_is_da_mcbc(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_exc_frame"]
    pub fn qdf_nbuf_is_exc_frame(buf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_icmp_pkt"]
    pub fn qdf_nbuf_is_icmp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_icmpv6_pkt"]
    pub fn qdf_nbuf_is_icmpv6_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_arp_pkt"]
    pub fn qdf_nbuf_is_ipv4_arp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_dhcp_pkt"]
    pub fn qdf_nbuf_is_ipv4_dhcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_eapol_pkt"]
    pub fn qdf_nbuf_is_ipv4_eapol_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_fragment"]
    pub fn qdf_nbuf_is_ipv4_fragment(nbuf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_last_fragment"]
    pub fn qdf_nbuf_is_ipv4_last_fragment(nbuf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_pkt"]
    pub fn qdf_nbuf_is_ipv4_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_tcp_pkt"]
    pub fn qdf_nbuf_is_ipv4_tcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_udp_pkt"]
    pub fn qdf_nbuf_is_ipv4_udp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_wapi_pkt"]
    pub fn qdf_nbuf_is_ipv4_wapi_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv6_dhcp_pkt"]
    pub fn qdf_nbuf_is_ipv6_dhcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv6_pkt"]
    pub fn qdf_nbuf_is_ipv6_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_mcast_replay"]
    pub fn qdf_nbuf_is_mcast_replay(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_tso"]
    pub fn qdf_nbuf_is_tso(nbuf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_kfree"]
    pub fn qdf_nbuf_kfree(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_len"]
    pub fn qdf_nbuf_len(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_list_free"]
    pub fn qdf_nbuf_list_free(buf_list: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_map"]
    pub fn qdf_nbuf_map(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_next"]
    pub fn qdf_nbuf_next(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_pkt_type_is_bcast"]
    pub fn qdf_nbuf_pkt_type_is_bcast(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_pkt_type_is_mcast"]
    pub fn qdf_nbuf_pkt_type_is_mcast(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_pull_head"]
    pub fn qdf_nbuf_pull_head(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_push_head"]
    pub fn qdf_nbuf_push_head(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_put_tail"]
    pub fn qdf_nbuf_put_tail(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_dequeue"]
    pub fn qdf_nbuf_queue_head_dequeue(nbuf_queue_head: *mut sk_buff_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_enqueue_tail"]
    pub fn qdf_nbuf_queue_head_enqueue_tail(nbuf_queue_head: *mut sk_buff_head, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_init"]
    pub fn qdf_nbuf_queue_head_init(nbuf_queue_head: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_lock"]
    pub fn qdf_nbuf_queue_head_lock(head: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_qlen"]
    pub fn qdf_nbuf_queue_head_qlen(nbuf_queue_head: *mut sk_buff_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_head_unlock"]
    pub fn qdf_nbuf_queue_head_unlock(head: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_queue_next"]
    pub fn qdf_nbuf_queue_next(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_csum_offset"]
    pub fn qdf_nbuf_set_csum_offset(buf: *mut sk_buff, len: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_csum_start"]
    pub fn qdf_nbuf_set_csum_start(buf: *mut sk_buff, len: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_data_len"]
    pub fn qdf_nbuf_set_data_len(nbuf: *mut sk_buff, len: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_dev"]
    pub fn qdf_nbuf_set_dev(nbuf: *mut sk_buff, dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_gso_segs"]
    pub fn qdf_nbuf_set_gso_segs(nbuf: *mut sk_buff, val: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_gso_size"]
    pub fn qdf_nbuf_set_gso_size(nbuf: *mut sk_buff, val: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_gso_type_udp_l4"]
    pub fn qdf_nbuf_set_gso_type_udp_l4(nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_hash"]
    pub fn qdf_nbuf_set_hash(buf: *mut sk_buff, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_ip_summed_partial"]
    pub fn qdf_nbuf_set_ip_summed_partial(nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_is_frag"]
    pub fn qdf_nbuf_set_is_frag(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_len"]
    pub fn qdf_nbuf_set_len(buf: *mut sk_buff, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_next"]
    pub fn qdf_nbuf_set_next(this_buf: *mut sk_buff, next_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_pktlen"]
    pub fn qdf_nbuf_set_pktlen(buf: *mut sk_buff, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_protocol_eth_tye_trans"]
    pub fn qdf_nbuf_set_protocol_eth_tye_trans(nbuf: *mut sk_buff);
    pub fn qdf_nbuf_set_state(nbuf: *mut sk_buff, current_state: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_tx_ip_cksum"]
    pub fn qdf_nbuf_set_tx_ip_cksum(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_ipv4_pkt"]
    pub fn qdf_nbuf_sock_is_ipv4_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_ipv6_pkt"]
    pub fn qdf_nbuf_sock_is_ipv6_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_tcp_pkt"]
    pub fn qdf_nbuf_sock_is_tcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_udp_pkt"]
    pub fn qdf_nbuf_sock_is_udp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_valid_fullsock"]
    pub fn qdf_nbuf_sock_is_valid_fullsock(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_trim_tail"]
    pub fn qdf_nbuf_trim_tail(buf: *mut sk_buff, size: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_unlink_no_lock"]
    pub fn qdf_nbuf_unlink_no_lock(buf: *mut sk_buff, list: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_unmap"]
    pub fn qdf_nbuf_unmap(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_buf_debug_acquire_skb"]
    pub fn qdf_net_buf_debug_acquire_skb(net_buf: *mut sk_buff, func_name: *const u8, line_num: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_buf_debug_release_skb"]
    pub fn qdf_net_buf_debug_release_skb(net_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_create_dummy_if"]
    pub fn qdf_net_if_create_dummy_if(nif: *mut *mut qdf_net_if) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_destroy_dummy_if"]
    pub fn qdf_net_if_destroy_dummy_if(nif: *mut qdf_net_if);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_hold_dev"]
    pub fn qdf_net_if_hold_dev(nif: *mut qdf_net_if) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_if_release_dev"]
    pub fn qdf_net_if_release_dev(nif: *mut qdf_net_if) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_rx_bytes"]
    pub fn qdf_net_stats_add_rx_bytes(stats: *mut net_device_stats, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_rx_pkts"]
    pub fn qdf_net_stats_add_rx_pkts(stats: *mut net_device_stats, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_tx_bytes"]
    pub fn qdf_net_stats_add_tx_bytes(stats: *mut net_device_stats, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_tx_pkts"]
    pub fn qdf_net_stats_add_tx_pkts(stats: *mut net_device_stats, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_get_rx_pkts"]
    pub fn qdf_net_stats_get_rx_pkts(stats: *mut net_device_stats) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_get_tx_bytes"]
    pub fn qdf_net_stats_get_tx_bytes(stats: *mut net_device_stats) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_get_tx_pkts"]
    pub fn qdf_net_stats_get_tx_pkts(stats: *mut net_device_stats) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_inc_tx_dropped"]
    pub fn qdf_net_stats_inc_tx_dropped(stats: *mut net_device_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_netdev_get_devname"]
    pub fn qdf_netdev_get_devname(dev: *mut net_device) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_netif_napi_add"]
    pub fn qdf_netif_napi_add(netdev: *mut net_device, napi: *mut napi_struct, poll: Option<unsafe extern "C" fn(*mut napi_struct, i32) -> i32>, weight: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_netif_napi_del"]
    pub fn qdf_netif_napi_del(napi: *mut napi_struct);
    pub fn qdf_opmode_str(opmode: u32) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_alloc_frag"]
    pub fn qdf_page_pool_alloc_frag(pp: *mut page_pool, offset: *mut u32, size: u64) -> *mut page;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_create"]
    pub fn qdf_page_pool_create(osdev: *mut __qdf_device, pool_size: u64, pp_page_size: u64, dir: u32) -> *mut page_pool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_destroy"]
    pub fn qdf_page_pool_destroy(pp: *mut page_pool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_put_page"]
    pub fn qdf_page_pool_put_page(pp: *mut page_pool, page: *mut page, direct_recycle: bool);
    pub fn qdf_periodic_work_start(pwork: *mut qdf_periodic_work, msec: u32) -> bool;
    pub fn qdf_periodic_work_stop_async(pwork: *mut qdf_periodic_work) -> bool;
    pub fn qdf_periodic_work_stop_sync(pwork: *mut qdf_periodic_work) -> bool;
    pub fn qdf_pm_system_wakeup();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_queue_work"]
    pub fn qdf_queue_work(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_rcu_read_lock_bh"]
    pub fn qdf_rcu_read_lock_bh();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_rcu_read_unlock_bh"]
    pub fn qdf_rcu_read_unlock_bh();
    pub fn qdf_reg_qmi_indication(cb_ctx: *mut core::ffi::c_void, qmi_ind_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> u32;
    pub fn qdf_register_atomic_notifier_chain(head: *mut atomic_notifier_head, qnb: *mut qdf_notif_block) -> u32;
    pub fn qdf_runtime_lock_deinit(lock: *mut qdf_runtime_lock);
    pub fn qdf_runtime_pm_allow_suspend(lock: *mut qdf_runtime_lock) -> u32;
    pub fn qdf_runtime_pm_prevent_suspend(lock: *mut qdf_runtime_lock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_sched_clock"]
    pub fn qdf_sched_clock() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_sched_work"]
    pub fn qdf_sched_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_set_dma_coherent_mask"]
    pub fn qdf_set_dma_coherent_mask(dev: *mut device, addr_bits: u8) -> i32;
    pub fn qdf_set_user_nice(thread: *mut task_struct, nice: i64);
    pub fn qdf_set_wake_up_idle(idle: bool);
    pub fn qdf_sleep(ms_interval: u32);
    pub fn qdf_sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_lock"]
    pub fn qdf_spin_lock(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_lock_bh"]
    pub fn qdf_spin_lock_bh(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_lock_irqsave"]
    pub fn qdf_spin_lock_irqsave(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_unlock"]
    pub fn qdf_spin_unlock(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_unlock_bh"]
    pub fn qdf_spin_unlock_bh(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_unlock_irqrestore"]
    pub fn qdf_spin_unlock_irqrestore(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_acquire(lock: *mut qdf_spinlock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spinlock_create"]
    pub fn qdf_spinlock_create(lock: *mut qdf_spinlock, func: *const u8, line: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_spinlock_destroy"]
    pub fn qdf_spinlock_destroy(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_release(lock: *mut qdf_spinlock) -> u32;
    pub fn qdf_ssr_driver_dump_register_region(region_name: *mut u8, region_buffer: *mut core::ffi::c_void, region_size: u64) -> u32;
    pub fn qdf_ssr_driver_dump_unregister_region(region_name: *mut u8) -> u32;
    pub fn qdf_status_from_os_return(rc: i32) -> u32;
    pub fn qdf_status_to_os_return(status: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_cmp"]
    pub fn qdf_str_cmp(str1: *const u8, str2: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_eq"]
    pub fn qdf_str_eq(left: *const u8, right: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_lcopy"]
    pub fn qdf_str_lcopy(dest: *mut u8, src: *const u8, dest_size: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_len"]
    pub fn qdf_str_len(str: *const u8) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_ncmp"]
    pub fn qdf_str_ncmp(str1: *const u8, str2: *const u8, limit: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_system_msecs_to_ticks"]
    pub fn qdf_system_msecs_to_ticks(msecs: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_system_ticks"]
    pub fn qdf_system_ticks() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_system_time_after"]
    pub fn qdf_system_time_after(a: u64, b: u64) -> bool;
    pub fn qdf_thread_cpumap_print_to_pagebuf(list: bool, new_mask_str: *mut u8, new_mask: *mut cpumask);
    pub fn qdf_thread_set_cpus_allowed_mask(thread: *mut task_struct, new_mask: *mut cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_time_ms_to_ktime"]
    pub fn qdf_time_ms_to_ktime(ms: u64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_time_ns_to_ktime"]
    pub fn qdf_time_ns_to_ktime(ns: u64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_time_sched_clock"]
    pub fn qdf_time_sched_clock() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_free"]
    pub fn qdf_timer_free(timer: *mut __qdf_timer_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_init"]
    pub fn qdf_timer_init(hdl: *mut core::ffi::c_void, timer: *mut __qdf_timer_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, r#type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_mod"]
    pub fn qdf_timer_mod(timer: *mut __qdf_timer_t, msec: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_start"]
    pub fn qdf_timer_start(timer: *mut __qdf_timer_t, msec: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_stop"]
    pub fn qdf_timer_stop(timer: *mut __qdf_timer_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_timer_sync_cancel"]
    pub fn qdf_timer_sync_cancel(timer: *mut __qdf_timer_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_topology_physical_package_id"]
    pub fn qdf_topology_physical_package_id(cpu: u32) -> i32;
    pub fn qdf_trace_dp_packet(nbuf: *mut sk_buff, dir: u32, tso_desc: *mut qdf_tso_seg_elem_t, enq_time: u64, status: u8);
    pub fn qdf_trace_hex_dump(module: u32, level: u32, data: *mut core::ffi::c_void, buf_len: i32);
    pub fn qdf_trace_msg(module: u32, level: u32, str_format: *const u8, ...);
    pub fn qdf_unregister_atomic_notifier_chain(head: *mut atomic_notifier_head, qnb: *mut qdf_notif_block) -> u32;
    pub fn qdf_wait_for_event_completion(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wait_single_event(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wake_lock_timeout_acquire(lock: *mut qdf_wake_lock, msec: u32) -> u32;
    pub fn qdf_wake_up_process(thread: *mut task_struct) -> i32;
    pub fn qdf_walt_get_cpus_taken() -> cpumask;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_walt_get_cpus_taken_supported"]
    pub fn qdf_walt_get_cpus_taken_supported() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qdf_zero_macaddr"]
    pub fn qdf_zero_macaddr(mac_addr: *mut qdf_mac_addr);
    pub fn register_netevent_notifier(nb: *mut notifier_block) -> i32;
    pub fn remove_proc_entry(arg0: *const u8, arg1: *mut proc_dir_entry);
    pub fn rtnl_trylock() -> i32;
    pub fn rtnl_unlock();
    pub fn schedule();
    pub fn scheduler_post_message_debug(src_id: u32, dest_id: u32, que_id: u32, msg: *mut scheduler_msg, line: i32, func: *const u8) -> u32;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn synchronize_rcu();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_target_if_cp_stats_get_rx_ops"]
    pub fn target_if_cp_stats_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_cp_stats_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_target_if_cp_stats_get_tx_ops"]
    pub fn target_if_cp_stats_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_cp_stats_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_target_if_dcs_get_rx_ops"]
    pub fn target_if_dcs_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_target_if_dcs_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_target_if_dcs_get_tx_ops"]
    pub fn target_if_dcs_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_target_if_dcs_tx_ops;
    pub fn target_if_get_psoc_from_scn_hdl(scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_target_if_is_vdev_valid"]
    pub fn target_if_is_vdev_valid(vdev_id: u8) -> bool;
    pub fn target_if_ll_sap_continue_csa_after_tsf_rsp(psoc: *mut wlan_objmgr_psoc, twt_params: *mut twt_session_stats_info) -> u32;
    pub fn target_if_ll_sap_is_twt_event_type_query_rsp(psoc: *mut wlan_objmgr_psoc, evt_buf: *mut u8, params: *mut twt_session_stats_event_param, twt_params: *mut twt_session_stats_info) -> bool;
    pub fn target_if_vdev_mgr_wmi_handle_get(vdev: *mut wlan_objmgr_vdev) -> *mut wmi_unified;
    pub fn tgt_vdev_mgr_peer_delete_all_send(vdev: *mut wlan_objmgr_vdev, param: *mut peer_delete_all_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_acquire"]
    pub fn twt_lock_acquire(twt_lock: *mut qdf_lock_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_create"]
    pub fn twt_lock_create(twt_lock: *mut qdf_lock_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_destroy"]
    pub fn twt_lock_destroy(twt_lock: *mut qdf_lock_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_release"]
    pub fn twt_lock_release(twt_lock: *mut qdf_lock_s);
    pub fn ucfg_cm_get_connected_band(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_is_fw_wdi_activated"]
    pub fn ucfg_ipa_is_fw_wdi_activated(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_reg_rps_enable_cb"]
    pub fn ucfg_ipa_reg_rps_enable_cb(pdev: *mut wlan_objmgr_pdev, cb: Option<unsafe extern "C" fn(u8, bool)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_set_perf_level"]
    pub fn ucfg_ipa_set_perf_level(pdev: *mut wlan_objmgr_pdev, tx_packets: u64, rx_packets: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_uc_stat_query"]
    pub fn ucfg_ipa_uc_stat_query(pdev: *mut wlan_objmgr_pdev, ipa_tx_diff: *mut u32, ipa_rx_diff: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_uc_stat_request"]
    pub fn ucfg_ipa_uc_stat_request(pdev: *mut wlan_objmgr_pdev, reason: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_update_tx_stats"]
    pub fn ucfg_ipa_update_tx_stats(pdev: *mut wlan_objmgr_pdev, sta_tx: u64, ap_tx: u64);
    pub fn ucfg_mlme_get_fine_time_meas_cap(psoc: *mut wlan_objmgr_psoc, fine_time_meas_cap: *mut u32) -> u32;
    pub fn ucfg_mlme_get_roam_disable_config(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_mlme_is_flexible_twt_enabled"]
    pub fn ucfg_mlme_is_flexible_twt_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_ucfg_mlme_set_twt_command_in_progress"]
    pub fn ucfg_mlme_set_twt_command_in_progress(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8, cmd: u32) -> u32;
    pub fn ucfg_tdls_notify_connect_failure(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_tdls_teardown_links(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn unregister_netevent_notifier(nb: *mut notifier_block) -> i32;
    pub fn vscnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn wbuff_buff_put(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wiphy_dev"]
    pub fn wiphy_dev(wiphy: *mut wiphy) -> *mut device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wiphy_priv"]
    pub fn wiphy_priv(wiphy: *mut wiphy) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg80211_nla_parse"]
    pub fn wlan_cfg80211_nla_parse(tb: *mut *mut nlattr, maxtype: i32, head: *const nlattr, len: i32, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg80211_nla_parse_nested"]
    pub fn wlan_cfg80211_nla_parse_nested(tb: *mut *mut nlattr, maxtype: i32, nla: *const nlattr, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg80211_nla_put_u64"]
    pub fn wlan_cfg80211_nla_put_u64(skb: *mut sk_buff, attrtype: i32, value: u64) -> i32;
    pub fn wlan_cfg_get_intr_idx_from_rx_ring_id(rx_ring_id: u8) -> i32;
    pub fn wlan_cfg_get_prealloc_cfg(ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, cfg: *mut wlan_dp_prealloc_cfg);
    pub fn wlan_cfg_get_rx_pp_cfg(ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, rx_pp_enabled: *mut bool, rx_buf_size: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg_get_tx_pp_cfg"]
    pub fn wlan_cfg_get_tx_pp_cfg(ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, tx_pp_enabled: *mut bool);
    pub fn wlan_cfg_is_lapb_enabled(cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool;
    pub fn wlan_cfg_is_rx_hash_enabled(cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool;
    pub fn wlan_cfg_is_swlm_enabled(cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool;
    pub fn wlan_cm_host_roam_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_is_vdev_active(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_connected(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_ctx_get_from_pdev"]
    pub fn wlan_cp_stats_ctx_get_from_pdev(pdev: *mut wlan_objmgr_pdev) -> *mut cp_stats_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_ctx_get_from_peer"]
    pub fn wlan_cp_stats_ctx_get_from_peer(peer: *mut wlan_objmgr_peer) -> *mut cp_stats_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_ctx_get_from_vdev"]
    pub fn wlan_cp_stats_ctx_get_from_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut cp_stats_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_comp_id"]
    pub fn wlan_cp_stats_get_comp_id(comp_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_pdev_stats_obj"]
    pub fn wlan_cp_stats_get_pdev_stats_obj(pdev: *mut wlan_objmgr_pdev) -> *mut pdev_cp_stats;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_peer_stats_obj"]
    pub fn wlan_cp_stats_get_peer_stats_obj(peer: *mut wlan_objmgr_peer) -> *mut peer_cp_stats;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_psoc_stats_obj"]
    pub fn wlan_cp_stats_get_psoc_stats_obj(psoc: *mut wlan_objmgr_psoc) -> *mut psoc_cp_stats;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_vdev_stats_obj"]
    pub fn wlan_cp_stats_get_vdev_stats_obj(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_cp_stats;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_pdev_obj_lock"]
    pub fn wlan_cp_stats_pdev_obj_lock(pdev: *mut pdev_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_pdev_obj_unlock"]
    pub fn wlan_cp_stats_pdev_obj_unlock(pdev: *mut pdev_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_peer_obj_lock"]
    pub fn wlan_cp_stats_peer_obj_lock(peer: *mut peer_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_peer_obj_unlock"]
    pub fn wlan_cp_stats_peer_obj_unlock(peer: *mut peer_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_psoc_obj_lock"]
    pub fn wlan_cp_stats_psoc_obj_lock(psoc: *mut psoc_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_psoc_obj_unlock"]
    pub fn wlan_cp_stats_psoc_obj_unlock(psoc: *mut psoc_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_vdev_obj_lock"]
    pub fn wlan_cp_stats_vdev_obj_lock(vdev: *mut vdev_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_vdev_obj_unlock"]
    pub fn wlan_cp_stats_vdev_obj_unlock(vdev: *mut vdev_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dcs_pdev_obj_lock"]
    pub fn wlan_dcs_pdev_obj_lock(dcs_pdev: *mut dcs_pdev_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dcs_pdev_obj_unlock"]
    pub fn wlan_dcs_pdev_obj_unlock(dcs_pdev: *mut dcs_pdev_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_cfg_is_rx_fisa_enabled"]
    pub fn wlan_dp_cfg_is_rx_fisa_enabled(dp_cfg: *mut wlan_dp_psoc_cfg) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_cfg_is_rx_fisa_lru_del_enabled"]
    pub fn wlan_dp_cfg_is_rx_fisa_lru_del_enabled(dp_cfg: *mut wlan_dp_psoc_cfg) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_cfg_is_stc_enabled"]
    pub fn wlan_dp_cfg_is_stc_enabled(dp_cfg: *mut wlan_dp_psoc_cfg) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_check_is_ring_ipa_rx"]
    pub fn wlan_dp_check_is_ring_ipa_rx(soc: *mut cdp_soc_t, ring_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_fb_enabled"]
    pub fn wlan_dp_fb_enabled(dp_ctx: *mut wlan_dp_psoc_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_fisa_get_flow_tuple_hash"]
    pub fn wlan_dp_fisa_get_flow_tuple_hash(sw_ft_entry: *mut dp_fisa_rx_sw_ft) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_get_flow_hash"]
    pub fn wlan_dp_get_flow_hash(dp_ctx: *mut wlan_dp_psoc_context, flow_tuple: *mut flow_info) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_indicate_rx_flow_add"]
    pub fn wlan_dp_indicate_rx_flow_add(dp_ctx: *mut wlan_dp_psoc_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_ip_proto_to_stc_proto"]
    pub fn wlan_dp_ip_proto_to_stc_proto(ip_proto: u16) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_link_check_cdp_vdev"]
    pub fn wlan_dp_link_check_cdp_vdev(dp_link: *mut wlan_dp_link, cdp_vdev: *mut cdp_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_ml_mon_supported"]
    pub fn wlan_dp_ml_mon_supported() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_pkt_add_timestamp"]
    pub fn wlan_dp_pkt_add_timestamp(dp_intf: *mut wlan_dp_intf, index: u32, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_resource_mgr_detect_tput_level_increase"]
    pub fn wlan_dp_resource_mgr_detect_tput_level_increase(rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, vote_node: *mut wlan_dp_resource_vote_node, prev_tput: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_resource_mgr_max_of_two_vote_nodes"]
    pub fn wlan_dp_resource_mgr_max_of_two_vote_nodes(node1: *mut wlan_dp_resource_vote_node, node2: *mut wlan_dp_resource_vote_node) -> *mut wlan_dp_resource_vote_node;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_rx_is_latency_sensitive_reo_enabled"]
    pub fn wlan_dp_rx_is_latency_sensitive_reo_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_check_n_track_rx_flow_features"]
    pub fn wlan_dp_stc_check_n_track_rx_flow_features(dp_ctx: *mut wlan_dp_psoc_context, nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_check_n_track_tx_flow_features"]
    pub fn wlan_dp_stc_check_n_track_tx_flow_features(dp_ctx: *mut wlan_dp_psoc_context, nbuf: *mut sk_buff, flow_track_enabled: u32, flow_id: u16, vdev_id: u8, peer_id: u16, metadata: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_dec_traffic_type"]
    pub fn wlan_dp_stc_dec_traffic_type(peer_tc: *mut wlan_dp_stc_peer_traffic_context, traffic_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_inc_traffic_type"]
    pub fn wlan_dp_stc_inc_traffic_type(peer_tc: *mut wlan_dp_stc_peer_traffic_context, traffic_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_mark_ping_ts"]
    pub fn wlan_dp_stc_mark_ping_ts(dp_ctx: *mut wlan_dp_psoc_context, peer_id: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_populate_flow_tuple"]
    pub fn wlan_dp_stc_populate_flow_tuple(flow_tuple: *mut flow_info, flow_tuple_info: *mut cdp_rx_flow_tuple_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_rx_flow_retire_ind"]
    pub fn wlan_dp_stc_rx_flow_retire_ind(dp_ctx: *mut wlan_dp_psoc_context, classified: u8, c_flow_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_tx_flow_retire_ind"]
    pub fn wlan_dp_stc_tx_flow_retire_ind(dp_ctx: *mut wlan_dp_psoc_context, classified: u8, c_flow_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_get_nan_config"]
    pub fn wlan_get_nan_config(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_get_opmode_from_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_get_pdev_id_from_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_get_vdev_coap_obj"]
    pub fn wlan_get_vdev_coap_obj(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_coap_comp_priv;
    pub fn wlan_get_vdev_status(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_handle_emlsr_sta_concurrency(psoc: *mut wlan_objmgr_psoc, conc_con_coming_up: bool, emlsr_sta_coming_up: bool);
    pub fn wlan_hdd_validate_modules_state(hdd_ctx: *mut hdd_context) -> bool;
    pub fn wlan_ll_sap_set_cur_freq_unused_cu(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, unused_cu: u32) -> u32;
    pub fn wlan_mlme_clear_peer_private_object_data(peer: *mut wlan_objmgr_peer) -> u32;
    pub fn wlan_mlme_get_ap_policy(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_mlme_get_indoor_support_for_nan(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_sap_max_peers(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    pub fn wlan_mlme_get_srd_master_mode_for_vdev(psoc: *mut wlan_objmgr_psoc, vdev_opmode: u32, value: *mut bool) -> u32;
    pub fn wlan_mlme_is_aux_emlsr_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_stats_get_periodic_display_time(psoc: *mut wlan_objmgr_psoc, periodic_display_time: *mut u32) -> u32;
    pub fn wlan_mlme_update_sr_data(vdev: *mut wlan_objmgr_vdev, val: *mut i32, srg_pd_threshold: i32, non_srg_pd_threshold: i32, is_sr_enable: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_mlo_mgr_register_link_switch_notifier"]
    pub fn wlan_mlo_mgr_register_link_switch_notifier(comp_id: u32, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_link_switch_req, u32) -> u32>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_mlo_mgr_unregister_link_switch_notifier"]
    pub fn wlan_mlo_mgr_unregister_link_switch_notifier(comp_id: u32) -> u32;
    pub fn wlan_objmgr_get_pdev_by_id(psoc: *mut wlan_objmgr_psoc, id: u8, dbg_id: u32) -> *mut wlan_objmgr_pdev;
    pub fn wlan_objmgr_get_peer(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, macaddr: *const u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_peer_by_mac(psoc: *mut wlan_objmgr_psoc, macaddr: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_psoc_by_id(psoc_id: u8, dbg_id: u32) -> *mut wlan_objmgr_psoc;
    pub fn wlan_objmgr_get_vdev_by_id_from_pdev(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_id_from_psoc(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc: *mut wlan_objmgr_psoc, opmode: u32, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_iterate_obj_list(psoc: *mut wlan_objmgr_psoc, obj_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, lock_free_op: u8, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_attach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_detach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_pdev_get_comp_private_obj(pdev: *mut wlan_objmgr_pdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_pdev_get_first_vdev(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_objmgr_pdev_get_pdev_id"]
    pub fn wlan_objmgr_pdev_get_pdev_id(pdev: *mut wlan_objmgr_pdev) -> u8;
    pub fn wlan_objmgr_pdev_iterate_obj_list(pdev: *mut wlan_objmgr_pdev, obj_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, lock_free_op: u8, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_release_ref(pdev: *mut wlan_objmgr_pdev, id: u32);
    pub fn wlan_objmgr_peer_component_obj_attach(peer: *mut wlan_objmgr_peer, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_peer_component_obj_detach(peer: *mut wlan_objmgr_peer, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_peer_get_comp_private_obj(peer: *mut wlan_objmgr_peer, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_peer_get_ref(peer: *mut wlan_objmgr_peer, id: u32);
    pub fn wlan_objmgr_peer_obj_delete(peer: *mut wlan_objmgr_peer) -> u32;
    pub fn wlan_objmgr_peer_release_ref(peer: *mut wlan_objmgr_peer, id: u32);
    pub fn wlan_objmgr_psoc_component_obj_attach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_psoc_component_obj_detach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_psoc_get_comp_private_obj(psoc: *mut wlan_objmgr_psoc, id: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_objmgr_psoc_get_dev_type"]
    pub fn wlan_objmgr_psoc_get_dev_type(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_objmgr_psoc_release_ref(psoc: *mut wlan_objmgr_psoc, id: u32);
    pub fn wlan_objmgr_psoc_try_get_ref(psoc: *mut wlan_objmgr_psoc, id: u32) -> u32;
    pub fn wlan_objmgr_register_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_peer_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_peer_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_peer_phymode_change_notify_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_peer_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_peer_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_peer_phymode_change_notify_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_attach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_detach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_find_peer_by_mac(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_vdev_get_comp_private_obj(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_vdev_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_release_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_try_get_bsspeer(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_vdev_try_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32) -> u32;
    pub fn wlan_p2p_abort_scan(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_get_ospriv"]
    pub fn wlan_pdev_get_ospriv(pdev: *mut wlan_objmgr_pdev) -> *mut pdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_get_peer_count"]
    pub fn wlan_pdev_get_peer_count(pdev: *mut wlan_objmgr_pdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_get_psoc"]
    pub fn wlan_pdev_get_psoc(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_obj_lock"]
    pub fn wlan_pdev_obj_lock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_obj_unlock"]
    pub fn wlan_pdev_obj_unlock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_macaddr"]
    pub fn wlan_peer_get_macaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    pub fn wlan_peer_get_next_active_peer_of_vdev(vdev: *mut wlan_objmgr_vdev, peer_list: *mut qdf_list_s, peer: *mut wlan_objmgr_peer, dbg_id: u32) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_peer_type"]
    pub fn wlan_peer_get_peer_type(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_phymode"]
    pub fn wlan_peer_get_phymode(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_vdev"]
    pub fn wlan_peer_get_vdev(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_obj_lock"]
    pub fn wlan_peer_obj_lock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_obj_unlock"]
    pub fn wlan_peer_obj_unlock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_pkt_capture_register_callbacks"]
    pub fn wlan_pkt_capture_register_callbacks(vdev: *mut wlan_objmgr_vdev, mon_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>, context: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_coex_obj_fl"]
    pub fn wlan_psoc_get_coex_obj_fl(psoc: *mut wlan_objmgr_psoc, func: *const u8, line: u32) -> *mut coex_psoc_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_dbam_rx_ops"]
    pub fn wlan_psoc_get_dbam_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_dbam_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_dbam_tx_ops"]
    pub fn wlan_psoc_get_dbam_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_dbam_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_dp_handle"]
    pub fn wlan_psoc_get_dp_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_lmac_if_rxops"]
    pub fn wlan_psoc_get_lmac_if_rxops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_lmac_if_txops"]
    pub fn wlan_psoc_get_lmac_if_txops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_qdf_dev"]
    pub fn wlan_psoc_get_qdf_dev(psoc: *mut wlan_objmgr_psoc) -> *mut __qdf_device;
    pub fn wlan_reg_freq_to_band(freq: u32) -> u32;
    pub fn wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u16, bw: u32, bonded_chan_ptr_ptr: *mut *const bonded_channel_freq, in_6g_pwr_mode: i32, input_puncture_bitmap: u16) -> u32;
    pub fn wlan_reg_get_6g_ap_master_chan_list(pdev: *mut wlan_objmgr_pdev, ap_pwr_type: u32, chan_list: *mut regulatory_channel) -> u32;
    pub fn wlan_reg_get_bonded_chan_entry(freq: u32, chwidth: u32, cen320_freq: u32) -> *const bonded_channel_freq;
    pub fn wlan_reg_get_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_is_24ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_6ghz_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_dfs_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_etsi_srd_chan_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_freq_enabled(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_freq_indoor(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_passive_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_same_band_freqs(freq1: u32, freq2: u32) -> bool;
    pub fn wlan_serialization_remove_cmd(cmd_info: *mut wlan_serialization_queued_cmd_info);
    pub fn wlan_serialization_request(cmd: *mut wlan_serialization_command) -> u32;
    pub fn wlan_tdls_update_rx_pkt_cnt(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr, dest_mac_addr: *mut qdf_mac_addr);
    pub fn wlan_tdls_update_tx_pkt_cnt(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr);
    pub fn wlan_util_is_vdev_in_cac_wait(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> bool;
    pub fn wlan_util_stats_get_rssi(db2dbm_enabled: bool, bcn_snr: i32, dat_snr: i32, rssi: *mut i8);
    pub fn wlan_vdev_get_active_channel(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_get_bss_peer_mac(vdev: *mut wlan_objmgr_vdev, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_bsspeer"]
    pub fn wlan_vdev_get_bsspeer(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_id"]
    pub fn wlan_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_ospriv"]
    pub fn wlan_vdev_get_ospriv(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_pdev"]
    pub fn wlan_vdev_get_pdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_peer_count"]
    pub fn wlan_vdev_get_peer_count(vdev: *mut wlan_objmgr_vdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_psoc"]
    pub fn wlan_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_selfpeer"]
    pub fn wlan_vdev_get_selfpeer(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_peer;
    pub fn wlan_vdev_is_up(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mgr_get_param_bssid(vdev: *mut wlan_objmgr_vdev, bssid: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_feat_ext2_cap_get"]
    pub fn wlan_vdev_mlme_feat_ext2_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_bss_chan"]
    pub fn wlan_vdev_mlme_get_bss_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_des_chan"]
    pub fn wlan_vdev_mlme_get_des_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_ext_hdl(vdev: *mut wlan_objmgr_vdev) -> *mut mlme_legacy_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_he_spr_enabled"]
    pub fn wlan_vdev_mlme_get_he_spr_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_macaddr"]
    pub fn wlan_vdev_mlme_get_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_non_srg_pd_offset"]
    pub fn wlan_vdev_mlme_get_non_srg_pd_offset(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_opmode"]
    pub fn wlan_vdev_mlme_get_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_sr_ctrl"]
    pub fn wlan_vdev_mlme_get_sr_ctrl(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_srg_bss_color_bit_map"]
    pub fn wlan_vdev_mlme_get_srg_bss_color_bit_map(vdev: *mut wlan_objmgr_vdev, srg_bss_color: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_srg_partial_bssid_bit_map"]
    pub fn wlan_vdev_mlme_get_srg_partial_bssid_bit_map(vdev: *mut wlan_objmgr_vdev, srg_partial_bssid: *mut u64);
    pub fn wlan_vdev_mlme_is_active(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_is_sr_disable_due_conc"]
    pub fn wlan_vdev_mlme_is_sr_disable_due_conc(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_is_sr_prohibit_en"]
    pub fn wlan_vdev_mlme_is_sr_prohibit_en(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_he_spr_enabled"]
    pub fn wlan_vdev_mlme_set_he_spr_enabled(vdev: *mut wlan_objmgr_vdev, enable_he_spr: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_non_srg_pd_offset"]
    pub fn wlan_vdev_mlme_set_non_srg_pd_offset(vdev: *mut wlan_objmgr_vdev, non_srg_pd_max_offset: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_sr_ctrl"]
    pub fn wlan_vdev_mlme_set_sr_ctrl(vdev: *mut wlan_objmgr_vdev, sr_ctrl: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_sr_disable_due_conc"]
    pub fn wlan_vdev_mlme_set_sr_disable_due_conc(vdev: *mut wlan_objmgr_vdev, he_spr_disabled_due_conc: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_sr_prohibit_en"]
    pub fn wlan_vdev_mlme_set_sr_prohibit_en(vdev: *mut wlan_objmgr_vdev, sr_prohibit_enabled: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_obj_lock"]
    pub fn wlan_vdev_obj_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_obj_unlock"]
    pub fn wlan_vdev_obj_unlock(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_vdev_peer_list_peek_active_head(vdev: *mut wlan_objmgr_vdev, peer_list: *mut qdf_list_s, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wma_fw_to_host_phymode(phymode: u32) -> u32;
    pub fn wmi_buf_alloc_fl(wmi_handle: *mut wmi_unified, len: u32, func: *const u8, line: u32) -> *mut sk_buff;
    pub fn wmi_buf_free(net_buf: *mut sk_buff);
    pub fn wmi_extract_big_data_stats_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, stats_param: *mut big_data_stats_event) -> u32;
    pub fn wmi_extract_cca_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, stats: *mut wmi_host_congestion_stats) -> u32;
    pub fn wmi_extract_dbam_config_response(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, resp: *mut coex_dbam_config_resp) -> u32;
    pub fn wmi_extract_dcs_awgn_info(wmi_hdl: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, awgn_info: *mut wlan_host_dcs_awgn_info) -> u32;
    pub fn wmi_extract_dcs_im_tgt_stats(wmi_hdl: *mut core::ffi::c_void, evt_buf: *mut core::ffi::c_void, wlan_stat: *mut wlan_host_dcs_im_tgt_stats) -> u32;
    pub fn wmi_extract_dcs_interference_type(wmi_hdl: *mut core::ffi::c_void, evt_buf: *mut core::ffi::c_void, param: *mut wlan_host_dcs_interference_param) -> u32;
    pub fn wmi_extract_interop_issues_ap_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut wlan_interop_issues_ap_event) -> u32;
    pub fn wmi_extract_mib_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, mib_stats: *mut mib_stats_metrics) -> u32;
    pub fn wmi_extract_nan_event_rsp(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, nan_evt_params: *mut nan_event_params, nan_msg_buf: *mut *mut u8, nan_config: u32) -> u32;
    pub fn wmi_extract_nan_msg(wmi_handle: *mut wmi_unified, data: *mut u8, msg: *mut nan_dump_msg) -> u32;
    pub fn wmi_extract_ndp_confirm(wmi_handle: *mut wmi_unified, data: *mut u8, ev: *mut nan_datapath_confirm_event) -> u32;
    pub fn wmi_extract_ndp_end_ind(wmi_handle: *mut wmi_unified, data: *mut u8, ind: *mut *mut nan_datapath_end_indication_event) -> u32;
    pub fn wmi_extract_ndp_end_rsp(wmi_handle: *mut wmi_unified, data: *mut u8, rsp: *mut nan_datapath_end_rsp_event) -> u32;
    pub fn wmi_extract_ndp_host_event(wmi_handle: *mut wmi_unified, data: *mut u8, evt: *mut nan_datapath_host_event) -> u32;
    pub fn wmi_extract_ndp_ind(wmi_handle: *mut wmi_unified, data: *mut u8, ind: *mut nan_datapath_indication_event) -> u32;
    pub fn wmi_extract_ndp_initiator_rsp(wmi_handle: *mut wmi_unified, data: *mut u8, rsp: *mut nan_datapath_initiator_rsp) -> u32;
    pub fn wmi_extract_ndp_responder_rsp(wmi_handle: *mut wmi_unified, data: *mut u8, rsp: *mut nan_datapath_responder_rsp) -> u32;
    pub fn wmi_extract_ndp_sch_update(wmi_handle: *mut wmi_unified, data: *mut u8, ind: *mut nan_datapath_sch_update_event) -> u32;
    pub fn wmi_extract_pdev_ext_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, pdev_ext_stats: *mut wmi_host_pdev_ext_stats) -> u32;
    pub fn wmi_extract_pdev_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, pdev_stats: *mut wmi_host_pdev_stats) -> u32;
    pub fn wmi_extract_peer_adv_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, peer_adv_stats: *mut wmi_host_peer_adv_stats) -> u32;
    pub fn wmi_extract_peer_extd_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, peer_extd_stats: *mut wmi_host_peer_extd_stats) -> u32;
    pub fn wmi_extract_peer_rx_pkt_per_mcs(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, peer_stats_info: *mut wmi_host_peer_stats_info) -> u32;
    pub fn wmi_extract_peer_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, peer_stats: *mut wmi_host_peer_stats) -> u32;
    pub fn wmi_extract_peer_stats_info(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, peer_stats_info: *mut wmi_host_peer_stats_info) -> u32;
    pub fn wmi_extract_peer_stats_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, stats_param: *mut wmi_host_stats_event) -> u32;
    pub fn wmi_extract_peer_tx_pkt_per_mcs(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, peer_stats_info: *mut wmi_host_peer_stats_info) -> u32;
    pub fn wmi_extract_per_chain_rssi_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, rssi_stats: *mut wmi_host_per_chain_rssi_stats) -> u32;
    pub fn wmi_extract_pmf_bcn_protect_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, bcn_stats: *mut wmi_host_pmf_bcn_protect_stats) -> u32;
    pub fn wmi_extract_recv_bcn_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, recv_bcn_stats: *mut wmi_host_recv_bcn_stats) -> u32;
    pub fn wmi_extract_stats_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, stats_param: *mut wmi_host_stats_event) -> u32;
    pub fn wmi_extract_twt_ack_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_ack_complete_event_param) -> u32;
    pub fn wmi_extract_twt_add_dialog_comp_additional_params(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, evt_buf_len: u32, idx: u32, additional_params: *mut twt_add_dialog_additional_params) -> u32;
    pub fn wmi_extract_twt_add_dialog_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_add_dialog_complete_event_param) -> u32;
    pub fn wmi_extract_twt_del_dialog_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_del_dialog_complete_event_param) -> u32;
    pub fn wmi_extract_twt_disable_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_disable_complete_event_param) -> u32;
    pub fn wmi_extract_twt_enable_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_enable_complete_event_param) -> u32;
    pub fn wmi_extract_twt_notify_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_notify_event_param) -> u32;
    pub fn wmi_extract_twt_nudge_dialog_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_nudge_dialog_complete_event_param) -> u32;
    pub fn wmi_extract_twt_pause_dialog_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_pause_dialog_complete_event_param) -> u32;
    pub fn wmi_extract_twt_resume_dialog_comp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_resume_dialog_complete_event_param) -> u32;
    pub fn wmi_extract_twt_session_stats_data(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_session_stats_event_param, session: *mut twt_session_stats_info, idx: u32) -> u32;
    pub fn wmi_extract_twt_session_stats_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_session_stats_event_param) -> u32;
    pub fn wmi_extract_vdev_prb_fils_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, vdev_prb_fils_stats: *mut wmi_host_vdev_prb_fils_stats) -> u32;
    pub fn wmi_extract_vdev_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, index: u32, vdev_stats: *mut wmi_host_vdev_stats) -> u32;
    pub fn wmi_mtrace(message_id: u32, vdev_id: u16, data: u32);
    pub fn wmi_send_dcs_pdev_param(wmi_handle: *mut wmi_unified, pdev_idx: u32, is_host_pdev_id: bool, dcs_enable: u32) -> u32;
    pub fn wmi_send_dcs_vdev_param(wmi_handle: *mut wmi_unified, vdev_id: u8, dcs_enable: u32) -> u32;
    pub fn wmi_service_enabled(wmi_handle: *mut wmi_unified, service_id: u32) -> bool;
    pub fn wmi_unified_big_data_stats_request_send(wmi_handle: *mut wmi_unified, param: *mut stats_request_params) -> u32;
    pub fn wmi_unified_cmd_send_fl(wmi_handle: *mut wmi_unified, buf: *mut sk_buff, len: u32, cmd_id: u32, func: *const u8, line: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_add_keepalive_pattern_cmd"]
    pub fn wmi_unified_coap_add_keepalive_pattern_cmd(wmi_handle: *mut wmi_unified, param: *mut coap_offload_periodic_tx_param) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_add_pattern_cmd"]
    pub fn wmi_unified_coap_add_pattern_cmd(wmi_handle: *mut wmi_unified, param: *mut coap_offload_reply_param) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_cache_get"]
    pub fn wmi_unified_coap_cache_get(wmi_handle: *mut wmi_unified, vdev_id: u8, pattern_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_del_keepalive_pattern_cmd"]
    pub fn wmi_unified_coap_del_keepalive_pattern_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, pattern_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_del_pattern_cmd"]
    pub fn wmi_unified_coap_del_pattern_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, pattern_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_extract_buf_info"]
    pub fn wmi_unified_coap_extract_buf_info(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, info: *mut coap_buf_info) -> u32;
    pub fn wmi_unified_extract_cp_stats_more_pending(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, more_flag: *mut u32) -> u32;
    pub fn wmi_unified_extract_infra_cp_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, evt_buf_len: u32, params: *mut infra_cp_stats_event) -> u32;
    pub fn wmi_unified_get_arp_stats_req(wmi_handle: *mut wmi_unified, req_buf: *mut get_arp_stats) -> u32;
    pub fn wmi_unified_infra_cp_stats_request_send(wmi_handle: *mut wmi_unified, param: *mut infra_cp_stats_cmd_info) -> u32;
    pub fn wmi_unified_lro_config_cmd(wmi_handle: *mut wmi_unified, wmi_lro_cmd: *mut wmi_lro_config_cmd_t) -> u32;
    pub fn wmi_unified_nan_disable_req_cmd(wmi_handle: *mut wmi_unified, nan_msg: *mut nan_disable_req) -> u32;
    pub fn wmi_unified_nan_req_cmd(wmi_handle: *mut wmi_unified, nan_msg: *mut nan_msg_params) -> u32;
    pub fn wmi_unified_ndp_end_req_cmd_send(wmi_handle: *mut wmi_unified, req: *mut nan_datapath_end_req) -> u32;
    pub fn wmi_unified_ndp_initiator_req_cmd_send(wmi_handle: *mut wmi_unified, req: *mut nan_datapath_initiator_req) -> u32;
    pub fn wmi_unified_ndp_responder_req_cmd_send(wmi_handle: *mut wmi_unified, req: *mut nan_datapath_responder_req) -> u32;
    pub fn wmi_unified_pdev_param_send(wmi_handle: *mut wmi_unified, param: *mut pdev_params, mac_id: u8) -> u32;
    pub fn wmi_unified_peer_active_traffic_map_send(wmi_handle: *mut wmi_unified, param: *mut peer_active_traffic_map_params) -> u32;
    pub fn wmi_unified_peer_stats_request_send(wmi_handle: *mut wmi_unified, param: *mut peer_stats_request_params) -> u32;
    pub fn wmi_unified_process_dhcp_ind(wmi_handle: *mut wmi_unified, ta_dhcp_ind: *mut wmi_peer_set_param_cmd_fixed_param) -> u32;
    pub fn wmi_unified_register_event_handler(wmi_handle: *mut wmi_unified, event_id: u32, handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, rx_ctx: u8) -> u32;
    pub fn wmi_unified_send_coex_config_cmd(wmi_handle: *mut wmi_unified, param: *mut coex_config_params) -> u32;
    pub fn wmi_unified_send_coex_multi_config_cmd(wmi_handle: *mut wmi_unified, param: *mut coex_multi_config) -> u32;
    pub fn wmi_unified_send_dbam_config_cmd(wmi_handle: *mut wmi_unified, param: *mut coex_dbam_config_params) -> u32;
    pub fn wmi_unified_send_opm_stats_cmd(wmi_handle: *mut wmi_unified, pdev_id: u8) -> u32;
    pub fn wmi_unified_send_self_srg_bss_color_bitmap_set_cmd(wmi_handle: *mut wmi_unified, bitmap_0: u32, bitmap_1: u32, pdev_id: u8) -> u32;
    pub fn wmi_unified_send_self_srg_partial_bssid_bitmap_set_cmd(wmi_handle: *mut wmi_unified, bitmap_0: u32, bitmap_1: u32, pdev_id: u8) -> u32;
    pub fn wmi_unified_set_arp_stats_req(wmi_handle: *mut wmi_unified, req_buf: *mut set_arp_stats) -> u32;
    pub fn wmi_unified_set_rap_ps_cmd(wmi_handle: *mut wmi_unified, rap: *mut wlan_interop_issues_ap_info) -> u32;
    pub fn wmi_unified_stats_request_send(wmi_handle: *mut wmi_unified, macaddr: *mut u8, param: *mut stats_request_params) -> u32;
    pub fn wmi_unified_terminate_all_ndps_req_cmd(wmi_handle: *mut wmi_unified, vdev_id: u32) -> u32;
    pub fn wmi_unified_twt_add_dialog_cmd(wmi_handle: *mut wmi_unified, params: *mut twt_add_dialog_param) -> u32;
    pub fn wmi_unified_twt_del_dialog_cmd(wmi_handle: *mut wmi_unified, params: *mut twt_del_dialog_param) -> u32;
    pub fn wmi_unified_twt_disable_cmd(wmi_handle: *mut wmi_unified, params: *mut twt_disable_param) -> u32;
    pub fn wmi_unified_twt_enable_cmd(wmi_handle: *mut wmi_unified, params: *mut twt_enable_param) -> u32;
    pub fn wmi_unified_twt_nudge_dialog_cmd(wmi_handle: *mut wmi_unified, params: *mut twt_nudge_dialog_cmd_param) -> u32;
    pub fn wmi_unified_twt_pause_dialog_cmd(wmi_handle: *mut wmi_unified, params: *mut twt_pause_dialog_cmd_param) -> u32;
    pub fn wmi_unified_twt_resume_dialog_cmd(wmi_handle: *mut wmi_unified, params: *mut twt_resume_dialog_cmd_param) -> u32;
    pub fn wmi_unified_unregister_event_handler(wmi_handle: *mut wmi_unified, event_id: u32) -> u32;
    pub fn wmi_unified_vdev_param_sr_prohibit_send(wmi_hdl: *mut wmi_unified, srp_param: *mut sr_prohibit_param) -> u32;
    pub fn wmi_unified_vdev_set_param_send(wmi_handle: *mut wmi_unified, param: *mut vdev_set_params) -> u32;
    // --- subsystem: power_clk (8 symbols) ---
    pub fn pm_runtime_allow(dev: *mut device);
    pub fn pm_runtime_forbid(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_get_noresume"]
    pub fn pm_runtime_get_noresume(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_mark_last_busy"]
    pub fn pm_runtime_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_put_noidle"]
    pub fn pm_runtime_put_noidle(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_set_active"]
    pub fn pm_runtime_set_active(dev: *mut device) -> i32;
    pub fn pm_runtime_set_autosuspend_delay(dev: *mut device, delay: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_use_autosuspend"]
    pub fn pm_runtime_use_autosuspend(dev: *mut device);
    // --- subsystem: qcom_ipc (8 symbols) ---
    pub fn qmi_add_lookup(qmi: *mut qmi_handle, service: u32, version: u32, instance: u32) -> i32;
    pub fn qmi_handle_init(qmi: *mut qmi_handle, max_msg_len: u64, ops: *const qmi_ops, handlers: *const qmi_msg_handler) -> i32;
    pub fn qmi_handle_release(qmi: *mut qmi_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_qmi_psoc_get_priv"]
    pub fn qmi_psoc_get_priv(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_qmi_psoc_context;
    pub fn qmi_send_request(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, txn: *mut qmi_txn, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    pub fn qmi_txn_cancel(txn: *mut qmi_txn);
    pub fn qmi_txn_init(qmi: *mut qmi_handle, txn: *mut qmi_txn, ei: *const qmi_elem_info, c_struct: *mut core::ffi::c_void) -> i32;
    pub fn qmi_txn_wait(txn: *mut qmi_txn, timeout: u64) -> i32;
    // --- subsystem: string (7 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strpbrk(arg0: *const u8, arg1: *const u8) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (10 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c5_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_1(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_2(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_3(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_4(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_5();
    pub fn __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_6();
    pub fn __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_7();
    // --- external kernel globals ---
    pub static mut __cpu_online_mask: cpumask;
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __this_module: module;
    pub static mut cpu_topology: [cpu_topology; 32];
    pub static mut jiffies: u64;
    pub static mut nr_cpu_ids: u32;
    pub static qmi_response_type_v01_ei: [qmi_elem_info; 0];
}
