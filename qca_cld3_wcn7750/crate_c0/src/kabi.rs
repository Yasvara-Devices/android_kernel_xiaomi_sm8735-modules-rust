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

// Kernel ABI Surface Summary (3029 total, 873 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 24 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 5 symbols
//   [mm        ] 3 symbols
//   [net       ] 42 symbols
//   [other     ] 2912 symbols
//   [string    ] 13 symbols
//   [sync      ] 15 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 6 symbols

extern "C" {
    // --- subsystem: driver (24 symbols) ---
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    pub fn dev_alloc_name(dev: *mut net_device, name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_dev_alloc_skb"]
    pub fn dev_alloc_skb(length: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_dev_hold"]
    pub fn dev_hold(dev: *mut net_device);
    pub fn dev_pm_qos_add_notifier(dev: *mut device, notifier: *mut notifier_block, r#type: u32) -> i32;
    pub fn dev_pm_qos_add_request(dev: *mut device, req: *mut dev_pm_qos_request, r#type: u32, value: i32) -> i32;
    pub fn dev_pm_qos_remove_notifier(dev: *mut device, notifier: *mut notifier_block, r#type: u32) -> i32;
    pub fn dev_pm_qos_remove_request(req: *mut dev_pm_qos_request) -> i32;
    pub fn dev_pm_qos_update_request(req: *mut dev_pm_qos_request, new_value: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_dev_put"]
    pub fn dev_put(dev: *mut net_device);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_create_file(device: *mut device, entry: *const device_attribute) -> i32;
    pub fn device_destroy(cls: *const class, devt: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_device_mode_to_string"]
    pub fn device_mode_to_string(idx: u32) -> *const u8;
    pub fn device_remove_file(dev: *mut device, attr: *const device_attribute);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sysfs_remove_file"]
    pub fn sysfs_remove_file(kobj: *mut kobject, attr: *const attribute);
    // --- subsystem: irq_work (4 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn flush_work(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (5 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn print_hex_dump(level: *const u8, prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn vprintk(fmt: *const u8, args: __va_list) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: net (42 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___netif_tx_trylock"]
    pub fn __netif_tx_trylock(txq: *mut netdev_queue) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___netif_tx_unlock"]
    pub fn __netif_tx_unlock(txq: *mut netdev_queue);
    pub fn alloc_netdev_mqs(sizeof_priv: i32, name: *const u8, name_assign_type: u8, setup: Option<unsafe extern "C" fn(*mut net_device)>, txqs: u32, rxqs: u32) -> *mut net_device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn consume_skb(skb: *mut sk_buff);
    pub fn ether_setup(dev: *mut net_device);
    pub fn free_netdev(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netdev_get_tx_queue"]
    pub fn netdev_get_tx_queue(dev: *const net_device, index: u32) -> *mut netdev_queue;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netdev_name"]
    pub fn netdev_name(dev: *const net_device) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    pub fn netdev_update_features(dev: *mut net_device);
    pub fn netif_carrier_off(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_carrier_ok"]
    pub fn netif_carrier_ok(dev: *const net_device) -> bool;
    pub fn netif_carrier_on(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_running"]
    pub fn netif_running(dev: *const net_device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_stop_subqueue"]
    pub fn netif_stop_subqueue(dev: *mut net_device, queue_index: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_trans_update"]
    pub fn netif_trans_update(dev: *mut net_device);
    pub fn netif_tx_lock(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_tx_queue_stopped"]
    pub fn netif_tx_queue_stopped(dev_queue: *const netdev_queue) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_tx_start_all_queues"]
    pub fn netif_tx_start_all_queues(dev: *mut net_device);
    pub fn netif_tx_stop_all_queues(dev: *mut net_device);
    pub fn netif_tx_unlock(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_tx_wake_all_queues"]
    pub fn netif_tx_wake_all_queues(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netif_wake_subqueue"]
    pub fn netif_wake_subqueue(dev: *mut net_device, queue_index: u16);
    pub fn register_netdev(dev: *mut net_device) -> i32;
    pub fn register_netdevice(dev: *mut net_device) -> i32;
    pub fn register_netdevice_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_end_pointer"]
    pub fn skb_end_pointer(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_get_hash"]
    pub fn skb_get_hash(skb: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_hwtstamps"]
    pub fn skb_hwtstamps(skb: *mut sk_buff) -> *mut skb_shared_hwtstamps;
    pub fn skb_push(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_put_data"]
    pub fn skb_put_data(skb: *mut sk_buff, data: *const core::ffi::c_void, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_reserve"]
    pub fn skb_reserve(skb: *mut sk_buff, len: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_reset_mac_header"]
    pub fn skb_reset_mac_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_reset_network_header"]
    pub fn skb_reset_network_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_set_queue_mapping"]
    pub fn skb_set_queue_mapping(skb: *mut sk_buff, queue_mapping: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_skb_tailroom"]
    pub fn skb_tailroom(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_txq_trans_update"]
    pub fn txq_trans_update(dev: *const net_device, txq: *mut netdev_queue);
    pub fn unregister_netdev(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_unregister_netdevice"]
    pub fn unregister_netdevice(dev: *mut net_device);
    pub fn unregister_netdevice_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: other (2912 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_MAC_CONTEXT"]
    pub fn MAC_CONTEXT(handle: *mut opaque_mac_handle) -> *mut mac_context;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __cds_get_context(module_id: u32, func: *const u8) -> *mut core::ffi::c_void;
    pub fn __cds_trigger_recovery(reason: u32, func: *const u8, line: u32);
    pub fn __compiletime_assert_1203();
    pub fn __compiletime_assert_1204();
    pub fn __compiletime_assert_1206();
    pub fn __compiletime_assert_1254();
    pub fn __compiletime_assert_1255();
    pub fn __compiletime_assert_1256();
    pub fn __compiletime_assert_1257();
    pub fn __compiletime_assert_1258();
    pub fn __compiletime_assert_1259();
    pub fn __compiletime_assert_1260();
    pub fn __compiletime_assert_1261();
    pub fn __compiletime_assert_1262();
    pub fn __compiletime_assert_1263();
    pub fn __compiletime_assert_1264();
    pub fn __compiletime_assert_1265();
    pub fn __compiletime_assert_1266();
    pub fn __compiletime_assert_1267();
    pub fn __compiletime_assert_1268();
    pub fn __compiletime_assert_1269();
    pub fn __compiletime_assert_1270();
    pub fn __compiletime_assert_1271();
    pub fn __compiletime_assert_1272();
    pub fn __compiletime_assert_1273();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___ffs"]
    pub fn __ffs(word: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___in6_dev_get"]
    pub fn __in6_dev_get(dev: *const net_device) -> *mut inet6_dev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___in_dev_get_rtnl"]
    pub fn __in_dev_get_rtnl(dev: *const net_device) -> *mut in_device;
    pub fn __osif_driver_sync_create_and_trans(out_driver_sync: *mut *mut osif_driver_sync, desc: *const u8) -> i32;
    pub fn __osif_driver_sync_op_start(out_driver_sync: *mut *mut osif_driver_sync, func: *const u8) -> i32;
    pub fn __osif_driver_sync_op_stop(driver_sync: *mut osif_driver_sync, func: *const u8);
    pub fn __osif_driver_sync_trans_start(out_driver_sync: *mut *mut osif_driver_sync, desc: *const u8) -> i32;
    pub fn __osif_driver_sync_trans_start_wait(out_driver_sync: *mut *mut osif_driver_sync, desc: *const u8) -> i32;
    pub fn __osif_psoc_sync_create_and_trans(out_psoc_sync: *mut *mut osif_psoc_sync, desc: *const u8) -> i32;
    pub fn __osif_psoc_sync_op_start(dev: *mut device, out_psoc_sync: *mut *mut osif_psoc_sync, func: *const u8) -> i32;
    pub fn __osif_psoc_sync_op_stop(psoc_sync: *mut osif_psoc_sync, func: *const u8);
    pub fn __osif_psoc_sync_trans_start(dev: *mut device, out_psoc_sync: *mut *mut osif_psoc_sync, desc: *const u8) -> i32;
    pub fn __osif_psoc_sync_trans_start_wait(dev: *mut device, out_psoc_sync: *mut *mut osif_psoc_sync, desc: *const u8) -> i32;
    pub fn __osif_vdev_sync_create_and_trans(dev: *mut device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    pub fn __osif_vdev_sync_op_start(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, func: *const u8) -> i32;
    pub fn __osif_vdev_sync_op_stop(vdev_sync: *mut osif_vdev_sync, func: *const u8);
    pub fn __osif_vdev_sync_trans_start(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    pub fn __osif_vdev_sync_trans_start_wait(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___osif_vdev_sync_wdev_op_start"]
    pub fn __osif_vdev_sync_wdev_op_start(wdev: *mut wireless_dev, out_vdev_sync: *mut *mut osif_vdev_sync, func: *const u8) -> i32;
    pub fn __policy_mgr_is_ll_lt_sap_restart_required(psoc: *mut wlan_objmgr_psoc, ll_lt_sap_start_freq: u32, func: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___preempt_count_add"]
    pub fn __preempt_count_add(val: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___preempt_count_dec_and_test"]
    pub fn __preempt_count_dec_and_test() -> bool;
    pub fn __qdf_delayed_work_create(dwork: *mut qdf_delayed_work, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, context: *mut core::ffi::c_void, func: *const u8, line: u32) -> u32;
    pub fn __qdf_delayed_work_destroy(dwork: *mut qdf_delayed_work, func: *const u8, line: u32);
    pub fn __qdf_delayed_work_start(dwork: *mut qdf_delayed_work, msec: u32) -> bool;
    pub fn __qdf_delayed_work_stop_sync(dwork: *mut qdf_delayed_work) -> bool;
    pub fn __qdf_mem_free(ptr: *mut core::ffi::c_void);
    pub fn __qdf_mem_malloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_runtime_lock_init(lock: *mut qdf_runtime_lock, name: *const u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___qdf_set_bit"]
    pub fn __qdf_set_bit(nr: u32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___qdf_trace_noop"]
    pub fn __qdf_trace_noop(module: u32, format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___qdf_trace_noop_ret"]
    pub fn __qdf_trace_noop_ret(module: u32, format: *const u8, ...) -> bool;
    pub fn __qdf_wake_lock_create(lock: *mut qdf_wake_lock, name: *const u8, func: *const u8, line: u32) -> u32;
    pub fn __qdf_wake_lock_destroy(lock: *mut qdf_wake_lock, func: *const u8, line: u32);
    pub fn __ucfg_nan_set_ndi_state(vdev: *mut wlan_objmgr_vdev, state: i32, func: *const u8) -> u32;
    pub fn _raw_read_lock_bh(lock: *mut rwlock);
    pub fn _raw_read_unlock_bh(lock: *mut rwlock);
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_arch_irqs_disabled_flags"]
    pub fn arch_irqs_disabled_flags(flags: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_arch_local_save_flags"]
    pub fn arch_local_save_flags() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_cfg_get"]
    pub fn cdp_cfg_get(soc: *mut cdp_soc_t, cfg: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_clear_pdev_obss_pd_stats"]
    pub fn cdp_clear_pdev_obss_pd_stats(soc: *mut cdp_soc_t, pdev_id: u8, req: *mut cdp_txrx_stats_req) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_clear_peer"]
    pub fn cdp_clear_peer(soc: *mut cdp_soc_t, pdev_id: u8, peer_addr: qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_clear_stats"]
    pub fn cdp_clear_stats(soc: *mut cdp_soc_t, pdev_id: u8, bitmap: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_data_stall_cb_deregister"]
    pub fn cdp_data_stall_cb_deregister(soc: *mut cdp_soc_t, pdev_id: u8, cb: Option<unsafe extern "C" fn(*mut data_stall_event_info)>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_data_stall_cb_register"]
    pub fn cdp_data_stall_cb_register(soc: *mut cdp_soc_t, pdev_id: u8, cb: Option<unsafe extern "C" fn(*mut data_stall_event_info)>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_display_stats"]
    pub fn cdp_display_stats(soc: *mut cdp_soc_t, value: u16, level: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_display_txrx_hw_info"]
    pub fn cdp_display_txrx_hw_info(soc: *mut cdp_soc_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_fc_vdev_flush"]
    pub fn cdp_fc_vdev_flush(soc: *mut cdp_soc_t, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_fc_vdev_unpause"]
    pub fn cdp_fc_vdev_unpause(soc: *mut cdp_soc_t, vdev_id: u8, reason: u32, pause_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_flow_pool_map"]
    pub fn cdp_flow_pool_map(soc: *mut cdp_soc_t, pdev_id: u8, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_flow_pool_unmap"]
    pub fn cdp_flow_pool_unmap(soc: *mut cdp_soc_t, pdev_id: u8, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_flush_cache_rx_queue"]
    pub fn cdp_flush_cache_rx_queue(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_get_mon_vdev_from_pdev"]
    pub fn cdp_get_mon_vdev_from_pdev(soc: *mut cdp_soc_t, pdev_id: u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_get_pdev_obss_pd_stats"]
    pub fn cdp_get_pdev_obss_pd_stats(soc: *mut cdp_soc_t, pdev_id: u8, stats: *mut cdp_pdev_obss_pd_stats_tlv, req: *mut cdp_txrx_stats_req) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_get_uplink_delay"]
    pub fn cdp_get_uplink_delay(soc: *mut cdp_soc_t, vdev_id: u32, val: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_hl_fc_register"]
    pub fn cdp_hl_fc_register(soc: *mut cdp_soc_t, pdev_id: u8, flowcontrol: Option<unsafe extern "C" fn(u8, u32, u32)>) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_hl_fc_set_td_limit"]
    pub fn cdp_hl_fc_set_td_limit(soc: *mut cdp_soc_t, vdev_id: u8, chan_freq: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_host_get_peer_stats"]
    pub fn cdp_host_get_peer_stats(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, peer_stats: *mut cdp_peer_stats) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_mlo_dev_ctxt_detach"]
    pub fn cdp_mlo_dev_ctxt_detach(soc: *mut cdp_soc_t, vdev_id: u8, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_flush_frags"]
    pub fn cdp_peer_flush_frags(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_register"]
    pub fn cdp_peer_register(soc: *mut cdp_soc_t, pdev_id: u8, sta_desc: *mut ol_txrx_desc_type) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_set_vlan_id"]
    pub fn cdp_peer_set_vlan_id(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, vlan_id: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_peer_state_update"]
    pub fn cdp_peer_state_update(soc: *mut cdp_soc_t, peer_addr: *mut u8, state: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_post_data_stall_event"]
    pub fn cdp_post_data_stall_event(soc: *mut cdp_soc_t, indicator: u32, data_stall_type: u32, pdev_id: u32, vdev_id_bitmap: u32, recovery_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_register_pause_cb"]
    pub fn cdp_register_pause_cb(soc: *mut cdp_soc_t, pause_cb: Option<unsafe extern "C" fn(u8, u32, u32)>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_request_rx_hw_stats"]
    pub fn cdp_request_rx_hw_stats(soc: *mut cdp_soc_t, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_reset_monitor_mode"]
    pub fn cdp_reset_monitor_mode(soc: *mut cdp_soc_t, pdev_id: u8, smart_monitor: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_reset_rx_hw_ext_stats"]
    pub fn cdp_reset_rx_hw_ext_stats(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_rx_get_pending"]
    pub fn cdp_rx_get_pending(soc: *mut cdp_soc_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_delta_tsf"]
    pub fn cdp_set_delta_tsf(soc: *mut cdp_soc_t, vdev_id: u8, delta_tsf: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_monitor_mode"]
    pub fn cdp_set_monitor_mode(soc: *mut cdp_soc_t, vdev_id: u8, smart_monitor: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_tsf_ul_delay_report"]
    pub fn cdp_set_tsf_ul_delay_report(soc: *mut cdp_soc_t, vdev_id: u8, enable: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_vlan_groupkey"]
    pub fn cdp_set_vlan_groupkey(soc: *mut cdp_soc_t, vdev_id: u8, vlan_id: u16, group_key: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_wisa_mode"]
    pub fn cdp_set_wisa_mode(soc: *mut cdp_soc_t, vdev_id: u8, enable: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_soc_is_swlm_enabled"]
    pub fn cdp_soc_is_swlm_enabled(soc: *mut cdp_soc_t) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_soc_set_swlm_enable"]
    pub fn cdp_soc_set_swlm_enable(soc: *mut cdp_soc_t, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_stats"]
    pub fn cdp_stats(soc: *mut cdp_soc_t, vdev_id: u8, buffer: *mut u8, buf_len: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_txrx_set_peer_param"]
    pub fn cdp_txrx_set_peer_param(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_txrx_set_vdev_param"]
    pub fn cdp_txrx_set_vdev_param(soc: *mut cdp_soc_t, vdev_id: u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_txrx_stats_request"]
    pub fn cdp_txrx_stats_request(soc: *mut cdp_soc_t, vdev_id: u8, req: *mut cdp_txrx_stats_req) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cdp_vdev_inform_ll_conn"]
    pub fn cdp_vdev_inform_ll_conn(soc: *mut cdp_soc_t, vdev_id: u8, action: u32) -> u32;
    pub fn cds_chan_to_freq(chan: u8) -> u32;
    pub fn cds_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn cds_deinit();
    pub fn cds_deinit_ini_config();
    pub fn cds_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn cds_dp_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn cds_dp_get_vdev_stats(vdev_id: u8, stats: *mut cds_vdev_dp_stats) -> bool;
    pub fn cds_dp_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn cds_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn cds_flush_logs(is_fatal: u32, indicator: u32, reason_code: u32, dump_mac_trace: bool, recovery_needed: bool) -> u32;
    pub fn cds_flush_work(work: *mut core::ffi::c_void);
    pub fn cds_freq_to_chan(freq: u32) -> u8;
    pub fn cds_get_conparam() -> u32;
    pub fn cds_get_driver_state() -> u32;
    pub fn cds_get_gfp_flags() -> i32;
    pub fn cds_get_global_context() -> *mut core::ffi::c_void;
    pub fn cds_get_ini_config() -> *mut cds_config_info;
    pub fn cds_get_recovery_reason(reason: *mut u32);
    pub fn cds_get_ring_log_level(ring_id: u32) -> u32;
    pub fn cds_get_vendor_reg_flags(pdev: *mut wlan_objmgr_pdev, freq: u32, bandwidth: u16, is_ht_enabled: bool, is_vht_enabled: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_host_diag_log_work"]
    pub fn cds_host_diag_log_work(lock: *mut qdf_wake_lock, msec: u32, reason: u32);
    pub fn cds_init() -> u32;
    pub fn cds_init_ini_config(cfg: *mut cds_config_info);
    pub fn cds_is_10_mhz_enabled() -> bool;
    pub fn cds_is_5_mhz_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_in_bad_state"]
    pub fn cds_is_driver_in_bad_state() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_loaded"]
    pub fn cds_is_driver_loaded() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_loading"]
    pub fn cds_is_driver_loading() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_recovering"]
    pub fn cds_is_driver_recovering() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_transitioning"]
    pub fn cds_is_driver_transitioning() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_unloading"]
    pub fn cds_is_driver_unloading() -> bool;
    pub fn cds_is_fatal_event_enabled() -> bool;
    pub fn cds_is_fw_down() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_group_addr"]
    pub fn cds_is_group_addr(mac_addr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_load_or_unload_in_progress"]
    pub fn cds_is_load_or_unload_in_progress() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_packet_log_enabled"]
    pub fn cds_is_packet_log_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_pcie_link_resume_fail"]
    pub fn cds_is_pcie_link_resume_fail() -> bool;
    pub fn cds_is_sub_20_mhz_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_is_target_ready"]
    pub fn cds_is_target_ready() -> bool;
    pub fn cds_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn cds_post_disable() -> u32;
    pub fn cds_pre_enable() -> u32;
    pub fn cds_print_htc_credit_history(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    pub fn cds_register_scan_flush_recovery_callback(cb: Option<unsafe extern "C" fn()>);
    pub fn cds_reset_recovery_reason();
    pub fn cds_set_context(module_id: u32, context: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_set_driver_in_bad_state"]
    pub fn cds_set_driver_in_bad_state(value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_set_driver_loaded"]
    pub fn cds_set_driver_loaded(value: u8);
    pub fn cds_set_driver_state(state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_set_driver_state_module_stop"]
    pub fn cds_set_driver_state_module_stop(value: bool);
    pub fn cds_set_fatal_event(value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_set_load_in_progress"]
    pub fn cds_set_load_in_progress(value: u8);
    pub fn cds_set_multicast_logging(value: u8);
    pub fn cds_set_radio_index(radio_index: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_set_recovery_in_progress"]
    pub fn cds_set_recovery_in_progress(value: u8);
    pub fn cds_set_ring_log_level(ring_id: u32, log_level: u32);
    pub fn cds_set_sub_20_channel_width(sub_20_ch_width: u32) -> u32;
    pub fn cds_set_sub_20_support(enable: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_set_target_ready"]
    pub fn cds_set_target_ready(value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cds_set_unload_in_progress"]
    pub fn cds_set_unload_in_progress(value: u8);
    pub fn cds_set_wakelock_logging(value: bool);
    pub fn cds_shutdown_notifier_call();
    pub fn cds_shutdown_notifier_purge();
    pub fn cds_shutdown_notifier_register(cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> u32;
    pub fn cds_smmu_mem_map_setup(osdev: *mut __qdf_device, ipa_present: bool) -> u32;
    pub fn cds_unregister_scan_flush_recovery_callback();
    pub fn cfg80211_calculate_bitrate(rate: *mut rate_info) -> u32;
    pub fn cfg80211_chandef_create(chandef: *mut cfg80211_chan_def, channel: *mut ieee80211_channel, chantype: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_del_sta"]
    pub fn cfg80211_del_sta(wdev: *mut wireless_dev, mac_addr: *const u8, gfp: u32);
    pub fn cfg80211_external_auth_request(netdev: *mut net_device, params: *mut cfg80211_external_auth_params, gfp: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_get_chandef_type"]
    pub fn cfg80211_get_chandef_type(chandef: *const cfg80211_chan_def) -> u32;
    pub fn cfg80211_gtk_rekey_notify(dev: *mut net_device, bssid: *const u8, replay_ctr: *const u8, gfp: u32);
    pub fn cfg80211_michael_mic_failure(dev: *mut net_device, addr: *const u8, key_type: u32, key_id: i32, tsc: *const u8, gfp: u32);
    pub fn cfg80211_new_sta(wdev: *mut wireless_dev, mac_addr: *const u8, sinfo: *mut station_info, gfp: u32);
    pub fn cfg80211_rx_mgmt_ext(wdev: *mut wireless_dev, info: *mut cfg80211_rx_info) -> bool;
    pub fn cfg80211_rx_unprot_mlme_mgmt(dev: *mut net_device, buf: *const u8, len: u64);
    pub fn cfg80211_scan_done(request: *mut cfg80211_scan_request, info: *mut cfg80211_scan_info);
    pub fn cfg80211_sched_scan_results(wiphy: *mut wiphy, reqid: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_stop_iface"]
    pub fn cfg80211_stop_iface(wiphy: *mut wiphy, wdev: *mut wireless_dev, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_testmode_alloc_event_skb"]
    pub fn cfg80211_testmode_alloc_event_skb(wiphy: *mut wiphy, approxlen: i32, gfp: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_testmode_event"]
    pub fn cfg80211_testmode_event(skb: *mut sk_buff, gfp: u32);
    pub fn cfg80211_update_owe_info_event(netdev: *mut net_device, owe_info: *mut cfg80211_update_owe_info, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_cmd_alloc_reply_skb"]
    pub fn cfg80211_vendor_cmd_alloc_reply_skb(wiphy: *mut wiphy, approxlen: i32) -> *mut sk_buff;
    pub fn cfg80211_vendor_cmd_get_sender(wiphy: *mut wiphy) -> u32;
    pub fn cfg80211_vendor_cmd_reply(skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_event"]
    pub fn cfg80211_vendor_event(skb: *mut sk_buff, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_event_alloc"]
    pub fn cfg80211_vendor_event_alloc(wiphy: *mut wiphy, wdev: *mut wireless_dev, approxlen: i32, event_idx: i32, gfp: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_event_alloc_ucast"]
    pub fn cfg80211_vendor_event_alloc_ucast(wiphy: *mut wiphy, wdev: *mut wireless_dev, portid: u32, approxlen: i32, event_idx: i32, gfp: u32) -> *mut sk_buff;
    pub fn cfg_nan_get_datapath_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_nan_get_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_nan_get_max_ndi(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn cfg_nan_get_ndi_mac_randomize(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_nan_get_ndp_inactivity_timeout(psoc: *mut wlan_objmgr_psoc, val: *mut u16) -> u32;
    pub fn cfg_nan_get_ndp_keepalive_period(psoc: *mut wlan_objmgr_psoc, val: *mut u16) -> u32;
    pub fn cfg_nan_get_ndp_max_sessions(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn cfg_nan_get_support_mp0_discovery(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_nan_is_roam_config_disabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_p2p_get_device_addr_admin(psoc: *mut wlan_objmgr_psoc, enable: *mut bool) -> u32;
    pub fn cfg_parse(path: *const u8) -> u32;
    pub fn cfg_psoc_get_values(psoc: *mut wlan_objmgr_psoc) -> *mut cfg_values;
    pub fn cfg_release();
    pub fn cfg_tdls_get_buffer_sta_enable(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_connected_peer_count(psoc: *mut wlan_objmgr_psoc) -> u16;
    pub fn cfg_tdls_get_external_control(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_link_id(psoc: *mut wlan_objmgr_psoc) -> i32;
    pub fn cfg_tdls_get_max_peer_count(psoc: *mut wlan_objmgr_psoc) -> u16;
    pub fn cfg_tdls_get_off_channel_enable(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_off_channel_enable_orig(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_sleep_sta_enable(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_support_enable(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn cfg_tdls_get_uapsd_mask(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn cfg_tdls_restore_off_channel_enable(psoc: *mut wlan_objmgr_psoc);
    pub fn cfg_tdls_set_buffer_sta_enable(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn cfg_tdls_set_fw_support(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn cfg_tdls_set_link_id(psoc: *mut wlan_objmgr_psoc, val: i32) -> u32;
    pub fn cfg_tdls_set_off_channel_enable(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn cfg_tdls_set_scan_enable(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn cfg_tdls_set_sleep_sta_enable(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn cfg_tdls_set_vdev_nss_2g(psoc: *mut wlan_objmgr_psoc, val: u8) -> u32;
    pub fn cfg_tdls_set_vdev_nss_5g(psoc: *mut wlan_objmgr_psoc, val: u8) -> u32;
    pub fn cfg_tdls_store_off_channel_enable(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn cm_is_vdev_disconnected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn cm_update_associated_ch_info(vdev: *mut wlan_objmgr_vdev, is_update: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cm_utf_register_os_if_cb"]
    pub fn cm_utf_register_os_if_cb() -> u32;
    pub fn cnss_diag_activate_service() -> i32;
    pub fn cnss_diag_deactivate_service() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_convert_cw"]
    pub fn convert_cw(cw: u16) -> u8;
    pub fn cpuidle_governor_latency_req(cpu: u32) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cpumask_clear"]
    pub fn cpumask_clear(dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_cpumask_set_cpu"]
    pub fn cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    pub fn csr_convert_from_reg_phy_mode(phymode: u32) -> u32;
    pub fn csr_convert_to_reg_phy_mode(csr_phy_mode: u32, freq: u32) -> u32;
    pub fn csr_is_auth_type_ese(AuthType: u32) -> bool;
    pub fn csr_phy_mode_str(phy_mode: u32) -> *const u8;
    pub fn default_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    pub fn deregister_cld_cmd_cb(cmd_id: u8) -> i32;
    pub fn disa_deinit() -> u32;
    pub fn disa_init() -> u32;
    pub fn disa_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn disa_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn dispatcher_deinit() -> u32;
    pub fn dispatcher_disable() -> u32;
    pub fn dispatcher_init() -> u32;
    pub fn dispatcher_pdev_close(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn dispatcher_pdev_open(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn dot11f_unpack_beacon_i_es(pCtx: *mut core::ffi::c_void, pBuf: *mut u8, nBuf: u32, pFrm: *mut sDot11fBeaconIEs, append_ie: bool) -> u32;
    pub fn dot11f_unpack_ie_ht_caps(pCtx: *mut core::ffi::c_void, pBuf: *mut u8, ielen: u8, pDst: *mut sDot11fIEHTCaps, append_ie: bool) -> u32;
    pub fn dot11f_unpack_ie_wapi(pCtx: *mut core::ffi::c_void, pBuf: *mut u8, ielen: u8, pDst: *mut sDot11fIEWAPI, append_ie: bool) -> u32;
    pub fn dot11f_unpack_ie_wpa(pCtx: *mut core::ffi::c_void, pBuf: *mut u8, ielen: u8, pDst: *mut sDot11fIEWPA, append_ie: bool) -> u32;
    pub fn dp_ucfg_disable_link_monitoring(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn dp_ucfg_enable_link_monitoring(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, threshold: u32);
    pub fn epping_close();
    pub fn epping_disable();
    pub fn epping_enable(parent_dev: *mut device, rtnl_held: bool) -> i32;
    pub fn epping_enable_adapter();
    pub fn epping_open() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_find_next_andnot_bit"]
    pub fn find_next_andnot_bit(addr1: *const u64, addr2: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    pub fn firmware_request_nowarn(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn get_cpu_device(cpu: u32) -> *mut device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn get_e_csr_roam_result_str(val: u32) -> *const u8;
    pub fn get_e_roam_cmd_status_str(val: u32) -> *const u8;
    pub fn get_random_bytes(buf: *mut core::ffi::c_void, len: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_get_wmi_unified_hdl_from_psoc"]
    pub fn get_wmi_unified_hdl_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_clear_sl_ml_adapter"]
    pub fn hdd_adapter_clear_sl_ml_adapter(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_flush_ipv6_notifier_work"]
    pub fn hdd_adapter_flush_ipv6_notifier_work(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_index_of_link_info"]
    pub fn hdd_adapter_get_index_of_link_info(link_info: *mut wlan_hdd_link_info) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_mac_handle"]
    pub fn hdd_adapter_get_mac_handle(adapter: *mut hdd_adapter) -> *mut opaque_mac_handle;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_netdev_mac_addr"]
    pub fn hdd_adapter_get_netdev_mac_addr(adapter: *mut hdd_adapter) -> *mut qdf_mac_addr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_next_active_link_info"]
    pub fn hdd_adapter_get_next_active_link_info(adapter: *mut hdd_adapter, link_info: *mut *mut wlan_hdd_link_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_ops_record_event"]
    pub fn hdd_adapter_ops_record_event(hdd_ctx: *mut hdd_context, event: u32, vdev_id: i32);
    pub fn hdd_adapter_restore_link_vdev_map(adapter: *mut hdd_adapter, same_vdev_mac_map: bool) -> bool;
    pub fn hdd_adapter_set_ml_adapter(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_set_sl_ml_adapter"]
    pub fn hdd_adapter_set_sl_ml_adapter(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_add_uplink_jitter"]
    pub fn hdd_add_uplink_jitter(adapter: *mut hdd_adapter, skb: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_beacon_latency_event_cb"]
    pub fn hdd_beacon_latency_event_cb(latency_level: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_cb_handle_to_context"]
    pub fn hdd_cb_handle_to_context(hdd_handle: *mut opaque_hdd_callback_handle) -> *mut hdd_context;
    pub fn hdd_close_pre_cac_adapter(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_context_get_mac_handle"]
    pub fn hdd_context_get_mac_handle(hdd_ctx: *mut hdd_context) -> *mut opaque_mac_handle;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_deregister_hl_netdev_fc_timer"]
    pub fn hdd_deregister_hl_netdev_fc_timer(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_deregister_tx_flow_control"]
    pub fn hdd_deregister_tx_flow_control(adapter: *mut hdd_adapter);
    pub fn hdd_derive_link_address_from_mld(psoc: *mut wlan_objmgr_psoc, mld_addr: *mut qdf_mac_addr, link_addr_list: *mut qdf_mac_addr, max_idx: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_dev_setup_destructor"]
    pub fn hdd_dev_setup_destructor(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_dump_log_buffer"]
    pub fn hdd_dump_log_buffer(print_ctx: *mut core::ffi::c_void, custom_print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_dynamic_mac_addr_supported"]
    pub fn hdd_dynamic_mac_addr_supported(hdd_ctx: *mut hdd_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_deinit"]
    pub fn hdd_fils_hlp_deinit(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_init"]
    pub fn hdd_fils_hlp_init(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_rx"]
    pub fn hdd_fils_hlp_rx(vdev_id: u8, ctx: *mut opaque_hdd_callback_handle, netbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_fils_hlp_workqueue_init"]
    pub fn hdd_fils_hlp_workqueue_init(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_ftm_time_sync_sta_state_notify"]
    pub fn hdd_ftm_time_sync_sta_state_notify(adapter: *mut hdd_adapter, state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_assoc_link_adapter"]
    pub fn hdd_get_assoc_link_adapter(ml_adapter: *mut hdd_adapter) -> *mut hdd_adapter;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_link_info_by_link_id"]
    pub fn hdd_get_link_info_by_link_id(adapter: *mut hdd_adapter, link_id: i32) -> *mut wlan_hdd_link_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_ml_adapter"]
    pub fn hdd_get_ml_adapter(hdd_ctx: *mut hdd_context) -> *mut hdd_adapter;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_tso_csum_feature_flags"]
    pub fn hdd_get_tso_csum_feature_flags() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_tx_flow_low_watermark"]
    pub fn hdd_get_tx_flow_low_watermark(cb_ctx: *mut opaque_hdd_callback_handle, netdev: *mut net_device) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_tx_resource"]
    pub fn hdd_get_tx_resource(vdev_id: u8, mac_addr: *mut qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_get_txrx_nss"]
    pub fn hdd_get_txrx_nss(adapter: *mut hdd_adapter, skb: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_handle_to_context"]
    pub fn hdd_handle_to_context(hdd_handle: *mut opaque_hdd_handle) -> *mut hdd_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_hastings_bt_war_disable_fw"]
    pub fn hdd_hastings_bt_war_disable_fw(hdd_ctx: *mut hdd_context) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_hastings_bt_war_enable_fw"]
    pub fn hdd_hastings_bt_war_enable_fw(hdd_ctx: *mut hdd_context) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_hif_set_enable_detection"]
    pub fn hdd_hif_set_enable_detection(hif_ctx: *mut hif_opaque_softc, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_hold_rtnl_lock"]
    pub fn hdd_hold_rtnl_lock() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_get_tx_pipe"]
    pub fn hdd_ipa_get_tx_pipe(hdd_ctx: *mut hdd_context, link: *mut wlan_hdd_link_info, tx_pipe: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_send_nbuf_to_network"]
    pub fn hdd_ipa_send_nbuf_to_network(skb: *mut sk_buff, dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_set_mcc_mode"]
    pub fn hdd_ipa_set_mcc_mode(mcc_mode: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_ipa_set_perf_level_bw"]
    pub fn hdd_ipa_set_perf_level_bw(bw: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_is_pkt_capture_mon_enable"]
    pub fn hdd_is_pkt_capture_mon_enable(adapter: *mut hdd_adapter) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_link_layer_stats_supported"]
    pub fn hdd_link_layer_stats_supported() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_lpc_is_work_scheduled"]
    pub fn hdd_lpc_is_work_scheduled(hdd_ctx: *mut hdd_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_mlo_is_last_sta_info"]
    pub fn hdd_mlo_is_last_sta_info(sta_info_container: *mut hdd_sta_info_obj, current_sta_info: *mut hdd_station_info) -> bool;
    pub fn hdd_mlo_mgr_register_osif_ops() -> u32;
    pub fn hdd_mlo_mgr_unregister_osif_ops() -> u32;
    pub fn hdd_mlo_t2lm_register_callback(vdev: *mut wlan_objmgr_vdev);
    pub fn hdd_mlo_t2lm_unregister_callback(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_napi_apply_throughput_policy"]
    pub fn hdd_napi_apply_throughput_policy(hddctx: *mut hdd_context, tx_packets: u64, rx_packets: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_napi_serialize"]
    pub fn hdd_napi_serialize(is_on: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_nb_get_link_id_from_params"]
    pub fn hdd_nb_get_link_id_from_params(params: *mut core::ffi::c_void, id: u32) -> i32;
    pub fn hdd_notify_tdls_reset_adapter(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_pktlog_enable_disable"]
    pub fn hdd_pktlog_enable_disable(hdd_ctx: *mut hdd_context, enable: bool, user_triggered: u8, size: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_place_marker"]
    pub fn hdd_place_marker(adapter: *mut hdd_adapter, format: *const u8, mac: *mut u8);
    pub fn hdd_pre_cac_register_cb() -> u32;
    pub fn hdd_pre_cac_unregister_cb();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_hl_netdev_fc_timer"]
    pub fn hdd_register_hl_netdev_fc_timer(adapter: *mut hdd_adapter, timer_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_hostapd_wext"]
    pub fn hdd_register_hostapd_wext(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_tx_flow_control"]
    pub fn hdd_register_tx_flow_control(adapter: *mut hdd_adapter, timer_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, flow_control_fp: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, flow_control_is_pause: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_wdev"]
    pub fn hdd_register_wdev(sta_adapter: *mut hdd_adapter, link_adapter: *mut hdd_adapter, adapter_params: *mut hdd_adapter_create_param);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_register_wext"]
    pub fn hdd_register_wext(dev: *mut net_device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_release_rtnl_lock"]
    pub fn hdd_release_rtnl_lock();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_reset_monitor_interface"]
    pub fn hdd_reset_monitor_interface(sta_adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_roam_profile"]
    pub fn hdd_roam_profile(link_info: *mut wlan_hdd_link_info) -> *mut csr_roam_profile;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_roaming_supported"]
    pub fn hdd_roaming_supported(hdd_ctx: *mut hdd_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_scan_random_mac_addr_supported"]
    pub fn hdd_scan_random_mac_addr_supported() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_send_oem_data_rsp_msg"]
    pub fn hdd_send_oem_data_rsp_msg(oem_rsp: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_send_peer_status_ind_to_app"]
    pub fn hdd_send_peer_status_ind_to_app(peer_mac: *mut qdf_mac_addr, peer_status: u8, peer_timing_meas_cap: u8, vdev_id: u8, chan_info: *mut oem_channel_info, dev_mode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_set_mld_address"]
    pub fn hdd_set_mld_address(adapter: *mut hdd_adapter, mac_addr: *const qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sme_passthrough_mode_callback"]
    pub fn hdd_sme_passthrough_mode_callback(vdev_id: u8, is_up: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_softap_ind_l2_update"]
    pub fn hdd_softap_ind_l2_update(adapter: *mut hdd_adapter, sta_mac: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_softap_tx_resume_cb"]
    pub fn hdd_softap_tx_resume_cb(adapter_context: *mut core::ffi::c_void, tx_resume: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_softap_tx_resume_timer_expired_handler"]
    pub fn hdd_softap_tx_resume_timer_expired_handler(adapter_context: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_acs_complete_event"]
    pub fn hdd_son_deliver_acs_complete_event(adapter: *mut hdd_adapter) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_assoc_disassoc_event"]
    pub fn hdd_son_deliver_assoc_disassoc_event(adapter: *mut hdd_adapter, sta_mac: qdf_mac_addr, reason_code: u32, flag: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_cac_status_event"]
    pub fn hdd_son_deliver_cac_status_event(adapter: *mut hdd_adapter, freq: u32, radar_detected: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_chan_change_event"]
    pub fn hdd_son_deliver_chan_change_event(adapter: *mut hdd_adapter, freq: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_deliver_peer_authorize_event"]
    pub fn hdd_son_deliver_peer_authorize_event(link_info: *mut wlan_hdd_link_info, peer_mac: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_register_callbacks"]
    pub fn hdd_son_register_callbacks(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_send_get_wifi_generic_command"]
    pub fn hdd_son_send_get_wifi_generic_command(wiphy: *mut wiphy, wdev: *mut wireless_dev, tb: *mut *mut nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_son_send_module_status_event"]
    pub fn hdd_son_send_module_status_event(event_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_create_dump_in_progress_interface"]
    pub fn hdd_sysfs_create_dump_in_progress_interface(wifi_kobject: *mut kobject, hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_destroy_dump_in_progress_interface"]
    pub fn hdd_sysfs_destroy_dump_in_progress_interface(wifi_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_dp_pkt_add_ts_create"]
    pub fn hdd_sysfs_dp_pkt_add_ts_create(driver_kobject: *mut kobject) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_dp_pkt_add_ts_destroy"]
    pub fn hdd_sysfs_dp_pkt_add_ts_destroy(driver_kobject: *mut kobject);
    pub fn hdd_sysfs_dp_stc_logmask_create(driver_kobject: *mut kobject) -> i32;
    pub fn hdd_sysfs_dp_stc_logmask_destroy(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_dp_trace_create"]
    pub fn hdd_sysfs_dp_trace_create(driver_kobject: *mut kobject) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_dp_trace_destroy"]
    pub fn hdd_sysfs_dp_trace_destroy(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_dp_tx_delay_stats_create"]
    pub fn hdd_sysfs_dp_tx_delay_stats_create(adapter: *mut hdd_adapter) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_dp_tx_delay_stats_destroy"]
    pub fn hdd_sysfs_dp_tx_delay_stats_destroy(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_ipa_create"]
    pub fn hdd_sysfs_ipa_create(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_ipa_destroy"]
    pub fn hdd_sysfs_ipa_destroy(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_ipa_opt_dp_ctrl_create"]
    pub fn hdd_sysfs_ipa_opt_dp_ctrl_create(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_ipa_opt_dp_ctrl_destroy"]
    pub fn hdd_sysfs_ipa_opt_dp_ctrl_destroy(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_ipa_opt_dp_ctrl_rm_create"]
    pub fn hdd_sysfs_ipa_opt_dp_ctrl_rm_create(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_ipa_opt_dp_ctrl_rm_destroy"]
    pub fn hdd_sysfs_ipa_opt_dp_ctrl_rm_destroy(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_motion_detection_create"]
    pub fn hdd_sysfs_motion_detection_create(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_motion_detection_destroy"]
    pub fn hdd_sysfs_motion_detection_destroy(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_pktlog_create"]
    pub fn hdd_sysfs_pktlog_create(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_pktlog_destroy"]
    pub fn hdd_sysfs_pktlog_destroy(driver_kobject: *mut kobject);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_resume_create"]
    pub fn hdd_sysfs_resume_create(adapter: *mut hdd_adapter) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_resume_destroy"]
    pub fn hdd_sysfs_resume_destroy(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_suspend_create"]
    pub fn hdd_sysfs_suspend_create(adapter: *mut hdd_adapter) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_sysfs_suspend_destroy"]
    pub fn hdd_sysfs_suspend_destroy(adapter: *mut hdd_adapter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_trace_init"]
    pub fn hdd_trace_init();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_flow_control_is_pause"]
    pub fn hdd_tx_flow_control_is_pause(adapter_context: *mut core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_latency_record_ingress_ts"]
    pub fn hdd_tx_latency_record_ingress_ts(adapter: *mut hdd_adapter, skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_latency_register_cb"]
    pub fn hdd_tx_latency_register_cb(soc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_latency_restore_config"]
    pub fn hdd_tx_latency_restore_config(link_info: *mut wlan_hdd_link_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_resume_cb"]
    pub fn hdd_tx_resume_cb(adapter_context: *mut core::ffi::c_void, tx_resume: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_tx_resume_timer_expired_handler"]
    pub fn hdd_tx_resume_timer_expired_handler(adapter_context: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_update_channel_bw_info"]
    pub fn hdd_update_channel_bw_info(hdd_ctx: *mut hdd_context, chan_freq: u32, hdd_chan_info: *mut core::ffi::c_void);
    pub fn hdd_update_link_state_cached_timestamp(adapter: *mut hdd_adapter);
    pub fn hdd_update_vdev_mac_address(adapter: *mut hdd_adapter, mac_addr: qdf_mac_addr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wds_config_dp_repeater_mode"]
    pub fn hdd_wds_config_dp_repeater_mode(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wext_send_event"]
    pub fn hdd_wext_send_event(dev: *mut net_device, cmd: u32, wrqu: *mut iwreq_data, extra: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wext_unregister"]
    pub fn hdd_wext_unregister(dev: *mut net_device, rtnl_locked: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wiphy_lock"]
    pub fn hdd_wiphy_lock(wiphy: *mut wiphy, dev_ptr: *mut wireless_dev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wiphy_unlock"]
    pub fn hdd_wiphy_unlock(wiphy: *mut wiphy, dev_ptr: *mut wireless_dev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wlan_nla_put_u64"]
    pub fn hdd_wlan_nla_put_u64(skb: *mut sk_buff, attrtype: i32, value: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wlan_register_mlo_interfaces"]
    pub fn hdd_wlan_register_mlo_interfaces(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hdd_wlan_unregister_mlo_interfaces"]
    pub fn hdd_wlan_unregister_mlo_interfaces(adapter: *mut hdd_adapter, rtnl_held: bool) -> u32;
    pub fn hex2bin(dst: *mut u8, src: *const u8, count: u64) -> i32;
    pub fn hex_to_bin(ch: u8) -> i32;
    pub fn hif_bus_early_suspend(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_bus_late_resume(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_bus_reset_resume(scn: *mut hif_opaque_softc) -> i32;
    pub fn hif_bus_resume(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_bus_resume_noirq(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_bus_suspend(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_bus_suspend_noirq(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_clear_stats(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_close(hif_ctx: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hif_config_irq_set_perf_affinity_hint"]
    pub fn hif_config_irq_set_perf_affinity_hint(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_crash_shutdown(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_disable(hif_ctx: *mut hif_opaque_softc, r#type: u32);
    pub fn hif_disable_isr(hif_hdl: *mut hif_opaque_softc);
    pub fn hif_disable_power_management(hif_hdl: *mut hif_opaque_softc);
    pub fn hif_display_ctrl_traffic_pipes_state(hif_ctx: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hif_display_latest_desc_hist"]
    pub fn hif_display_latest_desc_hist(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_display_stats(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_enable(hif_ctx: *mut hif_opaque_softc, dev: *mut device, bdev: *mut core::ffi::c_void, bid: *const hif_bus_id, bus_type: i32, r#type: u32) -> u32;
    pub fn hif_enable_power_management(hif_hdl: *mut hif_opaque_softc, is_packet_log_enabled: bool);
    pub fn hif_get_hw_info(scn: *mut hif_opaque_softc, version: *mut u32, revision: *mut u32, target_name: *mut *const u8);
    pub fn hif_get_napi(napi_id: i32, napid: *mut qca_napi_data) -> *mut qca_napi_info;
    pub fn hif_get_target_info_handle(hif_ctx: *mut hif_opaque_softc) -> *mut hif_target_info;
    pub fn hif_init_dma_mask(dev: *mut device, bus_type: i32) -> i32;
    pub fn hif_init_ini_config(hif_ctx: *mut hif_opaque_softc, cfg: *mut hif_config_info);
    pub fn hif_mask_interrupt_call(hif_hdl: *mut hif_opaque_softc);
    pub fn hif_napi_cpu_deinit(hif: *mut hif_opaque_softc) -> i32;
    pub fn hif_napi_cpu_denylist(napid: *mut qca_napi_data, op: u32) -> i32;
    pub fn hif_napi_create(hif_ctx: *mut hif_opaque_softc, poll: Option<unsafe extern "C" fn(*mut napi_struct, i32) -> i32>, budget: i32, scale: i32, flags: u8) -> i32;
    pub fn hif_napi_destroy(hif_ctx: *mut hif_opaque_softc, id: u8, force: i32) -> i32;
    pub fn hif_napi_enabled(hif_ctx: *mut hif_opaque_softc, ce: i32) -> i32;
    pub fn hif_napi_event(hif_ctx: *mut hif_opaque_softc, event: u32, data: *mut core::ffi::c_void) -> i32;
    pub fn hif_napi_get_all(hif_ctx: *mut hif_opaque_softc) -> *mut qca_napi_data;
    pub fn hif_napi_poll(hif_ctx: *mut hif_opaque_softc, napi: *mut napi_struct, budget: i32) -> i32;
    pub fn hif_napi_stats(napid: *mut qca_napi_data);
    pub fn hif_open(qdf_ctx: *mut __qdf_device, mode: u32, bus_type: i32, cbk: *mut hif_driver_state_callbacks, psoc: *mut wlan_objmgr_psoc) -> *mut hif_opaque_softc;
    pub fn hif_rtpm_get(r#type: u8, id: u32) -> u32;
    pub fn hif_rtpm_log_debug_stats(s: *mut core::ffi::c_void, r#type: u32) -> i32;
    pub fn hif_rtpm_put(r#type: u8, id: u32) -> u32;
    pub fn hif_rtpm_restore_autosuspend_delay() -> u32;
    pub fn hif_rtpm_set_autosuspend_delay(delay: i32) -> u32;
    pub fn hif_set_ce_service_max_rx_ind_flush(hif: *mut hif_opaque_softc, ce_service_max_rx_ind_flush: u8);
    pub fn hif_set_ce_service_max_yield_time(hif: *mut hif_opaque_softc, ce_service_max_yield_time: u32);
    pub fn hif_set_enable_rpm(hif_hdl: *mut hif_opaque_softc);
    pub fn hif_shutdown_notifier_cb(hif_ctx: *mut core::ffi::c_void);
    pub fn hif_srng_init_phase(hif_ctx: *mut hif_opaque_softc, init_phase: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hif_system_pm_set_state_on"]
    pub fn hif_system_pm_set_state_on(hif: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hif_system_pm_set_state_resuming"]
    pub fn hif_system_pm_set_state_resuming(hif: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_hif_system_pm_set_state_suspended"]
    pub fn hif_system_pm_set_state_suspended(hif: *mut hif_opaque_softc);
    pub fn hif_try_prevent_ep_vote_access(hif_ctx: *mut hif_opaque_softc) -> u32;
    pub fn hif_vote_link_up(hif_ctx: *mut hif_opaque_softc);
    pub fn host_diag_event_report_payload(event_Id: u16, length: u16, pPayload: *mut core::ffi::c_void);
    pub fn host_log_acs_req_event(intf: *mut u8, hw_mode: *const u8, bw: u16, ht: u8, vht: u8, chan_start: u16, chan_end: u16);
    pub fn host_log_device_status(status_code: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ieee80211_frequency_to_channel"]
    pub fn ieee80211_frequency_to_channel(freq: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ieee80211_get_channel"]
    pub fn ieee80211_get_channel(wiphy: *mut wiphy, freq: i32) -> *mut ieee80211_channel;
    pub fn ieee80211_hdrlen(fc: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_in_compat_syscall"]
    pub fn in_compat_syscall() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ipa_deinit"]
    pub fn ipa_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ipa_disable_register_cb"]
    pub fn ipa_disable_register_cb();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ipa_init"]
    pub fn ipa_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ipa_register_is_ipa_ready"]
    pub fn ipa_register_is_ipa_ready(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ipv6_addr_src_scope"]
    pub fn ipv6_addr_src_scope(addr: *const in6_addr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ipv6_hdr"]
    pub fn ipv6_hdr(skb: *const sk_buff) -> *mut ipv6hdr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_is_nan_oui"]
    pub fn is_nan_oui(frm: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_is_noise_floor_invalid"]
    pub fn is_noise_floor_invalid(noise_floor: u32) -> bool;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_put(kobj: *mut kobject);
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_kstrtos32"]
    pub fn kstrtos32(s: *const u8, base: u32, res: *mut i32) -> i32;
    pub fn kstrtos8(s: *const u8, base: u32, res: *mut i8) -> i32;
    pub fn kstrtou16(s: *const u8, base: u32, res: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn kstrtou8(s: *const u8, base: u32, res: *mut u8) -> i32;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    pub fn mac_pton(s: *const u8, mac: *mut u8) -> bool;
    pub fn mac_register_session_open_close_cb(mac_handle: *mut opaque_mac_handle, close_session: Option<unsafe extern "C" fn(u8) -> u32>, callback: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, *mut csr_roam_info, u32, u32) -> u32>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_might_fault"]
    pub fn might_fault();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ml_peerlist_lock_acquire"]
    pub fn ml_peerlist_lock_acquire(ml_peerlist: *mut wlan_mlo_peer_list);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ml_peerlist_lock_release"]
    pub fn ml_peerlist_lock_release(ml_peerlist: *mut wlan_mlo_peer_list);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_mlme_check_index_setparam"]
    pub fn mlme_check_index_setparam(param: *mut dev_set_param, paramid: u32, paramvalue: u32, index: u8, n_params: u8) -> u32;
    pub fn mlme_get_dynamic_vdev_config(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains;
    pub fn mlme_get_is_mscs_req_sent(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_get_peer_phymode(psoc: *mut wlan_objmgr_psoc, mac: *mut u8, peer_phymode: *mut u32) -> u32;
    pub fn mlme_get_psoc_ext_obj_fl(psoc: *mut wlan_objmgr_psoc, func: *const u8, line: u32) -> *mut wlan_mlme_psoc_ext_obj;
    pub fn mlme_set_bigtk_support(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_is_mscs_req_sent(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_roam_policy(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_policy: u32);
    pub fn mlme_set_roam_trigger_bitmap(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, val: u32);
    pub fn mlo_ap_vdev_attach(vdev: *mut wlan_objmgr_vdev, link_id: u8, vdev_count: u16) -> bool;
    pub fn mlo_ap_vdev_detach(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_defer_set_keys(vdev: *mut wlan_objmgr_vdev, link_id: u8, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_mlo_dev_lock_acquire"]
    pub fn mlo_dev_lock_acquire(mldev: *mut wlan_mlo_dev_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_mlo_dev_lock_release"]
    pub fn mlo_dev_lock_release(mldev: *mut wlan_mlo_dev_context);
    pub fn mlo_get_link_mac_addr_from_reassoc_rsp(vdev: *mut wlan_objmgr_vdev, link_mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn mlo_get_mlpeer(ml_dev: *mut wlan_mlo_dev_context, ml_addr: *const qdf_mac_addr) -> *mut wlan_mlo_peer_context;
    pub fn mlo_get_mlstats_vdev_params(psoc: *mut wlan_objmgr_psoc, info: *mut mlo_stats_vdev_params, vdev_id: u8) -> u32;
    pub fn mlo_get_vdev_by_link_id(vdev: *mut wlan_objmgr_vdev, link_id: u8, id: u32) -> *mut wlan_objmgr_vdev;
    pub fn mlo_is_set_key_defered(vdev: *mut wlan_objmgr_vdev, link_id: u8) -> bool;
    pub fn mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: i32) -> *mut mlo_link_info;
    pub fn mlo_mgr_get_per_link_chan_info(vdev: *mut wlan_objmgr_vdev, link_id: i32, chan_info: *mut wlan_channel) -> i32;
    pub fn mlo_mgr_is_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_mgr_update_link_info_mac_addr(vdev: *mut wlan_objmgr_vdev, ml_mac_update: *mut wlan_mlo_link_mac_update);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_mlo_peer_lock_acquire"]
    pub fn mlo_peer_lock_acquire(mlpeer: *mut wlan_mlo_peer_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_mlo_peer_lock_release"]
    pub fn mlo_peer_lock_release(mlpeer: *mut wlan_mlo_peer_context);
    pub fn mlo_release_vdev_ref(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_roam_is_auth_status_connected(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlo_roam_link_connect_notify(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn mlo_sta_get_vdev_list(vdev: *mut wlan_objmgr_vdev, vdev_count: *mut u16, wlan_vdev_list: *mut *mut wlan_objmgr_vdev);
    pub fn mlo_ttlm_send_cmd_register_resp_cb(vdev: *mut wlan_objmgr_vdev, req: *mut ttlm_send_cmd_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn nan_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nan_get_psoc_priv_obj"]
    pub fn nan_get_psoc_priv_obj(psoc: *mut wlan_objmgr_psoc) -> *mut nan_psoc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nan_get_vdev_priv_obj"]
    pub fn nan_get_vdev_priv_obj(vdev: *mut wlan_objmgr_vdev) -> *mut nan_vdev_priv_obj;
    pub fn nan_init() -> u32;
    pub fn nan_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn nan_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_netlink_kernel_create"]
    pub fn netlink_kernel_create(net: *mut net, unit: i32, cfg: *mut netlink_kernel_cfg) -> *mut sock;
    pub fn netlink_kernel_release(sk: *mut sock);
    pub fn netlink_register_notifier(nb: *mut notifier_block) -> i32;
    pub fn netlink_unregister_notifier(nb: *mut notifier_block) -> i32;
    pub fn nl_srv_bcast(skb: *mut sk_buff, mcgroup_id: i32, app_id: i32) -> i32;
    pub fn nl_srv_exit();
    pub fn nl_srv_ucast(skb: *mut sk_buff, dst_pid: i32, flag: i32, app_id: i32, mcgroup_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_attr_size"]
    pub fn nla_attr_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_get_flag"]
    pub fn nla_get_flag(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_get_s32"]
    pub fn nla_get_s32(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_get_s8"]
    pub fn nla_get_s8(nla: *const nlattr) -> i8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_get_u16"]
    pub fn nla_get_u16(nla: *const nlattr) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_get_u64"]
    pub fn nla_get_u64(nla: *const nlattr) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_nest_end"]
    pub fn nla_nest_end(skb: *mut sk_buff, start: *mut nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_nest_start"]
    pub fn nla_nest_start(skb: *mut sk_buff, attrtype: i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_next"]
    pub fn nla_next(nla: *const nlattr, remaining: *mut i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_ok"]
    pub fn nla_ok(nla: *const nlattr, remaining: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_flag"]
    pub fn nla_put_flag(skb: *mut sk_buff, attrtype: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_s32"]
    pub fn nla_put_s32(skb: *mut sk_buff, attrtype: i32, value: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_s8"]
    pub fn nla_put_s8(skb: *mut sk_buff, attrtype: i32, value: i8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_string"]
    pub fn nla_put_string(skb: *mut sk_buff, attrtype: i32, str: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_u16"]
    pub fn nla_put_u16(skb: *mut sk_buff, attrtype: i32, value: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_u64_64bit"]
    pub fn nla_put_u64_64bit(skb: *mut sk_buff, attrtype: i32, value: u64, padattr: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_total_size_64bit"]
    pub fn nla_total_size_64bit(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nla_type"]
    pub fn nla_type(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nlmsg_data"]
    pub fn nlmsg_data(nlh: *const nlmsghdr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nlmsg_hdr"]
    pub fn nlmsg_hdr(skb: *const sk_buff) -> *mut nlmsghdr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_nlmsg_put"]
    pub fn nlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, r#type: i32, payload: i32, flags: i32) -> *mut nlmsghdr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_num_possible_cpus"]
    pub fn num_possible_cpus() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ocb_psoc_disable"]
    pub fn ocb_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ocb_psoc_enable"]
    pub fn ocb_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ol_cds_free"]
    pub fn ol_cds_free();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ol_cds_init"]
    pub fn ol_cds_init(qdf_dev: *mut __qdf_device, hif_ctx: *mut core::ffi::c_void) -> u32;
    pub fn ol_deregister_timestamp_callback();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ol_init_ini_config"]
    pub fn ol_init_ini_config(ol_ctx: *mut ol_context, cfg: *mut ol_config_info);
    pub fn ol_register_timestamp_callback(ol_tx_timestamp_cb: Option<unsafe extern "C" fn(u32, *mut sk_buff, u64) -> i32>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ol_set_fw_crashed_cb"]
    pub fn ol_set_fw_crashed_cb(ol_ctx: *mut ol_context, callback_fn: Option<unsafe extern "C" fn()>);
    pub fn os_if_dp_flow_classify_result(wiphy: *mut wiphy, data: *const core::ffi::c_void, data_len: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_os_if_dp_local_pkt_capture_stop"]
    pub fn os_if_dp_local_pkt_capture_stop(psoc: *mut wlan_objmgr_psoc, opmode: u32) -> u32;
    pub fn os_if_dp_register_hdd_callbacks(psoc: *mut wlan_objmgr_psoc, cb_obj: *mut wlan_dp_psoc_callbacks);
    pub fn os_if_dp_service_class_cmd(wiphy: *mut wiphy, data: *const core::ffi::c_void, data_len: i32) -> u32;
    pub fn os_if_fwol_get_elna_bypass(vdev: *mut wlan_objmgr_vdev, skb: *mut sk_buff, attr: *const nlattr) -> i32;
    pub fn os_if_fwol_get_thermal_stats_req(psoc: *mut wlan_objmgr_psoc, req: u32, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut thermal_throttle_info)>, context: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_os_if_fwol_send_dscp_up_map_to_fw"]
    pub fn os_if_fwol_send_dscp_up_map_to_fw(vdev: *mut wlan_objmgr_vdev, dscp_to_up_map: *mut u32) -> i32;
    pub fn os_if_fwol_set_elna_bypass(vdev: *mut wlan_objmgr_vdev, attr: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_os_if_lpc_mon_intf_creation_allowed"]
    pub fn os_if_lpc_mon_intf_creation_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn os_if_nan_ndi_session_end(vdev: *mut wlan_objmgr_vdev);
    pub fn os_if_nan_post_ndi_create_rsp(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, success: bool);
    pub fn os_if_nan_post_ndi_delete_rsp(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, success: bool);
    pub fn os_if_nan_process_ndp_cmd(psoc: *mut wlan_objmgr_psoc, data: *const core::ffi::c_void, data_len: i32, is_ndp_allowed: bool, wdev: *mut wireless_dev) -> i32;
    pub fn os_if_nan_register_hdd_callbacks(psoc: *mut wlan_objmgr_psoc, cb_obj: *mut nan_callbacks) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_os_if_nan_set_ndi_state"]
    pub fn os_if_nan_set_ndi_state(vdev: *mut wlan_objmgr_vdev, state: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_os_if_nan_set_ndp_create_transaction_id"]
    pub fn os_if_nan_set_ndp_create_transaction_id(vdev: *mut wlan_objmgr_vdev, val: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_os_if_nan_set_ndp_delete_transaction_id"]
    pub fn os_if_nan_set_ndp_delete_transaction_id(vdev: *mut wlan_objmgr_vdev, val: u16) -> u32;
    pub fn os_if_process_nan_req(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn os_if_qmi_register_callbacks(psoc: *mut wlan_objmgr_psoc, cb_obj: *mut wlan_qmi_psoc_callbacks);
    pub fn os_if_qmi_wfds_send_ut_cmd_req_msg(cmd_info: *mut os_if_qmi_wfds_ut_cmd_info) -> u32;
    pub fn os_if_spectral_netlink_deinit(pdev: *mut wlan_objmgr_pdev);
    pub fn os_if_spectral_netlink_init(pdev: *mut wlan_objmgr_pdev);
    pub fn os_if_telemetry_stats_service(vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> u32;
    pub fn os_if_wifi_pos_deregister_nl() -> i32;
    pub fn os_if_wifi_pos_register_nl() -> i32;
    pub fn osif_cm_connect(dev: *mut net_device, vdev: *mut wlan_objmgr_vdev, req: *const cfg80211_connect_params, params: *const osif_connect_params) -> i32;
    pub fn osif_cm_disconnect(dev: *mut net_device, vdev: *mut wlan_objmgr_vdev, reason: u16) -> i32;
    pub fn osif_cm_disconnect_sync(vdev: *mut wlan_objmgr_vdev, reason: u16) -> i32;
    pub fn osif_cm_get_fils_auth_type(auth: u32) -> u32;
    pub fn osif_cm_mac_to_qca_connect_fail_reason(internal_reason: u32) -> u32;
    pub fn osif_cm_mac_to_qca_reason(internal_reason: u32) -> u32;
    pub fn osif_cm_osif_priv_deinit(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn osif_cm_osif_priv_init(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn osif_cm_register_cb() -> u32;
    pub fn osif_cm_reset_legacy_cb();
    pub fn osif_cm_set_legacy_cb(osif_legacy_ops: *mut osif_cm_ops);
    pub fn osif_dp_get_nud_stats(wiphy: *mut wiphy, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_osif_dp_lro_set_reset"]
    pub fn osif_dp_lro_set_reset(vdev: *mut wlan_objmgr_vdev, enable_flag: u8) -> u32;
    pub fn osif_dp_mark_pkt_type(skb: *mut sk_buff);
    pub fn osif_dp_nud_register_netevent_notifier(psoc: *mut wlan_objmgr_psoc) -> i32;
    pub fn osif_dp_nud_unregister_netevent_notifier(psoc: *mut wlan_objmgr_psoc);
    pub fn osif_dp_set_nud_stats(wiphy: *mut wiphy, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn osif_driver_sync_destroy(driver_sync: *mut osif_driver_sync);
    pub fn osif_driver_sync_register(driver_sync: *mut osif_driver_sync);
    pub fn osif_driver_sync_trans_stop(driver_sync: *mut osif_driver_sync);
    pub fn osif_driver_sync_unregister() -> *mut osif_driver_sync;
    pub fn osif_driver_sync_wait_for_ops(driver_sync: *mut osif_driver_sync);
    pub fn osif_get_vdev_sync_arr() -> *mut osif_vdev_sync;
    pub fn osif_ll_lt_sap_deliver_audio_transport_switch_resp(vdev: *mut wlan_objmgr_vdev, req_type: u32, status: u32) -> u32;
    pub fn osif_ll_lt_sap_high_ap_availability(vdev: *mut wlan_objmgr_vdev, operation: u32, duration: u32, cookie: u16) -> u32;
    pub fn osif_ll_lt_sap_request_for_audio_transport_switch(vdev: *mut wlan_objmgr_vdev, req_type: u32) -> u32;
    pub fn osif_ll_sap_register_cb() -> u32;
    pub fn osif_ll_sap_unregister_cb();
    pub fn osif_nl_to_crypto_cipher_type(cipher: u32) -> u32;
    pub fn osif_p2p_noa_cancel(adapter: *mut hdd_adapter, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn osif_p2p_parse_noa_params(adapter: *mut hdd_adapter, noa: *mut p2p_ps_config, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn osif_psoc_sync_destroy(psoc_sync: *mut osif_psoc_sync);
    pub fn osif_psoc_sync_register(dev: *mut device, psoc_sync: *mut osif_psoc_sync);
    pub fn osif_psoc_sync_trans_resume(dev: *mut device, out_psoc_sync: *mut *mut osif_psoc_sync) -> i32;
    pub fn osif_psoc_sync_trans_stop(psoc_sync: *mut osif_psoc_sync);
    pub fn osif_psoc_sync_unregister(dev: *mut device) -> *mut osif_psoc_sync;
    pub fn osif_psoc_sync_wait_for_ops(psoc_sync: *mut osif_psoc_sync);
    pub fn osif_request_alloc(params: *const osif_request_params) -> *mut osif_request;
    pub fn osif_request_complete(request: *mut osif_request);
    pub fn osif_request_cookie(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_get(cookie: *mut core::ffi::c_void) -> *mut osif_request;
    pub fn osif_request_manager_deinit();
    pub fn osif_request_manager_init();
    pub fn osif_request_priv(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_put(request: *mut osif_request);
    pub fn osif_request_wait_for_response(request: *mut osif_request) -> i32;
    pub fn osif_sync_deinit();
    pub fn osif_sync_init();
    pub fn osif_twt_clear_session_traffic_stats(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_concurrency_update_handler(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev);
    pub fn osif_twt_get_capabilities(vdev: *mut wlan_objmgr_vdev) -> i32;
    pub fn osif_twt_get_session_req(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_get_session_traffic_stats(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_nudge_req(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_pause_req(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_register_cb() -> u32;
    pub fn osif_twt_resume_req(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_sap_teardown_req(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_send_requestor_enable_cmd(psoc: *mut wlan_objmgr_psoc, pdev_id: u8) -> i32;
    pub fn osif_twt_send_responder_disable_cmd(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, reason: u32) -> i32;
    pub fn osif_twt_send_responder_enable_cmd(psoc: *mut wlan_objmgr_psoc, pdev_id: u8) -> i32;
    pub fn osif_twt_set_param(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_setup_req(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_sta_teardown_req(vdev: *mut wlan_objmgr_vdev, twt_param_attr: *mut nlattr) -> i32;
    pub fn osif_twt_teardown_in_ps_disable(psoc: *mut wlan_objmgr_psoc, mac_addr: *mut qdf_mac_addr, vdev_id: u8);
    pub fn osif_vdev_cache_command(vdev_sync: *mut osif_vdev_sync, cmd_id: u8);
    pub fn osif_vdev_get_cached_cmd(vdev_sync: *mut osif_vdev_sync) -> u8;
    pub fn osif_vdev_mgr_register_cb() -> u32;
    pub fn osif_vdev_mgr_reset_legacy_cb();
    pub fn osif_vdev_mgr_set_legacy_cb(osif_legacy_ops: *mut osif_vdev_mgr_ops);
    pub fn osif_vdev_sync_create(dev: *mut device, out_vdev_sync: *mut *mut osif_vdev_sync) -> i32;
    pub fn osif_vdev_sync_destroy(vdev_sync: *mut osif_vdev_sync);
    pub fn osif_vdev_sync_register(net_dev: *mut net_device, vdev_sync: *mut osif_vdev_sync);
    pub fn osif_vdev_sync_trans_stop(vdev_sync: *mut osif_vdev_sync);
    pub fn osif_vdev_sync_unregister(net_dev: *mut net_device) -> *mut osif_vdev_sync;
    pub fn osif_vdev_sync_wait_for_ops(vdev_sync: *mut osif_vdev_sync);
    pub fn p2p_peer_authorized(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut u8);
    pub fn p2p_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn p2p_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn param_get_int(buffer: *mut u8, kp: *const kernel_param) -> i32;
    pub fn param_get_string(buffer: *mut u8, kp: *const kernel_param) -> i32;
    pub fn param_set_copystring(val: *const u8, kp: *const kernel_param) -> i32;
    pub fn param_set_int(val: *const u8, kp: *const kernel_param) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn pld_auto_resume(dev: *mut device) -> i32;
    pub fn pld_auto_suspend(dev: *mut device) -> i32;
    pub fn pld_deinit();
    pub fn pld_get_bus_type(dev: *mut device) -> i32;
    pub fn pld_get_soc_info(dev: *mut device, info: *mut pld_soc_info) -> i32;
    pub fn pld_get_thermal_state(dev: *mut device, thermal_state: *mut u64, mon_id: i32) -> i32;
    pub fn pld_get_wifi_kobj(dev: *mut device) -> *mut kobject;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_pld_get_wlan_derived_mac_address"]
    pub fn pld_get_wlan_derived_mac_address(dev: *mut device, num: *mut u32) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_pld_get_wlan_mac_address"]
    pub fn pld_get_wlan_mac_address(dev: *mut device, num: *mut u32) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_pld_get_wlan_unsafe_channel"]
    pub fn pld_get_wlan_unsafe_channel(dev: *mut device, unsafe_ch_list: *mut u16, ch_count: *mut u16, buf_len: u16) -> i32;
    pub fn pld_idle_restart(dev: *mut device, restart_cb: Option<unsafe extern "C" fn(*mut device) -> i32>) -> i32;
    pub fn pld_idle_shutdown(dev: *mut device, shutdown_cb: Option<unsafe extern "C" fn(*mut device) -> i32>) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_pld_increment_driver_load_cnt"]
    pub fn pld_increment_driver_load_cnt(dev: *mut device);
    pub fn pld_init() -> i32;
    pub fn pld_is_fw_rejuvenate(dev: *mut device) -> i32;
    pub fn pld_is_ipa_offload_disabled(dev: *mut device) -> i32;
    pub fn pld_is_ipa_shared_smmu_enable(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_pld_is_low_power_mode"]
    pub fn pld_is_low_power_mode(dev: *mut device) -> i32;
    pub fn pld_is_pdr(dev: *mut device) -> i32;
    pub fn pld_oem_event_smem_write(dev: *mut device, flags: i32, data: *const u8, len: u32) -> i32;
    pub fn pld_power_off(dev: *mut device) -> i32;
    pub fn pld_power_on(dev: *mut device) -> i32;
    pub fn pld_qmi_send_get(dev: *mut device) -> i32;
    pub fn pld_qmi_send_put(dev: *mut device) -> i32;
    pub fn pld_register_driver(ops: *mut pld_driver_ops) -> i32;
    pub fn pld_remove_pm_qos(dev: *mut device);
    pub fn pld_request_pm_qos(dev: *mut device, qos_val: u32);
    pub fn pld_reset_tsf_sync_period(dev: *mut device);
    pub fn pld_set_fw_log_mode(dev: *mut device, fw_log_mode: u8) -> i32;
    pub fn pld_set_mode(mode: u8) -> i32;
    pub fn pld_set_pcie_gen_speed(dev: *mut device, pcie_gen_speed: u8) -> i32;
    pub fn pld_set_tsf_sync_period(dev: *mut device, val: u32);
    pub fn pld_set_wfc_mode(dev: *mut device, wfc_mode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_pld_set_wlan_unsafe_channel"]
    pub fn pld_set_wlan_unsafe_channel(dev: *mut device, unsafe_ch_list: *mut u16, ch_count: u16) -> i32;
    pub fn pld_socinfo_get_serial_number(dev: *mut device) -> u32;
    pub fn pld_thermal_register(dev: *mut device, max_state: u64, mon_id: i32) -> i32;
    pub fn pld_thermal_unregister(dev: *mut device, mon_id: i32);
    pub fn pld_unregister_driver();
    pub fn pld_wlan_hw_enable() -> i32;
    pub fn pmo_deinit() -> u32;
    pub fn pmo_init() -> u32;
    pub fn pmo_tgt_is_target_suspended(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn pmo_vdev_ready(vdev: *mut wlan_objmgr_vdev, bridgeaddr: *mut qdf_mac_addr) -> u32;
    pub fn policy_mgr_2_freq_always_on_same_mac(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_3_freq_always_on_same_mac(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32, freq_3: u32) -> bool;
    pub fn policy_mgr_allow_concurrency(psoc: *mut wlan_objmgr_psoc, mode: u32, ch_freq: u32, bw: u32, ext_flags: u32, vdev_id: u8) -> bool;
    pub fn policy_mgr_allow_concurrency_csa(psoc: *mut wlan_objmgr_psoc, mode: u32, ch_freq: u32, bw: u32, vdev_id: u32, forced: bool, reason: u32) -> bool;
    pub fn policy_mgr_ap_csa_end(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, failed: bool, update_target: bool);
    pub fn policy_mgr_ap_csa_request(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, curr_ch_freq: u32, csa_reason: u32, target_chan_freq: u32, target_bw: u32, forced: bool, always_wait_set_link: bool) -> u32;
    pub fn policy_mgr_are_2_freq_on_same_mac(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_are_sbs_chan(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_change_mcc_go_beacon_interval(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dev_mode: u32) -> u32;
    pub fn policy_mgr_change_sap_channel_with_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ch_freq: u32, ch_width: u32, forced: bool) -> u32;
    pub fn policy_mgr_check_and_stop_opportunistic_timer(psoc: *mut wlan_objmgr_psoc, id: u8);
    pub fn policy_mgr_check_bw_with_unsafe_chan_freq(psoc: *mut wlan_objmgr_psoc, center_freq: u32, ch_width: u32) -> bool;
    pub fn policy_mgr_check_concurrent_intf_and_restart_sap(psoc: *mut wlan_objmgr_psoc, is_acs_mode: bool);
    pub fn policy_mgr_check_mon_concurrency(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_check_sap_go_force_scc(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, reason_code: u32) -> u32;
    pub fn policy_mgr_check_sap_restart(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn policy_mgr_checkn_update_hw_mode_single_mac_mode(psoc: *mut wlan_objmgr_psoc, ch_freq: u32);
    pub fn policy_mgr_clear_concurrency_mode(psoc: *mut wlan_objmgr_psoc, mode: u32);
    pub fn policy_mgr_concurrent_sta_on_different_mac(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_current_concurrency_is_mcc(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_current_connections_update(psoc: *mut wlan_objmgr_psoc, session_id: u32, ch_freq: u32, reason: u32, request_id: u32) -> u32;
    pub fn policy_mgr_decr_session_set_pcl(psoc: *mut wlan_objmgr_psoc, mode: u32, session_id: u8);
    pub fn policy_mgr_deinit() -> u32;
    pub fn policy_mgr_deregister_hdd_cb(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_deregister_mode_change_cb(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_find_if_fw_supports_dbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_flush_deferred_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn policy_mgr_get_active_vdev_bitmap(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_alternate_channel_for_sap(psoc: *mut wlan_objmgr_psoc, sap_vdev_id: u8, sap_ch_freq: u32, pref_band: u32) -> u32;
    pub fn policy_mgr_get_ap_6ghz_capable(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, conn_flag: *mut u32) -> bool;
    pub fn policy_mgr_get_beaconing_mode_count(psoc: *mut wlan_objmgr_psoc, list: *mut u32) -> u32;
    pub fn policy_mgr_get_bw(chan_width: u32) -> u32;
    pub fn policy_mgr_get_chan_by_session_id(psoc: *mut wlan_objmgr_psoc, session_id: u8, ch_freq: *mut u32) -> u32;
    pub fn policy_mgr_get_channel(psoc: *mut wlan_objmgr_psoc, mode: u32, vdev_id: *mut u32) -> u32;
    pub fn policy_mgr_get_conc_ext_flags(vdev: *mut wlan_objmgr_vdev, force_mlo: bool) -> u32;
    pub fn policy_mgr_get_conc_vdev_on_same_mac(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, mac_id: u8) -> u32;
    pub fn policy_mgr_get_concurrency_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_conn_info(len: *mut u32) -> *mut policy_mgr_conc_connection_info;
    pub fn policy_mgr_get_connection_count(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_connection_info(psoc: *mut wlan_objmgr_psoc, info: *mut connection_info) -> u32;
    pub fn policy_mgr_get_dbs_hw_modes(psoc: *mut wlan_objmgr_psoc, one_by_one_dbs: *mut bool, two_by_two_dbs: *mut bool) -> u32;
    pub fn policy_mgr_get_dfs_beaconing_session_id(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_dfs_master_dynamic_enabled(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_get_ll_lt_sap_freq(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_mac_id_by_session_id(psoc: *mut wlan_objmgr_psoc, session_id: u8, mac_id: *mut u8) -> u32;
    pub fn policy_mgr_get_mcc_operating_channel(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_mode_specific_conn_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8, mode: u32) -> u32;
    pub fn policy_mgr_get_nondfs_preferred_channel(psoc: *mut wlan_objmgr_psoc, mode: u32, for_existing_conn: bool, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_original_bw_for_sap_restart(psoc: *mut wlan_objmgr_psoc, use_sap_original_bw: *mut bool) -> u32;
    pub fn policy_mgr_get_pcl(psoc: *mut wlan_objmgr_psoc, mode: u32, pcl_channels: *mut u32, len: *mut u32, pcl_weight: *mut u8, weight_len: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_get_pcl_ch_list_for_ll_sap(psoc: *mut wlan_objmgr_psoc, pcl: *mut policy_mgr_pcl_list, vdev_id: u8, info: *mut connection_info, connection_count: *mut u8) -> u32;
    pub fn policy_mgr_get_sap_force_20mhz_for_country_id(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, freq: u32) -> bool;
    pub fn policy_mgr_get_sap_go_count_on_mac(psoc: *mut wlan_objmgr_psoc, list: *mut u32, mac_id: u8) -> u32;
    pub fn policy_mgr_get_sap_mode_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8) -> u32;
    pub fn policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc: *mut wlan_objmgr_psoc, sta_sap_scc_on_dfs_chnl: *mut u8) -> u32;
    pub fn policy_mgr_get_updated_scan_and_fw_mode_config(psoc: *mut wlan_objmgr_psoc, scan_config: *mut u32, fw_mode_config: *mut u32, dual_mac_disable_ini: u32, channel_select_logic_conc: u32) -> u32;
    pub fn policy_mgr_get_valid_chan_weights(psoc: *mut wlan_objmgr_psoc, weight: *mut policy_mgr_pcl_chan_weights, mode: u32, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn policy_mgr_get_valid_chans(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, list_len: *mut u32) -> u32;
    pub fn policy_mgr_go_scc_enforced(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_incr_active_session(psoc: *mut wlan_objmgr_psoc, mode: u32, session_id: u8, update_flow_pool_map: bool);
    pub fn policy_mgr_init() -> u32;
    pub fn policy_mgr_init_sap_mandatory_chan(psoc: *mut wlan_objmgr_psoc, org_ch_freq: u32);
    pub fn policy_mgr_is_6ghz_conc_mode_supported(psoc: *mut wlan_objmgr_psoc, mode: u32) -> bool;
    pub fn policy_mgr_is_ap_ap_mcc_allow(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, ch_freq: u32, ch_width: u32, con_vdev_id: *mut u8, con_freq: *mut u32) -> bool;
    pub fn policy_mgr_is_beaconing_mode(mode: u32) -> bool;
    pub fn policy_mgr_is_chan_switch_in_progress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_current_hwmode_dbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_current_hwmode_sbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_dbs_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_dnsc_set(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn policy_mgr_is_force_scc(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_go_scc_strict(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_dbs_2x2_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_dbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_emlsr_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_mode_change_in_progress(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_is_hw_sbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_interband_mcc_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_mcc_in_24G(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_mlo_sap_concurrency_allowed(psoc: *mut wlan_objmgr_psoc, is_new_vdev_mlo: bool, new_vdev_id: u8) -> bool;
    pub fn policy_mgr_is_multi_sap_allowed_on_same_band(pdev: *mut wlan_objmgr_pdev, mode: u32, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_restart_sap_required(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, freq: u32, scc_mode: u32) -> bool;
    pub fn policy_mgr_is_safe_channel(psoc: *mut wlan_objmgr_psoc, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_sap_allowed_on_dfs_freq(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_sap_go_interface_allowed_on_indoor(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_sap_override_dfs_required(pdev: *mut wlan_objmgr_pdev, chan_freq: u32, ch_width: u32, acs_start_freq: u32, acs_end_freq: u32, puncture_enable: bool, con_vdev_id: *mut u32, con_ch_freq: *mut u32) -> bool;
    pub fn policy_mgr_is_sap_restart_required_after_sta_disconnect(psoc: *mut wlan_objmgr_psoc, sap_vdev_id: u32, intf_ch_freq: *mut u32, is_acs_mode: bool) -> bool;
    pub fn policy_mgr_is_scan_simultaneous_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_scc_with_this_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_is_set_link_in_progress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_active_connection_exists(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_gc_active_on_mac(psoc: *mut wlan_objmgr_psoc, mac_id: u8) -> bool;
    pub fn policy_mgr_is_sta_mon_concurrency(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_present_on_freq(psoc: *mut wlan_objmgr_psoc, vdev_id: *mut u8, ch_freq: u32, ch_width: *mut u32) -> bool;
    pub fn policy_mgr_is_sta_sap_scc(psoc: *mut wlan_objmgr_psoc, sap_freq: u32, check_for_inactive_links: bool) -> bool;
    pub fn policy_mgr_is_vdev_ll_lt_sap(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> bool;
    pub fn policy_mgr_ll_lt_sap_allow_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, target_freq: u32, pm_con_mode: u32) -> bool;
    pub fn policy_mgr_ll_lt_sap_restart_concurrent_sap(psoc: *mut wlan_objmgr_psoc, event: u32);
    pub fn policy_mgr_mode_get_macid_by_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> u32;
    pub fn policy_mgr_mode_specific_connection_count(psoc: *mut wlan_objmgr_psoc, mode: u32, list: *mut u32) -> u32;
    pub fn policy_mgr_mode_specific_num_active_sessions(psoc: *mut wlan_objmgr_psoc, mode: u32, num_sessions: *mut u8) -> u32;
    pub fn policy_mgr_modify_pcl_for_p2p_ndp_concurrency(psoc: *mut wlan_objmgr_psoc, pcl: *mut weighed_pcl, num_pcl: *mut u32) -> u32;
    pub fn policy_mgr_modify_pcl_for_vlp_channels(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev, pcl: *mut weighed_pcl, num_pcl: u32) -> u32;
    pub fn policy_mgr_mon_sbs_mac0_freq(psoc: *mut wlan_objmgr_psoc, freq: u32) -> bool;
    pub fn policy_mgr_nan_sap_post_enable_conc_check(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_nan_sap_pre_enable_conc_check(psoc: *mut wlan_objmgr_psoc, mode: u32, ch_freq: u32) -> bool;
    pub fn policy_mgr_nan_sap_scc_on_unsafe_ch_chk(psoc: *mut wlan_objmgr_psoc, sap_freq: u32) -> bool;
    pub fn policy_mgr_process_force_scc_for_nan(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_qdf_opmode_to_pm_con_mode(psoc: *mut wlan_objmgr_psoc, device_mode: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_register_dp_cb(psoc: *mut wlan_objmgr_psoc, dp_cbacks: *mut policy_mgr_dp_cbacks) -> u32;
    pub fn policy_mgr_register_hdd_cb(psoc: *mut wlan_objmgr_psoc, hdd_cbacks: *mut policy_mgr_hdd_cbacks) -> u32;
    pub fn policy_mgr_register_mode_change_cb(psoc: *mut wlan_objmgr_psoc, mode_change_cb: Option<unsafe extern "C" fn() -> i32>) -> u32;
    pub fn policy_mgr_reset_connection_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_reset_sap_mandatory_channels(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_restart_opportunistic_timer(psoc: *mut wlan_objmgr_psoc, check_state: bool) -> u32;
    pub fn policy_mgr_set_chan_switch_complete_evt(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_set_concurrency_mode(psoc: *mut wlan_objmgr_psoc, mode: u32);
    pub fn policy_mgr_set_cur_conc_system_pref(psoc: *mut wlan_objmgr_psoc, conc_system_pref: u8);
    pub fn policy_mgr_set_dual_mac_fw_mode_config(psoc: *mut wlan_objmgr_psoc, dbs: u8, dfs: u8);
    pub fn policy_mgr_set_dual_mac_scan_config(psoc: *mut wlan_objmgr_psoc, dbs_val: u8, dbs_plus_agile_scan_val: u8, single_mac_scan_with_dbs_val: u8);
    pub fn policy_mgr_set_hw_mode_on_channel_switch(psoc: *mut wlan_objmgr_psoc, session_id: u8) -> u32;
    pub fn policy_mgr_set_pcl_for_existing_combo(psoc: *mut wlan_objmgr_psoc, mode: u32, vdev_id: u8);
    pub fn policy_mgr_set_sap_mandatory_channels(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, len: u32) -> u32;
    pub fn policy_mgr_set_user_cfg(psoc: *mut wlan_objmgr_psoc, user_cfg: *mut policy_mgr_user_cfg) -> u32;
    pub fn policy_mgr_soc_set_dual_mac_cfg_cb(status: u32, scan_config: u32, fw_mode_config: u32);
    pub fn policy_mgr_sr_same_mac_conc_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_valid_sap_conc_channel_check(psoc: *mut wlan_objmgr_psoc, con_ch_freq: *mut u32, sap_ch_freq: u32, sap_vdev_id: u8, ch_params: *mut ch_params) -> u32;
    pub fn policy_mgr_wait_chan_switch_complete_evt(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_wait_for_connection_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_will_freq_lead_to_mcc(psoc: *mut wlan_objmgr_psoc, freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn preempt_schedule();
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn ptt_sock_activate_svc();
    pub fn ptt_sock_deactivate_svc();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qca_wlan_ac_to_sme_qos"]
    pub fn qca_wlan_ac_to_sme_qos(priority: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_alloc_high_prior_ordered_workqueue"]
    pub fn qdf_alloc_high_prior_ordered_workqueue(name: *mut u8) -> *mut workqueue_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_clear_bit"]
    pub fn qdf_atomic_clear_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_dec"]
    pub fn qdf_atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_dec_and_test"]
    pub fn qdf_atomic_dec_and_test(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_dec_return"]
    pub fn qdf_atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_inc"]
    pub fn qdf_atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_inc_return"]
    pub fn qdf_atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_init"]
    pub fn qdf_atomic_init(v: *mut atomic_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_read"]
    pub fn qdf_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_set"]
    pub fn qdf_atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_set_bit"]
    pub fn qdf_atomic_set_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_test_bit"]
    pub fn qdf_atomic_test_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_cancel_work"]
    pub fn qdf_cancel_work(work: *mut __qdf_work_t) -> bool;
    pub fn qdf_complete_wait_events();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_copy_macaddr"]
    pub fn qdf_copy_macaddr(dst_addr: *mut qdf_mac_addr, src_addr: *const qdf_mac_addr);
    pub fn qdf_cpuhp_deinit() -> u32;
    pub fn qdf_cpuhp_init() -> u32;
    pub fn qdf_cpumask_clear(dstp: *mut cpumask);
    pub fn qdf_cpumask_copy(dstp: *mut cpumask, srcp: *const cpumask);
    pub fn qdf_cpumask_empty(srcp: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_create_work"]
    pub fn qdf_create_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn qdf_debugfs_create_file(name: *const u8, mode: u16, parent: *mut dentry, fops: *mut qdf_debugfs_fops) -> *mut dentry;
    pub fn qdf_debugfs_exit();
    pub fn qdf_debugfs_get_root() -> *mut dentry;
    pub fn qdf_debugfs_init() -> u32;
    pub fn qdf_debugfs_printf(file: *mut seq_file, f: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_delayed_work_feature_deinit"]
    pub fn qdf_delayed_work_feature_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_delayed_work_feature_init"]
    pub fn qdf_delayed_work_feature_init();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_destroy_work"]
    pub fn qdf_destroy_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_destroy_workqueue"]
    pub fn qdf_destroy_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_dma_invalid_buf_free"]
    pub fn qdf_dma_invalid_buf_free(dev: *mut core::ffi::c_void, domain: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_dma_invalid_buf_list_deinit"]
    pub fn qdf_dma_invalid_buf_list_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_dma_invalid_buf_list_init"]
    pub fn qdf_dma_invalid_buf_list_init();
    pub fn qdf_dma_mem_stats_read() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_do_div"]
    pub fn qdf_do_div(dividend: u64, divisor: u32) -> u64;
    pub fn qdf_dp_rx_skb_max_mem_stats_read() -> i32;
    pub fn qdf_dp_rx_skb_mem_stats_read() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_dp_trace_deinit"]
    pub fn qdf_dp_trace_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_dp_trace_dump_all"]
    pub fn qdf_dp_trace_dump_all(count: u32, pdev_id: u8);
    pub fn qdf_dp_tx_skb_max_mem_stats_read() -> i32;
    pub fn qdf_dp_tx_skb_mem_stats_read() -> i32;
    pub fn qdf_ether_addr_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void);
    pub fn qdf_event_create(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_destroy(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_list_destroy();
    pub fn qdf_event_list_init();
    pub fn qdf_event_reset(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set_all(event: *mut qdf_evt) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_ffs64"]
    pub fn qdf_ffs64(x: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_flush_work"]
    pub fn qdf_flush_work(work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_flush_workqueue"]
    pub fn qdf_flush_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_hweight16"]
    pub fn qdf_get_hweight16(w: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_hweight32"]
    pub fn qdf_get_hweight32(w: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_hweight8"]
    pub fn qdf_get_hweight8(w: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_log_timestamp"]
    pub fn qdf_get_log_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_log_timestamp_usecs"]
    pub fn qdf_get_log_timestamp_usecs() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_monotonic_boottime"]
    pub fn qdf_get_monotonic_boottime() -> u64;
    pub fn qdf_get_pidx() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_random_bytes"]
    pub fn qdf_get_random_bytes(buf: *mut core::ffi::c_void, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_smp_processor_id"]
    pub fn qdf_get_smp_processor_id() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_system_timestamp"]
    pub fn qdf_get_system_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_system_uptime"]
    pub fn qdf_get_system_uptime() -> u64;
    pub fn qdf_get_time_of_the_day_in_hr_min_sec_usec(tbuf: *mut u8, len: i32);
    pub fn qdf_get_time_of_the_day_ms() -> u64;
    pub fn qdf_get_time_of_the_day_us() -> u64;
    pub fn qdf_hang_event_notifier_call(v: u64, data: *mut core::ffi::c_void) -> u32;
    pub fn qdf_hang_event_register_notifier(nb: *mut qdf_notif_block) -> u32;
    pub fn qdf_hang_event_unregister_notifier(nb: *mut qdf_notif_block) -> u32;
    pub fn qdf_heap_mem_stats_read() -> i32;
    pub fn qdf_ipv4_parse(ipv4_str: *const u8, out_addr: *mut qdf_ipv4_addr) -> u32;
    pub fn qdf_is_driver_unloading() -> bool;
    pub fn qdf_is_fw_down() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_broadcast"]
    pub fn qdf_is_macaddr_broadcast(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_equal"]
    pub fn qdf_is_macaddr_equal(mac_addr1: *const qdf_mac_addr, mac_addr2: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_group"]
    pub fn qdf_is_macaddr_group(mac_addr: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_is_macaddr_zero"]
    pub fn qdf_is_macaddr_zero(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_list_create"]
    pub fn qdf_list_create(list: *mut qdf_list_s, max_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_list_destroy"]
    pub fn qdf_list_destroy(list: *mut qdf_list_s);
    pub fn qdf_list_empty(list: *mut qdf_list_s) -> bool;
    pub fn qdf_list_insert_back(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_front(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_peek_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_peek_next(list: *mut qdf_list_s, node: *mut list_head, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_node(list: *mut qdf_list_s, node_to_remove: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_list_size"]
    pub fn qdf_list_size(list: *mut qdf_list_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_log_timestamp_to_usecs"]
    pub fn qdf_log_timestamp_to_usecs(time: u64) -> u64;
    pub fn qdf_mac_parse(mac_str: *const u8, out_addr: *mut qdf_mac_addr) -> u32;
    pub fn qdf_mc_timer_destroy(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_get_current_state(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_init(timer: *mut qdf_mc_timer_s, timer_type: u32, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_mc_timer_manager_exit"]
    pub fn qdf_mc_timer_manager_exit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_mc_timer_manager_init"]
    pub fn qdf_mc_timer_manager_init();
    pub fn qdf_mc_timer_start(timer: *mut qdf_mc_timer_s, expiration_time: u32) -> u32;
    pub fn qdf_mc_timer_stop(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_stop_sync(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mem_check_prealloc_leaks();
    pub fn qdf_mem_cmp(left: *const core::ffi::c_void, right: *const core::ffi::c_void, size: u64) -> i32;
    pub fn qdf_mem_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_dp_rx_skb_cnt_read() -> i32;
    pub fn qdf_mem_dp_rx_skb_max_cnt_read() -> i32;
    pub fn qdf_mem_dp_tx_skb_cnt_read() -> i32;
    pub fn qdf_mem_dp_tx_skb_max_cnt_read() -> i32;
    pub fn qdf_mem_exit();
    pub fn qdf_mem_init();
    pub fn qdf_mem_malloc_flags() -> i32;
    pub fn qdf_mem_set(ptr: *mut core::ffi::c_void, num_bytes: u32, value: u32);
    pub fn qdf_mem_stats_init();
    pub fn qdf_mem_tx_desc_cnt_read() -> i32;
    pub fn qdf_mem_tx_desc_max_read() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_mem_zero"]
    pub fn qdf_mem_zero(ptr: *mut core::ffi::c_void, num_bytes: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_minidump_deinit"]
    pub fn qdf_minidump_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_minidump_init"]
    pub fn qdf_minidump_init();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_mtrace"]
    pub fn qdf_mtrace(src_module: u32, dst_module: u32, message_id: u16, vdev_id: u8, data: u32);
    pub fn qdf_mutex_acquire(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_create(lock: *mut qdf_lock_s, func: *const u8, line: i32) -> u32;
    pub fn qdf_mutex_destroy(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_release(lock: *mut qdf_lock_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_alloc_fl"]
    pub fn qdf_nbuf_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, prio: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_clone"]
    pub fn qdf_nbuf_clone(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_data"]
    pub fn qdf_nbuf_data(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_data_is_ipv4_mcast_pkt"]
    pub fn qdf_nbuf_data_is_ipv4_mcast_pkt(data: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_deinit_replenish_timer"]
    pub fn qdf_nbuf_deinit_replenish_timer();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_free"]
    pub fn qdf_nbuf_free(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_get_icmpv6_subtype"]
    pub fn qdf_nbuf_get_icmpv6_subtype(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_init_replenish_timer"]
    pub fn qdf_nbuf_init_replenish_timer();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_icmpv6_pkt"]
    pub fn qdf_nbuf_is_icmpv6_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_arp_pkt"]
    pub fn qdf_nbuf_is_ipv4_arp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_dhcp_pkt"]
    pub fn qdf_nbuf_is_ipv4_dhcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_eapol_pkt"]
    pub fn qdf_nbuf_is_ipv4_eapol_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_udp_pkt"]
    pub fn qdf_nbuf_is_ipv4_udp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_v6_pure_tcp_ack"]
    pub fn qdf_nbuf_is_ipv4_v6_pure_tcp_ack(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv6_dhcp_pkt"]
    pub fn qdf_nbuf_is_ipv6_dhcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv6_udp_pkt"]
    pub fn qdf_nbuf_is_ipv6_udp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_net_buf_debug_release_skb"]
    pub fn qdf_net_buf_debug_release_skb(net_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_net_update_net_device_dev_addr"]
    pub fn qdf_net_update_net_device_dev_addr(ndev: *mut net_device, src_addr: *const core::ffi::c_void, len: u64);
    pub fn qdf_op_callbacks_register(on_protect: Option<unsafe extern "C" fn(*mut *mut core::ffi::c_void, *const u8) -> i32>, on_unprotect: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8)>);
    pub fn qdf_opmode_str(opmode: u32) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_periodic_work_feature_deinit"]
    pub fn qdf_periodic_work_feature_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_periodic_work_feature_init"]
    pub fn qdf_periodic_work_feature_init();
    pub fn qdf_pm_system_wakeup();
    pub fn qdf_print_ctrl_cleanup(idx: u32) -> u32;
    pub fn qdf_print_ctrl_register(cinfo: *const category_info, custom_print_handler: *mut core::ffi::c_void, custom_ctx: *mut core::ffi::c_void, pctrl_name: *const u8) -> i32;
    pub fn qdf_print_set_category_verbose(idx: u32, category: u32, verbose: u32, is_set: bool) -> u32;
    pub fn qdf_print_setup() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_queue_work"]
    pub fn qdf_queue_work(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct, work: *mut __qdf_work_t) -> bool;
    pub fn qdf_register_debug_callback(module_id: u32, qdf_state_infocb: Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>);
    pub fn qdf_register_debugcb_init();
    pub fn qdf_rtpm_deregister(id: u32) -> u32;
    pub fn qdf_rtpm_put(r#type: u8, id: u32) -> u32;
    pub fn qdf_rtpm_register(id: u32, hif_rpm_cbk: Option<unsafe extern "C" fn()>) -> u32;
    pub fn qdf_rtpm_sync_resume() -> u32;
    pub fn qdf_runtime_lock_deinit(lock: *mut qdf_runtime_lock);
    pub fn qdf_runtime_pm_allow_suspend(lock: *mut qdf_runtime_lock) -> u32;
    pub fn qdf_runtime_pm_prevent_suspend(lock: *mut qdf_runtime_lock) -> u32;
    pub fn qdf_runtime_pm_prevent_suspend_sync(lock: *mut qdf_runtime_lock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_sched_work"]
    pub fn qdf_sched_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_set_macaddr_broadcast"]
    pub fn qdf_set_macaddr_broadcast(mac_addr: *mut qdf_mac_addr);
    pub fn qdf_set_pidx(pidx: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_set_smmu_fault_state"]
    pub fn qdf_set_smmu_fault_state(smmu_fault_state: bool);
    pub fn qdf_skb_max_mem_stats_read() -> i32;
    pub fn qdf_skb_total_mem_stats_read() -> i32;
    pub fn qdf_sleep(ms_interval: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_lock"]
    pub fn qdf_spin_lock(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_lock_bh"]
    pub fn qdf_spin_lock_bh(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_lock_irqsave"]
    pub fn qdf_spin_lock_irqsave(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_unlock"]
    pub fn qdf_spin_unlock(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_unlock_bh"]
    pub fn qdf_spin_unlock_bh(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spin_unlock_irqrestore"]
    pub fn qdf_spin_unlock_irqrestore(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spinlock_create"]
    pub fn qdf_spinlock_create(lock: *mut qdf_spinlock, func: *const u8, line: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_spinlock_destroy"]
    pub fn qdf_spinlock_destroy(lock: *mut qdf_spinlock);
    pub fn qdf_ssr_driver_dump_deinit() -> u32;
    pub fn qdf_ssr_driver_dump_init() -> u32;
    pub fn qdf_ssr_driver_dump_register_region(region_name: *mut u8, region_buffer: *mut core::ffi::c_void, region_size: u64) -> u32;
    pub fn qdf_ssr_driver_dump_retrieve_regions(input_array: *mut cnss_ssr_driver_dump_entry, num_entries_loaded: *mut u64) -> u32;
    pub fn qdf_ssr_driver_dump_unregister_region(region_name: *mut u8) -> u32;
    pub fn qdf_state_info_dump_all(buf: *mut u8, size: u16, driver_dump_size: *mut u16) -> u32;
    pub fn qdf_status_from_os_return(rc: i32) -> u32;
    pub fn qdf_status_to_os_return(status: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_cmp"]
    pub fn qdf_str_cmp(str1: *const u8, str2: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_eq"]
    pub fn qdf_str_eq(left: *const u8, right: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_lcopy"]
    pub fn qdf_str_lcopy(dest: *mut u8, src: *const u8, dest_size: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_len"]
    pub fn qdf_str_len(str: *const u8) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_str_ncmp"]
    pub fn qdf_str_ncmp(str1: *const u8, str2: *const u8, limit: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_msecs_to_ticks"]
    pub fn qdf_system_msecs_to_ticks(msecs: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_ticks"]
    pub fn qdf_system_ticks() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_ticks_to_msecs"]
    pub fn qdf_system_ticks_to_msecs(clock_ticks: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_time_after"]
    pub fn qdf_system_time_after(a: u64, b: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_system_time_before"]
    pub fn qdf_system_time_before(a: u64, b: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_talloc_feature_deinit"]
    pub fn qdf_talloc_feature_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_talloc_feature_init"]
    pub fn qdf_talloc_feature_init() -> u32;
    pub fn qdf_timer_get_multiplier() -> u32;
    pub fn qdf_timer_set_multiplier(multiplier: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_trace_deinit"]
    pub fn qdf_trace_deinit();
    pub fn qdf_trace_hex_dump(module: u32, level: u32, data: *mut core::ffi::c_void, buf_len: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_trace_init"]
    pub fn qdf_trace_init();
    pub fn qdf_trace_msg(module: u32, level: u32, str_format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_trace_spin_lock_init"]
    pub fn qdf_trace_spin_lock_init() -> u32;
    pub fn qdf_uint32_parse(int_str: *const u8, out_int: *mut u32) -> u32;
    pub fn qdf_uint8_array_parse(in_str: *const u8, out_array: *mut u8, array_size: u64, out_size: *mut u64) -> u32;
    pub fn qdf_wait_for_event_completion(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wait_single_event(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wake_lock_acquire(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_wake_lock_feature_deinit"]
    pub fn qdf_wake_lock_feature_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_wake_lock_feature_init"]
    pub fn qdf_wake_lock_feature_init();
    pub fn qdf_wake_lock_release(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_timeout_acquire(lock: *mut qdf_wake_lock, msec: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_qdf_zero_macaddr"]
    pub fn qdf_zero_macaddr(mac_addr: *mut qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_reciprocal_scale"]
    pub fn reciprocal_scale(val: u32, ep_ro: u32) -> u32;
    pub fn reg_get_psoc_obj(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_regulatory_psoc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_reg_is_chan_enum_invalid"]
    pub fn reg_is_chan_enum_invalid(chan_enum: u32) -> bool;
    pub fn register_cld_cmd_cb(cmd_id: u8, cb: Option<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>, cb_ctx: *mut core::ffi::c_void) -> i32;
    pub fn register_inet6addr_notifier(nb: *mut notifier_block) -> i32;
    pub fn register_inetaddr_notifier(nb: *mut notifier_block) -> i32;
    pub fn regulatory_set_wiphy_regd(wiphy: *mut wiphy, rd: *mut ieee80211_regdomain) -> i32;
    pub fn regulatory_set_wiphy_regd_sync(wiphy: *mut wiphy, rd: *mut ieee80211_regdomain) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn remove_proc_entry(arg0: *const u8, arg1: *mut proc_dir_entry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_roaming_offload_enabled"]
    pub fn roaming_offload_enabled(hdd_ctx: *mut hdd_context) -> bool;
    pub fn rtnl_is_locked() -> i32;
    pub fn rtnl_lock();
    pub fn rtnl_trylock() -> i32;
    pub fn rtnl_unlock();
    pub fn sap_acquire_vdev_ref(psoc: *mut wlan_objmgr_psoc, sap_ctx: *mut sap_context, session_id: u8) -> u32;
    pub fn sap_acs_is_puncture_applicable(acs_cfg: *mut sap_acs_cfg) -> bool;
    pub fn sap_config_acs_result(mac_handle: *mut opaque_mac_handle, sap_ctx: *mut sap_context, sec_ch_freq: u32);
    pub fn sap_create_ctx(link_info: *mut core::ffi::c_void) -> *mut sap_context;
    pub fn sap_deinit_ctx(sap_ctx: *mut sap_context) -> u32;
    pub fn sap_destroy_ctx(sap_ctx: *mut sap_context) -> u32;
    pub fn sap_dump_acs_channel(acs_cfg: *mut sap_acs_cfg);
    pub fn sap_get_csa_reason_str(reason: u32) -> *const u8;
    pub fn sap_init_ctx(sap_ctx: *mut sap_context, mode: u32, addr: *mut u8, session_id: u32, cac_offload: bool, reinit: bool) -> u32;
    pub fn sap_is_auto_channel_select(sapcontext: *mut sap_context) -> bool;
    pub fn sap_phymode_is_eht(phymode: u32) -> bool;
    pub fn sap_release_vdev_ref(sap_ctx: *mut sap_context);
    pub fn sap_undo_acs(sap_ctx: *mut sap_context, sap_cfg: *mut sap_config);
    pub fn scheduler_clear_event_mask(event_mask: u32);
    pub fn scheduler_post_message_debug(src_id: u32, dest_id: u32, que_id: u32, msg: *mut scheduler_msg, line: i32, func: *const u8) -> u32;
    pub fn scheduler_register_hdd_suspend_callback(callback: Option<unsafe extern "C" fn()>);
    pub fn scheduler_resume();
    pub fn scheduler_set_event_mask(event_mask: u32);
    pub fn scheduler_wake_up_controller_thread();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_set_wiphy_dev"]
    pub fn set_wiphy_dev(wiphy: *mut wiphy, dev: *mut device);
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sk_fullsock"]
    pub fn sk_fullsock(sk: *const sock) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sk_tx_queue_set"]
    pub fn sk_tx_queue_set(sk: *mut sock, tx_queue: i32);
    pub fn sme_8023_multicast_list(mac_handle: *mut opaque_mac_handle, sessionId: u8, pMulticastAddrs: *mut sSirRcvFltMcAddrList) -> u32;
    pub fn sme_activate_mlo_links(mac_handle: *mut opaque_mac_handle, session_id: u8, num_links: u8, active_link_addr: *mut qdf_mac_addr);
    pub fn sme_add_beacon_filter(mac_handle: *mut opaque_mac_handle, vdev_id: u8, ie_map: *mut u32) -> u32;
    pub fn sme_add_key_btk(mac_handle: *mut opaque_mac_handle, session_id: u8, key: *const u8, key_len: i32) -> i32;
    pub fn sme_add_key_krk(mac_handle: *mut opaque_mac_handle, session_id: u8, key: *const u8, key_len: i32) -> i32;
    pub fn sme_add_periodic_tx_ptrn(mac_handle: *mut opaque_mac_handle, addPeriodicTxPtrnParams: *mut sSirAddPeriodicTxPtrn) -> u32;
    pub fn sme_add_qcn_ie(mac_handle: *mut opaque_mac_handle, ie_data: *mut u8, ie_len: *mut u16);
    pub fn sme_add_set_thermal_level_callback(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, u8)>);
    pub fn sme_ap_disable_intra_bss_fwd(mac_handle: *mut opaque_mac_handle, sessionId: u8, disablefwd: bool) -> u32;
    pub fn sme_apf_read_work_memory(mac_handle: *mut opaque_mac_handle, read_params: *mut wmi_apf_read_memory_params, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_apf_read_memory_resp_event_params)>) -> u32;
    pub fn sme_apf_write_work_memory(mac_handle: *mut opaque_mac_handle, write_params: *mut wmi_apf_write_memory_params) -> u32;
    pub fn sme_async_oem_event_deinit(mac_handle: *mut opaque_mac_handle);
    pub fn sme_async_oem_event_init(mac_handle: *mut opaque_mac_handle, oem_data_async_event_handler_cb: Option<unsafe extern "C" fn(*const oem_data)>);
    pub fn sme_beacon_debug_stats_req(mac_handle: *mut opaque_mac_handle, vdev_id: u32, callback_fn: Option<unsafe extern "C" fn(*mut bcn_reception_stats_rsp, *mut core::ffi::c_void)>, beacon_stats_context: *mut core::ffi::c_void) -> u32;
    pub fn sme_ch_avoid_update_req(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_check_for_duplicate_session(mac_handle: *mut opaque_mac_handle, mac_list: *mut *mut u8) -> u32;
    pub fn sme_chn_to_freq(chanNum: u8) -> u16;
    pub fn sme_cleanup_session(mac_handle: *mut opaque_mac_handle, vdev_id: u8);
    pub fn sme_clear_sae_single_pmk_info(psoc: *mut wlan_objmgr_psoc, session_id: u8, pmk_cache_info: *mut wlan_crypto_pmksa);
    pub fn sme_cli_set_command(vdev_id: i32, param_id: i32, sval: u32, vpdev: i32) -> i32;
    pub fn sme_config_action_tx_in_tb_ppdu(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_config_ba_mode_all_vdevs(mac_handle: *mut opaque_mac_handle, val: u8);
    pub fn sme_config_su_ppdu_queue(session_id: u8, enable: bool);
    pub fn sme_configure_guard_time(mac_handle: *mut opaque_mac_handle, session_id: u8, guard_time: u32) -> u32;
    pub fn sme_configure_stats_avg_factor(mac_handle: *mut opaque_mac_handle, session_id: u8, stats_avg_factor: u16) -> u32;
    pub fn sme_create_pe_session(mac_handle: *mut opaque_mac_handle, bss_id: *mut u8, vdev_id: u8, op_mode: u32) -> u32;
    pub fn sme_del_periodic_tx_ptrn(mac_handle: *mut opaque_mac_handle, delPeriodicTxPtrnParams: *mut sSirDelPeriodicTxPtrn) -> u32;
    pub fn sme_delete_pe_session(mac_handle: *mut opaque_mac_handle, vdev_id: u8, op_mode: u32) -> u32;
    pub fn sme_deregister_disconnect_cb(mac_handle: *mut opaque_mac_handle);
    pub fn sme_deregister_mgmt_frame(mac_handle: *mut opaque_mac_handle, sessionId: u8, frameType: u16, matchData: *mut u8, matchLen: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sme_deregister_oem_data_rsp_callback"]
    pub fn sme_deregister_oem_data_rsp_callback(mac_handle: *mut opaque_mac_handle);
    pub fn sme_deregister_ssr_on_pagefault_cb(mac_handle: *mut opaque_mac_handle);
    pub fn sme_deregister_tx_queue_cb(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_dhcp_done_ind(mac_handle: *mut opaque_mac_handle, session_id: u8);
    pub fn sme_dhcp_start_ind(mac_handle: *mut opaque_mac_handle, device_mode: u8, macAddr: *mut u8, sessionId: u8) -> u32;
    pub fn sme_dhcp_stop_ind(mac_handle: *mut opaque_mac_handle, device_mode: u8, macAddr: *mut u8, sessionId: u8) -> u32;
    pub fn sme_disable_active_apf_mode_ind(mac_handle: *mut opaque_mac_handle, device_mode: u8, macAddr: *mut u8, sessionId: u8) -> u32;
    pub fn sme_disable_uapsd_for_ac(ac: u32, sessionId: u32) -> u32;
    pub fn sme_display_disconnect_stats(mac_handle: *mut opaque_mac_handle, session_id: u8);
    pub fn sme_enable_active_apf_mode_ind(mac_handle: *mut opaque_mac_handle, device_mode: u8, macAddr: *mut u8, sessionId: u8) -> u32;
    pub fn sme_enable_dfs_chan_scan(mac_handle: *mut opaque_mac_handle, dfs_flag: u8) -> u32;
    pub fn sme_enable_disable_chanavoidind_event(mac_handle: *mut opaque_mac_handle, set_value: u8) -> u32;
    pub fn sme_enable_fw_module_log_level(mac_handle: *mut opaque_mac_handle, vdev_id: i32);
    pub fn sme_enable_uapsd_for_ac(ac: u32, tid: u8, pri: u8, srvc_int: u32, sus_int: u32, dir: u32, psb: u8, sessionId: u32, delay_interval: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sme_ext_scan_register_callback"]
    pub fn sme_ext_scan_register_callback(mac_handle: *mut opaque_mac_handle, ext_scan_ind_cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, u16, *mut core::ffi::c_void)>) -> u32;
    pub fn sme_fill_auth_type(auth_type: *mut u32, authmodeset: u32, akm: u32, ucastcipherset: u32);
    pub fn sme_fill_channel_change_request(mac_handle: *mut opaque_mac_handle, req: *mut channel_change_req, phy_mode: u32);
    pub fn sme_fill_enc_type(cipher_type: *mut u32, cipherset: u32);
    pub fn sme_fips_request(mac_handle: *mut opaque_mac_handle, param: *mut fips_params, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)>, context: *mut core::ffi::c_void) -> u32;
    pub fn sme_gateway_param_update(mac_handle: *mut opaque_mac_handle, gw_params: *mut gateway_update_req_param) -> u32;
    pub fn sme_generic_change_country_code(mac_handle: *mut opaque_mac_handle, pCountry: *mut u8) -> u32;
    pub fn sme_get_ani_level(mac_handle: *mut opaque_mac_handle, freqs: *mut u32, num_freqs: u8, callback: Option<unsafe extern "C" fn(*mut wmi_host_ani_level_event, u8, *mut core::ffi::c_void)>, context: *mut core::ffi::c_void) -> u32;
    pub fn sme_get_apf_capabilities(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sir_apf_get_offload)>, context: *mut core::ffi::c_void) -> u32;
    pub fn sme_get_bss_transition_status(mac_handle: *mut opaque_mac_handle, transition_reason: u8, bssid: *mut qdf_mac_addr, info: *mut bss_candidate_info, n_candidates: u16, is_bt_in_progress: bool) -> u32;
    pub fn sme_get_cfg_valid_channels(valid_ch_freq: *mut u32, len: *mut u32) -> u32;
    pub fn sme_get_command_q_status(mac_handle: *mut opaque_mac_handle);
    pub fn sme_get_config_param(mac_handle: *mut opaque_mac_handle, pParam: *mut sme_config_params) -> u32;
    pub fn sme_get_current_roam_state(mac_handle: *mut opaque_mac_handle, sessionId: u8) -> u32;
    pub fn sme_get_dfs_scan_mode(mac_handle: *mut opaque_mac_handle) -> u8;
    pub fn sme_get_eht_ch_width() -> u32;
    pub fn sme_get_full_roam_scan_period(mac_handle: *mut opaque_mac_handle, vdev_id: u8, full_roam_scan_period: *mut u32) -> u32;
    pub fn sme_get_full_roam_scan_period_global(mac_handle: *mut opaque_mac_handle) -> u16;
    pub fn sme_get_fw_state(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, context: *mut core::ffi::c_void) -> u32;
    pub fn sme_get_hs20vendor_ie(mac_handle: *mut opaque_mac_handle, frame: *mut u8, frame_len: u32, hs20vendor_ie: *mut sDot11fIEhs20vendor_ie);
    pub fn sme_get_ht2040_mode(mac_handle: *mut opaque_mac_handle, vdev_id: u8, channel_type: *mut u32) -> u32;
    pub fn sme_get_ht_config(mac_handle: *mut opaque_mac_handle, vdev_id: u8, ht_capab: u16) -> i16;
    pub fn sme_get_link_speed(mac_handle: *mut opaque_mac_handle, req: *mut link_speed_info, context: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(*mut link_speed_info, *mut core::ffi::c_void)>) -> u32;
    pub fn sme_get_link_status(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(u8, *mut core::ffi::c_void)>, context: *mut core::ffi::c_void, session_id: u8) -> u32;
    pub fn sme_get_mcs_idx(raw_rate: u16, rate_flags: u32, is_he_mcs_12_13_supported: bool, nss: *mut u8, dcm: *mut u8, guard_interval: *mut u32, mcs_rate_flags: *mut u32) -> u8;
    pub fn sme_get_mws_coex_info(mac_handle: *mut opaque_mac_handle, vdev_id: u32, cmd_id: u32, callback_fn: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32)>, context: *mut core::ffi::c_void) -> u32;
    pub fn sme_get_network_params(mac: *mut mac_context, dot11_cfg: *mut bss_dot11_config) -> u32;
    pub fn sme_get_opclass(mac_handle: *mut opaque_mac_handle, channel: u8, bw_offset: u8, opclass: *mut u8);
    pub fn sme_get_operation_channel(mac_handle: *mut opaque_mac_handle, chan_freq: *mut u32, sessionId: u8) -> u32;
    pub fn sme_get_phy_mode(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_get_rcpi(mac_handle: *mut opaque_mac_handle, rcpi: *mut sme_rcpi_req) -> u32;
    pub fn sme_get_reg_info(mac_handle: *mut opaque_mac_handle, chan_freq: u32, regInfo1: *mut u32, regInfo2: *mut u32) -> u32;
    pub fn sme_get_roam_config_status(mac_handle: *mut opaque_mac_handle, vdev_id: u8, config_status: *mut u8) -> u32;
    pub fn sme_get_roam_scan_ch(mac_handle: *mut opaque_mac_handle, vdev_id: u8, pcontext: *mut core::ffi::c_void) -> u32;
    pub fn sme_get_roam_scan_channel_list(mac_handle: *mut opaque_mac_handle, freq_list: *mut u32, pNumChannels: *mut u8, sessionId: u8) -> u32;
    pub fn sme_get_roam_scan_n_probes(mac_handle: *mut opaque_mac_handle, vdev_id: u8, roam_scan_n_probes: *mut u8) -> u32;
    pub fn sme_get_roam_scan_stats(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_roam_scan_stats_res)>, context: *mut core::ffi::c_void, vdev_id: u32) -> u32;
    pub fn sme_get_rssi_snr_by_bssid(mac_handle: *mut opaque_mac_handle, bssid: *const u8, rssi: *mut i8, snr: *mut i8) -> u32;
    pub fn sme_get_sap_vdev_type_nss(mac_handle: *mut opaque_mac_handle, vdev_nss: *mut u8, band: u32);
    pub fn sme_get_sar_power_limits(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)>, context: *mut core::ffi::c_void) -> u32;
    pub fn sme_get_snr(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(i8, *mut core::ffi::c_void)>, bssId: qdf_mac_addr, pContext: *mut core::ffi::c_void) -> u32;
    pub fn sme_get_temperature(mac_handle: *mut opaque_mac_handle, cb_context: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void)>) -> u32;
    pub fn sme_get_tsm_stats(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(sAniTrafStrmMetrics, *mut core::ffi::c_void)>, bssId: qdf_mac_addr, pContext: *mut core::ffi::c_void, tid: u8) -> u32;
    pub fn sme_get_valid_channels_by_band(mac_handle: *mut opaque_mac_handle, wifi_band: u8, valid_chan_list: *mut u32, valid_chan_len: *mut u8) -> u32;
    pub fn sme_get_vdev_type_nss(dev_mode: u32, nss_2g: *mut u8, nss_5g: *mut u8);
    pub fn sme_get_vht_ch_width() -> u32;
    pub fn sme_handle_bcn_recv_start(mac_handle: *mut opaque_mac_handle, vdev_id: u32, nth_value: u32, do_not_resume: bool) -> u32;
    pub fn sme_handle_sae_msg(mac_handle: *mut opaque_mac_handle, session_id: u8, sae_status: u8, peer_mac_addr: qdf_mac_addr, pmkid: *const u8) -> u32;
    pub fn sme_hdd_ready_ind(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_init_chan_list(mac_handle: *mut opaque_mac_handle, cc_src: u32) -> u32;
    pub fn sme_init_thermal_info(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_is_any_session_in_connected_state(mac_handle: *mut opaque_mac_handle) -> bool;
    pub fn sme_is_any_session_in_middle_of_roaming(mac_handle: *mut opaque_mac_handle) -> bool;
    pub fn sme_is_beacon_report_started(mac_handle: *mut opaque_mac_handle, session_id: u32) -> bool;
    pub fn sme_is_beacon_reporting_do_not_resume(mac_handle: *mut opaque_mac_handle, session_id: u32) -> bool;
    pub fn sme_is_channel_valid(mac_handle: *mut opaque_mac_handle, chan_freq: u32) -> bool;
    pub fn sme_is_feature_supported_by_fw(feature: u32) -> bool;
    pub fn sme_is_session_id_valid(mac_handle: *mut opaque_mac_handle, session_id: u32) -> bool;
    pub fn sme_is_sta_key_exchange_in_progress(mac_handle: *mut opaque_mac_handle, session_id: u8) -> bool;
    pub fn sme_ll_stats_clear_req(mac_handle: *mut opaque_mac_handle, pclearStatsReq: *mut tSirLLStatsClearReq) -> u32;
    pub fn sme_ll_stats_get_req(mac_handle: *mut opaque_mac_handle, get_stats_req: *mut tSirLLStatsGetReq, context: *mut core::ffi::c_void) -> u32;
    pub fn sme_ll_stats_set_req(mac_handle: *mut opaque_mac_handle, psetStatsReq: *mut tSirLLStatsSetReq) -> u32;
    pub fn sme_ll_stats_set_thresh(mac_handle: *mut opaque_mac_handle, threshold: *mut sir_ll_ext_stats_threshold) -> u32;
    pub fn sme_modify_nss_chains_tgt_cfg(mac_handle: *mut opaque_mac_handle, vdev_op_mode: u32, band: u32);
    pub fn sme_modify_roam_cand_sel_criteria(mac_handle: *mut opaque_mac_handle, vdev_id: u8, enable_scoring_for_roam: bool) -> u32;
    pub fn sme_multi_client_ll_rsp_deregister_callback(mac_handle: *mut opaque_mac_handle);
    pub fn sme_multi_client_ll_rsp_register_callback(mac_handle: *mut opaque_mac_handle, latency_level_event_handler_cb: Option<unsafe extern "C" fn(*const latency_level_data, u8)>) -> u32;
    pub fn sme_neighbor_roam_is11r_assoc(mac_handle: *mut opaque_mac_handle, session_id: u8) -> bool;
    pub fn sme_notify_modem_power_state(mac_handle: *mut opaque_mac_handle, value: u32) -> u32;
    pub fn sme_nss_chains_update(mac_handle: *mut opaque_mac_handle, user_cfg: *mut wlan_mlme_nss_chains, vdev_id: u8) -> u32;
    pub fn sme_oem_data_cmd(mac_handle: *mut opaque_mac_handle, oem_data_event_handler_cb: Option<unsafe extern "C" fn(*const oem_data, u8)>, oem_data: *mut oem_data, vdev_id: u8) -> u32;
    pub fn sme_oem_event_deinit(mac_handle: *mut opaque_mac_handle);
    pub fn sme_phy_mode_to_dot11mode(phy_mode: u32) -> u32;
    pub fn sme_populate_nss_chain_params(mac_handle: *mut opaque_mac_handle, vdev_ini_cfg: *mut wlan_mlme_nss_chains, device_mode: u32, rf_chains_supported: u8);
    pub fn sme_power_debug_stats_req(mac_handle: *mut opaque_mac_handle, callback_fn: Option<unsafe extern "C" fn(*mut power_stats_response, *mut core::ffi::c_void)>, power_stats_context: *mut core::ffi::c_void) -> u32;
    pub fn sme_ps_disable_auto_ps_timer(mac_handle: *mut opaque_mac_handle, session_id: u32) -> u32;
    pub fn sme_ps_enable_auto_ps_timer(mac_handle: *mut opaque_mac_handle, session_id: u32, timeout: u32) -> u32;
    pub fn sme_ps_enable_disable(mac_handle: *mut opaque_mac_handle, vdev_id: u32, command: u32) -> u32;
    pub fn sme_ps_set_powersave(mac_handle: *mut opaque_mac_handle, vdev_id: u8, allow_power_save: bool, timeout: u32, ap_supports_immediate_power_save: bool) -> u32;
    pub fn sme_ps_timer_flush_sync(mac_handle: *mut opaque_mac_handle, session_id: u8) -> u32;
    pub fn sme_ps_update(mac_handle: *mut opaque_mac_handle, vdev_id: u32) -> u32;
    pub fn sme_qos_get_acm_mask(mac: *mut mac_context, pSirBssDesc: *mut bss_description, pIes: *mut sDot11fBeaconIEs) -> u8;
    pub fn sme_qos_is_ts_info_ack_policy_valid(mac_handle: *mut opaque_mac_handle, pQoSInfo: *mut sme_qos_wmmtspecinfo, sessionId: u8) -> bool;
    pub fn sme_qos_modify_req(mac_handle: *mut opaque_mac_handle, pQoSInfo: *mut sme_qos_wmmtspecinfo, QosFlowID: u32) -> u32;
    pub fn sme_qos_release_req(mac_handle: *mut opaque_mac_handle, session_id: u8, QosFlowID: u32) -> u32;
    pub fn sme_qos_setup_req(mac_handle: *mut opaque_mac_handle, sessionId: u32, pQoSInfo: *mut sme_qos_wmmtspecinfo, QoSCallback: Option<unsafe extern "C" fn(*mut opaque_mac_handle, *mut core::ffi::c_void, *mut sme_qos_wmmtspecinfo, u32, u32) -> u32>, HDDcontext: *mut core::ffi::c_void, UPType: u32, pQosFlowID: *mut u32) -> u32;
    pub fn sme_radio_tx_mem_free();
    pub fn sme_reconfig_obss_scan_param(mac_handle: *mut opaque_mac_handle, session_id: u8, is_scan_reconfig: bool) -> u32;
    pub fn sme_register_bcn_recv_pause_ind_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, u8, u32, bool)>) -> u32;
    pub fn sme_register_bcn_report_pe_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut wlan_beacon_report) -> u32>) -> u32;
    pub fn sme_register_mgmt_frame(mac_handle: *mut opaque_mac_handle, sessionId: u8, frameType: u16, matchData: *mut u8, matchLen: u16) -> u32;
    pub fn sme_register_mgmt_frame_ind_callback(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut sSirSmeMgmtFrameInd)>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sme_register_oem_data_rsp_callback"]
    pub fn sme_register_oem_data_rsp_callback(mac_handle: *mut opaque_mac_handle, callback: *mut core::ffi::c_void) -> u32;
    pub fn sme_register_p2p_lo_event(mac_handle: *mut opaque_mac_handle, context: *mut core::ffi::c_void, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sir_p2p_lo_event)>);
    pub fn sme_register_pagefault_cb(mac_handle: *mut opaque_mac_handle, hdd_pagefault_action_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>);
    pub fn sme_register_set_connection_info_cb(mac_handle: *mut opaque_mac_handle, set_connection_info_cb: Option<unsafe extern "C" fn(bool) -> bool>, get_connection_info_cb: Option<unsafe extern "C" fn(*mut u8, *mut u32) -> bool>) -> u32;
    pub fn sme_register_set_disconnect_cb(mac_handle: *mut opaque_mac_handle, set_disconnect_link_info_cb: Option<unsafe extern "C" fn(u8, bool)>);
    pub fn sme_register_tx_queue_cb(mac_handle: *mut opaque_mac_handle, tx_queue_cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, u32, u32, u32)>) -> u32;
    pub fn sme_remove_beacon_filter(mac_handle: *mut opaque_mac_handle, vdev_id: u8) -> u32;
    pub fn sme_reset_eht_caps(mac_handle: *mut opaque_mac_handle, vdev_id: u8);
    pub fn sme_reset_he_caps(mac_handle: *mut opaque_mac_handle, vdev_id: u8);
    pub fn sme_reset_he_om_ctrl(mac_handle: *mut opaque_mac_handle);
    pub fn sme_reset_link_layer_stats_ind_cb(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_reset_power_debug_stats_cb(mac_handle: *mut opaque_mac_handle);
    pub fn sme_reset_rssi_threshold_breached_cb(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_reset_tsfcb(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_roam_control_restore_default_config(mac_handle: *mut opaque_mac_handle, vdev_id: u8) -> u32;
    pub fn sme_roam_ndi_stop(mac_handle: *mut opaque_mac_handle, vdev_id: u8) -> u32;
    pub fn sme_roam_set_psk_pmk(mac_handle: *mut opaque_mac_handle, pmksa: *mut wlan_crypto_pmksa, vdev_id: u8, update_to_fw: bool) -> u32;
    pub fn sme_roaming_in_progress(mac_handle: *mut opaque_mac_handle, vdev_id: u8) -> bool;
    pub fn sme_rso_cmd_status_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut rso_cmd_status)>) -> u32;
    pub fn sme_send_addba_req(mac_handle: *mut opaque_mac_handle, session_id: u8, tid: u8, buff_size: u16) -> i32;
    pub fn sme_send_channel_change_req(mac_handle: *mut opaque_mac_handle, req: *mut channel_change_req) -> u32;
    pub fn sme_send_coex_config_cmd(coex_cfg_params: *mut coex_config_params) -> u32;
    pub fn sme_send_disassoc_req_frame(mac_handle: *mut opaque_mac_handle, session_id: u8, peer_mac: *mut u8, reason: u16, wait_for_ack: u8);
    pub fn sme_send_he_om_ctrl_update(mac_handle: *mut opaque_mac_handle, session_id: u8, omi_data: *mut omi_ctrl_tx) -> i32;
    pub fn sme_send_hlp_ie_info(mac_handle: *mut opaque_mac_handle, vdev_id: u8, if_addr: u32);
    pub fn sme_send_limit_off_channel_params(mac_handle: *mut opaque_mac_handle, vdev_id: u8, is_tos_active: bool, max_off_chan_time: u32, rest_time: u32, skip_dfs_chan: bool) -> u32;
    pub fn sme_send_mgmt_tx(mac_handle: *mut opaque_mac_handle, session_id: u8, buf: *const u8, len: u32) -> u32;
    pub fn sme_send_mscs_action_frame(vdev_id: u8);
    pub fn sme_send_multi_pdev_vdev_set_params(param_type: u32, dev_id: u8, param: *mut dev_set_param, max_index: u8) -> u32;
    pub fn sme_send_rate_update_ind(mac_handle: *mut opaque_mac_handle, rateUpdateParams: *mut sSirRateUpdateInd) -> u32;
    pub fn sme_send_rso_connect_params(mac_handle: *mut opaque_mac_handle, vdev_id: u8) -> u32;
    pub fn sme_send_set_mac_addr(mac_addr: qdf_mac_addr, mld_addr: qdf_mac_addr, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn sme_send_unit_test_cmd(vdev_id: u32, module_id: u32, arg_count: u32, arg: *mut u32) -> u32;
    pub fn sme_send_vdev_pause_for_bcn_period(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_send_vendor_btm_params(mac_handle: *mut opaque_mac_handle, vdev_id: u8) -> u32;
    pub fn sme_set_addba_accept(mac_handle: *mut opaque_mac_handle, session_id: u8, value: i32) -> i32;
    pub fn sme_set_aggressive_roaming(mac_handle: *mut opaque_mac_handle, vdev_id: u8, is_aggressive_roam_mode: bool) -> u32;
    pub fn sme_set_amsdu(mac_handle: *mut opaque_mac_handle, enable: bool);
    pub fn sme_set_apf_enable_disable(mac_handle: *mut opaque_mac_handle, vdev_id: u8, apf_enable: bool) -> u32;
    pub fn sme_set_apf_instructions(mac_handle: *mut opaque_mac_handle, req: *mut sir_apf_set_offload) -> u32;
    pub fn sme_set_auto_rate_he_ltf(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_set_auto_rate_he_sgi(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_set_auto_rate_ldpc(mac_handle: *mut opaque_mac_handle, session_id: u8, ldpc_disable: u8) -> i32;
    pub fn sme_set_auto_rate_stbc(mac_handle: *mut opaque_mac_handle, session_id: u8, stbc_disable: u8) -> i32;
    pub fn sme_set_ba_buff_size(mac_handle: *mut opaque_mac_handle, session_id: u8, buff_size: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_sme_set_beacon_latency_event_cb"]
    pub fn sme_set_beacon_latency_event_cb(mac_handle: *mut opaque_mac_handle, beacon_latency_event_cb: Option<unsafe extern "C" fn(u32)>) -> u32;
    pub fn sme_set_bmiss_bcnt(vdev_id: u32, first_cnt: u32, final_cnt: u32) -> u32;
    pub fn sme_set_bss_max_idle_period(mac_handle: *mut opaque_mac_handle, cfg_val: u16);
    pub fn sme_set_bt_activity_info_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, u32)>) -> u32;
    pub fn sme_set_cal_failure_event_cb(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(u8, u8)>);
    pub fn sme_set_cck_tx_fir_override(mac_handle: *mut opaque_mac_handle, vdev_id: i32) -> i32;
    pub fn sme_set_cfg_disable_tx(mac_handle: *mut opaque_mac_handle, vdev_id: u8, val: u8);
    pub fn sme_set_chan_info_callback(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut scan_chan_info)>);
    pub fn sme_set_check_assoc_disallowed(mac_handle: *mut opaque_mac_handle, check_assoc_disallowed: bool) -> u32;
    pub fn sme_set_chip_pwr_save_fail_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut chip_pwr_save_fail_detected_params)>) -> u32;
    pub fn sme_set_cts2self_for_p2p_go(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_set_custom_mac_addr(customMacAddr: *mut u8) -> u32;
    pub fn sme_set_dbs_scan_selection_config(mac_handle: *mut opaque_mac_handle, params: *mut wmi_dbs_scan_sel_params) -> u32;
    pub fn sme_set_default_scan_ie(mac_handle: *mut opaque_mac_handle, session_id: u16, ie_data: *mut u8, ie_len: u16) -> u32;
    pub fn sme_set_del_peers_ind_callback(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8)>);
    pub fn sme_set_del_pmkid_cache(psoc: *mut wlan_objmgr_psoc, session_id: u8, pmk_cache_info: *mut wlan_crypto_pmksa, is_add: bool) -> u32;
    pub fn sme_set_eht_bw_cap(mac_handle: *mut opaque_mac_handle, vdev_id: u8, chwidth: u32);
    pub fn sme_set_eht_testbed_def(mac_handle: *mut opaque_mac_handle, vdev_id: u8);
    pub fn sme_set_enable_mem_deep_sleep(mac_handle: *mut opaque_mac_handle, vdev_id: i32) -> i32;
    pub fn sme_set_ese_beacon_request(mac_handle: *mut opaque_mac_handle, sessionId: u8, in_req: *const tagCsrEseBeaconReq) -> u32;
    pub fn sme_set_he_bss_color(mac_handle: *mut opaque_mac_handle, session_id: u8, bss_color: u8) -> u32;
    pub fn sme_set_he_bw_cap(mac_handle: *mut opaque_mac_handle, vdev_id: u8, chwidth: u32);
    pub fn sme_set_he_mu_edca_def_cfg(mac_handle: *mut opaque_mac_handle);
    pub fn sme_set_he_om_ctrl_param(mac_handle: *mut opaque_mac_handle, session_id: u8, param: u32, cfg_val: u8) -> i32;
    pub fn sme_set_he_testbed_def(mac_handle: *mut opaque_mac_handle, vdev_id: u8);
    pub fn sme_set_ht2040_mode(mac_handle: *mut opaque_mac_handle, sessionId: u8, channel_type: u8, obssEnabled: bool) -> u32;
    pub fn sme_set_idle_powersave_config(value: bool) -> u32;
    pub fn sme_set_keep_alive(mac_handle: *mut opaque_mac_handle, session_id: u8, request: *mut keep_alive_req) -> u32;
    pub fn sme_set_link_layer_ext_cb(mac_handle: *mut opaque_mac_handle, ll_stats_ext_cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut tSirLLStatsResults)>) -> u32;
    pub fn sme_set_link_layer_stats_ind_cb(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, i32, *mut tSirLLStatsResults, *mut core::ffi::c_void)>) -> u32;
    pub fn sme_set_listen_interval(mac_handle: *mut opaque_mac_handle, vdev_id: u8);
    pub fn sme_set_lost_link_info_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut sir_lost_link_info)>) -> u32;
    pub fn sme_set_mas(val: u32) -> u32;
    pub fn sme_set_max_tx_power(mac_handle: *mut opaque_mac_handle, pBssid: qdf_mac_addr, pSelfMacAddress: qdf_mac_addr, dB: i8) -> u32;
    pub fn sme_set_miracast(mac_handle: *mut opaque_mac_handle, filter_type: u8) -> u32;
    pub fn sme_set_mlo_max_links(mac_handle: *mut opaque_mac_handle, vdev_id: u8, val: u8);
    pub fn sme_set_mlo_max_simultaneous_links(mac_handle: *mut opaque_mac_handle, vdev_id: u8, val: u8);
    pub fn sme_set_neighbor_lookup_rssi_threshold(mac_handle: *mut opaque_mac_handle, vdev_id: u8, neighbor_lookup_rssi_threshold: u8) -> u32;
    pub fn sme_set_neighbor_scan_max_chan_time(mac_handle: *mut opaque_mac_handle, sessionId: u8, nNeighborScanMaxChanTime: u16) -> u32;
    pub fn sme_set_neighbor_scan_min_chan_time(mac_handle: *mut opaque_mac_handle, nNeighborScanMinChanTime: u16, sessionId: u8) -> u32;
    pub fn sme_set_neighbor_scan_period(mac_handle: *mut opaque_mac_handle, sessionId: u8, nNeighborScanPeriod: u16) -> u32;
    pub fn sme_set_neighbor_scan_refresh_period(mac_handle: *mut opaque_mac_handle, sessionId: u8, neighborScanResultsRefreshPeriod: u16) -> u32;
    pub fn sme_set_no_ack_policy(mac_handle: *mut opaque_mac_handle, session_id: u8, val: u8, ac: u8) -> i32;
    pub fn sme_set_nss_capability(mac_handle: *mut opaque_mac_handle, vdev_id: u8, nss: u8, op_mode: u32);
    pub fn sme_set_op_mode_cb(mac_handle: *mut opaque_mac_handle, monitor_mode_cb: Option<unsafe extern "C" fn(u8, bool)>, passthrough_mode_cb: Option<unsafe extern "C" fn(u8, bool)>) -> u32;
    pub fn sme_set_pdev_ht_vht_ies(mac_handle: *mut opaque_mac_handle, enable2x2: bool);
    pub fn sme_set_peer_ampdu(mac_handle: *mut opaque_mac_handle, vdev_id: u8, peer_mac: *mut qdf_mac_addr, cfg: u16) -> i32;
    pub fn sme_set_peer_authorized(peer_addr: *mut u8, vdev_id: u32) -> u32;
    pub fn sme_set_peer_param(peer_addr: *mut u8, param_id: u32, param_value: u32, vdev_id: u32) -> u32;
    pub fn sme_set_phy_mode(mac_handle: *mut opaque_mac_handle, phyMode: u32) -> u32;
    pub fn sme_set_plm_request(mac_handle: *mut opaque_mac_handle, req: *mut plm_req_params) -> u32;
    pub fn sme_set_pmf_wep_cfg(mac_handle: *mut opaque_mac_handle, pmf_wep: u8);
    pub fn sme_set_pmk_cache_ft(mac_handle: *mut opaque_mac_handle, vdev_id: u8, pmk_cache: *mut wlan_crypto_pmksa) -> u32;
    pub fn sme_set_reorder_timeout(mac_handle: *mut opaque_mac_handle, req: *mut sir_set_rx_reorder_timeout_val) -> u32;
    pub fn sme_set_roam_bmiss_final_bcnt(mac_handle: *mut opaque_mac_handle, sessionId: u8, nRoamBmissFinalBcnt: u8) -> u32;
    pub fn sme_set_roam_config_enable(mac_handle: *mut opaque_mac_handle, vdev_id: u8, roam_control_enable: u8) -> u32;
    pub fn sme_set_roam_opportunistic_scan_threshold_diff(mac_handle: *mut opaque_mac_handle, sessionId: u8, nOpportunisticThresholdDiff: u8) -> u32;
    pub fn sme_set_roam_rescan_rssi_diff(mac_handle: *mut opaque_mac_handle, sessionId: u8, nRoamRescanRssiDiff: u8) -> u32;
    pub fn sme_set_roam_scan_ch_event_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut roam_scan_ch_resp, *mut core::ffi::c_void)>) -> u32;
    pub fn sme_set_rssi_monitoring(mac_handle: *mut opaque_mac_handle, input: *mut rssi_monitor_param) -> u32;
    pub fn sme_set_rssi_threshold_breached_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut rssi_breach_event)>) -> u32;
    pub fn sme_set_ru_242_tone_tx_cfg(mac_handle: *mut opaque_mac_handle, cfg_val: u8);
    pub fn sme_set_rx_set_blocksize(mac_handle: *mut opaque_mac_handle, req: *mut sir_peer_set_rx_blocksize) -> u32;
    pub fn sme_set_sar_power_limits(mac_handle: *mut opaque_mac_handle, sar_limit_cmd: *mut sar_limit_cmd_params) -> u32;
    pub fn sme_set_scanning_mac_oui(mac_handle: *mut opaque_mac_handle, scan_mac_oui: *mut scan_mac_oui) -> u32;
    pub fn sme_set_smps_cfg(vdev_id: u32, param_id: u32, param_val: u32) -> u32;
    pub fn sme_set_thermal_mgmt(mac_handle: *mut opaque_mac_handle, lower_thresh_deg: u16, higher_thresh_deg: u16) -> u32;
    pub fn sme_set_thermal_throttle_cfg(mac_handle: *mut opaque_mac_handle, therm_params: *mut thermal_mitigation_params) -> u32;
    pub fn sme_set_tsfcb(mac_handle: *mut opaque_mac_handle, cb_fn: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut stsf) -> i32>, cb_ctx: *mut core::ffi::c_void) -> u32;
    pub fn sme_set_tx_power(mac_handle: *mut opaque_mac_handle, sessionId: u8, pBSSId: qdf_mac_addr, dev_mode: u32, dBm: i32) -> u32;
    pub fn sme_set_tx_power_per_mcs(mac_handle: *mut opaque_mac_handle, txpower_adjust_params: *mut tx_power_per_mcs_rate) -> u32;
    pub fn sme_set_usr_cfg_mu_edca(mac_handle: *mut opaque_mac_handle, val: bool);
    pub fn sme_set_vc_mode_config(vc_bitmap: u32) -> u32;
    pub fn sme_set_vdev_ies_per_band(mac_handle: *mut opaque_mac_handle, vdev_id: u8, device_mode: u32);
    pub fn sme_set_vdev_sw_retry(vdev_id: u8, sw_retry_count: u8, sw_retry_type: u32) -> u32;
    pub fn sme_set_wisa_params(mac_handle: *mut opaque_mac_handle, wisa_params: *mut sir_wisa_params) -> u32;
    pub fn sme_set_wlm_latency_level(mac_handle: *mut opaque_mac_handle, session_id: u16, latency_level: u16, client_id_bitmap: u32, force_reset: bool) -> u32;
    pub fn sme_setdef_dot11mode(mac_handle: *mut opaque_mac_handle);
    pub fn sme_smem_oem_event_deinit(mac_handle: *mut opaque_mac_handle);
    pub fn sme_smem_oem_event_init(mac_handle: *mut opaque_mac_handle, oem_data_smem_event_handler_cb: Option<unsafe extern "C" fn(*const oem_data)>);
    pub fn sme_soc_set_antenna_mode(mac_handle: *mut opaque_mac_handle, msg: *mut sir_antenna_mode_param) -> u32;
    pub fn sme_soc_set_dual_mac_config(msg: policy_mgr_dual_mac_config) -> u32;
    pub fn sme_start_bss(mac_handle: *mut opaque_mac_handle, vdev_id: u8, bss_config: *mut start_bss_config) -> u32;
    pub fn sme_start_roaming(mac_handle: *mut opaque_mac_handle, vdev_id: u8, reason: u8, requestor: u32) -> u32;
    pub fn sme_stats_ext2_register_callback(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut sir_sme_rx_aggr_hole_ind)>);
    pub fn sme_stats_ext_deregister_callback(mac_handle: *mut opaque_mac_handle);
    pub fn sme_stats_ext_register_callback(mac_handle: *mut opaque_mac_handle, callback: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut stats_ext_event)>);
    pub fn sme_stats_ext_request(session_id: u8, input: *mut sStatsExtRequestReq) -> u32;
    pub fn sme_stop_beacon_report(mac_handle: *mut opaque_mac_handle, session_id: u32);
    pub fn sme_stop_roaming(mac_handle: *mut opaque_mac_handle, vdev_id: u8, reason: u8, requestor: u32) -> u32;
    pub fn sme_store_nss_chains_cfg_in_vdev(vdev: *mut wlan_objmgr_vdev, vdev_ini_cfg: *mut wlan_mlme_nss_chains);
    pub fn sme_store_pdev(mac_handle: *mut opaque_mac_handle, pdev: *mut wlan_objmgr_pdev);
    pub fn sme_switch_channel(mac_handle: *mut opaque_mac_handle, bssid: *mut qdf_mac_addr, chan_freq: u32, chan_width: u32) -> u32;
    pub fn sme_txpower_limit(mac_handle: *mut opaque_mac_handle, psmetx: *mut tx_power_limit) -> u32;
    pub fn sme_unpack_assoc_rsp(mac_handle: *mut opaque_mac_handle, rsp: *mut wlan_cm_connect_resp, assoc_resp: *mut sDot11fAssocResponse) -> u32;
    pub fn sme_unpack_rsn_ie(mac_handle: *mut opaque_mac_handle, buf: *mut u8, buf_len: u8, rsn_ie: *mut sDot11fIERSN, append_ie: bool) -> u32;
    pub fn sme_update_access_policy_vendor_ie(mac_handle: *mut opaque_mac_handle, vdev_id: u8, vendor_ie: *mut u8, access_policy: i32) -> u32;
    pub fn sme_update_add_ie(mac_handle: *mut opaque_mac_handle, pUpdateIE: *mut sSirUpdateIE, updateType: u32) -> u32;
    pub fn sme_update_beacon_country_ie(mac_handle: *mut opaque_mac_handle, vdev_id: u8, country_ie_for_all_band: bool) -> u32;
    pub fn sme_update_bfer_caps_as_per_nss_chains(mac_handle: *mut opaque_mac_handle, cfg: *mut wma_tgt_cfg);
    pub fn sme_update_channel_list(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_update_config(mac_handle: *mut opaque_mac_handle, pSmeConfigParams: *mut sme_config_params) -> u32;
    pub fn sme_update_dfs_scan_mode(mac_handle: *mut opaque_mac_handle, sessionId: u8, allowDFSChannelRoam: u8) -> u32;
    pub fn sme_update_dsc_pto_up_mapping(mac_handle: *mut opaque_mac_handle, dscpmapping: *mut u32, sessionId: u8) -> u32;
    pub fn sme_update_eht_cap_mcs(mac_handle: *mut opaque_mac_handle, vdev_id: u8, mcs: u8);
    pub fn sme_update_eht_caps(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8, cap_type: u32, op_mode: u32) -> i32;
    pub fn sme_update_eht_om_ctrl_supp(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_update_eht_scs_traffic_desc_support(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_update_empty_scan_refresh_period(mac_handle: *mut opaque_mac_handle, sessionId: u8, empty_scan_refresh_period: u16) -> u32;
    pub fn sme_update_fine_time_measurement_capab(mac_handle: *mut opaque_mac_handle, session_id: u8, val: u32);
    pub fn sme_update_full_roam_scan_period(mac_handle: *mut opaque_mac_handle, vdev_id: u8, full_roam_scan_period: u32) -> u32;
    pub fn sme_update_he_capabilities(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8, cfg_id: u8) -> i32;
    pub fn sme_update_he_frag_supp(mac_handle: *mut opaque_mac_handle, session_id: u8, he_frag: u16) -> i32;
    pub fn sme_update_he_full_ul_mumimo(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_update_he_htc_he_supp(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: bool) -> i32;
    pub fn sme_update_he_ldpc_supp(mac_handle: *mut opaque_mac_handle, session_id: u8, he_ldpc: u16) -> i32;
    pub fn sme_update_he_mcs(mac_handle: *mut opaque_mac_handle, session_id: u8, he_mcs: u16) -> i32;
    pub fn sme_update_he_om_ctrl_supp(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_update_he_rx_stbc_cap(mac_handle: *mut opaque_mac_handle, session_id: u8, value: i32) -> i32;
    pub fn sme_update_he_trigger_frm_mac_pad(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_update_he_twt_req_support(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_update_he_tx_stbc_cap(mac_handle: *mut opaque_mac_handle, session_id: u8, value: i32) -> i32;
    pub fn sme_update_hidden_ssid_status_cb(mac_handle: *mut opaque_mac_handle, cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, u8)>) -> u32;
    pub fn sme_update_ht_config(mac_handle: *mut opaque_mac_handle, vdev_id: u8, htCapab: u16, value: i32) -> i32;
    pub fn sme_update_is_ese_feature_enabled(mac_handle: *mut opaque_mac_handle, sessionId: u8, isEseIniFeatureEnabled: bool) -> u32;
    pub fn sme_update_is_fast_roam_ini_feature_enabled(mac_handle: *mut opaque_mac_handle, sessionId: u8, isFastRoamIniFeatureEnabled: bool) -> u32;
    pub fn sme_update_mu_edca_params(mac_handle: *mut opaque_mac_handle, session_id: u8) -> i32;
    pub fn sme_update_new_channel_event(mac_handle: *mut opaque_mac_handle, session_id: u8) -> u32;
    pub fn sme_update_nss(mac_handle: *mut opaque_mac_handle, nss: u8) -> u32;
    pub fn sme_update_nss_in_mlme_cfg(mac_handle: *mut opaque_mac_handle, rx_nss: u8, tx_nss: u8, vdev_op_mode: u32, band: u32);
    pub fn sme_update_rnr_ie(mac_handle: *mut opaque_mac_handle, updateie: *mut ssirupdaternrie) -> u32;
    pub fn sme_update_roam_params(mac_handle: *mut opaque_mac_handle, vdev_id: u8, src_rso_config: *mut rso_config_params, src_rso_usr_cfg: *mut rso_user_config, update_param: i32) -> u32;
    pub fn sme_update_roam_rssi_diff(mac_handle: *mut opaque_mac_handle, vdev_id: u8, roam_rssi_diff: u8) -> u32;
    pub fn sme_update_roam_scan_freq_list(mac_handle: *mut opaque_mac_handle, vdev_id: u8, freq_list: *mut u32, num_chan: u8, freq_list_type: u32) -> u32;
    pub fn sme_update_roam_scan_home_away_time(mac_handle: *mut opaque_mac_handle, vdev_id: u8, roam_scan_home_away_time: u16, send_offload_cmd: bool) -> u32;
    pub fn sme_update_roam_scan_n_probes(mac_handle: *mut opaque_mac_handle, vdev_id: u8, probes: u8) -> u32;
    pub fn sme_update_score_config(mac_handle: *mut opaque_mac_handle, phy_mode: u32, num_rf_chains: u8);
    pub fn sme_update_session_txq_edca_params(mac_handle: *mut opaque_mac_handle, session_id: u8, txq_edca_params: *mut sSirMacEdcaParamRecord) -> u32;
    pub fn sme_update_sta_inactivity_timeout(mac_handle: *mut opaque_mac_handle, sta_inactivity_timer: *mut sme_sta_inactivity_timeout) -> u32;
    pub fn sme_update_sta_roam_policy(mac_handle: *mut opaque_mac_handle, dfs_mode: u32, skip_unsafe_channels: bool, vdev_id: u8, sap_operating_band: u8) -> u32;
    pub fn sme_update_tgt_eht_cap(mac_handle: *mut opaque_mac_handle, cfg: *mut wma_tgt_cfg);
    pub fn sme_update_tgt_he_cap(mac_handle: *mut opaque_mac_handle, cfg: *mut wma_tgt_cfg, he_cap_ini: *mut sDot11fIEhe_cap);
    pub fn sme_update_tgt_services(mac_handle: *mut opaque_mac_handle, cfg: *mut wma_tgt_services);
    pub fn sme_update_tx_bfee_nsts(mac_handle: *mut opaque_mac_handle, session_id: u8, usr_cfg_val: u8, nsts_val: u8) -> i32;
    pub fn sme_update_tx_bfee_supp(mac_handle: *mut opaque_mac_handle, session_id: u8, cfg_val: u8) -> i32;
    pub fn sme_update_tx_fail_cnt_threshold(mac_handle: *mut opaque_mac_handle, session_id: u8, tx_fail_count: u32) -> u32;
    pub fn sme_update_user_configured_nss(mac_handle: *mut opaque_mac_handle, nss: u8);
    pub fn sme_update_vdev_mac_addr(vdev: *mut wlan_objmgr_vdev, mac_addr: qdf_mac_addr, mld_addr: qdf_mac_addr, update_sta_self_peer: bool, update_mld_addr: bool, req_status: i32, skip_attach: bool) -> u32;
    pub fn sme_update_vdev_type_nss(mac_handle: *mut opaque_mac_handle, max_supp_nss: u8, band: u32);
    pub fn sme_update_wes_mode(mac_handle: *mut opaque_mac_handle, isWESModeEnabled: bool, sessionId: u8) -> u32;
    pub fn sme_validate_channel_list(mac_handle: *mut opaque_mac_handle, chan_freq_list: *mut u32, num_channels: u8) -> bool;
    pub fn sme_validate_txrx_chain_mask(id: u32, value: u32) -> u32;
    pub fn sme_vdev_create(mac_handle: *mut opaque_mac_handle, vdev_params: *mut wlan_vdev_create_params) -> *mut wlan_objmgr_vdev;
    pub fn sme_vdev_delete(mac_handle: *mut opaque_mac_handle, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn sme_vdev_post_vdev_create_setup(mac_handle: *mut opaque_mac_handle, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn sme_vdev_set_data_tx_callback(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn sme_wifi_start_logger(mac_handle: *mut opaque_mac_handle, start_log: sir_wifi_start_log) -> u32;
    pub fn sock_queue_err_skb(sk: *mut sock, skb: *mut sk_buff) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn sys_build_message_header(msg_id: u32, msg: *mut scheduler_msg) -> u32;
    pub fn target_if_alloc_pdev_tgt_info(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn target_if_deinit() -> u32;
    pub fn target_if_free_pdev_tgt_info(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn target_if_init(psoc_hdl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut wlan_objmgr_psoc>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_target_psoc_get_version_info"]
    pub fn target_psoc_get_version_info(psoc_info: *mut target_psoc_info, reg_major: *mut u8, reg_minor: *mut u8, bdf_major: *mut u8, bdf_minor: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_target_psoc_get_wmi_ready"]
    pub fn target_psoc_get_wmi_ready(psoc_info: *mut target_psoc_info) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_target_psoc_set_total_mac_phy_cnt"]
    pub fn target_psoc_set_total_mac_phy_cnt(psoc_info: *mut target_psoc_info, total_mac_phy_cnt: u8);
    pub fn tgt_dfs_process_radar_ind(pdev: *mut wlan_objmgr_pdev, radar_found: *mut radar_found_info) -> u32;
    pub fn tgt_dfs_set_tx_leakage_threshold(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ttlm_sm_deliver_event(ml_peer: *mut wlan_mlo_peer_context, event: u32, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_action_oui_cleanup(psoc: *mut wlan_objmgr_psoc, action_id: u32) -> u32;
    pub fn ucfg_action_oui_deinit();
    pub fn ucfg_action_oui_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_action_oui_get_config(psoc: *mut wlan_objmgr_psoc, action_id: u32) -> *mut u8;
    pub fn ucfg_action_oui_init() -> u32;
    pub fn ucfg_action_oui_parse(psoc: *mut wlan_objmgr_psoc, in_str: *const u8, action_id: u32) -> u32;
    pub fn ucfg_action_oui_psoc_disable(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_action_oui_psoc_enable(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_action_oui_search(psoc: *mut wlan_objmgr_psoc, attr: *mut action_oui_search_attr, action_id: u32) -> bool;
    pub fn ucfg_action_oui_send_by_id(psoc: *mut wlan_objmgr_psoc, id: u32) -> u32;
    pub fn ucfg_cfg_ini_config_print(psoc: *mut wlan_objmgr_psoc, buf: *mut u8, plen: *mut i64, buflen: i64) -> u32;
    pub fn ucfg_cfg_store_print(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_cfr_committed_rcc_config(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_cfr_get_rcc_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_cfr_resume(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ucfg_cfr_set_bw_nss(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_set_capture_duration(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_set_capture_interval(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_set_en_bitmap(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_set_frame_type_subtype(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_set_freeze_tlv_delay_cnt(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_set_rcc_mode(vdev: *mut wlan_objmgr_vdev, mode: u32, value: u8) -> u32;
    pub fn ucfg_cfr_set_tara_config(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_set_ul_mu_user_mask(vdev: *mut wlan_objmgr_vdev, params: *mut cfr_wlanconfig_param) -> u32;
    pub fn ucfg_cfr_stop_indication(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_cfr_subscribe_ppdu_desc(pdev: *mut wlan_objmgr_pdev, is_subscribe: bool) -> u32;
    pub fn ucfg_cfr_suspend(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ucfg_clear_user_disabled_roaming(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn ucfg_cm_abort_roam_scan(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_check_ft_status"]
    pub fn ucfg_cm_check_ft_status(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn ucfg_cm_delete_crypto_keys_for_all_links(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_cm_exclude_rm_partial_scan_freq(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, param_value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_ft_reset"]
    pub fn ucfg_cm_ft_reset(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_get_associated_ch_info"]
    pub fn ucfg_cm_get_associated_ch_info(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, scanned_ch_width: u32, assoc_chan_info: *mut assoc_channel_info);
    pub fn ucfg_cm_get_empty_scan_refresh_period(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, refresh_threshold: *mut u16) -> u32;
    pub fn ucfg_cm_get_empty_scan_refresh_period_global(psoc: *mut wlan_objmgr_psoc, roam_scan_period_global: *mut u16) -> u32;
    pub fn ucfg_cm_get_is_ese_feature_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_cm_get_is_ft_feature_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_cm_get_is_lfr_feature_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_cm_get_neighbor_lookup_rssi_threshold(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, next_rssi_threshold: *mut u8) -> u32;
    pub fn ucfg_cm_get_neighbor_scan_max_chan_time(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u16;
    pub fn ucfg_cm_get_neighbor_scan_min_chan_time(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u16;
    pub fn ucfg_cm_get_neighbor_scan_period(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u16;
    pub fn ucfg_cm_get_neighbor_scan_refresh_period(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    pub fn ucfg_cm_get_roam_band(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_band: *mut u32) -> u32;
    pub fn ucfg_cm_get_roam_intra_band(psoc: *mut wlan_objmgr_psoc, val: *mut u16) -> u32;
    pub fn ucfg_cm_get_roam_opportunistic_scan_threshold_diff(psoc: *mut wlan_objmgr_psoc, val: *mut i8) -> u32;
    pub fn ucfg_cm_get_roam_rescan_rssi_diff(psoc: *mut wlan_objmgr_psoc, val: *mut u8) -> u32;
    pub fn ucfg_cm_get_roam_rssi_diff(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, rssi_diff: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_get_roam_rt_stats"]
    pub fn ucfg_cm_get_roam_rt_stats(psoc: *mut wlan_objmgr_psoc, stats: u32) -> u8;
    pub fn ucfg_cm_get_roam_scan_home_away_time(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_scan_home_away_time: *mut u16) -> u32;
    pub fn ucfg_cm_get_wes_mode(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_cm_is_bssid_present_on_any_assoc_link(vdev: *mut wlan_objmgr_vdev, target_bssid: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_is_change_in_band_allowed"]
    pub fn ucfg_cm_is_change_in_band_allowed(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_band_mask: u32) -> bool;
    pub fn ucfg_cm_is_link_switch_connect_resp(resp: *mut wlan_cm_connect_resp) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_is_linkspeed_roam_trigger_supported"]
    pub fn ucfg_cm_is_linkspeed_roam_trigger_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_is_sae_auth_addr_conversion_required"]
    pub fn ucfg_cm_is_sae_auth_addr_conversion_required(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_cm_is_vdev_active(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_cm_is_vdev_connected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_cm_is_vdev_connecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_cm_is_vdev_disconnected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_cm_is_vdev_roaming(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_cm_reset_key(pdev: *mut wlan_objmgr_pdev, vdev_id: u8);
    pub fn ucfg_cm_roam_full_scan_6ghz_on_disc(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, param_value: u8) -> u32;
    pub fn ucfg_cm_roam_get_roam_score_algo(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_info_get"]
    pub fn ucfg_cm_roam_info_get(vdev: *mut wlan_objmgr_vdev, roam_info: *mut *mut enhance_roam_info, idx: u8) -> u32;
    pub fn ucfg_cm_roam_is_vendor_handoff_control_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_link_speed_update"]
    pub fn ucfg_cm_roam_link_speed_update(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, is_link_speed_good: bool);
    pub fn ucfg_cm_roam_reject_reassoc_event(pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, connected_bssid: *mut qdf_mac_addr);
    pub fn ucfg_cm_roam_reset_vendor_handoff_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn ucfg_cm_roam_send_ho_delay_config(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, param_value: u16) -> u32;
    pub fn ucfg_cm_roam_send_rt_stats_config(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, param_value: u8) -> u32;
    pub fn ucfg_cm_roam_send_vendor_handoff_param_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, param_id: u32, vendor_handoff_context: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_stats_info_get"]
    pub fn ucfg_cm_roam_stats_info_get(vdev: *mut wlan_objmgr_vdev, roam_info: *mut *mut enhance_roam_info, roam_num: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_stats_info_put"]
    pub fn ucfg_cm_roam_stats_info_put(roam_info: *mut enhance_roam_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roaming_get_peer_mld_addr"]
    pub fn ucfg_cm_roaming_get_peer_mld_addr(vdev: *mut wlan_objmgr_vdev) -> *mut qdf_mac_addr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_rso_set_roam_trigger"]
    pub fn ucfg_cm_rso_set_roam_trigger(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, trigger: *mut wlan_roam_triggers) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_btm_config"]
    pub fn ucfg_cm_set_btm_config(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, is_disable_btm: bool) -> u32;
    pub fn ucfg_cm_set_cckm_ie(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, cck_ie: *const u8, cck_ie_len: u8) -> u32;
    pub fn ucfg_cm_set_ese_roam_scan_channel_list(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, chan_freq_list: *mut u32, num_chan: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_ft_ies"]
    pub fn ucfg_cm_set_ft_ies(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ft_ies: *const u8, ft_ies_length: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_roam_band_mask"]
    pub fn ucfg_cm_set_roam_band_mask(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_band_mask: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_roam_band_update"]
    pub fn ucfg_cm_set_roam_band_update(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_set_roam_scan_high_rssi_offset"]
    pub fn ucfg_cm_set_roam_scan_high_rssi_offset(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, param_value: u8) -> u32;
    pub fn ucfg_cm_update_fils_config(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, fils_info: *mut wlan_fils_con_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_update_roam_rt_stats"]
    pub fn ucfg_cm_update_roam_rt_stats(psoc: *mut wlan_objmgr_psoc, value: u8, stats: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_update_roam_scan_scheme_bitmap"]
    pub fn ucfg_cm_update_roam_scan_scheme_bitmap(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_scan_scheme_bitmap: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_update_session_assoc_ie"]
    pub fn ucfg_cm_update_session_assoc_ie(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, assoc_ie: *mut element_info);
    pub fn ucfg_coex_psoc_get_btc_chain_mode(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_coex_send_dbam_config(vdev: *mut wlan_objmgr_vdev, param: *mut coex_dbam_config_params, clbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32)>, context: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_coex_send_logging_config(psoc: *mut wlan_objmgr_psoc, apps_args: *mut u32) -> u32;
    pub fn ucfg_coex_send_multi_config(vdev: *mut wlan_objmgr_vdev, param: *mut coex_multi_config) -> u32;
    pub fn ucfg_config_dcs_disable(psoc: *mut wlan_objmgr_psoc, mac_id: u32, interference_type: u8);
    pub fn ucfg_config_dcs_enable(psoc: *mut wlan_objmgr_psoc, mac_id: u32, interference_type: u8);
    pub fn ucfg_config_dcs_event_data(psoc: *mut wlan_objmgr_psoc, mac_id: u32, dcs_algorithm_process: bool);
    pub fn ucfg_cp_stats_cstats_register_tx_rx_ops(ops: *mut cstats_tx_rx_ops);
    pub fn ucfg_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_crypto_flush_entries(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_crypto_free_key_by_link_id(psoc: *mut wlan_objmgr_psoc, link_addr: *mut qdf_mac_addr, link_id: u8);
    pub fn ucfg_crypto_set_key_req(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_crypto_key, key_type: u32) -> u32;
    pub fn ucfg_dcs_clear(psoc: *mut wlan_objmgr_psoc, mac_id: u32);
    pub fn ucfg_dcs_register_afc_sel_chan_cb(psoc: *mut wlan_objmgr_psoc, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32, *mut u32) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_dcs_register_awgn_cb(psoc: *mut wlan_objmgr_psoc, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32>) -> u32;
    pub fn ucfg_dcs_register_cb(psoc: *mut wlan_objmgr_psoc, cbk: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dcs_param, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void);
    pub fn ucfg_dcs_register_user_cb(psoc: *mut wlan_objmgr_psoc, mac_id: u8, vdev_id: u8, cb: Option<unsafe extern "C" fn(u8, *mut wlan_host_dcs_im_user_stats, i32)>);
    pub fn ucfg_dcs_reset_user_stats(psoc: *mut wlan_objmgr_psoc, mac_id: u8);
    pub fn ucfg_dcs_set_user_request(psoc: *mut wlan_objmgr_psoc, mac_id: u8, user_request_count: u32);
    pub fn ucfg_dcs_switch_chan(vdev: *mut wlan_objmgr_vdev, tgt_freq: u32, tgt_width: u32) -> u32;
    pub fn ucfg_dfs_update_config(psoc: *mut wlan_objmgr_psoc, req: *mut dfs_user_config) -> u32;
    pub fn ucfg_disa_encrypt_decrypt_req(psoc: *mut wlan_objmgr_psoc, req: *mut disa_encrypt_decrypt_req_params, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut disa_encrypt_decrypt_resp_params)>, cookie: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_disable_nan_discovery(psoc: *mut wlan_objmgr_psoc, data: *mut u8, data_len: u32) -> u32;
    pub fn ucfg_dlm_add_bssid_to_reject_list(pdev: *mut wlan_objmgr_pdev, ap_info: *mut reject_ap_info) -> u32;
    pub fn ucfg_dlm_add_userspace_deny_list(pdev: *mut wlan_objmgr_pdev, bssid_deny_list: *mut qdf_mac_addr, num_of_bssid: u8) -> u32;
    pub fn ucfg_dlm_deinit() -> u32;
    pub fn ucfg_dlm_dump_deny_list_ap(pdev: *mut wlan_objmgr_pdev);
    pub fn ucfg_dlm_init() -> u32;
    pub fn ucfg_dlm_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dlm_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dlm_wifi_off(pdev: *mut wlan_objmgr_pdev);
    pub fn ucfg_dp_add_latency_critical_client(vdev: *mut wlan_objmgr_vdev, phymode: u32);
    pub fn ucfg_dp_bbm_apply_independent_policy(psoc: *mut wlan_objmgr_psoc, params: *mut bbm_params);
    pub fn ucfg_dp_bbm_context_deinit(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_bbm_context_init(psoc: *mut wlan_objmgr_psoc) -> i32;
    pub fn ucfg_dp_bus_bw_compute_prev_txrx_stats(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_bus_bw_compute_reset_prev_txrx_stats(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_bus_bw_compute_timer_start(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_bus_bw_compute_timer_stop(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_bus_bw_compute_timer_try_start(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_bus_bw_compute_timer_try_stop(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_bus_resume(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    pub fn ucfg_dp_bus_suspend(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    pub fn ucfg_dp_clear_net_dev_stats(dev: *mut net_device);
    pub fn ucfg_dp_config_direct_link(dev: *mut net_device, config_direct_link: bool, enable_low_latency: bool) -> u32;
    pub fn ucfg_dp_conn_info_set_arp_service(vdev: *mut wlan_objmgr_vdev, proxy_arp_service: u8);
    pub fn ucfg_dp_conn_info_set_bssid(vdev: *mut wlan_objmgr_vdev, bssid: *mut qdf_mac_addr);
    pub fn ucfg_dp_conn_info_set_peer_authenticate(vdev: *mut wlan_objmgr_vdev, is_authenticated: u8);
    pub fn ucfg_dp_create_intf(psoc: *mut wlan_objmgr_psoc, intf_addr: *mut qdf_mac_addr, ndev: *mut net_device) -> u32;
    pub fn ucfg_dp_deinit() -> u32;
    pub fn ucfg_dp_del_latency_critical_client(vdev: *mut wlan_objmgr_vdev, phymode: u32);
    pub fn ucfg_dp_destroy_intf(psoc: *mut wlan_objmgr_psoc, intf_addr: *mut qdf_mac_addr) -> u32;
    pub fn ucfg_dp_direct_link_deinit(psoc: *mut wlan_objmgr_psoc, is_ssr: bool);
    pub fn ucfg_dp_direct_link_init(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dp_fim_update_metadata(nbuf: *mut sk_buff, vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_fisa_route_to_latency_sensitive_reo(vdev: *mut wlan_objmgr_vdev, value: bool);
    pub fn ucfg_dp_fpm_check_tid_override_tagged(nbuf: *mut sk_buff) -> bool;
    pub fn ucfg_dp_fw_data_stall_evt_enabled() -> u32;
    pub fn ucfg_dp_get_bus_bw_compute_interval(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dp_get_current_throughput_level(psoc: *mut wlan_objmgr_psoc) -> i32;
    pub fn ucfg_dp_get_dev_stats(dev: *mut net_device) -> *mut net_device_stats;
    pub fn ucfg_dp_get_disable_rx_ol_val(psoc: *mut wlan_objmgr_psoc, disable_conc: *mut u8, disable_low_tput: *mut u8);
    pub fn ucfg_dp_get_napi_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_dp_get_net_dev_stats(vdev: *mut wlan_objmgr_vdev, stats: *mut net_device_stats);
    pub fn ucfg_dp_get_per_link_peer_stats(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, peer_stats: *mut cdp_peer_stats, peer_type: u32, num_link: u8) -> u32;
    pub fn ucfg_dp_get_rx_aggregation_val(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dp_get_rx_softirq_yield_duration(psoc: *mut wlan_objmgr_psoc) -> u64;
    pub fn ucfg_dp_get_txrx_stats(vdev: *mut wlan_objmgr_vdev, dp_stats: *mut dp_tx_rx_stats) -> u32;
    pub fn ucfg_dp_haps_clear_stats(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_haps_dump_stats(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dp_haps_set_fail_safe_timeout(dev: *mut net_device, is_default: bool, timeout: u16);
    pub fn ucfg_dp_init() -> u32;
    pub fn ucfg_dp_is_disconect_after_roam_fail(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_dp_is_local_pkt_capture_enabled"]
    pub fn ucfg_dp_is_local_pkt_capture_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_dp_is_ol_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_dp_is_roam_after_nud_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_dp_is_rx_common_thread_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_dp_is_rx_threads_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_dp_ml_mon_supported() -> bool;
    pub fn ucfg_dp_mon_register_txrx_ops(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_dp_nud_fail_data_stall_evt_enabled() -> bool;
    pub fn ucfg_dp_nud_indicate_roam(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_nud_reset_tracking(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_nud_set_gateway_addr(vdev: *mut wlan_objmgr_vdev, gw_mac_addr: qdf_mac_addr);
    pub fn ucfg_dp_periodic_sta_stats_start(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_periodic_sta_stats_stop(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_prealloc_deinit();
    pub fn ucfg_dp_prealloc_get_consistent_mem_unaligned(size: u64, base_addr: *mut u64, ring_type: u32) -> *mut core::ffi::c_void;
    pub fn ucfg_dp_prealloc_get_multi_pages(desc_type: u32, elem_size: u64, elem_num: u16, pages: *mut qdf_mem_multi_page_t, cacheable: bool);
    pub fn ucfg_dp_prealloc_init(ctrl_psoc: *mut cdp_ctrl_objmgr_psoc) -> u32;
    pub fn ucfg_dp_prealloc_put_consistent_mem_unaligned(va_unaligned: *mut core::ffi::c_void);
    pub fn ucfg_dp_prealloc_put_multi_pages(desc_type: u32, pages: *mut qdf_mem_multi_page_t);
    pub fn ucfg_dp_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dp_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dp_reg_ipa_rsp_ind(pdev: *mut wlan_objmgr_pdev);
    pub fn ucfg_dp_register_rx_mic_error_ind_handler(soc: *mut core::ffi::c_void);
    pub fn ucfg_dp_remove_conn_info(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_reset_cont_txtimeout_cnt(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_resume_wlan(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_runtime_disable_rx_fisa_aggr(vdev: *mut wlan_objmgr_vdev, value: bool);
    pub fn ucfg_dp_runtime_disable_rx_thread(vdev: *mut wlan_objmgr_vdev, value: bool);
    pub fn ucfg_dp_rx_aggr_dis_req(vdev: *mut wlan_objmgr_vdev, id: u32, disable: bool);
    pub fn ucfg_dp_rx_handle_concurrency(psoc: *mut wlan_objmgr_psoc, disable: bool);
    pub fn ucfg_dp_rx_ol_init(psoc: *mut wlan_objmgr_psoc, is_wifi3_0_target: bool) -> u32;
    pub fn ucfg_dp_rx_packet_cbk(vdev: *mut wlan_objmgr_vdev, nbuf: *mut sk_buff) -> u32;
    pub fn ucfg_dp_rx_skip_fisa(value: u32);
    pub fn ucfg_dp_set_bss_state_start(vdev: *mut wlan_objmgr_vdev, start: bool);
    pub fn ucfg_dp_set_current_throughput_level(psoc: *mut wlan_objmgr_psoc, next_vote_level: u32);
    pub fn ucfg_dp_set_dfs_cac_tx(vdev: *mut wlan_objmgr_vdev, tx_block: bool);
    pub fn ucfg_dp_set_hif_handle(psoc: *mut wlan_objmgr_psoc, hif_handle: *mut hif_opaque_softc);
    pub fn ucfg_dp_set_high_bus_bw_request(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, high_bus_bw: bool);
    pub fn ucfg_dp_set_mon_conf_flags(psoc: *mut wlan_objmgr_psoc, flags: u32);
    pub fn ucfg_dp_set_rx_aggregation_val(psoc: *mut wlan_objmgr_psoc, value: u32);
    pub fn ucfg_dp_set_rx_mode_rps(enable: bool);
    pub fn ucfg_dp_set_rx_thread_affinity(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_softap_check_wait_for_tx_eap_pkt(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr);
    pub fn ucfg_dp_softap_register_txrx_ops(vdev: *mut wlan_objmgr_vdev, txrx_ops: *mut ol_txrx_ops) -> u32;
    pub fn ucfg_dp_softap_start_xmit(nbuf: *mut sk_buff, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_dp_softap_tx_timeout(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_sta_register_txrx_ops(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_dp_start_xmit(nbuf: *mut sk_buff, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_dp_suspend_wlan(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_tdlsta_register_txrx_ops(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_dp_traffic_end_indication_get(vdev: *mut wlan_objmgr_vdev, info: *mut dp_traffic_end_indication) -> u32;
    pub fn ucfg_dp_traffic_end_indication_set(vdev: *mut wlan_objmgr_vdev, info: dp_traffic_end_indication) -> u32;
    pub fn ucfg_dp_traffic_end_indication_update_dscp(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dscp: *mut u8);
    pub fn ucfg_dp_try_send_rps_ind(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_try_set_rps_cpu_mask(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_tx_timeout(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_txrx_ext_dump_stats(soc: *mut cdp_soc_t, stats_id: u8) -> u32;
    pub fn ucfg_dp_update_config(psoc: *mut wlan_objmgr_psoc, req: *mut wlan_dp_user_config) -> u32;
    pub fn ucfg_dp_update_dhcp_state_on_disassoc(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr);
    pub fn ucfg_dp_update_intf_mac(psoc: *mut wlan_objmgr_psoc, cur_mac: *mut qdf_mac_addr, new_mac: *mut qdf_mac_addr, vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_dp_update_link_mac_addr(vdev: *mut wlan_objmgr_vdev, new_mac_addr: *mut qdf_mac_addr, is_link_switch: bool) -> u32;
    pub fn ucfg_dp_wait_complete_tasks();
    pub fn ucfg_epcs_deliver_cmd(vdev: *mut wlan_objmgr_vdev, event: u32) -> u32;
    pub fn ucfg_epcs_set_config(vdev: *mut wlan_objmgr_vdev, flag: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_extscan_get_enable"]
    pub fn ucfg_extscan_get_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ftm_time_sync_deinit"]
    pub fn ucfg_ftm_time_sync_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ftm_time_sync_init"]
    pub fn ucfg_ftm_time_sync_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ftm_time_sync_update_bss_state"]
    pub fn ucfg_ftm_time_sync_update_bss_state(vdev: *mut wlan_objmgr_vdev, ap_state: u32);
    pub fn ucfg_fwol_configure_global_params(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ucfg_fwol_configure_vdev_params(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_fwol_deinit();
    pub fn ucfg_fwol_get_all_adaptive_dwelltime_params(psoc: *mut wlan_objmgr_psoc, dwelltime_params: *mut adaptive_dwelltime_params) -> u32;
    pub fn ucfg_fwol_get_all_allowlist_params(psoc: *mut wlan_objmgr_psoc, allowlist: *mut wlan_fwol_ie_allowlist) -> u32;
    pub fn ucfg_fwol_get_ani_enabled(psoc: *mut wlan_objmgr_psoc, ani_enabled: *mut bool) -> u32;
    pub fn ucfg_fwol_get_coex_config_params(psoc: *mut wlan_objmgr_psoc, coex_config: *mut wlan_fwol_coex_config) -> u32;
    pub fn ucfg_fwol_get_ddr_bwm_config(psoc: *mut wlan_objmgr_psoc, ddr_bwm_info: *mut wlan_fwol_bwm_params) -> u32;
    pub fn ucfg_fwol_get_enable_fw_log_level(psoc: *mut wlan_objmgr_psoc, enable_fw_log_level: *mut u16) -> u32;
    pub fn ucfg_fwol_get_enable_fw_log_type(psoc: *mut wlan_objmgr_psoc, enable_fw_log_type: *mut u16) -> u32;
    pub fn ucfg_fwol_get_enable_secondary_rate(psoc: *mut wlan_objmgr_psoc, enable_secondary_rate: *mut u32) -> u32;
    pub fn ucfg_fwol_get_enable_tx_sch_delay(psoc: *mut wlan_objmgr_psoc, enable_tx_sch_delay: *mut u8) -> u32;
    pub fn ucfg_fwol_get_gcmp_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_fwol_get_ie_allowlist(psoc: *mut wlan_objmgr_psoc, ie_allowlist: *mut bool) -> u32;
    pub fn ucfg_fwol_get_ofdm_scrambler_seed(psoc: *mut wlan_objmgr_psoc, enable_ofdm_scrambler_seed: *mut bool) -> u32;
    pub fn ucfg_fwol_get_pcie_config(psoc: *mut wlan_objmgr_psoc, pcie_config: *mut u8) -> u32;
    pub fn ucfg_fwol_get_rts_profile(psoc: *mut wlan_objmgr_psoc, get_rts_profile: *mut u16) -> u32;
    pub fn ucfg_fwol_get_sae_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_fwol_get_sap_xlna_bypass(psoc: *mut wlan_objmgr_psoc, sap_xlna_bypass: *mut bool) -> u32;
    pub fn ucfg_fwol_get_thermal_temp(psoc: *mut wlan_objmgr_psoc, thermal_info: *mut wlan_fwol_thermal_temp) -> u32;
    pub fn ucfg_fwol_get_tsf_ptp_options(psoc: *mut wlan_objmgr_psoc, tsf_ptp_options: *mut u32) -> u32;
    pub fn ucfg_fwol_get_tsf_sync_enable(psoc: *mut wlan_objmgr_psoc, tsf_sync_enable: *mut bool) -> u32;
    pub fn ucfg_fwol_init() -> u32;
    pub fn ucfg_fwol_psoc_close(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_fwol_psoc_disable(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_fwol_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_fwol_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_fwol_set_adaptive_dwelltime_config"]
    pub fn ucfg_fwol_set_adaptive_dwelltime_config(dwelltime_params: *mut adaptive_dwelltime_params) -> u32;
    pub fn ucfg_fwol_thermal_get_target_level(psoc: *mut wlan_objmgr_psoc, level: *mut u32) -> u32;
    pub fn ucfg_fwol_thermal_register_callbacks(psoc: *mut wlan_objmgr_psoc, cb: *mut fwol_thermal_callbacks) -> u32;
    pub fn ucfg_fwol_thermal_unregister_callbacks(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_get_alternative_chainmask_enabled(psoc: *mut wlan_objmgr_psoc, alternative_chainmask_enabled: *mut bool) -> u32;
    pub fn ucfg_get_dcs_enable(psoc: *mut wlan_objmgr_psoc, mac_id: u8) -> u8;
    pub fn ucfg_get_dynamic_bw_switch_value(psoc: *mut wlan_objmgr_psoc, dynamic_bw_switch: *mut bool) -> u32;
    pub fn ucfg_get_enable_dtim_1chrx(psoc: *mut wlan_objmgr_psoc, enable_dtim_1chrx: *mut bool) -> u32;
    pub fn ucfg_get_enable_phy_reg_retention(psoc: *mut wlan_objmgr_psoc, enable_phy_reg_retention: *mut u8) -> u32;
    pub fn ucfg_get_enable_rts_sifsbursting(psoc: *mut wlan_objmgr_psoc, enable_rts_sifsbursting: *mut bool) -> u32;
    pub fn ucfg_get_enable_sifs_burst(psoc: *mut wlan_objmgr_psoc, enable_sifs_burst: *mut u8) -> u32;
    pub fn ucfg_get_lower_brssi_thresh(psoc: *mut wlan_objmgr_psoc, lower_brssi_thresh: *mut u16) -> u32;
    pub fn ucfg_get_max_mpdus_inampdu(psoc: *mut wlan_objmgr_psoc, max_mpdus_inampdu: *mut u8) -> u32;
    pub fn ucfg_get_roam_policy(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_get_scan_backoff_multiplier(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_get_smart_chainmask_enabled(psoc: *mut wlan_objmgr_psoc, smart_chainmask_enabled: *mut bool) -> u32;
    pub fn ucfg_get_tdls_conn_peer_count(vdev: *mut wlan_objmgr_vdev) -> u16;
    pub fn ucfg_get_tdls_vdev(psoc: *mut wlan_objmgr_psoc, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_get_tx_power"]
    pub fn ucfg_get_tx_power(psoc: *mut wlan_objmgr_psoc, band: u8) -> u8;
    pub fn ucfg_get_upper_brssi_thresh(psoc: *mut wlan_objmgr_psoc, upper_brssi_thresh: *mut u16) -> u32;
    pub fn ucfg_green_ap_enable_egap(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ucfg_green_ap_get_ps_config(pdev: *mut wlan_objmgr_pdev, ps_enable: *mut u8) -> u32;
    pub fn ucfg_green_ap_ll_ps(pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, state: u32, bcn_interval: u32, cookie_id: *mut u64) -> u32;
    pub fn ucfg_green_ap_set_ps_config(pdev: *mut wlan_objmgr_pdev, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_if_mgr_deliver_event"]
    pub fn ucfg_if_mgr_deliver_event(vdev: *mut wlan_objmgr_vdev, event: u32, event_data: *mut if_mgr_event_data) -> u32;
    pub fn ucfg_interop_issues_ap_deinit() -> u32;
    pub fn ucfg_interop_issues_ap_init() -> u32;
    pub fn ucfg_interop_issues_ap_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_interop_issues_ap_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_cleanup_dev_iface"]
    pub fn ucfg_ipa_cleanup_dev_iface(pdev: *mut wlan_objmgr_pdev, net_dev: *mut net_device, session_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_component_config_free"]
    pub fn ucfg_ipa_component_config_free();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_component_config_update"]
    pub fn ucfg_ipa_component_config_update(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_flush"]
    pub fn ucfg_ipa_flush(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_flush_pending_vdev_events"]
    pub fn ucfg_ipa_flush_pending_vdev_events(pdev: *mut wlan_objmgr_pdev, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_fw_rejuvenate_send_msg"]
    pub fn ucfg_ipa_fw_rejuvenate_send_msg(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_is_enabled"]
    pub fn ucfg_ipa_is_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_is_ready"]
    pub fn ucfg_ipa_is_ready() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_is_tx_pending"]
    pub fn ucfg_ipa_is_tx_pending(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_reg_is_driver_unloading_cb"]
    pub fn ucfg_ipa_reg_is_driver_unloading_cb(pdev: *mut wlan_objmgr_pdev, cb: Option<unsafe extern "C" fn() -> bool>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_reg_sap_xmit_cb"]
    pub fn ucfg_ipa_reg_sap_xmit_cb(pdev: *mut wlan_objmgr_pdev, cb: Option<unsafe extern "C" fn(*mut sk_buff, *mut net_device) -> u32>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_reg_send_to_nw_cb"]
    pub fn ucfg_ipa_reg_send_to_nw_cb(pdev: *mut wlan_objmgr_pdev, cb: Option<unsafe extern "C" fn(*mut sk_buff, *mut net_device)>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_resume"]
    pub fn ucfg_ipa_resume(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_send_mcc_scc_msg"]
    pub fn ucfg_ipa_send_mcc_scc_msg(pdev: *mut wlan_objmgr_pdev, mcc_mode: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_ap_ibss_fwd"]
    pub fn ucfg_ipa_set_ap_ibss_fwd(pdev: *mut wlan_objmgr_pdev, session_id: u8, intra_bss: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_dfs_cac_tx"]
    pub fn ucfg_ipa_set_dfs_cac_tx(pdev: *mut wlan_objmgr_pdev, tx_block: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_dp_handle"]
    pub fn ucfg_ipa_set_dp_handle(psoc: *mut wlan_objmgr_psoc, dp_soc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_perf_level_bw_enabled"]
    pub fn ucfg_ipa_set_perf_level_bw_enabled(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_pld_enable"]
    pub fn ucfg_ipa_set_pld_enable(flag: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_set_shared_smmu_enable"]
    pub fn ucfg_ipa_set_shared_smmu_enable(flag: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_suspend"]
    pub fn ucfg_ipa_suspend(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_cleanup_sta"]
    pub fn ucfg_ipa_uc_cleanup_sta(pdev: *mut wlan_objmgr_pdev, net_dev: *mut net_device, session_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_disconnect_ap"]
    pub fn ucfg_ipa_uc_disconnect_ap(pdev: *mut wlan_objmgr_pdev, net_dev: *mut net_device) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_force_pipe_shutdown"]
    pub fn ucfg_ipa_uc_force_pipe_shutdown(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_is_enabled"]
    pub fn ucfg_ipa_uc_is_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_ol_deinit"]
    pub fn ucfg_ipa_uc_ol_deinit(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_shutdown_opt_dp_ctrl_cleanup"]
    pub fn ucfg_ipa_uc_shutdown_opt_dp_ctrl_cleanup(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_ssr_cleanup"]
    pub fn ucfg_ipa_uc_ssr_cleanup(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_wlan_evt"]
    pub fn ucfg_ipa_wlan_evt(pdev: *mut wlan_objmgr_pdev, net_dev: *mut net_device, device_mode: u8, session_id: u8, ipa_event_type: u32, mac_addr: *const u8, is_2g_iface: bool) -> u32;
    pub fn ucfg_is_ll_lt_sap_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_nan_conc_control_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_nan_dbs_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_nan_disc_active(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_ndi_dbs_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_p2p_device_dynamic_set_mac_addr_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_rso_enabled(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn ucfg_is_sta_vdev_for_p2p_device_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_vdev_level_dcs_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_ll_lt_sap_get_target_tsf(vdev: *mut wlan_objmgr_vdev, target_tsf: *mut u64);
    pub fn ucfg_ll_lt_sap_switch_bearer_for_p2p_go_start(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, oper_freq: u32, device_mode: u32);
    pub fn ucfg_ll_lt_sap_switch_bearer_on_p2p_go_complete(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, device_mode: u32);
    pub fn ucfg_ll_sap_deinit() -> u32;
    pub fn ucfg_ll_sap_init() -> u32;
    pub fn ucfg_ll_sap_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_ll_sap_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_mc_cp_get_big_data_fw_support(psoc: *mut wlan_objmgr_psoc, enable: *mut bool);
    pub fn ucfg_mc_cp_stats_cca_stats_get(vdev: *mut wlan_objmgr_vdev, cca_stats: *mut cca_stats) -> u32;
    pub fn ucfg_mc_cp_stats_get_pending_req(psoc: *mut wlan_objmgr_psoc, r#type: u32, info: *mut request_info) -> u32;
    pub fn ucfg_mc_cp_stats_get_tx_power(vdev: *mut wlan_objmgr_vdev, dbm: *mut i32) -> u32;
    pub fn ucfg_mc_cp_stats_is_req_pending(psoc: *mut wlan_objmgr_psoc, r#type: u32) -> bool;
    pub fn ucfg_mc_cp_stats_register_lost_link_info_cb(psoc: *mut wlan_objmgr_psoc, lost_link_cp_stats_info_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>);
    pub fn ucfg_mc_cp_stats_reset_pending_req(psoc: *mut wlan_objmgr_psoc, r#type: u32, last_req: *mut request_info, pending: *mut bool) -> u32;
    pub fn ucfg_mc_cp_stats_send_stats_request(vdev: *mut wlan_objmgr_vdev, r#type: u32, info: *mut request_info) -> u32;
    pub fn ucfg_mc_cp_stats_set_pending_req(psoc: *mut wlan_objmgr_psoc, r#type: u32, req: *mut request_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mgmt_rx_srng_deinit"]
    pub fn ucfg_mgmt_rx_srng_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mgmt_rx_srng_init"]
    pub fn ucfg_mgmt_rx_srng_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_assemble_rate_code"]
    pub fn ucfg_mlme_assemble_rate_code(preamble: u8, nss: u8, rate: u8) -> u32;
    pub fn ucfg_mlme_cfg_chan_to_freq(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_eht_caps"]
    pub fn ucfg_mlme_cfg_get_eht_caps(psoc: *mut wlan_objmgr_psoc, eht_cap: *mut sDot11fIEeht_cap) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_enable_ul_mimo"]
    pub fn ucfg_mlme_cfg_get_enable_ul_mimo(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_enable_ul_ofdm"]
    pub fn ucfg_mlme_cfg_get_enable_ul_ofdm(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_he_caps"]
    pub fn ucfg_mlme_cfg_get_he_caps(psoc: *mut wlan_objmgr_psoc, he_cap: *mut sDot11fIEhe_cap) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_he_ul_mumimo"]
    pub fn ucfg_mlme_cfg_get_he_ul_mumimo(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_ht_smps"]
    pub fn ucfg_mlme_cfg_get_ht_smps(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn ucfg_mlme_cfg_get_multi_client_ll_ini_support(psoc: *mut wlan_objmgr_psoc, multi_client_ll_support: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_ampdu_len_exp"]
    pub fn ucfg_mlme_cfg_get_vht_ampdu_len_exp(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_max_mpdu_len"]
    pub fn ucfg_mlme_cfg_get_vht_max_mpdu_len(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_rx_mcs_map"]
    pub fn ucfg_mlme_cfg_get_vht_rx_mcs_map(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_tx_bfee_ant_supp"]
    pub fn ucfg_mlme_cfg_get_vht_tx_bfee_ant_supp(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_tx_mcs_map"]
    pub fn ucfg_mlme_cfg_get_vht_tx_mcs_map(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_vht_tx_stbc"]
    pub fn ucfg_mlme_cfg_get_vht_tx_stbc(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_wlm_level"]
    pub fn ucfg_mlme_cfg_get_wlm_level(psoc: *mut wlan_objmgr_psoc, level: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_wlm_reset"]
    pub fn ucfg_mlme_cfg_get_wlm_reset(psoc: *mut wlan_objmgr_psoc, reset: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_he_ul_mumimo"]
    pub fn ucfg_mlme_cfg_set_he_ul_mumimo(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_ldpc_coding_cap"]
    pub fn ucfg_mlme_cfg_set_vht_ldpc_coding_cap(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_rx_supp_data_rate"]
    pub fn ucfg_mlme_cfg_set_vht_rx_supp_data_rate(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_tx_bfee_ant_supp"]
    pub fn ucfg_mlme_cfg_set_vht_tx_bfee_ant_supp(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_vht_tx_supp_data_rate"]
    pub fn ucfg_mlme_cfg_set_vht_tx_supp_data_rate(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_configure_chain_mask"]
    pub fn ucfg_mlme_configure_chain_mask(psoc: *mut wlan_objmgr_psoc, session_id: u8) -> u32;
    pub fn ucfg_mlme_connected_chan_stats_request(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_mlme_deinit() -> u32;
    pub fn ucfg_mlme_get_11d_in_world_mode(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_5dot9_ghz_chan_in_master_mode(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_80211e_is_enabled"]
    pub fn ucfg_mlme_get_80211e_is_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_acs_avoid_freq_list(psoc: *mut wlan_objmgr_psoc, freq_list: *mut u16, freq_list_num: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_acs_support_for_dfs_ltecoex"]
    pub fn ucfg_mlme_get_acs_support_for_dfs_ltecoex(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_acs_with_more_param"]
    pub fn ucfg_mlme_get_acs_with_more_param(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_adaptive11r_enabled(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ap_policy"]
    pub fn ucfg_mlme_get_ap_policy(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_mlme_get_ap_random_bssid_enable(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_auto_bmps_timer_value"]
    pub fn ucfg_mlme_get_auto_bmps_timer_value(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_band_capability"]
    pub fn ucfg_mlme_get_band_capability(psoc: *mut wlan_objmgr_psoc, band_capability: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_bigtk_support"]
    pub fn ucfg_mlme_get_bigtk_support(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_bmps_max_listen_interval"]
    pub fn ucfg_mlme_get_bmps_max_listen_interval(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_bmps_min_listen_interval"]
    pub fn ucfg_mlme_get_bmps_min_listen_interval(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ch_width_from_phymode"]
    pub fn ucfg_mlme_get_ch_width_from_phymode(phy_mode: u32) -> u32;
    pub fn ucfg_mlme_get_channel_bonding_24ghz(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_get_channel_bonding_5ghz(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer_for_sap(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_get_coex_unsafe_chan_reg_disable(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_connection_roaming_ini_present"]
    pub fn ucfg_mlme_get_connection_roaming_ini_present(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_crash_inject"]
    pub fn ucfg_mlme_get_crash_inject(psoc: *mut wlan_objmgr_psoc, crash_inject: *mut bool) -> u32;
    pub fn ucfg_mlme_get_dfs_disable_channel_switch(psoc: *mut wlan_objmgr_psoc, dfs_disable_channel_switch: *mut bool) -> u32;
    pub fn ucfg_mlme_get_dfs_filter_offload(psoc: *mut wlan_objmgr_psoc, dfs_filter_offload: *mut bool) -> u32;
    pub fn ucfg_mlme_get_dfs_ignore_cac(psoc: *mut wlan_objmgr_psoc, dfs_ignore_cac: *mut bool) -> u32;
    pub fn ucfg_mlme_get_dfs_master_capability(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_mlme_get_dot11p_mode(psoc: *mut wlan_objmgr_psoc, out_mode: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_dtim_selection_diversity"]
    pub fn ucfg_mlme_get_dtim_selection_diversity(psoc: *mut wlan_objmgr_psoc, dtim_selection_div: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_dual_sta_policy"]
    pub fn ucfg_mlme_get_dual_sta_policy(psoc: *mut wlan_objmgr_psoc, dual_sta_config: *mut u8) -> u32;
    pub fn ucfg_mlme_get_dual_sta_roaming_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_dynamic_vdev_config"]
    pub fn ucfg_mlme_get_dynamic_vdev_config(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_eht_mld_id"]
    pub fn ucfg_mlme_get_eht_mld_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_eht_mode"]
    pub fn ucfg_mlme_get_eht_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_enable_dynamic_nss_chains_cfg"]
    pub fn ucfg_mlme_get_enable_dynamic_nss_chains_cfg(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_etsi_srd_chan_in_master_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ext_opr_rate"]
    pub fn ucfg_mlme_get_ext_opr_rate(vdev: *mut wlan_objmgr_vdev, buf: *mut u8, len: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_external_acs_policy"]
    pub fn ucfg_mlme_get_external_acs_policy(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_fils_enabled_info"]
    pub fn ucfg_mlme_get_fils_enabled_info(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_fine_time_meas_cap(psoc: *mut wlan_objmgr_psoc, fine_time_meas_cap: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_force_sap_enabled"]
    pub fn ucfg_mlme_get_force_sap_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_fw_timeout_crash"]
    pub fn ucfg_mlme_get_fw_timeout_crash(psoc: *mut wlan_objmgr_psoc, fw_timeout_crash: *mut bool) -> u32;
    pub fn ucfg_mlme_get_go_cts2self_for_sta(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_go_force_11n_for_11ac"]
    pub fn ucfg_mlme_get_go_force_11n_for_11ac(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ht_cap_info"]
    pub fn ucfg_mlme_get_ht_cap_info(psoc: *mut wlan_objmgr_psoc, ht_cap_info: *mut mlme_ht_capabilities_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ht_mpdu_density"]
    pub fn ucfg_mlme_get_ht_mpdu_density(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ignore_fw_reg_offload_ind"]
    pub fn ucfg_mlme_get_ignore_fw_reg_offload_ind(psoc: *mut wlan_objmgr_psoc, disabled: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_inactivity_interval"]
    pub fn ucfg_mlme_get_inactivity_interval(psoc: *mut wlan_objmgr_psoc, value: *mut u32);
    pub fn ucfg_mlme_get_indoor_channel_support(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_is_ts_burst_size_enable"]
    pub fn ucfg_mlme_get_is_ts_burst_size_enable(psoc: *mut wlan_objmgr_psoc, value: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ito_repeat_count"]
    pub fn ucfg_mlme_get_ito_repeat_count(psoc: *mut wlan_objmgr_psoc, ito_repeat_count: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_keepalive_period"]
    pub fn ucfg_mlme_get_keepalive_period(vdev: *mut wlan_objmgr_vdev) -> u16;
    pub fn ucfg_mlme_get_latency_enable(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_latency_host_flags(psoc: *mut wlan_objmgr_psoc, latency_level: u8, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_lpass_support"]
    pub fn ucfg_mlme_get_lpass_support(psoc: *mut wlan_objmgr_psoc, lpass_support: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_max_modulated_dtim_ms"]
    pub fn ucfg_mlme_get_max_modulated_dtim_ms(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_bcast_prob_resp"]
    pub fn ucfg_mlme_get_mcc_bcast_prob_resp(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_duty_cycle_percentage"]
    pub fn ucfg_mlme_get_mcc_duty_cycle_percentage(pdev: *mut wlan_objmgr_pdev) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_feature"]
    pub fn ucfg_mlme_get_mcc_feature(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcc_rts_cts_prot"]
    pub fn ucfg_mlme_get_mcc_rts_cts_prot(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcs_rate"]
    pub fn ucfg_mlme_get_mcs_rate(vdev: *mut wlan_objmgr_vdev, buf: *mut u8, len: u64) -> u64;
    pub fn ucfg_mlme_get_mrsno_support(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_mlme_get_mws_coex_4g_quick_tdm(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_get_mws_coex_5g_nr_pwr_limit(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_get_mws_coex_pcc_channel_avoid_delay(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_get_mws_coex_scc_channel_avoid_delay(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_get_neighbor_scan_max_chan_time(psoc: *mut wlan_objmgr_psoc, val: *mut u16) -> u32;
    pub fn ucfg_mlme_get_neighbor_scan_min_chan_time(psoc: *mut wlan_objmgr_psoc, val: *mut u16) -> u32;
    pub fn ucfg_mlme_get_nol_across_regdmn(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_num_11ag_tx_chains"]
    pub fn ucfg_mlme_get_num_11ag_tx_chains(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_num_11b_tx_chains"]
    pub fn ucfg_mlme_get_num_11b_tx_chains(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_oce_sap_enabled_info"]
    pub fn ucfg_mlme_get_oce_sap_enabled_info(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_oce_sta_enabled_info"]
    pub fn ucfg_mlme_get_oce_sta_enabled_info(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ocv_support"]
    pub fn ucfg_mlme_get_ocv_support(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_oem_6g_supported(psoc: *mut wlan_objmgr_psoc, oem_6g_disable: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_opr_rate"]
    pub fn ucfg_mlme_get_opr_rate(vdev: *mut wlan_objmgr_vdev, buf: *mut u8, len: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_peer_ch_width"]
    pub fn ucfg_mlme_get_peer_ch_width(psoc: *mut wlan_objmgr_psoc, mac: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_peer_phymode"]
    pub fn ucfg_mlme_get_peer_phymode(psoc: *mut wlan_objmgr_psoc, mac: *mut u8, peer_phymode: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_phy_max_freq_range"]
    pub fn ucfg_mlme_get_phy_max_freq_range(psoc: *mut wlan_objmgr_psoc, low_2ghz_chan: *mut u32, high_2ghz_chan: *mut u32, low_5ghz_chan: *mut u32, high_5ghz_chan: *mut u32) -> u32;
    pub fn ucfg_mlme_get_pmkid_modes(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_power_usage"]
    pub fn ucfg_mlme_get_power_usage(psoc: *mut wlan_objmgr_psoc) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_prevent_link_down"]
    pub fn ucfg_mlme_get_prevent_link_down(psoc: *mut wlan_objmgr_psoc, prevent_link_down: *mut bool) -> u32;
    pub fn ucfg_mlme_get_qcn_ie_support(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_reduce_power_scan_mode"]
    pub fn ucfg_mlme_get_reduce_power_scan_mode(psoc: *mut wlan_objmgr_psoc, scan_mode: *mut bool) -> u32;
    pub fn ucfg_mlme_get_restart_beaconing_on_ch_avoid(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_restart_sap_on_dynamic_nss_chains_cfg"]
    pub fn ucfg_mlme_get_restart_sap_on_dynamic_nss_chains_cfg(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_restricted_80p80_bw_supp(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_get_roam_bmiss_first_bcnt(psoc: *mut wlan_objmgr_psoc, val: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_roam_reason_vsie_status"]
    pub fn ucfg_mlme_get_roam_reason_vsie_status(psoc: *mut wlan_objmgr_psoc, roam_reason_vsie_enabled: *mut u8) -> u32;
    pub fn ucfg_mlme_get_roaming_offload(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_roaming_triggers"]
    pub fn ucfg_mlme_get_roaming_triggers(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_rts_threshold"]
    pub fn ucfg_mlme_get_rts_threshold(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_rtt_mac_randomization"]
    pub fn ucfg_mlme_get_rtt_mac_randomization(psoc: *mut wlan_objmgr_psoc, rtt_mac_randomization: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_allow_all_channels"]
    pub fn ucfg_mlme_get_sap_allow_all_channels(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_bcast_deauth_enabled"]
    pub fn ucfg_mlme_get_sap_bcast_deauth_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_chn_switch_bcn_count"]
    pub fn ucfg_mlme_get_sap_chn_switch_bcn_count(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_country_priority"]
    pub fn ucfg_mlme_get_sap_country_priority(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_force_11n_for_11ac"]
    pub fn ucfg_mlme_get_sap_force_11n_for_11ac(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_get_peer_info"]
    pub fn ucfg_mlme_get_sap_get_peer_info(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_inactivity_override"]
    pub fn ucfg_mlme_get_sap_inactivity_override(psoc: *mut wlan_objmgr_psoc, value: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_internal_restart"]
    pub fn ucfg_mlme_get_sap_internal_restart(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_modulated_dtim"]
    pub fn ucfg_mlme_get_sap_max_modulated_dtim(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_offload_peers"]
    pub fn ucfg_mlme_get_sap_max_offload_peers(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_offload_reorder_buffs"]
    pub fn ucfg_mlme_get_sap_max_offload_reorder_buffs(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_max_peers"]
    pub fn ucfg_mlme_get_sap_max_peers(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sap_mcc_chnl_avoid"]
    pub fn ucfg_mlme_get_sap_mcc_chnl_avoid(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn ucfg_mlme_get_scan_11d_interval(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_scan_probe_unicast_ra"]
    pub fn ucfg_mlme_get_scan_probe_unicast_ra(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_self_recovery"]
    pub fn ucfg_mlme_get_self_recovery(psoc: *mut wlan_objmgr_psoc, self_recovery: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sr_enable_modes"]
    pub fn ucfg_mlme_get_sr_enable_modes(psoc: *mut wlan_objmgr_psoc, val: *mut u8);
    pub fn ucfg_mlme_get_srd_master_mode_for_vdev(psoc: *mut wlan_objmgr_psoc, vdev_opmode: u32, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_sta_keep_alive_period(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_get_sta_keepalive_method(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_miracast_mcc_rest_time"]
    pub fn ucfg_mlme_get_sta_miracast_mcc_rest_time(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_num_rx_chains"]
    pub fn ucfg_mlme_get_sta_num_rx_chains(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, rx_chains: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_num_tx_chains"]
    pub fn ucfg_mlme_get_sta_num_tx_chains(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, tx_chains: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_sta_tx_nss"]
    pub fn ucfg_mlme_get_sta_tx_nss(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, tx_nss: *mut u8) -> u32;
    pub fn ucfg_mlme_get_supported_mcs_set(psoc: *mut wlan_objmgr_psoc, buf: *mut u8, len: *mut u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_tdls_chan_switch_prohibited"]
    pub fn ucfg_mlme_get_tdls_chan_switch_prohibited(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_tdls_prohibited"]
    pub fn ucfg_mlme_get_tdls_prohibited(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_tl_delayed_trgr_frm_int"]
    pub fn ucfg_mlme_get_tl_delayed_trgr_frm_int(psoc: *mut wlan_objmgr_psoc, value: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ts_info_ack_policy"]
    pub fn ucfg_mlme_get_ts_info_ack_policy(psoc: *mut wlan_objmgr_psoc, value: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_tx_chainmask_1ss"]
    pub fn ucfg_mlme_get_tx_chainmask_1ss(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn ucfg_mlme_get_update_chan_width_allowed(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_usr_disable_sta_eht"]
    pub fn ucfg_mlme_get_usr_disable_sta_eht(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_get_valid_channels(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, list_len: *mut u32) -> u32;
    pub fn ucfg_mlme_get_vdev_phy_mode(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vendor_acs_support"]
    pub fn ucfg_mlme_get_vendor_acs_support(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht20_mcs9"]
    pub fn ucfg_mlme_get_vht20_mcs9(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht_channel_width"]
    pub fn ucfg_mlme_get_vht_channel_width(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht_enable2x2"]
    pub fn ucfg_mlme_get_vht_enable2x2(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht_for_24ghz"]
    pub fn ucfg_mlme_get_vht_for_24ghz(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wds_mode"]
    pub fn ucfg_mlme_get_wds_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_mlme_get_wlm_multi_client_ll_caps(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wls_6ghz_cap"]
    pub fn ucfg_mlme_get_wls_6ghz_cap(psoc: *mut wlan_objmgr_psoc, wls_6ghz_capable: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_be"]
    pub fn ucfg_mlme_get_wmm_dir_ac_be(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_bk"]
    pub fn ucfg_mlme_get_wmm_dir_ac_bk(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_vi"]
    pub fn ucfg_mlme_get_wmm_dir_ac_vi(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_vo"]
    pub fn ucfg_mlme_get_wmm_dir_ac_vo(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_be"]
    pub fn ucfg_mlme_get_wmm_mean_data_rate_ac_be(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_bk"]
    pub fn ucfg_mlme_get_wmm_mean_data_rate_ac_bk(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_vi"]
    pub fn ucfg_mlme_get_wmm_mean_data_rate_ac_vi(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_vo"]
    pub fn ucfg_mlme_get_wmm_mean_data_rate_ac_vo(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_be"]
    pub fn ucfg_mlme_get_wmm_min_phy_rate_ac_be(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_bk"]
    pub fn ucfg_mlme_get_wmm_min_phy_rate_ac_bk(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_vi"]
    pub fn ucfg_mlme_get_wmm_min_phy_rate_ac_vi(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_vo"]
    pub fn ucfg_mlme_get_wmm_min_phy_rate_ac_vo(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mode"]
    pub fn ucfg_mlme_get_wmm_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_be"]
    pub fn ucfg_mlme_get_wmm_nom_msdu_size_ac_be(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_bk"]
    pub fn ucfg_mlme_get_wmm_nom_msdu_size_ac_bk(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_vi"]
    pub fn ucfg_mlme_get_wmm_nom_msdu_size_ac_vi(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_vo"]
    pub fn ucfg_mlme_get_wmm_nom_msdu_size_ac_vo(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_be"]
    pub fn ucfg_mlme_get_wmm_sba_ac_be(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_bk"]
    pub fn ucfg_mlme_get_wmm_sba_ac_bk(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_vi"]
    pub fn ucfg_mlme_get_wmm_sba_ac_vi(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_vo"]
    pub fn ucfg_mlme_get_wmm_sba_ac_vo(psoc: *mut wlan_objmgr_psoc, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_be_srv_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_be_srv_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_be_sus_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_be_sus_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_bk_srv_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_bk_srv_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_bk_sus_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_bk_sus_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_mask"]
    pub fn ucfg_mlme_get_wmm_uapsd_mask(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vi_srv_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_vi_srv_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vi_sus_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_vi_sus_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vo_srv_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_vo_srv_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vo_sus_intv"]
    pub fn ucfg_mlme_get_wmm_uapsd_vo_sus_intv(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn ucfg_mlme_global_deinit() -> u32;
    pub fn ucfg_mlme_global_init() -> u32;
    pub fn ucfg_mlme_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_init_twt_context"]
    pub fn ucfg_mlme_init_twt_context(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_11d_enabled"]
    pub fn ucfg_mlme_is_11d_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_11h_enabled"]
    pub fn ucfg_mlme_is_11h_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_6g_sap_fd_enabled"]
    pub fn ucfg_mlme_is_6g_sap_fd_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_bmps_enabled"]
    pub fn ucfg_mlme_is_bmps_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_chain_mask_supported"]
    pub fn ucfg_mlme_is_chain_mask_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_is_chwidth_with_notify_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_is_ese_enabled(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_mlme_is_fast_transition_enabled(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_go_11ac_override"]
    pub fn ucfg_mlme_is_go_11ac_override(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_imps_enabled"]
    pub fn ucfg_mlme_is_imps_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_is_lfr_enabled(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_mlme_is_mawc_enabled(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_multipass_sap"]
    pub fn ucfg_mlme_is_multipass_sap(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_relaxed_lpi_conn_policy_enabled"]
    pub fn ucfg_mlme_is_relaxed_lpi_conn_policy_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_rf_test_mode_enabled"]
    pub fn ucfg_mlme_is_rf_test_mode_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_is_roam_scan_offload_enabled(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_sap_11ac_override"]
    pub fn ucfg_mlme_is_sap_11ac_override(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_sap_suspend_supported"]
    pub fn ucfg_mlme_is_sap_suspend_supported(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_sta_mon_conc_supported"]
    pub fn ucfg_mlme_is_sta_mon_conc_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_is_standard_6ghz_conn_policy_enabled"]
    pub fn ucfg_mlme_is_standard_6ghz_conn_policy_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_is_subnet_detection_enabled(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_override_bmps_imps"]
    pub fn ucfg_mlme_override_bmps_imps(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_mlme_pdev_close(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ucfg_mlme_pdev_open(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_peer_config_vlan"]
    pub fn ucfg_mlme_peer_config_vlan(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_peer_get_assoc_rsp_ies"]
    pub fn ucfg_mlme_peer_get_assoc_rsp_ies(peer: *mut wlan_objmgr_peer, ie_buf: *mut *const u8, ie_len: *mut u64) -> u32;
    pub fn ucfg_mlme_psoc_close(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_mlme_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_mlme_send_ch_width_update_with_notify(psoc: *mut wlan_objmgr_psoc, link_vdev: *mut wlan_objmgr_vdev, ch_width: u32, link_vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_11d_enabled"]
    pub fn ucfg_mlme_set_11d_enabled(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_11h_enabled"]
    pub fn ucfg_mlme_set_11h_enabled(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ap_policy"]
    pub fn ucfg_mlme_set_ap_policy(vdev: *mut wlan_objmgr_vdev, ap_cfg_policy: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_band_capability"]
    pub fn ucfg_mlme_set_band_capability(psoc: *mut wlan_objmgr_psoc, band_capability: u32) -> u32;
    pub fn ucfg_mlme_set_bss_color_collision_det_sta(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlme_set_bss_color_collision_det_support(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_mlme_set_bt_profile_con(psoc: *mut wlan_objmgr_psoc, bt_profile_con: bool);
    pub fn ucfg_mlme_set_channel_bonding_24ghz(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    pub fn ucfg_mlme_set_channel_bonding_5ghz(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_connection_roaming_ini_present"]
    pub fn ucfg_mlme_set_connection_roaming_ini_present(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlme_set_current_tx_power_level(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_dual_sta_policy"]
    pub fn ucfg_mlme_set_dual_sta_policy(psoc: *mut wlan_objmgr_psoc, dual_sta_config: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_eht_mld_id"]
    pub fn ucfg_mlme_set_eht_mld_id(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_eht_mode"]
    pub fn ucfg_mlme_set_eht_mode(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_emlsr_mode_enabled"]
    pub fn ucfg_mlme_set_emlsr_mode_enabled(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_enable_bcast_probe_rsp"]
    pub fn ucfg_mlme_set_enable_bcast_probe_rsp(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlme_set_fast_roam_in_concurrency_enabled(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_mlme_set_fast_transition_enabled(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_fils_enabled_info"]
    pub fn ucfg_mlme_set_fils_enabled_info(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlme_set_fine_time_meas_cap(psoc: *mut wlan_objmgr_psoc, fine_time_meas_cap: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_frag_threshold"]
    pub fn ucfg_mlme_set_frag_threshold(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ft_over_ds"]
    pub fn ucfg_mlme_set_ft_over_ds(psoc: *mut wlan_objmgr_psoc, ft_over_ds_enable: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_go_11ac_override"]
    pub fn ucfg_mlme_set_go_11ac_override(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ht_cap_info"]
    pub fn ucfg_mlme_set_ht_cap_info(psoc: *mut wlan_objmgr_psoc, ht_cap_info: mlme_ht_capabilities_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ht_mpdu_density"]
    pub fn ucfg_mlme_set_ht_mpdu_density(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn ucfg_mlme_set_lfr_enabled(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_mlme_set_mawc_enabled(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_mlme_set_ml_link_control_mode(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, value: u8);
    pub fn ucfg_mlme_set_obss_color_collision_offload_enabled(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn ucfg_mlme_set_obss_detection_offload_enabled(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_p2p_device_mac_addr"]
    pub fn ucfg_mlme_set_p2p_device_mac_addr(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn ucfg_mlme_set_pmkid_modes(psoc: *mut wlan_objmgr_psoc, val: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_primary_interface"]
    pub fn ucfg_mlme_set_primary_interface(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn ucfg_mlme_set_restricted_80p80_bw_supp(psoc: *mut wlan_objmgr_psoc, restricted_80p80_supp: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_rf_test_mode_enabled"]
    pub fn ucfg_mlme_set_rf_test_mode_enabled(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlme_set_roam_intra_band(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_roam_reason_vsie_status"]
    pub fn ucfg_mlme_set_roam_reason_vsie_status(psoc: *mut wlan_objmgr_psoc, roam_reason_vsie_enabled: u8) -> u32;
    pub fn ucfg_mlme_set_roam_scan_offload_enabled(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_mlme_set_roaming_offload(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_roaming_triggers"]
    pub fn ucfg_mlme_set_roaming_triggers(psoc: *mut wlan_objmgr_psoc, trigger_bitmap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_rts_threshold"]
    pub fn ucfg_mlme_set_rts_threshold(psoc: *mut wlan_objmgr_psoc, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_11ac_override"]
    pub fn ucfg_mlme_set_sap_11ac_override(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_get_peer_info"]
    pub fn ucfg_mlme_set_sap_get_peer_info(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_listen_interval"]
    pub fn ucfg_mlme_set_sap_listen_interval(psoc: *mut wlan_objmgr_psoc, value: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_suspend_resume"]
    pub fn ucfg_mlme_set_sap_suspend_resume(psoc: *mut wlan_objmgr_psoc, param: *mut vdev_suspend_param) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sap_uapsd_flag"]
    pub fn ucfg_mlme_set_sap_uapsd_flag(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_scan_probe_unicast_ra"]
    pub fn ucfg_mlme_set_scan_probe_unicast_ra(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_sub_20_chan_width"]
    pub fn ucfg_mlme_set_sub_20_chan_width(psoc: *mut wlan_objmgr_psoc, sub_20_chan_width: u8) -> u32;
    pub fn ucfg_mlme_set_supported_mcs_set(psoc: *mut wlan_objmgr_psoc, buf: *mut u8, len: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_t2lm_negotiation_supported"]
    pub fn ucfg_mlme_set_t2lm_negotiation_supported(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_ul_mu_config"]
    pub fn ucfg_mlme_set_ul_mu_config(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ulmu_disable: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_user_ps"]
    pub fn ucfg_mlme_set_user_ps(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ps_enable: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_usr_disable_sta_eht"]
    pub fn ucfg_mlme_set_usr_disable_sta_eht(psoc: *mut wlan_objmgr_psoc, disable: bool);
    pub fn ucfg_mlme_set_vdev_traffic_low_latency(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, set: bool) -> u32;
    pub fn ucfg_mlme_set_vdev_wifi_std(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, wifi_std: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_vht_ch_width"]
    pub fn ucfg_mlme_set_vht_ch_width(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_vht_enable2x2"]
    pub fn ucfg_mlme_set_vht_enable2x2(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_vht_for_24ghz"]
    pub fn ucfg_mlme_set_vht_for_24ghz(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_set_wds_mode"]
    pub fn ucfg_mlme_set_wds_mode(psoc: *mut wlan_objmgr_psoc, mode: u32);
    pub fn ucfg_mlme_stats_get_cfg_values(psoc: *mut wlan_objmgr_psoc, link_speed_rssi_high: *mut i32, link_speed_rssi_mid: *mut i32, link_speed_rssi_low: *mut i32, link_speed_rssi_report: *mut u32) -> u32;
    pub fn ucfg_mlme_stats_is_link_speed_report_actual(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_stats_is_link_speed_report_max(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_stats_is_link_speed_report_max_scaled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mlme_update_bss_rate_flags(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, ch_width: u32, eht_present: u8, he_present: u8, vht_present: u8, ht_present: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_dynamic_nss_chains_support"]
    pub fn ucfg_mlme_update_dynamic_nss_chains_support(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_nss_vht_cap"]
    pub fn ucfg_mlme_update_nss_vht_cap(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_oce_flags"]
    pub fn ucfg_mlme_update_oce_flags(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_tgt_eht_cap"]
    pub fn ucfg_mlme_update_tgt_eht_cap(psoc: *mut wlan_objmgr_psoc, cfg: *mut wma_tgt_cfg) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_tgt_he_cap"]
    pub fn ucfg_mlme_update_tgt_he_cap(psoc: *mut wlan_objmgr_psoc, cfg: *mut wma_tgt_cfg) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_tgt_mlo_cap"]
    pub fn ucfg_mlme_update_tgt_mlo_cap(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_vht_cap"]
    pub fn ucfg_mlme_update_vht_cap(psoc: *mut wlan_objmgr_psoc, cfg: *mut wma_tgt_vht_cap) -> u32;
    pub fn ucfg_mlme_validate_full_roam_scan_period(full_roam_scan_period: u32) -> bool;
    pub fn ucfg_mlme_validate_roam_bmiss_final_bcnt(bmiss_final_bcnt: u32) -> bool;
    pub fn ucfg_mlme_validate_scan_period(psoc: *mut wlan_objmgr_psoc, roam_scan_period: u32) -> bool;
    pub fn ucfg_mlme_vendor_set_disable_dfs_master_capability(psoc: *mut wlan_objmgr_psoc, disable: bool) -> u32;
    pub fn ucfg_nan_check_and_disable_unsupported_ndi(psoc: *mut wlan_objmgr_psoc, force: bool) -> u32;
    pub fn ucfg_nan_clear_peer_mc_list(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, peer_mac_addr: *mut qdf_mac_addr);
    pub fn ucfg_nan_disable_concurrency(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_nan_disable_ind_to_userspace(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_nan_disable_ndi(psoc: *mut wlan_objmgr_psoc, ndi_vdev_id: u32) -> u32;
    pub fn ucfg_nan_get_fw_addr(psoc: *mut wlan_objmgr_psoc) -> *mut qdf_mac_addr;
    pub fn ucfg_nan_get_peer_mc_list(vdev: *mut wlan_objmgr_vdev, peer_mc_addr_list: *mut *mut qdf_mac_addr);
    pub fn ucfg_nan_get_prefer_nan_chan_for_p2p(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_is_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_is_enable_disable_in_progress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_is_sta_p2p_ndp_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_is_sta_sap_ndp_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_is_vdev_creation_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_psoc_close(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_nan_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_nan_remove_ndp_peer_mac_addr(psoc: *mut wlan_objmgr_psoc, peer_mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn ucfg_nan_send_delete_pasn_peer(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, peer_mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn ucfg_nan_send_pasn_peer_create_cmd(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, peer_mac_addr: qdf_mac_addr) -> u32;
    pub fn ucfg_nan_set_ndp_create_transaction_id(vdev: *mut wlan_objmgr_vdev, val: u16) -> u32;
    pub fn ucfg_nan_set_peer_mc_list(vdev: *mut wlan_objmgr_vdev, peer_mac_addr: qdf_mac_addr);
    pub fn ucfg_nan_set_tgt_caps(psoc: *mut wlan_objmgr_psoc, nan_caps: *mut nan_tgt_caps);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ocb_deinit"]
    pub fn ucfg_ocb_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ocb_init"]
    pub fn ucfg_ocb_init() -> u32;
    pub fn ucfg_p2p_check_ap_assist_dfs_group_go(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_p2p_check_random_mac(soc: *mut wlan_objmgr_psoc, vdev_id: u32, random_mac_addr: *mut u8) -> bool;
    pub fn ucfg_p2p_cleanup_roc_by_psoc(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_p2p_cleanup_roc_by_vdev(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_p2p_cleanup_tx_by_psoc(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_p2p_cleanup_tx_by_vdev(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_p2p_deinit() -> u32;
    pub fn ucfg_p2p_extract_ap_assist_dfs_params(vdev: *mut wlan_objmgr_vdev, ie: *const u8, ie_len: u16, is_connected: bool, freq: u32, is_self: bool) -> u32;
    pub fn ucfg_p2p_force_restrict_dfs_go_csa(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn ucfg_p2p_fw_support_ap_assist_dfs_group(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_p2p_get_ap_assist_dfs_params(vdev: *mut wlan_objmgr_vdev, is_dfs_owner: *mut bool, is_valid_ap_assist: *mut bool, is_usr_restrict_csa: *mut bool, ap_bssid: *mut qdf_mac_addr, opclass: *mut u8, chan: *mut u8) -> u32;
    pub fn ucfg_p2p_get_indoor_ch_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_p2p_get_sta_vdev_for_p2p_dev_upon_vdev_exhaust_cap(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_p2p_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_p2p_is_fw_cancel_one_shot_noa_supported"]
    pub fn ucfg_p2p_is_fw_cancel_one_shot_noa_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_p2p_is_p2p_go_noa_in_progress(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_p2p_is_vdev_wfd_r2_mode(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_p2p_lo_start(soc: *mut wlan_objmgr_psoc, p2p_lo_start: *mut p2p_lo_start) -> u32;
    pub fn ucfg_p2p_lo_stop(soc: *mut wlan_objmgr_psoc, vdev_id: u32) -> u32;
    pub fn ucfg_p2p_psoc_close(soc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_p2p_psoc_open(soc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_p2p_psoc_priv_get_sta_vdev_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_p2p_psoc_priv_set_sta_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn ucfg_p2p_send_chan_switch_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, chan: u8, opclass: u8) -> u32;
    pub fn ucfg_p2p_set_ps(soc: *mut wlan_objmgr_psoc, ps_config: *mut p2p_ps_config) -> u32;
    pub fn ucfg_p2p_set_sta_vdev_for_p2p_dev_operations(psoc: *mut wlan_objmgr_psoc, val: bool);
    pub fn ucfg_p2p_status_disconnect(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_p2p_status_scan(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_p2p_status_start_bss(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_p2p_status_stop_bss(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_deinit"]
    pub fn ucfg_pkt_capture_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_deregister_callbacks"]
    pub fn ucfg_pkt_capture_deregister_callbacks(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_get_mode"]
    pub fn ucfg_pkt_capture_get_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_get_pktcap_mode"]
    pub fn ucfg_pkt_capture_get_pktcap_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_init"]
    pub fn ucfg_pkt_capture_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_record_channel"]
    pub fn ucfg_pkt_capture_record_channel(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_resume_mon_thread"]
    pub fn ucfg_pkt_capture_resume_mon_thread(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_suspend_mon_thread"]
    pub fn ucfg_pkt_capture_suspend_mon_thread(vdev: *mut wlan_objmgr_vdev) -> i32;
    pub fn ucfg_pmo_add_wow_user_pattern(vdev: *mut wlan_objmgr_vdev, ptrn: *mut pmo_wow_add_pattern) -> u32;
    pub fn ucfg_pmo_cache_arp_offload_req(arp_req: *mut pmo_arp_req) -> u32;
    pub fn ucfg_pmo_cache_gtk_offload_req(vdev: *mut wlan_objmgr_vdev, gtk_req: *mut pmo_gtk_req) -> u32;
    pub fn ucfg_pmo_cache_mc_addr_list(mc_list_config: *mut pmo_mc_addr_list_params) -> u32;
    pub fn ucfg_pmo_cache_ns_offload_req(ns_req: *mut pmo_ns_req) -> u32;
    pub fn ucfg_pmo_check_arp_offload(psoc: *mut wlan_objmgr_psoc, trigger: u32, vdev_id: u8) -> u32;
    pub fn ucfg_pmo_check_icmp_offload(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_pmo_clear_pkt_filter(psoc: *mut wlan_objmgr_psoc, pmo_clr_pkt_fltr_param: *mut pmo_rcv_pkt_fltr_clear_param, vdev_id: u8) -> u32;
    pub fn ucfg_pmo_config_icmp_offload(psoc: *mut wlan_objmgr_psoc, pmo_icmp_req: *mut pmo_icmp_offload) -> u32;
    pub fn ucfg_pmo_config_listen_interval(vdev: *mut wlan_objmgr_vdev, listen_interval: u32) -> u32;
    pub fn ucfg_pmo_config_modulated_dtim(vdev: *mut wlan_objmgr_vdev, mod_dtim: u32) -> u32;
    pub fn ucfg_pmo_core_txrx_resume(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_core_txrx_suspend(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_core_vdev_set_ps_opm_mode(vdev: *mut wlan_objmgr_vdev, opm_mode: u32) -> u32;
    pub fn ucfg_pmo_del_wow_pattern(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_del_wow_user_pattern(vdev: *mut wlan_objmgr_vdev, pattern_id: u8) -> u32;
    pub fn ucfg_pmo_disable_action_frame_patterns(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_disable_arp_offload_in_fwr(vdev: *mut wlan_objmgr_vdev, trigger: u32) -> u32;
    pub fn ucfg_pmo_disable_gtk_offload_in_fwr(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_disable_hw_filter_in_fwr(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_disable_mc_addr_filtering_in_fwr(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, trigger: u32) -> u32;
    pub fn ucfg_pmo_disable_ns_offload_in_fwr(vdev: *mut wlan_objmgr_vdev, trigger: u32) -> u32;
    pub fn ucfg_pmo_disable_wakeup_event(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, wow_event: u32);
    pub fn ucfg_pmo_enable_action_frame_patterns(vdev: *mut wlan_objmgr_vdev, suspend_type: u32) -> u32;
    pub fn ucfg_pmo_enable_arp_offload_in_fwr(vdev: *mut wlan_objmgr_vdev, trigger: u32) -> u32;
    pub fn ucfg_pmo_enable_gtk_offload_in_fwr(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_enable_hw_filter_in_fwr(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_enable_igmp_offload(vdev: *mut wlan_objmgr_vdev, igmp_req: *mut pmo_igmp_offload_req) -> u32;
    pub fn ucfg_pmo_enable_mc_addr_filtering_in_fwr(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, trigger: u32) -> u32;
    pub fn ucfg_pmo_enable_ns_offload_in_fwr(vdev: *mut wlan_objmgr_vdev, trigger: u32) -> u32;
    pub fn ucfg_pmo_enable_wakeup_event(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, wow_event: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pmo_enhanced_mc_filter_disable"]
    pub fn ucfg_pmo_enhanced_mc_filter_disable(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pmo_enhanced_mc_filter_enable"]
    pub fn ucfg_pmo_enhanced_mc_filter_enable(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_flush_arp_offload_req(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_flush_gtk_offload_req(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_flush_mc_addr_list(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_pmo_flush_ns_offload_req(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pmo_get_arp_ns_offload_dynamic_disable"]
    pub fn ucfg_pmo_get_arp_ns_offload_dynamic_disable(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_pmo_get_arp_offload_params(vdev: *mut wlan_objmgr_vdev, params: *mut pmo_arp_offload_params) -> u32;
    pub fn ucfg_pmo_get_auto_power_fail_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_default_power_save_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_disconnect_sap_tdls_in_wow(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_get_enable_sap_suspend(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_get_gtk_rsp(vdev: *mut wlan_objmgr_vdev, gtk_rsp_req: *mut pmo_gtk_rsp_req) -> u32;
    pub fn ucfg_pmo_get_listen_interval(vdev: *mut wlan_objmgr_vdev, listen_interval: *mut u32) -> u32;
    pub fn ucfg_pmo_get_max_ps_poll(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_mc_addr_list(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, mc_list_req: *mut pmo_mc_addr_list) -> u32;
    pub fn ucfg_pmo_get_ns_offload_enable_dynamic(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_pmo_get_ns_offload_params(vdev: *mut wlan_objmgr_vdev, params: *mut pmo_ns_offload_params) -> u32;
    pub fn ucfg_pmo_get_num_wow_filters(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_pkt_filter_bitmap(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_power_save_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_ps_params(vdev: *mut wlan_objmgr_vdev, ps_params: *mut pmo_ps_params) -> u32;
    pub fn ucfg_pmo_get_psoc_config(psoc: *mut wlan_objmgr_psoc, psoc_cfg: *mut pmo_psoc_cfg) -> u32;
    pub fn ucfg_pmo_get_runtime_pm_delay(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_ssr_frequency_on_pagefault(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_suspend_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_wow_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_is_active_mode_offloaded(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_apf_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_arp_offload_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_configure_apf_per_screen_state(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_fw_debug_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_icmp_offload_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_igmp_offload_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_mc_addr_list_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_ns_offloaded(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_pkt_filter_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_vdev_connected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_pmo_is_vdev_supports_offload(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_pmo_lphb_config_req(psoc: *mut wlan_objmgr_psoc, lphb_req: *mut pmo_lphb_req, lphb_cb_ctx: *mut core::ffi::c_void, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut pmo_lphb_rsp)>) -> u32;
    pub fn ucfg_pmo_max_mc_addr_supported(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_notify_system_resume(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_pmo_ns_addr_scope(ipv6_scope: u32) -> u32;
    pub fn ucfg_pmo_ns_offload_check(psoc: *mut wlan_objmgr_psoc, trigger: u32, vdev_id: u8) -> u32;
    pub fn ucfg_pmo_psoc_bus_resume_req(psoc: *mut wlan_objmgr_psoc, r#type: u32) -> u32;
    pub fn ucfg_pmo_psoc_bus_runtime_resume(psoc: *mut wlan_objmgr_psoc, pld_cb: Option<unsafe extern "C" fn() -> i32>) -> u32;
    pub fn ucfg_pmo_psoc_bus_runtime_suspend(psoc: *mut wlan_objmgr_psoc, pld_cb: Option<unsafe extern "C" fn() -> i32>) -> u32;
    pub fn ucfg_pmo_psoc_bus_suspend_req(psoc: *mut wlan_objmgr_psoc, r#type: u32, wow_params: *mut pmo_wow_enable_params) -> u32;
    pub fn ucfg_pmo_psoc_clear_target_wake_up(psoc: *mut wlan_objmgr_psoc) -> i32;
    pub fn ucfg_pmo_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_psoc_is_target_wake_up_received(psoc: *mut wlan_objmgr_psoc) -> i32;
    pub fn ucfg_pmo_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_psoc_set_hif_handle(psoc: *mut wlan_objmgr_psoc, hif_handle: *mut core::ffi::c_void);
    pub fn ucfg_pmo_psoc_user_space_resume_req(psoc: *mut wlan_objmgr_psoc, r#type: u32) -> u32;
    pub fn ucfg_pmo_psoc_user_space_suspend_req(psoc: *mut wlan_objmgr_psoc, r#type: u32) -> u32;
    pub fn ucfg_pmo_rate_limit_needed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_register_wow_default_patterns(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_pmo_resume_all_components(psoc: *mut wlan_objmgr_psoc, r#type: u32) -> u32;
    pub fn ucfg_pmo_set_arp_offload_enabled(psoc: *mut wlan_objmgr_psoc, val: bool);
    pub fn ucfg_pmo_set_igmp_offload_enabled(psoc: *mut wlan_objmgr_psoc, val: bool);
    pub fn ucfg_pmo_set_ns_offload_enable_dynamic(vdev: *mut wlan_objmgr_vdev, trigger: u32, ns_offload_enable_dyn: bool);
    pub fn ucfg_pmo_set_pkt_filter(psoc: *mut wlan_objmgr_psoc, pmo_set_pkt_fltr_req: *mut pmo_rcv_pkt_fltr_cfg, vdev_id: u8) -> u32;
    pub fn ucfg_pmo_set_power_save_mode(psoc: *mut wlan_objmgr_psoc, val: u32);
    pub fn ucfg_pmo_set_ps_params(vdev: *mut wlan_objmgr_vdev, ps_params: *mut pmo_ps_params);
    pub fn ucfg_pmo_set_vdev_bridge_addr(vdev: *mut wlan_objmgr_vdev, bridgeaddr: *mut qdf_mac_addr) -> u32;
    pub fn ucfg_pmo_set_wow_data_inactivity_timeout(psoc: *mut wlan_objmgr_psoc, val: u8);
    pub fn ucfg_pmo_set_wow_enable(psoc: *mut wlan_objmgr_psoc, val: u32);
    pub fn ucfg_pmo_suspend_all_components(psoc: *mut wlan_objmgr_psoc, r#type: u32) -> u32;
    pub fn ucfg_pmo_tgt_psoc_send_idle_roam_suspend_mode(psoc: *mut wlan_objmgr_psoc, val: u8) -> u32;
    pub fn ucfg_pmo_update_psoc_config(psoc: *mut wlan_objmgr_psoc, psoc_cfg: *mut pmo_psoc_cfg) -> u32;
    pub fn ucfg_policy_mgr_acs_completed(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_policy_mgr_acs_start(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_policy_mgr_find_current_hw_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_policy_mgr_get_allow_mcc_go_diff_bi(psoc: *mut wlan_objmgr_psoc, allow_mcc_go_diff_bi: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_chnl_select_plcy(psoc: *mut wlan_objmgr_psoc, chnl_select_plcy: *mut u32) -> u32;
    pub fn ucfg_policy_mgr_get_conc_rule1(psoc: *mut wlan_objmgr_psoc, conc_rule1: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_conc_rule2(psoc: *mut wlan_objmgr_psoc, conc_rule2: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_connection_count(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_policy_mgr_get_dbs_hw_modes(psoc: *mut wlan_objmgr_psoc, one_by_one_dbs: *mut bool, two_by_two_dbs: *mut bool) -> u32;
    pub fn ucfg_policy_mgr_get_dual_mac_feature(psoc: *mut wlan_objmgr_psoc, dual_mac_feature: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_dual_sta_feature(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_policy_mgr_get_force_1x1(psoc: *mut wlan_objmgr_psoc, force_1x1: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_indoor_chnl_marking(psoc: *mut wlan_objmgr_psoc, indoor_chnl_marking: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_mcc_adaptive_sch(psoc: *mut wlan_objmgr_psoc, mcc_adaptive_sch: *mut bool) -> u32;
    pub fn ucfg_policy_mgr_get_mcc_scc_switch(psoc: *mut wlan_objmgr_psoc, mcc_scc_switch: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_radio_combinations(psoc: *mut wlan_objmgr_psoc, comb: *mut radio_combination, comb_max: u32, comb_num: *mut u32) -> u32;
    pub fn ucfg_policy_mgr_get_sap_mandt_chnl(psoc: *mut wlan_objmgr_psoc, sap_mandt_chnl: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_sta_cxn_5g_band(psoc: *mut wlan_objmgr_psoc, enable_sta_cxn_5g_band: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_sta_sap_scc_lte_coex_chnl(psoc: *mut wlan_objmgr_psoc, sta_sap_scc_lte_coex: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_get_sta_sap_scc_on_indoor_chnl(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_policy_mgr_get_sys_pref(psoc: *mut wlan_objmgr_psoc, sys_pref: *mut u8) -> u32;
    pub fn ucfg_policy_mgr_init_chan_avoidance(psoc: *mut wlan_objmgr_psoc, chan_freq_list: *mut u32, chan_cnt: u16) -> u32;
    pub fn ucfg_policy_mgr_is_fw_supports_dbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_policy_mgr_post_ap_start_failed(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_policy_mgr_pre_ap_start(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn ucfg_policy_mgr_psoc_close(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_policy_mgr_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_policy_mgr_set_dynamic_mcc_adaptive_sch(psoc: *mut wlan_objmgr_psoc, dynamic_mcc_adaptive_sch: bool) -> u32;
    pub fn ucfg_pre_cac_adapter_is_active(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_pre_cac_clean_up(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_pre_cac_deinit();
    pub fn ucfg_pre_cac_init() -> u32;
    pub fn ucfg_pre_cac_is_active(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pre_cac_set_status(vdev: *mut wlan_objmgr_vdev, status: bool) -> u32;
    pub fn ucfg_pre_cac_stop(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_psoc_mlme_get_11be_capab(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_psoc_mlme_set_11be_capab(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_qmi_deinit() -> u32;
    pub fn ucfg_qmi_init() -> u32;
    pub fn ucfg_reg_11d_vdev_created_update(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_reg_11d_vdev_delete_update(psoc: *mut wlan_objmgr_psoc, op_mode: u32, vdev_id: u32) -> u32;
    pub fn ucfg_reg_cache_channel_freq_state(pdev: *mut wlan_objmgr_pdev, channel_list: *mut u32, num_channels: u32);
    pub fn ucfg_reg_ch_avoid(psoc: *mut wlan_objmgr_psoc, ch_avoid: *mut ch_avoid_ind_type);
    pub fn ucfg_reg_disable_cached_channels(pdev: *mut wlan_objmgr_pdev);
    pub fn ucfg_reg_enable_dfs_channels(pdev: *mut wlan_objmgr_pdev, dfs_enable: bool) -> u32;
    pub fn ucfg_reg_get_band(pdev: *mut wlan_objmgr_pdev, band_bitmap: *mut u32) -> u32;
    pub fn ucfg_reg_get_cc_and_src(psoc: *mut wlan_objmgr_psoc, alpha2: *mut u8) -> u32;
    pub fn ucfg_reg_get_current_chan_list(pdev: *mut wlan_objmgr_pdev, chan_list: *mut regulatory_channel) -> u32;
    pub fn ucfg_reg_get_current_country(psoc: *mut wlan_objmgr_psoc, country_code: *mut u8) -> u32;
    pub fn ucfg_reg_get_hal_reg_cap(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_psoc_host_hal_reg_capabilities_ext;
    pub fn ucfg_reg_get_keep_6ghz_sta_cli_connection(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn ucfg_reg_get_num_rules_of_ap_pwr_type(pdev: *mut wlan_objmgr_pdev, ap_pwr_type: u32) -> u8;
    pub fn ucfg_reg_get_regd_rules(pdev: *mut wlan_objmgr_pdev, reg_rules: *mut reg_rule_info) -> u32;
    pub fn ucfg_reg_is_fcc_constraint_set(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn ucfg_reg_is_regdb_offloaded(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_reg_is_user_country_set_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_reg_is_vlp_depriority_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn ucfg_reg_notify_sap_event(pdev: *mut wlan_objmgr_pdev, sap_state: bool) -> u32;
    pub fn ucfg_reg_program_default_cc(pdev: *mut wlan_objmgr_pdev, regdmn: u16) -> u32;
    pub fn ucfg_reg_register_chan_change_callback(psoc: *mut wlan_objmgr_psoc, cbk: *mut core::ffi::c_void, arg: *mut core::ffi::c_void);
    pub fn ucfg_reg_restore_cached_channels(pdev: *mut wlan_objmgr_pdev);
    pub fn ucfg_reg_set_band(pdev: *mut wlan_objmgr_pdev, band_bitmap: u32) -> u32;
    pub fn ucfg_reg_set_config_vars(psoc: *mut wlan_objmgr_psoc, config_vars: reg_config_vars) -> u32;
    pub fn ucfg_reg_set_country(pdev: *mut wlan_objmgr_pdev, country: *mut u8) -> u32;
    pub fn ucfg_reg_set_fcc_constraint(pdev: *mut wlan_objmgr_pdev, fcc_constraint: bool) -> u32;
    pub fn ucfg_reg_set_keep_6ghz_sta_cli_connection(pdev: *mut wlan_objmgr_pdev, keep_6ghz_sta_cli_connection: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_active_2g_dwelltime"]
    pub fn ucfg_scan_cfg_get_active_2g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_active_6g_dwelltime"]
    pub fn ucfg_scan_cfg_get_active_6g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_active_dwelltime"]
    pub fn ucfg_scan_cfg_get_active_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_conc_max_resttime"]
    pub fn ucfg_scan_cfg_get_conc_max_resttime(psoc: *mut wlan_objmgr_psoc, rest_time: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_dfs_chan_scan_allowed"]
    pub fn ucfg_scan_cfg_get_dfs_chan_scan_allowed(psoc: *mut wlan_objmgr_psoc, dfs_scan_enable: *mut bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_passive_6g_dwelltime"]
    pub fn ucfg_scan_cfg_get_passive_6g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_passive_dwelltime"]
    pub fn ucfg_scan_cfg_get_passive_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_active_2g_dwelltime"]
    pub fn ucfg_scan_cfg_set_active_2g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_active_6g_dwelltime"]
    pub fn ucfg_scan_cfg_set_active_6g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_active_dwelltime"]
    pub fn ucfg_scan_cfg_set_active_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_conc_active_dwelltime"]
    pub fn ucfg_scan_cfg_set_conc_active_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_conc_passive_dwelltime"]
    pub fn ucfg_scan_cfg_set_conc_passive_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_dfs_chan_scan_allowed"]
    pub fn ucfg_scan_cfg_set_dfs_chan_scan_allowed(psoc: *mut wlan_objmgr_psoc, dfs_scan_enable: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_passive_6g_dwelltime"]
    pub fn ucfg_scan_cfg_set_passive_6g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_passive_dwelltime"]
    pub fn ucfg_scan_cfg_set_passive_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_get_cached_scan_report_fw_cap"]
    pub fn ucfg_scan_get_cached_scan_report_fw_cap(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn ucfg_scan_get_pdev_status(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ucfg_scan_get_pno_scan_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_scan_get_result(pdev: *mut wlan_objmgr_pdev, filter: *mut scan_filter) -> *mut qdf_list_s;
    pub fn ucfg_scan_get_vdev_status(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_scan_is_connected_scan_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_scan_is_mac_spoofing_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_scan_is_pno_offload_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_is_snr_monitor_enabled"]
    pub fn ucfg_scan_is_snr_monitor_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_scan_psoc_set_disable(psoc: *mut wlan_objmgr_psoc, reason: u32) -> u32;
    pub fn ucfg_scan_psoc_set_enable(psoc: *mut wlan_objmgr_psoc, reason: u32) -> u32;
    pub fn ucfg_scan_purge_results(scan_list: *mut qdf_list_s) -> u32;
    pub fn ucfg_scan_register_bcn_cb(psoc: *mut wlan_objmgr_psoc, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut scan_cache_entry)>, r#type: u32) -> u32;
    pub fn ucfg_scan_set_bt_activity(psoc: *mut wlan_objmgr_psoc, bt_a2dp_active: bool);
    pub fn ucfg_scan_set_miracast(psoc: *mut wlan_objmgr_psoc, enable: bool) -> u32;
    pub fn ucfg_scan_set_obss_scan_offload(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn ucfg_scan_set_pno_offload(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn ucfg_scan_update_user_config(psoc: *mut wlan_objmgr_psoc, scan_cfg: *mut scan_user_cfg) -> u32;
    pub fn ucfg_scan_vdev_set_disable(vdev: *mut wlan_objmgr_vdev, reason: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_send_wfatest_cmd"]
    pub fn ucfg_send_wfatest_cmd(vdev: *mut wlan_objmgr_vdev, wmi_wfatest: *mut set_wfatest_params) -> u32;
    pub fn ucfg_set_ignore_fw_reg_offload_ind(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_set_ratemask_params"]
    pub fn ucfg_set_ratemask_params(vdev: *mut wlan_objmgr_vdev, num_ratemask: u8, rate_params: *mut config_ratemask_params) -> u32;
    pub fn ucfg_set_roam_policy(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_policy: u32);
    pub fn ucfg_set_tdls_offchan_mode(vdev: *mut wlan_objmgr_vdev, offchanmode: i32) -> u32;
    pub fn ucfg_set_tdls_offchannel(vdev: *mut wlan_objmgr_vdev, offchannel: i32) -> u32;
    pub fn ucfg_set_tdls_secoffchanneloffset(vdev: *mut wlan_objmgr_vdev, offchanoffset: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ucfg_son_disable_cbs"]
    pub fn ucfg_son_disable_cbs(vdev: *mut wlan_objmgr_vdev) -> i32;
    pub fn ucfg_spatial_reuse_get_sr_config(vdev: *mut wlan_objmgr_vdev, sr_ctrl: *mut u8, non_srg_max_pd_offset: *mut u8, he_spr_enabled: *mut bool);
    pub fn ucfg_spatial_reuse_operation_allowed(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_spatial_reuse_register_cb(psoc: *mut wlan_objmgr_psoc, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32)>);
    pub fn ucfg_spatial_reuse_send_sr_prohibit(vdev: *mut wlan_objmgr_vdev, enable_he_siga_val15_prohibit: bool) -> u32;
    pub fn ucfg_spatial_reuse_set_sr_config(vdev: *mut wlan_objmgr_vdev, sr_ctrl: u8, non_srg_max_pd_offset: u8);
    pub fn ucfg_spatial_reuse_set_sr_enable(vdev: *mut wlan_objmgr_vdev, enable: bool);
    pub fn ucfg_spatial_reuse_setup_req(vdev: *mut wlan_objmgr_vdev, pdev: *mut wlan_objmgr_pdev, is_sr_enable: bool, srg_pd_threshold: i32, non_srg_pd_threshold: i32) -> u32;
    pub fn ucfg_spectral_get_version(pdev: *mut wlan_objmgr_pdev, version: *mut u32, sub_version: *mut u32) -> u32;
    pub fn ucfg_spectral_register_to_dbr(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn ucfg_spectral_scan_set_ppid(pdev: *mut wlan_objmgr_pdev, ppid: u32);
    pub fn ucfg_tdls_check_is_tdls_allowed(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_tdls_deinit() -> u32;
    pub fn ucfg_tdls_get_current_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_tdls_get_tdls_link_vdev(vdev: *mut wlan_objmgr_vdev, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn ucfg_tdls_init() -> u32;
    pub fn ucfg_tdls_is_key_install_allowed(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut qdf_mac_addr) -> bool;
    pub fn ucfg_tdls_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_tdls_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_tdls_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_tdls_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_tdls_put_tdls_link_vdev(vdev: *mut wlan_objmgr_vdev, dbg_id: u32);
    pub fn ucfg_tdls_set_user_tdls_enable(vdev: *mut wlan_objmgr_vdev, is_user_tdls_enable: bool);
    pub fn ucfg_tdls_teardown_links_sync(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_tdls_update_config(psoc: *mut wlan_objmgr_psoc, req: *mut tdls_start_params) -> u32;
    pub fn ucfg_tdls_update_fw_11ax_capability(psoc: *mut wlan_objmgr_psoc, is_fw_tdls_11ax_capable: bool);
    pub fn ucfg_tdls_update_fw_mlo_capability(psoc: *mut wlan_objmgr_psoc, is_fw_tdls_mlo_capable: bool);
    pub fn ucfg_tdls_update_fw_wideband_capability(psoc: *mut wlan_objmgr_psoc, is_fw_tdls_wideband_capable: bool);
    pub fn ucfg_twt_cfg_get_requestor(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_twt_cfg_get_responder(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_twt_cfg_is_twt_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_twt_cfg_reset_responder(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_twt_cfg_set_responder(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_twt_get_pmo_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_twt_get_responder(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_twt_init_context(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr, dialog_id: u8) -> u32;
    pub fn ucfg_twt_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_twt_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_twt_update_psoc_config(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_update_fw_tdls_6g_capability(psoc: *mut wlan_objmgr_psoc, is_fw_tdls_6g_capable: bool);
    pub fn ucfg_user_space_enable_disable_rso(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, is_fast_roam_enabled: bool) -> u32;
    pub fn ucfg_util_vdev_mgr_set_acs_mode_for_vdev(vdev: *mut wlan_objmgr_vdev, is_acs_mode: bool);
    pub fn ucfg_vdev_mgr_cdp_vdev_detach(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_wifi_pos_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_wifi_pos_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_wifi_pos_set_ftm_cap(psoc: *mut wlan_objmgr_psoc, val: u32);
    pub fn ucfg_wifi_pos_set_oem_6g_supported(psoc: *mut wlan_objmgr_psoc, val: bool);
    pub fn ucfg_wlan_cm_roam_invoke(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, bssid: *mut qdf_mac_addr, ch_freq: u32, source: u32) -> u32;
    pub fn ucfg_wlan_dcs_cmd(psoc: *mut wlan_objmgr_psoc, mac_id: u32, is_host_pdev_id: bool) -> u32;
    pub fn ucfg_wlan_dcs_cmd_for_vdev(psoc: *mut wlan_objmgr_psoc, mac_id: u32, vdev_id: u8) -> u32;
    pub fn ucfg_wlan_dp_clear_tx_rx_histogram(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_wlan_dp_display_tx_rx_histogram(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_wlan_mlme_get_reg_tpc_info(vdev: *mut wlan_objmgr_vdev, tpc_info: *mut reg_tpc_power_info) -> u32;
    pub fn ucfg_wlan_vdev_mgr_get_param(vdev: *mut wlan_objmgr_vdev, param_id: u32, value: *mut u32);
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn unregister_inet6addr_notifier(nb: *mut notifier_block) -> i32;
    pub fn unregister_inetaddr_notifier(nb: *mut notifier_block) -> i32;
    pub fn util_find_mlie(buf: *mut u8, buflen: u64, mlieseq: *mut *mut u8, mlieseqlen: *mut u64) -> u32;
    pub fn util_get_bvmlie_persta_partner_info(mlieseq: *mut u8, mlieseqlen: u64, partner_info: *mut mlo_partner_info, subtype: u8) -> u32;
    pub fn utils_dfs_print_nol_channels(pdev: *mut wlan_objmgr_pdev);
    pub fn vscnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn wbuff_module_deinit() -> u32;
    pub fn wbuff_module_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wifi_pos_get_pasn_peer_max_num_per_vdev"]
    pub fn wifi_pos_get_pasn_peer_max_num_per_vdev() -> u8;
    pub fn wifi_pos_get_rsta_11az_ranging_cap() -> u32;
    pub fn wifi_pos_send_pasn_peer_deauth(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wifi_pos_set_drv_ver_build(psoc: *mut wlan_objmgr_psoc, val: u8);
    pub fn wifi_pos_set_drv_ver_major(psoc: *mut wlan_objmgr_psoc, val: u8);
    pub fn wifi_pos_set_drv_ver_minor(psoc: *mut wlan_objmgr_psoc, val: u8);
    pub fn wifi_pos_set_drv_ver_patch(psoc: *mut wlan_objmgr_psoc, val: u8);
    pub fn wifi_pos_set_dwell_time_max(psoc: *mut wlan_objmgr_psoc, val: u16);
    pub fn wifi_pos_set_dwell_time_min(psoc: *mut wlan_objmgr_psoc, val: u16);
    pub fn wifi_pos_set_oem_fw_version(psoc: *mut wlan_objmgr_psoc, val: u32);
    pub fn wifi_pos_set_oem_target_type(psoc: *mut wlan_objmgr_psoc, val: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wiphy_dev"]
    pub fn wiphy_dev(wiphy: *mut wiphy) -> *mut device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wiphy_ext_feature_isset"]
    pub fn wiphy_ext_feature_isset(wiphy: *mut wiphy, ftidx: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wiphy_ext_feature_set"]
    pub fn wiphy_ext_feature_set(wiphy: *mut wiphy, ftidx: u32);
    pub fn wiphy_free(wiphy: *mut wiphy);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wiphy_new"]
    pub fn wiphy_new(ops: *const cfg80211_ops, sizeof_priv: i32) -> *mut wiphy;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wiphy_priv"]
    pub fn wiphy_priv(wiphy: *mut wiphy) -> *mut core::ffi::c_void;
    pub fn wiphy_register(wiphy: *mut wiphy) -> i32;
    pub fn wiphy_unregister(wiphy: *mut wiphy);
    pub fn wlan_abort_scan(pdev: *mut wlan_objmgr_pdev, pdev_id: u32, vdev_id: u32, scan_id: u32, sync: bool) -> u32;
    pub fn wlan_acquire_peer_key_wakelock(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut u8);
    pub fn wlan_cfg80211_abort_scan(pdev: *mut wlan_objmgr_pdev) -> i32;
    pub fn wlan_cfg80211_cancel_roc(vdev: *mut wlan_objmgr_vdev, cookie: u64, opmode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_ch_switch_notify"]
    pub fn wlan_cfg80211_ch_switch_notify(dev: *mut net_device, chandef: *mut cfg80211_chan_def, link_id: u32, puncture_bitmap: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_ch_switch_started_notify"]
    pub fn wlan_cfg80211_ch_switch_started_notify(dev: *mut net_device, chandef: *mut cfg80211_chan_def, link_id: u32, count: u8, quiet: bool, puncture_bitmap: u16);
    pub fn wlan_cfg80211_cleanup_scan_queue(pdev: *mut wlan_objmgr_pdev, dev: *mut net_device);
    pub fn wlan_cfg80211_crypto_add_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_type: u32, key_index: u8, sync: bool) -> i32;
    pub fn wlan_cfg80211_ftm_testmode_cmd(pdev: *mut wlan_objmgr_pdev, data: *mut core::ffi::c_void, len: u32) -> i32;
    pub fn wlan_cfg80211_inform_bss_frame(pdev: *mut wlan_objmgr_pdev, scan_params: *mut scan_cache_entry);
    pub fn wlan_cfg80211_init_interop_issues_ap(pdev: *mut wlan_objmgr_pdev);
    pub fn wlan_cfg80211_mc_bmiss_get_infra_cp_stats(vdev: *mut wlan_objmgr_vdev, mac: *mut u8, errno: *mut i32) -> *mut infra_cp_stats_event;
    pub fn wlan_cfg80211_mc_cp_get_big_data_stats(vdev: *mut wlan_objmgr_vdev, errno: *mut i32) -> *mut big_data_stats_event;
    pub fn wlan_cfg80211_mc_cp_stats_free_big_data_stats_event(stats: *mut big_data_stats_event);
    pub fn wlan_cfg80211_mc_cp_stats_free_stats_event(stats: *mut stats_event);
    pub fn wlan_cfg80211_mc_cp_stats_get_mib_stats(vdev: *mut wlan_objmgr_vdev, errno: *mut i32) -> *mut stats_event;
    pub fn wlan_cfg80211_mc_cp_stats_get_peer_rssi(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut u8, errno: *mut i32) -> *mut stats_event;
    pub fn wlan_cfg80211_mc_cp_stats_get_peer_stats(vdev: *mut wlan_objmgr_vdev, mac_addr: *const u8, errno: *mut i32) -> *mut stats_event;
    pub fn wlan_cfg80211_mc_cp_stats_get_peer_stats_ext(vdev: *mut wlan_objmgr_vdev, mac_addr: *const u8, errno: *mut i32) -> *mut stats_event;
    pub fn wlan_cfg80211_mc_cp_stats_get_station_stats(vdev: *mut wlan_objmgr_vdev, errno: *mut i32) -> *mut stats_event;
    pub fn wlan_cfg80211_mc_cp_stats_get_tx_power(vdev: *mut wlan_objmgr_vdev, dbm: *mut i32) -> i32;
    pub fn wlan_cfg80211_mc_cp_stats_get_wakelock_stats(psoc: *mut wlan_objmgr_psoc, wiphy: *mut wiphy) -> i32;
    pub fn wlan_cfg80211_mgmt_tx(vdev: *mut wlan_objmgr_vdev, chan: *mut ieee80211_channel, offchan: bool, wait: u32, buf: *const u8, len: u32, no_cck: bool, dont_wait_for_ack: bool, cookie: *mut u64, opmode: u32) -> i32;
    pub fn wlan_cfg80211_mgmt_tx_cancel(vdev: *mut wlan_objmgr_vdev, cookie: u64, opmode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_nla_parse"]
    pub fn wlan_cfg80211_nla_parse(tb: *mut *mut nlattr, maxtype: i32, head: *const nlattr, len: i32, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_nla_parse_nested"]
    pub fn wlan_cfg80211_nla_parse_nested(tb: *mut *mut nlattr, maxtype: i32, nla: *const nlattr, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_nla_put_u64"]
    pub fn wlan_cfg80211_nla_put_u64(skb: *mut sk_buff, attrtype: i32, value: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_register_netdevice"]
    pub fn wlan_cfg80211_register_netdevice(dev: *mut net_device) -> i32;
    pub fn wlan_cfg80211_roc(vdev: *mut wlan_objmgr_vdev, chan: *mut ieee80211_channel, duration: u32, cookie: *mut u64, opmode: u32) -> i32;
    pub fn wlan_cfg80211_scan(vdev: *mut wlan_objmgr_vdev, request: *mut cfg80211_scan_request, params: *mut scan_params) -> i32;
    pub fn wlan_cfg80211_scan_priv_deinit(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_cfg80211_scan_priv_init(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_cfg80211_scan_request_cached_scan_report(wiphy: *mut wiphy, wdev: *mut wireless_dev, pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_cfg80211_sched_scan_start(vdev: *mut wlan_objmgr_vdev, request: *mut cfg80211_sched_scan_request, scan_backoff_multiplier: u8) -> i32;
    pub fn wlan_cfg80211_sched_scan_stop(vdev: *mut wlan_objmgr_vdev) -> i32;
    pub fn wlan_cfg80211_set_default_key(vdev: *mut wlan_objmgr_vdev, key_index: u8, bssid: *mut qdf_mac_addr) -> i32;
    pub fn wlan_cfg80211_set_feature(feature_flags: *mut u8, feature: u8);
    pub fn wlan_cfg80211_set_interop_issues_ap_config(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_spectral_scan_config_and_start(wiphy: *mut wiphy, pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_spectral_scan_get_cap(wiphy: *mut wiphy, pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_spectral_scan_get_config(wiphy: *mut wiphy, pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_spectral_scan_get_diag_stats(wiphy: *mut wiphy, pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_spectral_scan_get_status(wiphy: *mut wiphy, pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_spectral_scan_stop(wiphy: *mut wiphy, pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_start_gpio_config(wiphy: *mut wiphy, psoc: *mut wlan_objmgr_psoc, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_cfg80211_store_key(vdev: *mut wlan_objmgr_vdev, key_index: u8, key_type: u32, mac_addr: *const u8, params: *mut key_params) -> i32;
    pub fn wlan_cfg80211_store_link_key(psoc: *mut wlan_objmgr_psoc, key_index: u8, key_type: u32, mac_addr: *const u8, params: *mut key_params, link_addr: *mut qdf_mac_addr, link_id: u8) -> i32;
    pub fn wlan_cfg80211_tdls_add_peer_mlo(adapter: *mut hdd_adapter, mac: *const u8, link_id: u8) -> i32;
    pub fn wlan_cfg80211_tdls_configure_mode(vdev: *mut wlan_objmgr_vdev, trigger_mode: u32) -> i32;
    pub fn wlan_cfg80211_tdls_event_callback(user_data: *mut core::ffi::c_void, r#type: u32, ind: *mut tdls_osif_indication);
    pub fn wlan_cfg80211_tdls_get_all_peers(vdev: *mut wlan_objmgr_vdev, buf: *mut u8, buflen: i32) -> i32;
    pub fn wlan_cfg80211_tdls_is_fw_wideband_capable(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cfg80211_tdls_mgmt_mlo(adapter: *mut hdd_adapter, peer: *const u8, action_code: u8, dialog_token: u8, status_code: u16, peer_capability: u32, buf: *const u8, len: u64, link_id: i32) -> i32;
    pub fn wlan_cfg80211_tdls_oper(vdev: *mut wlan_objmgr_vdev, peer: *const u8, oper: u32) -> i32;
    pub fn wlan_cfg80211_tdls_osif_priv_deinit(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_cfg80211_tdls_osif_priv_init(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_cfg80211_tdls_rx_callback(user_data: *mut core::ffi::c_void, rx_frame: *mut tdls_rx_mgmt_frame);
    pub fn wlan_cfg80211_tdls_send_mgmt_on_active_link(adapter: *mut hdd_adapter, peer: *const u8, action_code: u8, dialog_token: u8, status_code: u16, peer_capability: u32, buf: *const u8, len: u64, link_id: i32) -> i32;
    pub fn wlan_cfg80211_tdls_update_peer(vdev: *mut wlan_objmgr_vdev, mac: *const u8, params: *mut station_parameters) -> i32;
    pub fn wlan_cfg80211_unlink_bss_list(pdev: *mut wlan_objmgr_pdev, scan_entry: *mut scan_cache_entry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_cfg80211_unregister_netdevice"]
    pub fn wlan_cfg80211_unregister_netdevice(dev: *mut net_device);
    pub fn wlan_cm_6ghz_allowed_for_akm(psoc: *mut wlan_objmgr_psoc, key_mgmt: u32, rsn_caps: u16, rsnxe: *const u8, sae_pwe: u8, is_wps: bool) -> bool;
    pub fn wlan_cm_get_fils_connection_info(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> *mut wlan_fils_connection_info;
    pub fn wlan_cm_get_roam_scan_high_rssi_offset(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_cm_get_roam_states(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, states: u32) -> u32;
    pub fn wlan_cm_is_roam_sync_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_is_vdev_connected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_disconnected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_roam_set_vendor_btm_params(psoc: *mut wlan_objmgr_psoc, param: *mut wlan_cm_roam_vendor_btm_params);
    pub fn wlan_cm_roam_state_change(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, requested_state: u32, reason: u8) -> u32;
    pub fn wlan_cm_roaming_in_progress(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_cm_set_6ghz_key_mgmt_mask(psoc: *mut wlan_objmgr_psoc, value: u32);
    pub fn wlan_cm_set_check_6ghz_security(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn wlan_cm_set_relaxed_lpi_conn_policy(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn wlan_cm_set_standard_6ghz_conn_policy(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn wlan_cm_update_roam_states(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, value: u32, states: u32) -> u32;
    pub fn wlan_config_sched_scan_plans_to_wiphy(wiphy: *mut wiphy, psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_connectivity_logging_stop"]
    pub fn wlan_connectivity_logging_stop();
    pub fn wlan_cp_stats_cstats_write_to_buff(r#type: u32, to_be_sent: *mut core::ffi::c_void, plen: u32);
    pub fn wlan_crypto_free_key_by_link_id(psoc: *mut wlan_objmgr_psoc, link_addr: *mut qdf_mac_addr, link_id: u8);
    pub fn wlan_crypto_get_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_index: u8) -> *mut wlan_crypto_key;
    pub fn wlan_crypto_get_param(vdev: *mut wlan_objmgr_vdev, param: u32) -> i32;
    pub fn wlan_crypto_reset_vdev_params(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_crypto_rsnie_check(crypto_params: *mut wlan_crypto_params, frm: *const u8) -> u32;
    pub fn wlan_crypto_set_del_pmksa(vdev: *mut wlan_objmgr_vdev, pmksa: *mut wlan_crypto_pmksa, set: bool) -> u32;
    pub fn wlan_crypto_set_vdev_param(vdev: *mut wlan_objmgr_vdev, param: u32, value: u32) -> u32;
    pub fn wlan_crypto_vdev_get_crypto_params(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_crypto_params;
    pub fn wlan_crypto_vdev_set_param(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, param_id: u32, param_value: u32) -> u32;
    pub fn wlan_dcs_get_trnsprt_switch_rjt_th_cu(psoc: *mut wlan_objmgr_psoc, pdev_id: u8) -> u32;
    pub fn wlan_deregister_txrx_packetdump(pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_dp_is_local_pkt_capture_active"]
    pub fn wlan_dp_is_local_pkt_capture_active(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_get_connected_vdev_by_bssid(pdev: *mut wlan_objmgr_pdev, bssid: *mut u8, vdev_id: *mut u8) -> bool;
    pub fn wlan_get_ext_ie_ptr_from_ext_id(oui: *const u8, oui_size: u8, ie: *const u8, ie_len: u16) -> *const u8;
    pub fn wlan_get_ie_ptr_from_eid(eid: u8, ie: *const u8, ie_len: i32) -> *const u8;
    pub fn wlan_get_operation_chan_freq(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_get_opmode_from_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_get_rand_from_lst_for_freq(freq_lst: *mut u16, num_chan: u8) -> u16;
    pub fn wlan_get_vendor_ie_ptr_from_oui(oui: *const u8, oui_size: u8, ie: *const u8, ie_len: u16) -> *const u8;
    pub fn wlan_global_lmac_if_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_green_ap_add_sta(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_green_ap_del_sta(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_green_ap_start(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_green_ap_stop(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_hdd_apply_user_mcc_quota(adapter: *mut hdd_adapter) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_auto_shutdown_enable"]
    pub fn wlan_hdd_auto_shutdown_enable(hdd_ctx: *mut hdd_context, enable: bool);
    pub fn wlan_hdd_cfg80211_avoid_freq_ext(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_hdd_cfg80211_coap_offload(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_cfg80211_extscan_callback"]
    pub fn wlan_hdd_cfg80211_extscan_callback(hdd_handle: *mut opaque_hdd_handle, event_id: u16, msg: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_cfg80211_extscan_init"]
    pub fn wlan_hdd_cfg80211_extscan_init(hdd_ctx: *mut hdd_context);
    pub fn wlan_hdd_cfg80211_peer_txq_flush_config(wiphy: *mut wiphy, wdev: *mut wireless_dev, attr: *const core::ffi::c_void, attr_len: i32) -> i32;
    pub fn wlan_hdd_cfg80211_process_ml_link_state(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_hdd_cfg80211_set_mcc_quota(wiphy: *mut wiphy, wdev: *mut wireless_dev, attr: *const core::ffi::c_void, attr_len: i32) -> i32;
    pub fn wlan_hdd_cfg80211_set_mdns_offload(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_hdd_cfg80211_set_secure_ranging_context(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_hdd_cfg80211_vendor_fpm(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_hdd_connectivity_fail_event(vdev: *mut wlan_objmgr_vdev, rsp: *mut wlan_cm_connect_resp);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_dcc_register_for_dcc_stats_event"]
    pub fn wlan_hdd_dcc_register_for_dcc_stats_event(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_debugfs_unit_test_host_create"]
    pub fn wlan_hdd_debugfs_unit_test_host_create(hdd_ctx: *mut hdd_context) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_del_monitor"]
    pub fn wlan_hdd_del_monitor(hdd_ctx: *mut hdd_context, adapter: *mut hdd_adapter, rtnl_held: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_del_p2p_interface"]
    pub fn wlan_hdd_del_p2p_interface(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_ft_set_key_delay"]
    pub fn wlan_hdd_ft_set_key_delay(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_get_default_pm_qos_cpu_latency"]
    pub fn wlan_hdd_get_default_pm_qos_cpu_latency() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_gpio_wakeup_deinit"]
    pub fn wlan_hdd_gpio_wakeup_deinit(hdd_ctx: *mut hdd_context) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_gpio_wakeup_init"]
    pub fn wlan_hdd_gpio_wakeup_init(hdd_ctx: *mut hdd_context) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_is_lpc_powersave_disabled"]
    pub fn wlan_hdd_is_lpc_powersave_disabled(hdd_ctx: *mut hdd_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_is_mon_concurrency"]
    pub fn wlan_hdd_is_mon_concurrency() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_lpc_handle_concurrency"]
    pub fn wlan_hdd_lpc_handle_concurrency(hdd_ctx: *mut hdd_context, is_virtual_iface: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_mod_fc_timer"]
    pub fn wlan_hdd_mod_fc_timer(adapter: *mut hdd_adapter, action: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_mpta_helper_enable"]
    pub fn wlan_hdd_mpta_helper_enable(coex_cfg_params: *mut coex_config_params, config: *mut wlan_fwol_coex_config) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_nl_init"]
    pub fn wlan_hdd_nl_init(hdd_ctx: *mut hdd_context) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_register_afc_pld_cb"]
    pub fn wlan_hdd_register_afc_pld_cb(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_register_btc_chain_mode_handler"]
    pub fn wlan_hdd_register_btc_chain_mode_handler(psoc: *mut wlan_objmgr_psoc);
    pub fn wlan_hdd_register_mcc_quota_event_callback(hdd_ctx: *mut hdd_context);
    pub fn wlan_hdd_request_pre_cac(hdd_ctx: *mut hdd_context, chan_freq: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_rx_thread_resume"]
    pub fn wlan_hdd_rx_thread_resume(hdd_ctx: *mut hdd_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_rx_thread_suspend"]
    pub fn wlan_hdd_rx_thread_suspend(hdd_ctx: *mut hdd_context) -> i32;
    pub fn wlan_hdd_send_t2lm_event(vdev: *mut wlan_objmgr_vdev, t2lm: *mut wlan_t2lm_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_set_lpc_powersave_disabled"]
    pub fn wlan_hdd_set_lpc_powersave_disabled(hdd_ctx: *mut hdd_context, is_disabled: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_set_tx_flow_info"]
    pub fn wlan_hdd_set_tx_flow_info();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_start_connectivity_logging"]
    pub fn wlan_hdd_start_connectivity_logging(hdd_ctx: *mut hdd_context);
    pub fn wlan_hdd_wifi_pos_send_pasn_auth_status(wiphy: *mut wiphy, wdev: *mut wireless_dev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_wondertap_register_ops"]
    pub fn wlan_hdd_wondertap_register_ops(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_wondertap_unregister_ops"]
    pub fn wlan_hdd_wondertap_unregister_ops(dev: *mut device, force_cleanup: bool);
    pub fn wlan_ioctl_ftm_testmode_cmd(pdev: *mut wlan_objmgr_pdev, cmd: i32, userdata: *mut u8) -> i32;
    pub fn wlan_is_ie_valid(ie: *const u8, ie_len: u64) -> bool;
    pub fn wlan_is_scan_allowed(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_is_tdls_session_present(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_ll_lt_sap_bearer_switch_get_id(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_ll_lt_sap_override_freq(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, chan_freq: u32) -> u32;
    pub fn wlan_ll_lt_sap_switch_bearer_to_ble(psoc: *mut wlan_objmgr_psoc, bs_request: *mut wlan_bearer_switch_request) -> u32;
    pub fn wlan_ll_lt_sap_switch_bearer_to_wlan(psoc: *mut wlan_objmgr_psoc, bs_request: *mut wlan_bearer_switch_request) -> u32;
    pub fn wlan_ll_lt_store_to_avoid_list_and_flush_old(psoc: *mut wlan_objmgr_psoc, freq: u32, csa_src: u32);
    pub fn wlan_ll_sap_get_cu_for_freq(pdev: *mut wlan_objmgr_pdev, ch_freq: u32) -> u32;
    pub fn wlan_ll_sap_set_cur_freq_unused_cu(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, unused_cu: u32) -> u32;
    pub fn wlan_ll_sap_switch_bearer_on_stop_ap(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn wlan_logging_set_active(active: bool);
    pub fn wlan_logging_set_per_pkt_stats();
    pub fn wlan_logging_sock_deinit_svc() -> i32;
    pub fn wlan_logging_sock_init_svc() -> i32;
    pub fn wlan_logging_wait_for_flush_log_completion() -> u32;
    pub fn wlan_mlme_cfg_set_emlsr_pad_delay(psoc: *mut wlan_objmgr_psoc, val: u8);
    pub fn wlan_mlme_check_chan_param_has_dfs(pdev: *mut wlan_objmgr_pdev, ch_params: *mut ch_params, chan_freq: u32) -> bool;
    pub fn wlan_mlme_clear_user_set_link_num(psoc: *mut wlan_objmgr_psoc);
    pub fn wlan_mlme_convert_ap_policy_config(ap_config: u32) -> u32;
    pub fn wlan_mlme_get_ap_nss(vdev: *mut wlan_objmgr_vdev) -> u8;
    pub fn wlan_mlme_get_ap_policy(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_mlme_get_bssid_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_mlme_get_bw_no_punct(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, bss_chan: *mut wlan_channel, new_ch_width: *mut u32) -> u32;
    pub fn wlan_mlme_get_ch_width_from_phymode(phy_mode: u32) -> u32;
    pub fn wlan_mlme_get_channel_bonding_5ghz(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn wlan_mlme_get_dfs_chan_ageout_time(psoc: *mut wlan_objmgr_psoc, dfs_chan_ageout_time: *mut u8) -> u32;
    pub fn wlan_mlme_get_mgmt_6ghz_rate_support(psoc: *mut wlan_objmgr_psoc, enable_he_mcs0_for_6ghz_mgmt: *mut bool) -> u32;
    pub fn wlan_mlme_get_mgmt_max_retry(psoc: *mut wlan_objmgr_psoc, max_retry: *mut u8) -> u32;
    pub fn wlan_mlme_get_sta_ch_width(vdev: *mut wlan_objmgr_vdev, ch_width: *mut u32, phy_mode: *mut u32) -> u32;
    pub fn wlan_mlme_get_sta_mlo_conn_max_num(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_mlme_get_sta_mlo_simultaneous_links(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_mlme_get_sta_rx_nss(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, rx_nss: *mut u8) -> u32;
    pub fn wlan_mlme_get_status_ring_buffer(psoc: *mut wlan_objmgr_psoc, enable_ring_buffer: *mut u32) -> u32;
    pub fn wlan_mlme_get_tx_retry_multiplier(psoc: *mut wlan_objmgr_psoc, tx_retry_multiplier: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_mlme_get_wds_mode"]
    pub fn wlan_mlme_get_wds_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlme_is_primary_interface_configured(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_ll_lt_sap_send_oce_flags_fw(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_mlme_restore_user_set_link_num(psoc: *mut wlan_objmgr_psoc);
    pub fn wlan_mlme_send_ch_width_update_with_notify(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, vdev_id: u8, ch_width: u32) -> u32;
    pub fn wlan_mlme_set_btm_abridge_flag(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn wlan_mlme_set_safe_mode_enable(psoc: *mut wlan_objmgr_psoc, safe_mode_enable: bool);
    pub fn wlan_mlme_set_t2lm_negotiation_supported(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_mlo_mgr_link_switch_defer_disconnect_req"]
    pub fn wlan_mlo_mgr_link_switch_defer_disconnect_req(vdev: *mut wlan_objmgr_vdev, source: u32, reason: u32) -> u32;
    pub fn wlan_mlo_set_ttlm_mapping(vdev: *mut wlan_objmgr_vdev, t2lm: *mut wlan_t2lm_info) -> u32;
    pub fn wlan_nan_is_sta_sap_nan_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_sap_override_freq(psoc: *mut wlan_objmgr_psoc, vdev_id: u32, chan_freq: u32) -> u32;
    pub fn wlan_objmgr_get_pdev_by_id(psoc: *mut wlan_objmgr_psoc, id: u8, dbg_id: u32) -> *mut wlan_objmgr_pdev;
    pub fn wlan_objmgr_get_peer(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, macaddr: *const u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_peer_by_mac(psoc: *mut wlan_objmgr_psoc, macaddr: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_vdev_by_id_from_pdev(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_id_from_psoc(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_pdev_get_comp_private_obj(pdev: *mut wlan_objmgr_pdev, id: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_objmgr_pdev_get_pdev_id"]
    pub fn wlan_objmgr_pdev_get_pdev_id(pdev: *mut wlan_objmgr_pdev) -> u8;
    pub fn wlan_objmgr_pdev_obj_create(psoc: *mut wlan_objmgr_psoc, osdev_priv: *mut pdev_osif_priv) -> *mut wlan_objmgr_pdev;
    pub fn wlan_objmgr_pdev_obj_delete(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_objmgr_pdev_release_ref(pdev: *mut wlan_objmgr_pdev, id: u32);
    pub fn wlan_objmgr_pdev_try_get_ref(pdev: *mut wlan_objmgr_pdev, id: u32) -> u32;
    pub fn wlan_objmgr_peer_release_ref(peer: *mut wlan_objmgr_peer, id: u32);
    pub fn wlan_objmgr_print_ref_all_objects_per_psoc(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_objmgr_psoc_obj_create(phy_version: u32, dev_type: u32) -> *mut wlan_objmgr_psoc;
    pub fn wlan_objmgr_psoc_obj_delete(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_objmgr_psoc_release_ref(psoc: *mut wlan_objmgr_psoc, id: u32);
    pub fn wlan_objmgr_psoc_set_user_config(psoc: *mut wlan_objmgr_psoc, user_config_data: *mut wlan_objmgr_psoc_user_config) -> u32;
    pub fn wlan_objmgr_psoc_try_get_ref(psoc: *mut wlan_objmgr_psoc, id: u32) -> u32;
    pub fn wlan_objmgr_vdev_get_comp_private_obj(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_vdev_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_release_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_try_get_bsspeer(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_vdev_try_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_get_ospriv"]
    pub fn wlan_pdev_get_ospriv(pdev: *mut wlan_objmgr_pdev) -> *mut pdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_get_psoc"]
    pub fn wlan_pdev_get_psoc(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_get_vdev_count"]
    pub fn wlan_pdev_get_vdev_count(pdev: *mut wlan_objmgr_pdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_obj_lock"]
    pub fn wlan_pdev_obj_lock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_obj_unlock"]
    pub fn wlan_pdev_obj_unlock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_reset_ospriv"]
    pub fn wlan_pdev_reset_ospriv(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_pdev_vdev_list_peek_head"]
    pub fn wlan_pdev_vdev_list_peek_head(vdev_list: *mut qdf_list_s) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_get_macaddr"]
    pub fn wlan_peer_get_macaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_get_peer_type"]
    pub fn wlan_peer_get_peer_type(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_get_vdev"]
    pub fn wlan_peer_get_vdev(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_mlme_get_mldaddr"]
    pub fn wlan_peer_mlme_get_mldaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_mlme_set_auth_state"]
    pub fn wlan_peer_mlme_set_auth_state(peer: *mut wlan_objmgr_peer, is_authenticated: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_mlme_set_state"]
    pub fn wlan_peer_mlme_set_state(peer: *mut wlan_objmgr_peer, state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_obj_lock"]
    pub fn wlan_peer_obj_lock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_peer_obj_unlock"]
    pub fn wlan_peer_obj_unlock(peer: *mut wlan_objmgr_peer);
    pub fn wlan_pmo_enable_ssr_on_page_fault(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_get_dp_handle"]
    pub fn wlan_psoc_get_dp_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_get_nif_phy_version"]
    pub fn wlan_psoc_get_nif_phy_version(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_get_tgt_if_handle"]
    pub fn wlan_psoc_get_tgt_if_handle(psoc: *mut wlan_objmgr_psoc) -> *mut target_psoc_info;
    pub fn wlan_psoc_mlme_get_11be_capab(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_nif_fw_ext_cap_get"]
    pub fn wlan_psoc_nif_fw_ext_cap_get(psoc: *mut wlan_objmgr_psoc, ext_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_set_max_vdev_count"]
    pub fn wlan_psoc_set_max_vdev_count(psoc: *mut wlan_objmgr_psoc, max_vdev_count: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_set_qdf_dev"]
    pub fn wlan_psoc_set_qdf_dev(psoc: *mut wlan_objmgr_psoc, dev: *mut __qdf_device);
    pub fn wlan_rec_debug_log(rec_type: u32, vdev_id: u8, op: u8, peer_id: u16, mac_addr: *const core::ffi::c_void, peer_obj: *mut core::ffi::c_void, arg1: u32, arg2: u32);
    pub fn wlan_reg_band_bitmap_to_band_info(band_bitmap: u32) -> u32;
    pub fn wlan_reg_ch_to_freq(ch_enum: u32) -> u32;
    pub fn wlan_reg_chan_band_to_freq(pdev: *mut wlan_objmgr_pdev, chan: u8, band_mask: u8) -> u32;
    pub fn wlan_reg_chan_opclass_to_freq(chan: u8, op_class: u8, global_tbl_lookup: bool) -> u16;
    pub fn wlan_reg_dmn_get_chanwidth_from_opclass(country: *mut u8, channel: u8, opclass: u8) -> u16;
    pub fn wlan_reg_freq_to_band(freq: u32) -> u32;
    pub fn wlan_reg_freq_to_chan(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_get_2g_bonded_channel_state_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32, sec_ch_freq: u32, bw: u32) -> u32;
    pub fn wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, ch_params: *mut ch_params, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_6g_ap_master_chan_list(pdev: *mut wlan_objmgr_pdev, ap_pwr_type: u32, chan_list: *mut regulatory_channel) -> u32;
    pub fn wlan_reg_get_bonded_chan_entry(freq: u32, chwidth: u32, cen320_freq: u32) -> *const bonded_channel_freq;
    pub fn wlan_reg_get_bw_value(bw: u32) -> u16;
    pub fn wlan_reg_get_cc_and_src(psoc: *mut wlan_objmgr_psoc, alpha: *mut u8) -> u32;
    pub fn wlan_reg_get_chan_enum_for_freq(freq: u32) -> u32;
    pub fn wlan_reg_get_channel_reg_power_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_get_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_channel_state_from_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u32;
    pub fn wlan_reg_get_chip_mode(pdev: *mut wlan_objmgr_pdev, chip_mode: *mut u64) -> u32;
    pub fn wlan_reg_get_input_punc_bitmap(ch_params: *mut ch_params) -> u16;
    pub fn wlan_reg_get_keep_6ghz_sta_cli_connection(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_get_max_phymode(pdev: *mut wlan_objmgr_pdev, phy_in: u32, freq: u32) -> u32;
    pub fn wlan_reg_get_next_lower_bandwidth(ch_width: u32) -> u32;
    pub fn wlan_reg_get_power_string(power_type: u32) -> *const u8;
    pub fn wlan_reg_get_pwrmode_chan_list(pdev: *mut wlan_objmgr_pdev, chan_list: *mut regulatory_channel, in_6g_pwr_mode: i32) -> u32;
    pub fn wlan_reg_get_reg_punc_bitmap(ch_params: *mut ch_params) -> u16;
    pub fn wlan_reg_get_secondary_current_chan_list(pdev: *mut wlan_objmgr_pdev, chan_list: *mut regulatory_channel) -> u32;
    pub fn wlan_reg_get_usable_channel(pdev: *mut wlan_objmgr_pdev, req_msg: get_usable_chan_req_params, res_msg: *mut get_usable_chan_res_params, usable_channels: *mut u32, in_6g_pwr_mode: i32) -> u32;
    pub fn wlan_reg_is_24ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_5ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_6ghz_band_set(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_is_6ghz_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_op_class(pdev: *mut wlan_objmgr_pdev, op_class: u8) -> bool;
    pub fn wlan_reg_is_6ghz_psc_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_dfs_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_disable_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_etsi_srd_chan_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_freq_enabled(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_passive_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_passive_or_disable_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_same_band_freqs(freq1: u32, freq2: u32) -> bool;
    pub fn wlan_reg_legacy_chan_to_freq(pdev: *mut wlan_objmgr_pdev, chan_num: u8) -> u32;
    pub fn wlan_reg_max_24ghz_chan_freq() -> u32;
    pub fn wlan_reg_max_5ghz_ch_num() -> u8;
    pub fn wlan_reg_max_5ghz_chan_freq() -> u32;
    pub fn wlan_reg_max_6ghz_chan_freq() -> u16;
    pub fn wlan_reg_max_chan_freq() -> u32;
    pub fn wlan_reg_min_24ghz_chan_freq() -> u32;
    pub fn wlan_reg_min_5ghz_chan_freq() -> u32;
    pub fn wlan_reg_min_6ghz_chan_freq() -> u16;
    pub fn wlan_reg_min_chan_freq() -> u32;
    pub fn wlan_reg_phybitmap_support_11be(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_read_current_country(psoc: *mut wlan_objmgr_psoc, country: *mut u8) -> u32;
    pub fn wlan_reg_recompute_current_chan_list(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_set_channel_params_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, sec_ch_2g_freq: u32, ch_params: *mut ch_params, in_6g_pwr_mode: i32);
    pub fn wlan_reg_set_create_punc_bitmap(ch_params: *mut ch_params, is_create_punc_bitmap: bool);
    pub fn wlan_reg_set_input_punc_bitmap(ch_params: *mut ch_params, punc_bitmap: u16);
    pub fn wlan_reg_update_tx_power_on_ctry_change(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_report_log_completion(is_fatal: u32, indicator: u32, reason_code: u32, ring_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_roam_debug_deinit"]
    pub fn wlan_roam_debug_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_roam_debug_init"]
    pub fn wlan_roam_debug_init();
    pub fn wlan_sap_get_ch_params(sap_ctx: *mut sap_context, ch_params: *mut ch_params) -> bool;
    pub fn wlan_sap_get_phymode(sap_ctx: *mut sap_context) -> u32;
    pub fn wlan_sap_set_acs_with_more_param(mac_handle: *mut opaque_mac_handle, acs_with_more_param: bool) -> u32;
    pub fn wlan_sap_set_sap_ctx_acs_cfg(sap_ctx: *mut sap_context, sap_config: *mut sap_config);
    pub fn wlan_sap_set_vendor_acs(sap_context: *mut sap_context, is_vendor_acs: bool) -> u32;
    pub fn wlan_sap_update_next_channel(sap_ctx: *mut sap_context, channel: u8, chan_bw: u32) -> u32;
    pub fn wlan_scan_cfg80211_add_connected_pno_support(wiphy: *mut wiphy);
    pub fn wlan_scan_get_last_scan_ageout_time(psoc: *mut wlan_objmgr_psoc, last_scan_ageout_time: *mut u32);
    pub fn wlan_scan_runtime_pm_deinit(pdev: *mut wlan_objmgr_pdev);
    pub fn wlan_scan_runtime_pm_init(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_serialization_is_cmd_present_in_active_queue(psoc: *mut wlan_objmgr_psoc, cmd: *mut wlan_serialization_command) -> bool;
    pub fn wlan_set_chipset_stats_bit(is_drv_dump_in_progress_valid: bool, dump_in_progress: u8);
    pub fn wlan_set_console_log_levels(console_log_levels: u32);
    pub fn wlan_set_sap_user_config_freq(vdev: *mut wlan_objmgr_vdev, freq: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_son_deliver_tx_power"]
    pub fn wlan_son_deliver_tx_power(vdev: *mut wlan_objmgr_vdev, max_pwr: i32) -> i32;
    pub fn wlan_spatial_reuse_osif_event(vdev: *mut wlan_objmgr_vdev, sr_osif_oper: u32, sr_osif_rc: u32);
    pub fn wlan_tdls_antenna_switch(vdev: *mut wlan_objmgr_vdev, mode: u32) -> i32;
    pub fn wlan_tdls_notify_sta_connect(session_id: u8, tdls_chan_swit_prohibited: bool, tdls_prohibited: bool, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_tdls_notify_sta_disconnect(vdev_id: u8, lfr_roam: bool, user_disconnect: bool, vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_update_mlo_reject_ap_info"]
    pub fn wlan_update_mlo_reject_ap_info(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ap_info: *mut reject_ap_info);
    pub fn wlan_vdev_get_active_channel(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_get_bss_peer_mac(vdev: *mut wlan_objmgr_vdev, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_vdev_get_bss_peer_mld_mac(vdev: *mut wlan_objmgr_vdev, mld_mac: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_id"]
    pub fn wlan_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_link_id"]
    pub fn wlan_vdev_get_link_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_next_vdev_of_pdev"]
    pub fn wlan_vdev_get_next_vdev_of_pdev(vdev_list: *mut qdf_list_s, vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_ospriv"]
    pub fn wlan_vdev_get_ospriv(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_pdev"]
    pub fn wlan_vdev_get_pdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_peer_count"]
    pub fn wlan_vdev_get_peer_count(vdev: *mut wlan_objmgr_vdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_get_psoc"]
    pub fn wlan_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    pub fn wlan_vdev_id_is_open_cipher(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_vdev_is_dfs_cac_wait(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_restart_progress(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_up(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_up_active_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_cap_clear"]
    pub fn wlan_vdev_mlme_cap_clear(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_cap_set"]
    pub fn wlan_vdev_mlme_cap_set(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_feat_ext_cap_clear"]
    pub fn wlan_vdev_mlme_feat_ext_cap_clear(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_feat_ext_cap_set"]
    pub fn wlan_vdev_mlme_feat_ext_cap_set(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_bss_chan"]
    pub fn wlan_vdev_mlme_get_bss_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_cmpt_obj(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_mlme_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_des_chan"]
    pub fn wlan_vdev_mlme_get_des_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_ext_hdl(vdev: *mut wlan_objmgr_vdev) -> *mut mlme_legacy_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_he_mcs_12_13_map"]
    pub fn wlan_vdev_mlme_get_he_mcs_12_13_map(vdev: *mut wlan_objmgr_vdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_he_spr_enabled"]
    pub fn wlan_vdev_mlme_get_he_spr_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_get_is_mlo_link(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_vdev_mlme_get_is_mlo_vdev(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_linkaddr"]
    pub fn wlan_vdev_mlme_get_linkaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_macaddr"]
    pub fn wlan_vdev_mlme_get_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_mldaddr"]
    pub fn wlan_vdev_mlme_get_mldaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_non_srg_pd_offset"]
    pub fn wlan_vdev_mlme_get_non_srg_pd_offset(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_nss"]
    pub fn wlan_vdev_mlme_get_nss(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_opmode"]
    pub fn wlan_vdev_mlme_get_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_sr_ctrl"]
    pub fn wlan_vdev_mlme_get_sr_ctrl(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_srg_pd_offset"]
    pub fn wlan_vdev_mlme_get_srg_pd_offset(vdev: *mut wlan_objmgr_vdev, srg_max_pd_offset: *mut u8, srg_min_pd_offset: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_state"]
    pub fn wlan_vdev_mlme_get_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_substate"]
    pub fn wlan_vdev_mlme_get_substate(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_is_active(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_mlo_ap"]
    pub fn wlan_vdev_mlme_is_mlo_ap(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_mlo_link_vdev"]
    pub fn wlan_vdev_mlme_is_mlo_link_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_is_mlo_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_is_sap_go_move_before_sta"]
    pub fn wlan_vdev_mlme_is_sap_go_move_before_sta(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_set_pd_threshold_present"]
    pub fn wlan_vdev_mlme_set_pd_threshold_present(vdev: *mut wlan_objmgr_vdev, is_pd_threshold_present: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_set_rxchainmask"]
    pub fn wlan_vdev_mlme_set_rxchainmask(vdev: *mut wlan_objmgr_vdev, chainmask: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_set_sr_disable_due_conc"]
    pub fn wlan_vdev_mlme_set_sr_disable_due_conc(vdev: *mut wlan_objmgr_vdev, he_spr_disabled_due_conc: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_obj_lock"]
    pub fn wlan_vdev_obj_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_obj_unlock"]
    pub fn wlan_vdev_obj_unlock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_set_max_peer_count"]
    pub fn wlan_vdev_set_max_peer_count(vdev: *mut wlan_objmgr_vdev, count: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_set_mlo_external_sae_auth_conversion"]
    pub fn wlan_vdev_set_mlo_external_sae_auth_conversion(vdev: *mut wlan_objmgr_vdev, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_set_rsno_gen_supported"]
    pub fn wlan_vdev_set_rsno_gen_supported(vdev: *mut wlan_objmgr_vdev, val: u8);
    pub fn wlan_vendor_abort_scan(pdev: *mut wlan_objmgr_pdev, data: *const core::ffi::c_void, data_len: i32) -> i32;
    pub fn wlan_wifi_pos_cfg80211_set_features(psoc: *mut wlan_objmgr_psoc, feature_flags: *mut u8);
    pub fn wlan_wifi_pos_cfg80211_set_wiphy_ext_feature(wiphy: *mut wiphy, psoc: *mut wlan_objmgr_psoc);
    pub fn wlansap_acs_chselect(sap_context: *mut sap_context, acs_event_callback: Option<unsafe extern "C" fn(*mut sap_context, *mut sap_event) -> u32>, config: *mut sap_config) -> u32;
    pub fn wlansap_check_cc_intf(sap_ctx: *mut sap_context) -> u16;
    pub fn wlansap_cleanup_cac_timer(sap_ctx: *mut sap_context);
    pub fn wlansap_context_get(ctx: *mut sap_context) -> u32;
    pub fn wlansap_context_put(ctx: *mut sap_context);
    pub fn wlansap_dcs_get_freq(sap_context: *mut sap_context) -> u32;
    pub fn wlansap_dcs_is_wlan_interference_mitigation_enabled(sap_context: *mut sap_context) -> bool;
    pub fn wlansap_dcs_set_vdev_starting(sap_context: *mut sap_context, vdev_starting: bool) -> u32;
    pub fn wlansap_dcs_set_vdev_wlan_interference_mitigation(sap_context: *mut sap_context, wlan_interference_mitigation_enable: bool) -> u32;
    pub fn wlansap_dcs_set_wlan_interference_mitigation_on_band(sap_context: *mut sap_context, sap_cfg: *mut sap_config) -> u32;
    pub fn wlansap_deauth_sta(sap_ctx: *mut sap_context, params: *mut csr_del_sta_params) -> u32;
    pub fn wlansap_disassoc_sta(sap_ctx: *mut sap_context, params: *mut csr_del_sta_params) -> u32;
    pub fn wlansap_filter_vendor_unsafe_ch_freq(sap_context: *mut sap_context, sap_config: *mut sap_config) -> bool;
    pub fn wlansap_get_chan_band_restrict(sap_ctx: *mut sap_context, csa_reason: *mut u32) -> u32;
    pub fn wlansap_get_chan_width(sap_ctx: *mut sap_context) -> u32;
    pub fn wlansap_get_csa_chanwidth_from_phymode(sap_context: *mut sap_context, chan_freq: u32, tgt_ch_params: *mut ch_params) -> u32;
    pub fn wlansap_get_dfs_cac_state(mac_handle: *mut opaque_mac_handle, sapcontext: *mut sap_context, cac_state: *mut bool) -> u32;
    pub fn wlansap_get_dfs_ignore_cac(mac_handle: *mut opaque_mac_handle, ignore_cac: *mut u8) -> u32;
    pub fn wlansap_get_safe_channel_from_pcl_and_acs_range(sap_ctx: *mut sap_context, ch_width: *mut u32) -> u32;
    pub fn wlansap_global_deinit() -> u32;
    pub fn wlansap_global_init() -> u32;
    pub fn wlansap_is_6ghz_included_in_acs_range(sap_ctx: *mut sap_context) -> bool;
    pub fn wlansap_is_channel_in_nol_list(sap_ctx: *mut sap_context, chan_freq: u32, chanBondState: u32) -> bool;
    pub fn wlansap_is_channel_leaking_in_nol(sap_ctx: *mut sap_context, chan_freq: u16, chan_bw: u8) -> bool;
    pub fn wlansap_modify_acl(sap_ctx: *mut sap_context, peer_sta_mac: *mut u8, list_type: u32, cmd: u32) -> u32;
    pub fn wlansap_override_csa_strict_for_sap(mac_handle: *mut opaque_mac_handle, sap_ctx: *mut sap_context, target_chan_freq: u32, strict: bool) -> bool;
    pub fn wlansap_populate_del_sta_params(mac: *const u8, reason_code: u16, subtype: u8, params: *mut csr_del_sta_params);
    pub fn wlansap_query_radar_history(mac_handle: *mut opaque_mac_handle, radar_history: *mut *mut dfs_radar_history, count: *mut u32) -> u32;
    pub fn wlansap_release_vdev_ref(sap_ctx: *mut sap_context) -> u32;
    pub fn wlansap_reset_sap_config_add_ie(config: *mut sap_config, updateType: u32) -> u32;
    pub fn wlansap_roam_callback(ctx: *mut core::ffi::c_void, csr_roam_info: *mut csr_roam_info, roam_status: u32, roam_result: u32) -> u32;
    pub fn wlansap_set_channel_change_with_csa(sap_ctx: *mut sap_context, target_chan_freq: u32, ccfs1: u32, target_bw: u32, punct_bitmap: u32, strict: bool) -> u32;
    pub fn wlansap_set_dfs_ignore_cac(mac_handle: *mut opaque_mac_handle, ignore_cac: u8) -> u32;
    pub fn wlansap_set_dfs_nol(sap_ctx: *mut sap_context, conf: u32) -> u32;
    pub fn wlansap_set_dfs_preferred_channel_location(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn wlansap_set_mac_acl(sap_ctx: *mut sap_context, config: *mut sap_config) -> u32;
    pub fn wlansap_start_bss(sap_ctx: *mut sap_context, sap_event_cb: Option<unsafe extern "C" fn(*mut sap_context, *mut sap_event) -> u32>, config: *mut sap_config) -> u32;
    pub fn wlansap_stop_bss(sap_ctx: *mut sap_context) -> u32;
    pub fn wlansap_update_ft_info(sap_ctx: *mut sap_context, peer: *mut u8, ie: *const u8, ie_len: u32, ft_status: u16) -> u32;
    pub fn wlansap_update_ll_lt_sap_acs_result(sap_ctx: *mut sap_context, last_acs_freq: u32);
    pub fn wlansap_update_owe_info(sap_ctx: *mut sap_context, peer: *mut u8, ie: *const u8, ie_len: u32, owe_status: u16) -> u32;
    pub fn wlansap_update_sap_chan_list(sap_config: *mut sap_config, freq_list: *mut u32, count: u16) -> i32;
    pub fn wlansap_update_sap_config_add_ie(config: *mut sap_config, pAdditionIEBuffer: *const u8, additionIELength: u16, updateType: u32) -> u32;
    pub fn wlansap_validate_channel_post_csa(mac_handle: *mut opaque_mac_handle, sap_ctx: *mut sap_context) -> bool;
    pub fn wma_capability_enhanced_mcast_filter() -> bool;
    pub fn wma_cli_get_command(vdev_id: i32, param_id: i32, vpdev: i32) -> i32;
    pub fn wma_cli_set2_command(vdev_id: i32, param_id: i32, sval1: u32, sval2: u32, vpdev: i32) -> i32;
    pub fn wma_cli_set_command(vdev_id: i32, param_id: i32, sval: u32, vpdev: i32) -> i32;
    pub fn wma_crash_inject(wma_handle: *mut core::ffi::c_void, r#type: u32, delay_time_ms: u32) -> u32;
    pub fn wma_critical_events_in_flight() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_d0_wow_is_supported"]
    pub fn wma_d0_wow_is_supported() -> bool;
    pub fn wma_get_caps_for_phyidx_hwmode(caps_per_phy: *mut wma_caps_per_phy, hw_mode: u32, band: u32) -> u32;
    pub fn wma_get_he_capabilities(he_cap: *mut he_capability) -> u32;
    pub fn wma_get_orig_eht_ch_width() -> u32;
    pub fn wma_get_psoc_from_scn_handle(scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc;
    pub fn wma_get_rx_chainmask(pdev_id: u8, chainmask_2g: *mut u32, chainmask_5g: *mut u32) -> u32;
    pub fn wma_get_vht_ch_width() -> u32;
    pub fn wma_is_p2p_lo_capable() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_cmd_log"]
    pub fn wma_print_wmi_cmd_log(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_cmd_tx_cmp_log"]
    pub fn wma_print_wmi_cmd_tx_cmp_log(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_event_log"]
    pub fn wma_print_wmi_event_log(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_mgmt_cmd_log"]
    pub fn wma_print_wmi_mgmt_cmd_log(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_mgmt_cmd_tx_cmp_log"]
    pub fn wma_print_wmi_mgmt_cmd_tx_cmp_log(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_mgmt_event_log"]
    pub fn wma_print_wmi_mgmt_event_log(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_rx_event_log"]
    pub fn wma_print_wmi_rx_event_log(count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    pub fn wma_send_multi_pdev_vdev_set_params(param_type: u32, dev_id: u8, param: *mut dev_set_param, n_params: u8) -> u32;
    pub fn wma_send_reduce_pwr_scan_mode(pdev_id: u32, param_val: u32) -> u32;
    pub fn wma_set_peer_ucast_cipher(mac_addr: *mut u8, uc_cipher: i32, cipher_cap: i32);
    pub fn wma_set_power_config(vdev_id: u8, power: u32) -> u32;
    pub fn wma_set_power_config_ito(vdev_id: u8, ps_ito: u16) -> u32;
    pub fn wma_set_power_config_opm_level(vdev_id: u8, ps_opm_level: u8) -> u32;
    pub fn wma_set_power_config_spec_wake(vdev_id: u8, spec_wake: u16) -> u32;
    pub fn wma_set_tx_power_scale(vdev_id: u8, value: i32) -> u32;
    pub fn wma_set_tx_power_scale_decr_db(vdev_id: u8, value: i32) -> u32;
    pub fn wma_set_tx_rx_aggr_size(vdev_id: u8, tx_size: u32, rx_size: u32, aggr_type: u32) -> u32;
    pub fn wma_set_wakeup_logs_to_console(value: bool);
    pub fn wma_update_set_key(session_id: u8, pairwise: bool, key_index: u8, peer_mac: *const u8, cipher_type: u32);
    pub fn wmi_service_enabled(wmi_handle: *mut wmi_unified, service_id: u32) -> bool;
    pub fn wmi_set_qmi_stats(wmi_handle: *mut wmi_unified, val: bool);
    pub fn wmi_to_sir_peer_type(r#type: u32) -> u32;
    // --- subsystem: string (13 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strchrnul(arg0: *const u8, arg1: i32) -> *mut u8;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncasecmp(s1: *const u8, s2: *const u8, n: u64) -> i32;
    pub fn strnchr(arg0: *const u8, arg1: u64, arg2: i32) -> *mut u8;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strpbrk(arg0: *const u8, arg1: *const u8) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (15 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_atomic_dec_and_test"]
    pub fn atomic_dec_and_test(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (5 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ktime_get_ns"]
    pub fn ktime_get_ns() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ktime_get_real_ns"]
    pub fn ktime_get_real_ns() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ktime_set"]
    pub fn ktime_set(secs: i64, nsecs: u64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_ktime_to_us"]
    pub fn ktime_to_us(kt: i64) -> i64;
    pub fn msleep(msecs: u32);
    // --- subsystem: uaccess (6 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0___uaccess_mask_ptr"]
    pub fn __uaccess_mask_ptr(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_access_ok"]
    pub fn access_ok(addr: *const core::ffi::c_void, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_uaccess_ttbr0_disable"]
    pub fn uaccess_ttbr0_disable() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c0_uaccess_ttbr0_enable"]
    pub fn uaccess_ttbr0_enable() -> bool;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_goto_qca_cld3_wcn7750_c0_wlan_hdd_ftm_1(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    // --- external kernel globals ---
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __cpu_present_mask: cpumask;
    pub static mut __this_module: module;
    pub static _ctype: [u8; 0];
    pub static avoid_freq_ext_policy: [nla_policy; 7];
    pub static cfg80211_scan_policy: [nla_policy; 17];
    pub static coap_offload_policy: [nla_policy; 6];
    pub static flow_classify_result_policy: [nla_policy; 3];
    pub static fpm_policy: [nla_policy; 6];
    pub static mut init_net: net;
    pub static interop_issues_ap_policy: [nla_policy; 4];
    pub static mut jiffies: u64;
    pub static mut kernel_kobj: *mut kobject;
    pub static ml_link_state_request_policy: [nla_policy; 6];
    pub static nan_attr_policy: [nla_policy; 5];
    pub static mut nr_cpu_ids: u32;
    pub static p2p_noa_attr_policy: [nla_policy; 7];
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_int: kernel_param_ops;
    pub static peer_txq_flush_policy: [nla_policy; 5];
    pub static set_mcc_quota_policy: [nla_policy; 7];
    pub static set_service_class_cmd_policy: [nla_policy; 3];
    pub static spectral_scan_policy: [nla_policy; 35];
    pub static stats_service_policy: [nla_policy; 4];
    pub static vendor_attr_policy: [nla_policy; 34];
    pub static wifi_pos_pasn_auth_status_policy: [nla_policy; 46];
    pub static wifi_pos_pasn_set_ranging_ctx_policy: [nla_policy; 9];
    pub static wlan_cfg80211_gpio_config_policy: [nla_policy; 10];
    pub static wlan_hdd_set_mdns_offload_policy: [nla_policy; 7];
}
