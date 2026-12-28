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

// Kernel ABI Surface Summary (1375 total, 660 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 1 symbols
//   [io        ] 2 symbols
//   [irq_work  ] 10 symbols
//   [log       ] 4 symbols
//   [mm        ] 2 symbols
//   [other     ] 1344 symbols
//   [string    ] 3 symbols
//   [sync      ] 8 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (1 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    // --- subsystem: io (2 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (10 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn disable_irq(irq: u32);
    pub fn disable_irq_nosync(irq: u32);
    pub fn enable_irq(irq: u32);
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_tasklet_hi_schedule"]
    pub fn tasklet_hi_schedule(t: *mut tasklet_struct);
    pub fn tasklet_init(t: *mut tasklet_struct, func: Option<unsafe extern "C" fn(u64)>, data: u64);
    pub fn tasklet_kill(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_tasklet_schedule"]
    pub fn tasklet_schedule(t: *mut tasklet_struct);
    // --- subsystem: log (4 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn dump_stack();
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: other (1344 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_GET_WMI_HDL_FROM_PSOC"]
    pub fn GET_WMI_HDL_FROM_PSOC(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn __cds_get_context(module_id: u32, func: *const u8) -> *mut core::ffi::c_void;
    pub fn __cds_trigger_recovery(reason: u32, func: *const u8, line: u32);
    pub fn __compiletime_assert_1182();
    pub fn __compiletime_assert_1183();
    pub fn __compiletime_assert_1187();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    pub fn __icnss_register_driver(ops: *mut icnss_driver_ops, owner: *mut module, mod_name: *const u8) -> i32;
    pub fn __osif_psoc_sync_trans_start_wait(dev: *mut device, out_psoc_sync: *mut *mut osif_psoc_sync, desc: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6___qdf_clear_bit"]
    pub fn __qdf_clear_bit(nr: u32, addr: *mut u64);
    pub fn __qdf_mem_alloc_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, paddr: *mut u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_free(ptr: *mut core::ffi::c_void);
    pub fn __qdf_mem_free_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, vaddr: *mut core::ffi::c_void, paddr: u64, memctx: u64);
    pub fn __qdf_mem_malloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_runtime_lock_init(lock: *mut qdf_runtime_lock, name: *const u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6___qdf_set_bit"]
    pub fn __qdf_set_bit(nr: u32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6___qdf_trace_noop"]
    pub fn __qdf_trace_noop(module: u32, format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6___qdf_trace_noop_ret"]
    pub fn __qdf_trace_noop_ret(module: u32, format: *const u8, ...) -> bool;
    pub fn __qdf_trigger_self_recovery(psoc: *mut core::ffi::c_void, reason: u32, func: *const u8, line: u32);
    pub fn __qdf_wake_lock_create(lock: *mut qdf_wake_lock, name: *const u8, func: *const u8, line: u32) -> u32;
    pub fn __qdf_wake_lock_destroy(lock: *mut qdf_wake_lock, func: *const u8, line: u32);
    pub fn __wmi_validate_handle(wmi_handle: *mut wmi_unified, func: *const u8) -> i32;
    pub fn ap_mlme_is_hidden_ssid_restart_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ap_mlme_set_hidden_ssid_restart_in_progress(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_arch_local_irq_restore"]
    pub fn arch_local_irq_restore(flags: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_arch_local_irq_save"]
    pub fn arch_local_irq_save() -> u64;
    pub fn athdiag_procfs_init(scn: *mut core::ffi::c_void) -> i32;
    pub fn athdiag_procfs_remove();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_aggr_cfg"]
    pub fn cdp_aggr_cfg(soc: *mut cdp_soc_t, vdev_id: u8, max_subfrms_ampdu: i32, max_subfrms_amsdu: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_get_peer_unmap_conf_support"]
    pub fn cdp_cfg_get_peer_unmap_conf_support(soc: *mut cdp_soc_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_is_high_latency"]
    pub fn cdp_cfg_is_high_latency(soc: *mut cdp_soc_t, cfg_pdev: *mut cdp_cfg) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_set_new_htt_msg_format"]
    pub fn cdp_cfg_set_new_htt_msg_format(soc: *mut cdp_soc_t, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_set_peer_unmap_conf_support"]
    pub fn cdp_cfg_set_peer_unmap_conf_support(soc: *mut cdp_soc_t, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_set_tx_compl_tsf64"]
    pub fn cdp_cfg_set_tx_compl_tsf64(soc: *mut cdp_soc_t, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_tx_set_is_mgmt_over_wmi_enabled"]
    pub fn cdp_cfg_tx_set_is_mgmt_over_wmi_enabled(soc: *mut cdp_soc_t, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_vdev_rx_set_intrabss_fwd"]
    pub fn cdp_cfg_vdev_rx_set_intrabss_fwd(soc: *mut cdp_soc_t, vdev_id: u8, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_data_tx_cb_set"]
    pub fn cdp_data_tx_cb_set(soc: *mut cdp_soc_t, vdev_id: u8, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, i32)>, ctxt: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_display_stats"]
    pub fn cdp_display_stats(soc: *mut cdp_soc_t, value: u16, level: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_fc_vdev_flush"]
    pub fn cdp_fc_vdev_flush(soc: *mut cdp_soc_t, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_fc_vdev_pause"]
    pub fn cdp_fc_vdev_pause(soc: *mut cdp_soc_t, vdev_id: u8, reason: u32, pause_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_fc_vdev_unpause"]
    pub fn cdp_fc_vdev_unpause(soc: *mut cdp_soc_t, vdev_id: u8, reason: u32, pause_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_find_peer_exist"]
    pub fn cdp_find_peer_exist(soc: *mut cdp_soc_t, pdev_id: u8, peer_addr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_find_peer_exist_on_vdev"]
    pub fn cdp_find_peer_exist_on_vdev(soc: *mut cdp_soc_t, vdev_id: u8, peer_addr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_fw_stats_get"]
    pub fn cdp_fw_stats_get(soc: *mut cdp_soc_t, vdev_id: u8, req: *mut ol_txrx_stats_req, per_vdev: bool, response_expected: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_get_ctrl_pdev_from_vdev"]
    pub fn cdp_get_ctrl_pdev_from_vdev(soc: *mut cdp_soc_t, vdev_id: u8) -> *mut cdp_cfg;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_get_vdev_mac_addr"]
    pub fn cdp_get_vdev_mac_addr(soc: *mut cdp_soc_t, vdev_id: u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_hl_tdls_flag_reset"]
    pub fn cdp_hl_tdls_flag_reset(soc: *mut cdp_soc_t, vdev_id: u8, flag: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_host_get_peer_stats"]
    pub fn cdp_host_get_peer_stats(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, peer_stats: *mut cdp_peer_stats) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_mark_first_wakeup_packet"]
    pub fn cdp_mark_first_wakeup_packet(soc: *mut cdp_soc_t, pdev_id: u8, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_mgmt_send_ext"]
    pub fn cdp_mgmt_send_ext(soc: *mut cdp_soc_t, vdev_id: u8, tx_mgmt_frm: *mut sk_buff, r#type: u8, use_6mbps: u8, chanfreq: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_mgmt_tx_cb_set"]
    pub fn cdp_mgmt_tx_cb_set(soc: *mut cdp_soc_t, pdev_id: u8, r#type: u8, download_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, i32)>, ota_ack_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, i32)>, ctxt: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_add_last_real_peer"]
    pub fn cdp_peer_add_last_real_peer(soc: *mut cdp_soc_t, pdev_id: u8, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_copy_mac_addr_raw"]
    pub fn cdp_peer_copy_mac_addr_raw(soc: *mut cdp_soc_t, vdev_id: u8, bss_addr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_create"]
    pub fn cdp_peer_create(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_delete"]
    pub fn cdp_peer_delete(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, bitmap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_delete_sync"]
    pub fn cdp_peer_delete_sync(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, delete_cb: Option<unsafe extern "C" fn(u8, u32, *mut u16) -> u32>, bitmap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_detach_force_delete"]
    pub fn cdp_peer_detach_force_delete(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_get_vdevid"]
    pub fn cdp_peer_get_vdevid(soc: *mut cdp_soc_t, peer_mac: *mut u8, vdev_id: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_is_vdev_restore_last_peer"]
    pub fn cdp_peer_is_vdev_restore_last_peer(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_set_peer_as_tdls"]
    pub fn cdp_peer_set_peer_as_tdls(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_set_tdls_offchan_enabled"]
    pub fn cdp_peer_set_tdls_offchan_enabled(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_setup"]
    pub fn cdp_peer_setup(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, setup_info: *mut cdp_peer_setup_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_state_get"]
    pub fn cdp_peer_state_get(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, slowpath: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_state_update"]
    pub fn cdp_peer_state_update(soc: *mut cdp_soc_t, peer_addr: *mut u8, state: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_teardown"]
    pub fn cdp_peer_teardown(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_unmap_sync_cb_set"]
    pub fn cdp_peer_unmap_sync_cb_set(soc: *mut cdp_soc_t, pdev_id: u8, unmap_resp_cb: Option<unsafe extern "C" fn(u8, u32, *mut u16) -> u32>);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_update_last_real_peer"]
    pub fn cdp_peer_update_last_real_peer(soc: *mut cdp_soc_t, pdev_id: u8, vdev_id: u8, restore_last_peer: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_post_data_stall_event"]
    pub fn cdp_post_data_stall_event(soc: *mut cdp_soc_t, indicator: u32, data_stall_type: u32, pdev_id: u32, vdev_id_bitmap: u32, recovery_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_set_desc_global_pool_size"]
    pub fn cdp_set_desc_global_pool_size(soc: *mut cdp_soc_t, num_msdu_desc: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_set_wmm_param"]
    pub fn cdp_set_wmm_param(soc: *mut cdp_soc_t, pdev_id: u8, wmm_param: ol_tx_wmm_param_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_throttle_init_period"]
    pub fn cdp_throttle_init_period(soc: *mut cdp_soc_t, pdev_id: u8, period: i32, dutycycle_level: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_throttle_set_level"]
    pub fn cdp_throttle_set_level(soc: *mut cdp_soc_t, pdev_id: u8, level: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_delay"]
    pub fn cdp_tx_delay(soc: *mut cdp_soc_t, pdev_id: u8, queue_delay_microsec: *mut u32, tx_delay_microsec: *mut u32, category: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_delay_hist"]
    pub fn cdp_tx_delay_hist(soc: *mut cdp_soc_t, pdev_id: u8, bin_values: *mut u16, category: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_non_std"]
    pub fn cdp_tx_non_std(soc: *mut cdp_soc_t, vdev_id: u8, tx_spec: u32, msdu_list: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_packet_count"]
    pub fn cdp_tx_packet_count(soc: *mut cdp_soc_t, pdev_id: u8, out_packet_count: *mut u16, out_packet_loss_count: *mut u16, category: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_set_compute_interval"]
    pub fn cdp_tx_set_compute_interval(soc: *mut cdp_soc_t, pdev_id: u8, interval: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_ext_stats_request"]
    pub fn cdp_txrx_ext_stats_request(soc: *mut cdp_soc_t, pdev_id: u8, req: *mut cdp_txrx_ext_stats) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_get_pdev_param"]
    pub fn cdp_txrx_get_pdev_param(soc: *mut cdp_soc_t, pdev_id: u8, r#type: u32, value: *mut cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_set_peer_param"]
    pub fn cdp_txrx_set_peer_param(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_set_vdev_param"]
    pub fn cdp_txrx_set_vdev_param(soc: *mut cdp_soc_t, vdev_id: u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_update_mac_id"]
    pub fn cdp_update_mac_id(psoc: *mut core::ffi::c_void, vdev_id: u8, mac_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cdp_vdev_detach"]
    pub fn cdp_vdev_detach(soc: *mut cdp_soc_t, vdev_id: u8, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, cb_context: *mut core::ffi::c_void) -> u32;
    pub fn cds_alloc_context(module_id: u32, module_context: *mut *mut core::ffi::c_void, size: u32) -> u32;
    pub fn cds_chan_to_freq(chan: u8) -> u32;
    pub fn cds_flush_work(work: *mut core::ffi::c_void);
    pub fn cds_free_context(module_id: u32, module_context: *mut core::ffi::c_void) -> u32;
    pub fn cds_freq_to_chan(freq: u32) -> u8;
    pub fn cds_get_conparam() -> u32;
    pub fn cds_get_global_context() -> *mut core::ffi::c_void;
    pub fn cds_get_gmac_mmie_size() -> u8;
    pub fn cds_get_mmie_size() -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cds_host_diag_log_work"]
    pub fn cds_host_diag_log_work(lock: *mut qdf_wake_lock, msec: u32, reason: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cds_is_driver_in_bad_state"]
    pub fn cds_is_driver_in_bad_state() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cds_is_driver_recovering"]
    pub fn cds_is_driver_recovering() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cds_is_driver_unloading"]
    pub fn cds_is_driver_unloading() -> bool;
    pub fn cds_is_fw_down() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cds_is_load_or_unload_in_progress"]
    pub fn cds_is_load_or_unload_in_progress() -> bool;
    pub fn cds_is_log_report_in_progress() -> bool;
    pub fn cds_logging_set_fw_flush_complete();
    pub fn cds_packet_alloc(size: u16, data: *mut *mut core::ffi::c_void, ppPacket: *mut *mut core::ffi::c_void) -> u32;
    pub fn cds_packet_free(pPacket: *mut core::ffi::c_void);
    pub fn cds_pkt_return_packet(packet: *mut cds_pkt_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cds_set_driver_loaded"]
    pub fn cds_set_driver_loaded(value: u8);
    pub fn cds_set_log_completion(is_fatal: u32, indicator: u32, reason_code: u32, recovery_needed: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_cds_set_unload_in_progress"]
    pub fn cds_set_unload_in_progress(value: u8);
    pub fn cds_shutdown_notifier_register(cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ce_h2t_tx_ce_cleanup"]
    pub fn ce_h2t_tx_ce_cleanup(ce_hdl: *mut CE_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ce_pkt_error_count_incr"]
    pub fn ce_pkt_error_count_incr(_hif_state: *mut HIF_CE_state, _hif_ecode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ce_ring_get_clear_event"]
    pub fn ce_ring_get_clear_event(ring: *mut CE_ring_state, event: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ce_ring_set_event"]
    pub fn ce_ring_set_event(ring: *mut CE_ring_state, event: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ce_t2h_msg_ce_cleanup"]
    pub fn ce_t2h_msg_ce_cleanup(ce_hdl: *mut CE_handle);
    pub fn cfg_nan_get_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_nan_get_max_ndi(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn cfg_nan_get_ndp_max_sessions(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn cfg_nan_is_eht_cap_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_p2p_get_go_keepalive_period(psoc: *mut wlan_objmgr_psoc, period: *mut u32) -> u32;
    pub fn cfg_p2p_get_go_link_monitor_period(psoc: *mut wlan_objmgr_psoc, period: *mut u32) -> u32;
    pub fn cfg_psoc_get_values(psoc: *mut wlan_objmgr_psoc) -> *mut cfg_values;
    pub fn cfg_tdls_get_max_peer_count(psoc: *mut wlan_objmgr_psoc) -> u16;
    pub fn cm_crypto_authmode_to_wmi_authmode(authmodeset: i32, akm: i32, ucastcipherset: i32) -> u32;
    pub fn cm_free_join_req(join_req: *mut cm_vdev_join_req);
    pub fn cm_fw_ho_fail_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, bssid: qdf_mac_addr);
    pub fn cm_fw_roam_abort_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn cm_fw_roam_invoke_fail(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn cm_fw_roam_start_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn cm_get_ho_disconnect_pending(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn cm_report_roam_rt_stats(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, events: u32, roam_info: *mut roam_stats_event, value: u32, idx: u8, reason: u32);
    pub fn cnss_utils_smem_mailbox_write(dev: *mut device, flags: i32, data: *const u8, len: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn dbglog_deinit(wmi_handle: *mut wmi_unified) -> i32;
    pub fn dbglog_init(wmi_handle: *mut wmi_unified) -> i32;
    pub fn dbglog_module_log_enable(wmi_handle: *mut wmi_unified, mod_id: u32, isenable: bool) -> i32;
    pub fn dbglog_parser_type_init(wmi_handle: *mut wmi_unified, r#type: i32) -> i32;
    pub fn dbglog_report_enable(wmi_handle: *mut wmi_unified, isenable: bool) -> i32;
    pub fn dbglog_set_log_lvl(wmi_handle: *mut wmi_unified, log_lvl: u32) -> i32;
    pub fn dbglog_set_mod_log_lvl(wmi_handle: *mut wmi_unified, mod_log_lvl: u32) -> i32;
    pub fn dbglog_set_mod_wow_log_lvl(wmi_handle: *mut wmi_unified, mod_log_lvl: u32) -> i32;
    pub fn dbglog_vap_log_enable(wmi_handle: *mut wmi_unified, vap_id: u16, isenable: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_get_wmi_unified_hdl_from_psoc"]
    pub fn get_wmi_unified_hdl_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_construct_shadow_regs"]
    pub fn hal_construct_shadow_regs(hal_soc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_cookie_conversion_reg_cfg_generic_be"]
    pub fn hal_cookie_conversion_reg_cfg_generic_be(hal_soc_hdl: *mut hal_soc_handle, cc_cfg: *mut hal_hw_cc_config);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_dump_wbm_rel_desc"]
    pub fn hal_dump_wbm_rel_desc(src_srng_desc: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_find_one_bit"]
    pub fn hal_find_one_bit(x: u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_find_zero_bit"]
    pub fn hal_find_zero_bit(x: u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_ba_aging_timeout_be_generic"]
    pub fn hal_get_ba_aging_timeout_be_generic(hal_soc_hdl: *mut hal_soc_handle, ac: u8, value: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_hw_hptp"]
    pub fn hal_get_hw_hptp(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, headp: *mut u32, tailp: *mut u32, ring_type: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_hw_hptp_generic"]
    pub fn hal_get_hw_hptp_generic(hal_soc: *mut hal_soc, hal_ring_hdl: *mut hal_ring_handle, headp: *mut u32, tailp: *mut u32, ring: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_reo_ent_desc_qdesc_addr_be"]
    pub fn hal_get_reo_ent_desc_qdesc_addr_be(desc: *mut u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_reo_reg_base_offset"]
    pub fn hal_get_reo_reg_base_offset(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_sw_hptp"]
    pub fn hal_get_sw_hptp(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle, tailp: *mut u32, headp: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_tlv_hdr_size"]
    pub fn hal_get_tlv_hdr_size(hal_soc_hdl: *mut hal_soc_handle) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_get_window_address"]
    pub fn hal_get_window_address(hal_soc: *mut hal_soc, addr: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_le_srng_access_start_in_cpu_order"]
    pub fn hal_le_srng_access_start_in_cpu_order(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_reo_config"]
    pub fn hal_reo_config(hal_soc: *mut hal_soc, reg_val: u32, reo_params: *mut hal_reo_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_reo_shared_qaddr_detach"]
    pub fn hal_reo_shared_qaddr_detach(hal_soc_hdl: *mut hal_soc_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_reo_status_get_header"]
    pub fn hal_reo_status_get_header(ring_desc: *mut hal_ring_desc, b: i32, h: *mut core::ffi::c_void, hal_soc: *mut hal_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_ring_handle_to_hal_srng"]
    pub fn hal_ring_handle_to_hal_srng(hal_ring: *mut hal_ring_handle) -> *mut hal_srng;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_desc_is_first_msdu_be"]
    pub fn hal_rx_desc_is_first_msdu_be(hw_desc_addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_encryption_info_valid_be"]
    pub fn hal_rx_encryption_info_valid_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_flow_delete_entry_be"]
    pub fn hal_rx_flow_delete_entry_be(rx_fst: *mut u8, hal_rx_fse: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_flow_get_tuple_info_be"]
    pub fn hal_rx_flow_get_tuple_info_be(rx_fst: *mut u8, hal_hash: u32, flow_tuple_info: *mut u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_fst_get_fse_size_be"]
    pub fn hal_rx_fst_get_fse_size_be() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_bb_info_7750"]
    pub fn hal_rx_get_bb_info_7750(rx_tlv: *mut core::ffi::c_void, ppdu_info_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fc_valid_be"]
    pub fn hal_rx_get_fc_valid_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fisa_cumulative_ip_length_be"]
    pub fn hal_rx_get_fisa_cumulative_ip_length_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fisa_cumulative_l4_checksum_be"]
    pub fn hal_rx_get_fisa_cumulative_l4_checksum_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_fisa_timeout_be"]
    pub fn hal_rx_get_fisa_timeout_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_flow_agg_continuation_be"]
    pub fn hal_rx_get_flow_agg_continuation_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_flow_agg_count_be"]
    pub fn hal_rx_get_flow_agg_count_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_frame_ctrl_field_be"]
    pub fn hal_rx_get_frame_ctrl_field_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_l3_l4_offsets_be"]
    pub fn hal_rx_get_l3_l4_offsets_be(buf: *mut u8, l3_hdr_offset: *mut u32, l4_hdr_offset: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mac_addr2_valid_be"]
    pub fn hal_rx_get_mac_addr2_valid_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mpdu_frame_control_valid_be"]
    pub fn hal_rx_get_mpdu_frame_control_valid_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mpdu_mac_ad4_valid_be"]
    pub fn hal_rx_get_mpdu_mac_ad4_valid_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_mpdu_sequence_control_valid_be"]
    pub fn hal_rx_get_mpdu_sequence_control_valid_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_proto_params_be"]
    pub fn hal_rx_get_proto_params_be(buf: *mut u8, proto_params: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_rtt_info_7750"]
    pub fn hal_rx_get_rtt_info_7750(rx_tlv: *mut core::ffi::c_void, ppdu_info_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_rx_fragment_number_be"]
    pub fn hal_rx_get_rx_fragment_number_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_rx_sequence_be"]
    pub fn hal_rx_get_rx_sequence_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_tlv_size_generic_be"]
    pub fn hal_rx_get_tlv_size_generic_be(rx_pkt_tlv_size: *mut u16, rx_mon_pkt_tlv_size: *mut u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_to_ds_flag_be"]
    pub fn hal_rx_get_to_ds_flag_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_get_udp_proto_be"]
    pub fn hal_rx_get_udp_proto_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_is_unicast_be"]
    pub fn hal_rx_is_unicast_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_link_desc_msdu0_ptr"]
    pub fn hal_rx_link_desc_msdu0_ptr(msdu_link_ptr: *mut core::ffi::c_void, hal_soc: *mut hal_soc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mon_hw_desc_get_mpdu_status_be"]
    pub fn hal_rx_mon_hw_desc_get_mpdu_status_be(hw_desc_addr: *mut core::ffi::c_void, rs: *mut mon_rx_status);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_desc_info_get_be"]
    pub fn hal_rx_mpdu_desc_info_get_be(desc_addr: *mut core::ffi::c_void, mpdu_desc_info_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_addr1_be"]
    pub fn hal_rx_mpdu_get_addr1_be(buf: *mut u8, mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_addr2_be"]
    pub fn hal_rx_mpdu_get_addr2_be(buf: *mut u8, mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_addr3_be"]
    pub fn hal_rx_mpdu_get_addr3_be(buf: *mut u8, mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_fr_ds_be"]
    pub fn hal_rx_mpdu_get_fr_ds_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_get_to_ds_be"]
    pub fn hal_rx_mpdu_get_to_ds_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_start_offset_get_generic"]
    pub fn hal_rx_mpdu_start_offset_get_generic() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_mpdu_start_wmask_get_be"]
    pub fn hal_rx_mpdu_start_wmask_get_be() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_cce_match_get_be"]
    pub fn hal_rx_msdu_cce_match_get_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_cce_metadata_get_be"]
    pub fn hal_rx_msdu_cce_metadata_get_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_end_da_idx_get_be"]
    pub fn hal_rx_msdu_end_da_idx_get_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_end_offset_get_generic"]
    pub fn hal_rx_msdu_end_offset_get_generic() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_end_wmask_get_be"]
    pub fn hal_rx_msdu_end_wmask_get_be() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_ext_desc_info_get_ptr"]
    pub fn hal_rx_msdu_ext_desc_info_get_ptr(msdu_details_ptr: *mut core::ffi::c_void, hal_soc: *mut hal_soc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flags_get_be"]
    pub fn hal_rx_msdu_flags_get_be(msdu_desc_info_hdl: *mut rx_msdu_desc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flow_idx_get_be"]
    pub fn hal_rx_msdu_flow_idx_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flow_idx_invalid_be"]
    pub fn hal_rx_msdu_flow_idx_invalid_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_flow_idx_timeout_be"]
    pub fn hal_rx_msdu_flow_idx_timeout_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_fse_metadata_get_be"]
    pub fn hal_rx_msdu_fse_metadata_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_get_flow_params_be"]
    pub fn hal_rx_msdu_get_flow_params_be(buf: *mut u8, flow_invalid: *mut bool, flow_timeout: *mut bool, flow_index: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_get_reo_destination_indication_be"]
    pub fn hal_rx_msdu_get_reo_destination_indication_be(buf: *mut u8, reo_destination_indication: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_is_wlan_mcast_generic_be"]
    pub fn hal_rx_msdu_is_wlan_mcast_generic_be(nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_packet_metadata_get_generic_be"]
    pub fn hal_rx_msdu_packet_metadata_get_generic_be(buf: *mut u8, pkt_msdu_metadata: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_start_msdu_len_get_be"]
    pub fn hal_rx_msdu_start_msdu_len_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_msdu_start_msdu_len_set_be"]
    pub fn hal_rx_msdu_start_msdu_len_set_be(buf: *mut u8, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_parse_eht_sig_hdr_be"]
    pub fn hal_rx_parse_eht_sig_hdr_be(hal_soc: *mut hal_soc, tlv: *mut u8, ppdu_info_handle: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_phy_legacy_get_rssi_be"]
    pub fn hal_rx_phy_legacy_get_rssi_be(buf: *mut u8) -> i8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_pkt_hdr_get_be"]
    pub fn hal_rx_pkt_hdr_get_be(buf: *mut u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_proc_phyrx_all_sigb_tlv_be"]
    pub fn hal_rx_proc_phyrx_all_sigb_tlv_be(rx_tlv_hdr: *mut core::ffi::c_void, ppdu_info_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_ru_info_details_be"]
    pub fn hal_rx_ru_info_details_be(rx_tlv_hdr: *mut core::ffi::c_void, ppdu_info_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_status_get_tlv_info_wrapper_be"]
    pub fn hal_rx_status_get_tlv_info_wrapper_be(rx_tlv_hdr: *mut core::ffi::c_void, ppduinfo: *mut core::ffi::c_void, hal_soc_hdl: *mut hal_soc_handle, nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tid_get_be"]
    pub fn hal_rx_tid_get_be(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_bw_get_be"]
    pub fn hal_rx_tlv_bw_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_csum_err_get_be"]
    pub fn hal_rx_tlv_csum_err_get_be(rx_tlv_hdr: *mut u8, ip_csum_err: *mut u32, tcp_udp_csum_err: *mut u32, ip_frag: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_da_is_mcbc_get_be"]
    pub fn hal_rx_tlv_da_is_mcbc_get_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_da_is_valid_get_be"]
    pub fn hal_rx_tlv_da_is_valid_get_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_decap_format_get_be"]
    pub fn hal_rx_tlv_decap_format_get_be(hw_desc_addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_decrypt_err_get_be"]
    pub fn hal_rx_tlv_decrypt_err_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_first_mpdu_get_be"]
    pub fn hal_rx_tlv_first_mpdu_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_first_msdu_get_be"]
    pub fn hal_rx_tlv_first_msdu_get_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_is_decrypted_be"]
    pub fn hal_rx_tlv_get_is_decrypted_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_offload_info_be"]
    pub fn hal_rx_tlv_get_offload_info_be(rx_tlv: *mut u8, offload_info: *mut hal_offload_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_pkt_type_be"]
    pub fn hal_rx_tlv_get_pkt_type_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_pn_num_be"]
    pub fn hal_rx_tlv_get_pn_num_be(buf: *mut u8, pn_num: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_get_tcp_chksum_be"]
    pub fn hal_rx_tlv_get_tcp_chksum_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_l3_hdr_padding_get_be"]
    pub fn hal_rx_tlv_l3_hdr_padding_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_l3_hdr_padding_set_be"]
    pub fn hal_rx_tlv_l3_hdr_padding_set_be(buf: *mut u8, l3_hdr_pad: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_last_msdu_get_be"]
    pub fn hal_rx_tlv_last_msdu_get_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_mic_err_get_be"]
    pub fn hal_rx_tlv_mic_err_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_mpdu_fcs_err_get_be"]
    pub fn hal_rx_tlv_mpdu_fcs_err_get_be(hw_desc_addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_mpdu_len_err_get_be"]
    pub fn hal_rx_tlv_mpdu_len_err_get_be(hw_desc_addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_msdu_done_get_be"]
    pub fn hal_rx_tlv_msdu_done_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_nss_get_be"]
    pub fn hal_rx_tlv_nss_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_rate_mcs_get_be"]
    pub fn hal_rx_tlv_rate_mcs_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_reception_type_get_be"]
    pub fn hal_rx_tlv_reception_type_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_sa_idx_get_be"]
    pub fn hal_rx_tlv_sa_idx_get_be(buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_sa_is_valid_get_be"]
    pub fn hal_rx_tlv_sa_is_valid_get_be(buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_sgi_get_be"]
    pub fn hal_rx_tlv_sgi_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_tlv_tid_get_be"]
    pub fn hal_rx_tlv_tid_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_rx_wbm_get_cookie_convert_done"]
    pub fn hal_rx_wbm_get_cookie_convert_done(hal_desc: *mut core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_set_ba_aging_timeout_be_generic"]
    pub fn hal_set_ba_aging_timeout_be_generic(hal_soc_hdl: *mut hal_soc_handle, ac: u8, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_set_reo_ent_desc_reo_dest_ind_be"]
    pub fn hal_set_reo_ent_desc_reo_dest_ind_be(desc: *mut u8, dst_ind: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_set_shadow_regs"]
    pub fn hal_set_shadow_regs(hal_soc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_setup_link_idle_list_generic_be"]
    pub fn hal_setup_link_idle_list_generic_be(soc: *mut hal_soc, scatter_bufs_base_paddr: *mut u64, scatter_bufs_base_vaddr: *mut *mut core::ffi::c_void, num_scatter_bufs: u32, scatter_buf_size: u32, last_buf_end_offset: u32, num_entries: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_soc_to_hal_soc_handle"]
    pub fn hal_soc_to_hal_soc_handle(hal_soc: *mut hal_soc) -> *mut hal_soc_handle;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_access_end"]
    pub fn hal_srng_access_end(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_access_end_reap"]
    pub fn hal_srng_access_end_reap(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_access_start"]
    pub fn hal_srng_access_start(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_check_and_update_hptp"]
    pub fn hal_srng_check_and_update_hptp(hal_soc: *mut hal_soc, srng: *mut hal_srng, update: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_get_next"]
    pub fn hal_srng_dst_get_next(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_hw_init"]
    pub fn hal_srng_dst_hw_init(hal: *mut hal_soc, srng: *mut hal_srng, idle_check: bool, idx: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_hw_init_generic"]
    pub fn hal_srng_dst_hw_init_generic(hal: *mut hal_soc, srng: *mut hal_srng, idle_check: bool, idx: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_num_valid"]
    pub fn hal_srng_dst_num_valid(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle, sync_hw_ptr: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_peek"]
    pub fn hal_srng_dst_peek(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_get_hp_addr"]
    pub fn hal_srng_get_hp_addr(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_get_tp_addr"]
    pub fn hal_srng_get_tp_addr(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_hw_disable"]
    pub fn hal_srng_hw_disable(hal_soc: *mut hal_soc, srng: *mut hal_srng);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_hw_reg_offset_init_generic"]
    pub fn hal_srng_hw_reg_offset_init_generic(hal_soc: *mut hal_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_inc_flush_cnt"]
    pub fn hal_srng_inc_flush_cnt(hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_reg_his_add"]
    pub fn hal_srng_reg_his_add(srng: *mut hal_srng, reg_val: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_reg_his_init"]
    pub fn hal_srng_reg_his_init(srng: *mut hal_srng);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_set_event"]
    pub fn hal_srng_set_event(hal_ring_hdl: *mut hal_ring_handle, event: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_set_msi_config"]
    pub fn hal_srng_set_msi_config(ring_hdl: *mut hal_ring_handle, params: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_set_msi_irq_config"]
    pub fn hal_srng_set_msi_irq_config(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, ring_params: *mut hal_srng_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_done_val"]
    pub fn hal_srng_src_done_val(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_get_next"]
    pub fn hal_srng_src_get_next(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_get_next_reaped"]
    pub fn hal_srng_src_get_next_reaped(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_hw_init"]
    pub fn hal_srng_src_hw_init(hal: *mut hal_soc, srng: *mut hal_srng, idle_check: bool, idx: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_hw_init_generic"]
    pub fn hal_srng_src_hw_init_generic(hal: *mut hal_soc, srng: *mut hal_srng, idle_check: bool, idx: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_num_avail"]
    pub fn hal_srng_src_num_avail(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle, sync_hw_ptr: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_pending_reap_next"]
    pub fn hal_srng_src_pending_reap_next(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_reap_next"]
    pub fn hal_srng_src_reap_next(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_comp_get_status_generic_be"]
    pub fn hal_tx_comp_get_status_generic_be(desc: *mut core::ffi::c_void, ts1: *mut core::ffi::c_void, hal: *mut hal_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_config_rbm_mapping_be_7750"]
    pub fn hal_tx_config_rbm_mapping_be_7750(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, rbm_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_init_cmd_credit_ring_7750"]
    pub fn hal_tx_init_cmd_credit_ring_7750(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_mcast_mlo_reinject_routing_set_generic_be"]
    pub fn hal_tx_mcast_mlo_reinject_routing_set_generic_be(hal_soc_hdl: *mut hal_soc_handle, config: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_populate_bank_register_be"]
    pub fn hal_tx_populate_bank_register_be(hal_soc_hdl: *mut hal_soc_handle, config: *mut hal_tx_bank_config, bank_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_set_dscp_tid_map_7750"]
    pub fn hal_tx_set_dscp_tid_map_7750(hal_soc: *mut hal_soc, map: *mut u8, id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_set_pcp_tid_map_generic_be"]
    pub fn hal_tx_set_pcp_tid_map_generic_be(soc: *mut hal_soc, map: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_update_dscp_tid_7750"]
    pub fn hal_tx_update_dscp_tid_7750(hal_soc: *mut hal_soc, tid: u8, id: u8, dscp: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_update_pcp_tid_generic_be"]
    pub fn hal_tx_update_pcp_tid_generic_be(soc: *mut hal_soc, pcp: u8, tid: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_update_tidmap_prty_generic_be"]
    pub fn hal_tx_update_tidmap_prty_generic_be(soc: *mut hal_soc, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_vdev_mcast_ctrl_set_be"]
    pub fn hal_tx_vdev_mcast_ctrl_set_be(hal_soc_hdl: *mut hal_soc_handle, vdev_id: u8, mcast_ctrl_val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_tx_vdev_mismatch_routing_set_generic_be"]
    pub fn hal_tx_vdev_mismatch_routing_set_generic_be(hal_soc_hdl: *mut hal_soc_handle, config: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_uniform_desc_hdr_setup"]
    pub fn hal_uniform_desc_hdr_setup(desc: *mut u32, owner: u32, buffer_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_update_non_ba_win_size"]
    pub fn hal_update_non_ba_win_size(tid: i32, ba_window_size: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_update_stats_counter_index"]
    pub fn hal_update_stats_counter_index(reo_queue_desc: *mut u32, vdev_stats_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_write32_mb_confirm_retry"]
    pub fn hal_write32_mb_confirm_retry(hal_soc: *mut hal_soc, offset: u32, value: u32, recovery: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hal_write_address_32_mb"]
    pub fn hal_write_address_32_mb(hal_soc: *mut hal_soc, addr: *mut core::ffi::c_void, value: u32, wr_confirm: bool);
    pub fn hif_affinity_mgr_affine_irq(scn: *mut hif_softc);
    pub fn hif_affinity_mgr_set_qrg_irq_affinity(scn: *mut hif_softc, irq: u32, grp_id: u32, irq_index: u32, cpu_mask: *mut cpumask) -> u32;
    pub fn hif_apps_disable_irq_wake(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_apps_disable_irqs_except_wake_irq(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_apps_enable_irq_wake(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_apps_enable_irqs_except_wake_irq(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_apps_grp_irqs_disable(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_apps_grp_irqs_enable(hif_ctx: *mut hif_opaque_softc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_ce_ipa_get_ce_resource"]
    pub fn hif_ce_ipa_get_ce_resource(scn: *mut hif_softc, ce_sr: *mut *mut qdf_shared_mem, ce_sr_ring_size: *mut u32, ce_reg_paddr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_ce_irq_remove_affinity_hint"]
    pub fn hif_ce_irq_remove_affinity_hint(irq: i32);
    pub fn hif_config_irq_by_ceid(hif_sc: *mut hif_softc, ce_id: i32) -> i32;
    pub fn hif_disable_isr(hif_hdl: *mut hif_opaque_softc);
    pub fn hif_dummy_addr_in_boundary(scn: *mut hif_softc, offset: u32) -> i32;
    pub fn hif_dummy_bus_reg_read32(hif_sc: *mut hif_softc, offset: u32) -> u32;
    pub fn hif_dummy_bus_reg_write32(hif_sc: *mut hif_softc, offset: u32, value: u32);
    pub fn hif_dummy_cancel_deferred_target_sleep(hif_sc: *mut hif_softc);
    pub fn hif_dummy_claim_device(hif_sc: *mut hif_softc);
    pub fn hif_dummy_config_irq_affinity(scn: *mut hif_softc);
    pub fn hif_dummy_config_irq_by_ceid(scn: *mut hif_softc, ce_id: i32) -> i32;
    pub fn hif_dummy_get_config_item(hif_sc: *mut hif_softc, opcode: i32, config: *mut core::ffi::c_void, config_len: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_dummy_grp_done"]
    pub fn hif_dummy_grp_done(grp_entry: *mut hif_exec_context, work_done: i32) -> bool;
    pub fn hif_dummy_irq_disable(hif_sc: *mut hif_softc, irq_id: i32);
    pub fn hif_dummy_irq_enable(hif_sc: *mut hif_softc, irq_id: i32);
    pub fn hif_dummy_log_bus_info(scn: *mut hif_softc, data: *mut u8, offset: *mut u32) -> bool;
    pub fn hif_dummy_mask_interrupt_call(hif_sc: *mut hif_softc);
    pub fn hif_dummy_reset_soc(hif_ctx: *mut hif_softc);
    pub fn hif_dummy_set_mailbox_swap(hif_sc: *mut hif_softc);
    pub fn hif_dummy_target_sleep_state_adjust(scn: *mut hif_softc, sleep_ok: bool, wait_for_it: bool) -> i32;
    pub fn hif_exec_kill(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_ext_group_interrupt_handler(irq: i32, context: *mut core::ffi::c_void) -> u32;
    pub fn hif_get_bandwidth_level(hif_handle: *mut hif_opaque_softc) -> i32;
    pub fn hif_get_ce_service_max_yield_time(hif: *mut hif_opaque_softc) -> u64;
    pub fn hif_get_conparam(scn: *mut hif_softc) -> u32;
    pub fn hif_get_dev_ba(hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void;
    pub fn hif_get_dev_ba_ce(hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void;
    pub fn hif_get_dev_ba_cmem(hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void;
    pub fn hif_get_dev_ba_pmm(hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void;
    pub fn hif_get_device_type(device_id: u32, revision_id: u32, hif_type: *mut u32, target_type: *mut u32) -> i32;
    pub fn hif_get_ep_vote_access(hif_ctx: *mut hif_opaque_softc, r#type: u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_get_hal_handle"]
    pub fn hif_get_hal_handle(hif_hdl: *mut hif_opaque_softc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_get_num_active_tasklets"]
    pub fn hif_get_num_active_tasklets(scn: *mut hif_softc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_get_perf_cluster_bitmap"]
    pub fn hif_get_perf_cluster_bitmap() -> u16;
    pub fn hif_get_soc_version(hif_handle: *mut hif_opaque_softc) -> u32;
    pub fn hif_get_target_info_handle(hif_ctx: *mut hif_opaque_softc) -> *mut hif_target_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_ipci_config_irq_clear_cpu_affinity"]
    pub fn hif_ipci_config_irq_clear_cpu_affinity(scn: *mut hif_softc, intr_ctxt_id: i32, cpu: i32);
    pub fn hif_irq_disable(hif_sc: *mut hif_softc, irq_id: i32);
    pub fn hif_irq_enable(hif_sc: *mut hif_softc, irq_id: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_is_attribute_set"]
    pub fn hif_is_attribute_set(sc: *mut hif_softc, hif_attrib: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_is_ep_vote_access_disabled"]
    pub fn hif_is_ep_vote_access_disabled(scn: *mut hif_softc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_is_nss_wifi_enabled"]
    pub fn hif_is_nss_wifi_enabled(sc: *mut hif_softc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_is_target_register_access_allowed"]
    pub fn hif_is_target_register_access_allowed(hif_sc: *mut hif_softc) -> bool;
    pub fn hif_max_num_receives_reached(scn: *mut hif_softc, count: u32) -> bool;
    pub fn hif_mem_alloc_consistent_unaligned(scn: *mut hif_softc, size: u64, paddr: *mut u64, ring_type: u32, is_mem_prealloc: *mut u8) -> *mut core::ffi::c_void;
    pub fn hif_mem_free_consistent_unaligned(scn: *mut hif_softc, size: u64, vaddr: *mut core::ffi::c_void, paddr: u64, memctx: u64, is_mem_prealloc: u8);
    pub fn hif_napi_enabled(hif_ctx: *mut hif_opaque_softc, ce: i32) -> i32;
    pub fn hif_napi_event(hif_ctx: *mut hif_opaque_softc, event: u32, data: *mut core::ffi::c_void) -> i32;
    pub fn hif_napi_schedule(hif_ctx: *mut hif_opaque_softc, ce_id: i32) -> bool;
    pub fn hif_napi_update_yield_stats(ce_state: *mut CE_state, time_limit_reached: bool, rxpkt_thresh_reached: bool);
    pub fn hif_nointrs(hif_sc: *mut hif_softc);
    pub fn hif_prealloc_get_multi_pages(scn: *mut hif_softc, desc_type: u32, elem_size: u64, elem_num: u16, pages: *mut qdf_mem_multi_page_t, cacheable: bool);
    pub fn hif_prealloc_put_multi_pages(scn: *mut hif_softc, desc_type: u32, pages: *mut qdf_mem_multi_page_t, cacheable: bool);
    pub fn hif_read_phy_mem_base(scn: *mut hif_softc, phy_mem_base: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_record_ce_srng_desc_event"]
    pub fn hif_record_ce_srng_desc_event(scn: *mut hif_softc, ce_id: i32, r#type: u32, descriptor: *mut ce_srng_desc, memory: *mut core::ffi::c_void, index: i32, len: i32, hal_ring: *mut core::ffi::c_void);
    pub fn hif_rtpm_check_and_request_resume(suspend_in_progress: bool);
    pub fn hif_rtpm_close(scn: *mut hif_softc);
    pub fn hif_rtpm_deregister(id: u32) -> u32;
    pub fn hif_rtpm_get(r#type: u8, id: u32) -> u32;
    pub fn hif_rtpm_get_monitor_wake_intr() -> i32;
    pub fn hif_rtpm_mark_last_busy(id: u32);
    pub fn hif_rtpm_open(scn: *mut hif_softc);
    pub fn hif_rtpm_put(r#type: u8, id: u32) -> u32;
    pub fn hif_rtpm_record_ce_last_busy_evt(scn: *mut hif_softc, ce_id: u64);
    pub fn hif_rtpm_register(id: u32, hif_rtpm_cbk: Option<unsafe extern "C" fn()>) -> u32;
    pub fn hif_rtpm_set_autosuspend_delay(delay: i32) -> u32;
    pub fn hif_rtpm_start(scn: *mut hif_softc);
    pub fn hif_rtpm_stop(scn: *mut hif_softc);
    pub fn hif_system_pm_state_check(hif: *mut hif_opaque_softc) -> i32;
    pub fn hif_target_sleep_state_adjust(hif_sc: *mut hif_softc, sleep_ok: bool, wait_for_it: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_tasklet_latency_record_exec"]
    pub fn hif_tasklet_latency_record_exec(scn: *mut hif_softc, idx: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_tasklet_latency_record_sched"]
    pub fn hif_tasklet_latency_record_sched(scn: *mut hif_softc, idx: i32);
    pub fn hif_try_complete_tasks(scn: *mut hif_softc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_hif_ut_fw_resume"]
    pub fn hif_ut_fw_resume(scn: *mut hif_softc) -> u32;
    pub fn host_diag_event_report_payload(event_Id: u16, length: u16, pPayload: *mut core::ffi::c_void);
    pub fn host_diag_log_set_code(ptr: *mut core::ffi::c_void, code: u16);
    pub fn host_diag_log_set_length(ptr: *mut core::ffi::c_void, length: u16);
    pub fn host_diag_log_submit(plog_hdr_ptr: *mut core::ffi::c_void);
    pub fn htc_vote_link_down(htc_handle: *mut opaque_htc_handle, id: u32);
    pub fn htc_vote_link_up(htc_handle: *mut opaque_htc_handle, id: u32);
    pub fn icnss_get_msi_irq(dev: *mut device, vector: u32) -> i32;
    pub fn icnss_get_soc_info(dev: *mut device, info: *mut icnss_soc_info) -> i32;
    pub fn icnss_get_user_msi_assignment(dev: *mut device, user_name: *mut u8, num_vectors: *mut i32, user_base_data: *mut u32, base_vector: *mut u32) -> i32;
    pub fn icnss_unregister_driver(ops: *mut icnss_driver_ops) -> i32;
    pub fn icnss_wlan_disable(dev: *mut device, mode: u32) -> i32;
    pub fn icnss_wlan_enable(dev: *mut device, config: *mut icnss_wlan_enable_cfg, mode: u32, host_version: *const u8) -> i32;
    pub fn init_buffer_count(maxSize: u64) -> u64;
    pub fn init_deinit_free_num_units(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    pub fn init_deinit_register_tgt_psoc_ev_handlers(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn is_both_psd_eirp_support_present_for_sp(wmi_handle: *mut wmi_unified, param: *mut reg_tpc_power_info) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_is_cdp_peer_detach_force_delete_supported"]
    pub fn is_cdp_peer_detach_force_delete_supported(soc: *mut cdp_soc_t) -> bool;
    pub fn is_multi_link_roam(sync_ind: *mut roam_offload_synch_ind) -> bool;
    pub fn lim_cm_send_connect_rsp(mac_ctx: *mut mac_context, pe_session: *mut pe_session, req: *mut cm_vdev_join_req, reason: u32, connect_status: u32, status_code: u32, is_reassoc: bool);
    pub fn lim_create_and_fill_link_session(mac_ctx: *mut mac_context, vdev_id: u8, sync_ind: *mut roam_offload_synch_ind, ie_len: u16) -> u32;
    pub fn lim_fill_roamed_peer_twt_caps(mac_ctx: *mut mac_context, vdev_id: u8, roam_synch: *mut roam_offload_synch_ind);
    pub fn lim_handle_add_bss_rsp(mac_ctx: *mut mac_context, add_bss_rsp: *mut add_bss_rsp);
    pub fn lim_is_in_mcc(mac_ctx: *mut mac_context) -> u8;
    pub fn lim_join_result_callback(mac: *mut mac_context, vdev_id: u8);
    pub fn lim_mlo_roam_peer_disconn_del(vdev: *mut wlan_objmgr_vdev);
    pub fn lim_pasn_peer_del_all_resp_vdev_delete_resume(mac: *mut mac_context, vdev: *mut wlan_objmgr_vdev);
    pub fn lim_post_msg_api(mac: *mut mac_context, msg: *mut scheduler_msg) -> u32;
    pub fn lim_process_mlm_update_hidden_ssid_rsp(mac_ctx: *mut mac_context, vdev_id: u8);
    pub fn lim_process_switch_channel_rsp(mac: *mut mac_context, rsp: *mut vdev_start_response);
    pub fn lim_roam_mlo_create_peer(mac: *mut mac_context, sync_ind: *mut roam_offload_synch_ind, vdev_id: u8, peer_mac: *mut u8) -> u32;
    pub fn lim_sae_auth_cleanup_retry(mac_ctx: *mut mac_context, vdev_id: u8);
    pub fn lim_send_peer_create_resp(mac: *mut mac_context, vdev_id: u8, qdf_status: u32, peer_mac: *mut u8);
    pub fn lim_send_sme_tdls_add_sta_rsp(mac: *mut mac_context, vdev_id: u8, peer_mac: *mut u8, update: u8, sta: *mut sDphHashNode, status: u8) -> u32;
    pub fn lim_update_cuflag_bpcc_each_link(cu_params: *mut mlo_mgmt_ml_info);
    pub fn lim_update_lost_link_rssi(mac: *mut mac_context, rssi: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    pub fn lmac_get_htc_hdl(psoc: *mut wlan_objmgr_psoc) -> *mut opaque_htc_handle;
    pub fn lmac_get_pdev_wmi_handle(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    pub fn lmac_get_tgt_res_cfg(psoc: *mut wlan_objmgr_psoc) -> *mut target_resource_config;
    pub fn mac_trace_get_wma_msg_string(wma_msg: u16) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mgmt_txrx_frame_hex_dump(frame_data: *mut core::ffi::c_void, frame_len: i32, is_tx: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_get_nbuf"]
    pub fn mgmt_txrx_get_nbuf(pdev: *mut wlan_objmgr_pdev, desc_id: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_get_vdev_id"]
    pub fn mgmt_txrx_get_vdev_id(pdev: *mut wlan_objmgr_pdev, desc_id: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_rx_handler"]
    pub fn mgmt_txrx_rx_handler(psoc: *mut wlan_objmgr_psoc, nbuf: *mut sk_buff, params: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_tx_completion_handler"]
    pub fn mgmt_txrx_tx_completion_handler(pdev: *mut wlan_objmgr_pdev, desc_id: u32, status: u32, params: *mut core::ffi::c_void) -> u32;
    pub fn ml_nlink_init_concurrency_link_request(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn ml_nlink_set_curr_force_inactive_state(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, link_bitmap: u16, ctrl: u32);
    pub fn mlme_cfg_get_eht_caps(psoc: *mut wlan_objmgr_psoc, eht_cap: *mut sDot11fIEeht_cap) -> u32;
    pub fn mlme_cfg_get_orig_eht_caps(psoc: *mut wlan_objmgr_psoc, eht_cap: *mut sDot11fIEeht_cap) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_mlme_check_index_setparam"]
    pub fn mlme_check_index_setparam(param: *mut dev_set_param, paramid: u32, paramvalue: u32, index: u8, n_params: u8) -> u32;
    pub fn mlme_get_assoc_type(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_get_bigtk_support(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_get_dynamic_vdev_config(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains;
    pub fn mlme_get_ini_vdev_config(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains;
    pub fn mlme_get_max_reg_power(vdev: *mut wlan_objmgr_vdev) -> i8;
    pub fn mlme_get_peer_mic_len(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, peer_mac: *mut u8, mic_len: *mut u8, mic_hdr_len: *mut u8) -> u32;
    pub fn mlme_get_peer_pmf_status(peer: *mut wlan_objmgr_peer) -> bool;
    pub fn mlme_get_psoc_ext_obj_fl(psoc: *mut wlan_objmgr_psoc, func: *const u8, line: u32) -> *mut wlan_mlme_psoc_ext_obj;
    pub fn mlme_get_roam_state(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn mlme_get_tx_power(vdev: *mut wlan_objmgr_vdev) -> i8;
    pub fn mlme_get_vdev_start_failed(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_get_vdev_stop_type(vdev: *mut wlan_objmgr_vdev, vdev_stop_type: *mut u32) -> u32;
    pub fn mlme_is_24ghz_twt_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn mlme_is_chan_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_is_connection_fail(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_is_twt_disable_info_frame(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn mlme_set_chan_switch_in_progress(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_connection_fail(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_hb_ap_rssi(vdev: *mut wlan_objmgr_vdev, val: u32) -> u32;
    pub fn mlme_set_max_reg_power(vdev: *mut wlan_objmgr_vdev, max_reg_power: i8) -> u32;
    pub fn mlme_set_peer_pmf_status(peer: *mut wlan_objmgr_peer, is_pmf_enabled: bool);
    pub fn mlme_set_roam_reason_better_ap(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_tgt_wpa3_roam_cap(psoc: *mut wlan_objmgr_psoc, akm_bitmap: u32) -> u32;
    pub fn mlme_set_tx_power(vdev: *mut wlan_objmgr_vdev, tx_power: i8) -> u32;
    pub fn mlme_set_vdev_start_failed(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlme_set_vdev_stop_type(vdev: *mut wlan_objmgr_vdev, vdev_stop_type: u32) -> u32;
    pub fn mlme_sr_update(vdev: *mut wlan_objmgr_vdev, enable: bool);
    pub fn mlme_vdev_del_resp(vdev_id: u8);
    pub fn mlme_vdev_self_peer_delete_resp(param: *mut del_vdev_params);
    pub fn mlme_vdev_uses_self_peer(vdev_type: u32, vdev_subtype: u32) -> bool;
    pub fn mlo_get_single_link_ml_roaming(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlo_get_sta_link_mac_addr(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind, link_mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn mlo_is_roaming_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: i32) -> *mut mlo_link_info;
    pub fn mlo_mgr_ml_peer_exist_on_diff_ml_ctx(peer_addr: *mut u8, peer_vdev_id: *mut u8) -> bool;
    pub fn mlo_mgr_num_roam_links(vdev: *mut wlan_objmgr_vdev) -> u8;
    pub fn mlo_mgr_update_csa_link_info(pdev: *mut wlan_objmgr_pdev, mlo_dev_ctx: *mut wlan_mlo_dev_context, csa_param: *mut csa_offload_params, link_id: u8) -> bool;
    pub fn mlo_roam_get_bssid_chan_for_link(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind, bssid: *mut qdf_mac_addr, chan: *mut wmi_channel) -> u32;
    pub fn mlo_roam_get_chan_freq(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind) -> u32;
    pub fn osif_psoc_sync_destroy(psoc_sync: *mut osif_psoc_sync);
    pub fn osif_psoc_sync_trans_stop(psoc_sync: *mut osif_psoc_sync);
    pub fn osif_psoc_sync_unregister(dev: *mut device) -> *mut osif_psoc_sync;
    pub fn osif_psoc_sync_wait_for_ops(psoc_sync: *mut osif_psoc_sync);
    pub fn pci_read_config_dword(dev: *const pci_dev, r#where: i32, val: *mut u32) -> i32;
    pub fn pci_read_config_word(dev: *const pci_dev, r#where: i32, val: *mut u16) -> i32;
    pub fn pci_write_config_dword(dev: *const pci_dev, r#where: i32, val: u32) -> i32;
    pub fn pci_write_config_word(dev: *const pci_dev, r#where: i32, val: u16) -> i32;
    pub fn pe_delete_session(mac_ctx: *mut mac_context, session: *mut pe_session);
    pub fn pe_find_session_by_vdev_id(mac: *mut mac_context, vdev_id: u8) -> *mut pe_session;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pfrm_disable_irq_nosync"]
    pub fn pfrm_disable_irq_nosync(dev: *mut device, irq: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pfrm_enable_irq"]
    pub fn pfrm_enable_irq(dev: *mut device, irq: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pfrm_free_irq"]
    pub fn pfrm_free_irq(dev: *mut device, irq: i32, ctx: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pfrm_request_irq"]
    pub fn pfrm_request_irq(dev: *mut device, ce_id: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, ctx: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_allow_l1"]
    pub fn pld_ipci_allow_l1(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_athdiag_read"]
    pub fn pld_ipci_athdiag_read(dev: *mut device, offset: u32, memtype: u32, datalen: u32, output: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_athdiag_write"]
    pub fn pld_ipci_athdiag_write(dev: *mut device, offset: u32, memtype: u32, datalen: u32, input: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_audio_is_direct_link_supported"]
    pub fn pld_ipci_audio_is_direct_link_supported(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_audio_smmu_map"]
    pub fn pld_ipci_audio_smmu_map(dev: *mut device, paddr: u64, iova: u64, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_audio_smmu_unmap"]
    pub fn pld_ipci_audio_smmu_unmap(dev: *mut device, iova: u64, size: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_exit_power_save"]
    pub fn pld_ipci_exit_power_save(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_force_assert_target"]
    pub fn pld_ipci_force_assert_target(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_force_wake_release"]
    pub fn pld_ipci_force_wake_release(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_force_wake_request"]
    pub fn pld_ipci_force_wake_request(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_direct_link_sid"]
    pub fn pld_ipci_get_direct_link_sid(dev: *mut device, sid: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_dump_inprogress"]
    pub fn pld_ipci_get_dump_inprogress(dev: *mut device, val: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_fw_lpass_shared_mem"]
    pub fn pld_ipci_get_fw_lpass_shared_mem(dev: *mut device, iova: *mut u64, size: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_msi_address"]
    pub fn pld_ipci_get_msi_address(dev: *mut device, msi_addr_low: *mut u32, msi_addr_high: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_msi_irq"]
    pub fn pld_ipci_get_msi_irq(dev: *mut device, vector: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_thermal_state"]
    pub fn pld_ipci_get_thermal_state(dev: *mut device, thermal_state: *mut u64, mon_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_get_user_msi_assignment"]
    pub fn pld_ipci_get_user_msi_assignment(dev: *mut device, user_name: *mut u8, num_vectors: *mut i32, user_base_data: *mut u32, base_vector: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_idle_restart"]
    pub fn pld_ipci_idle_restart(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_idle_shutdown"]
    pub fn pld_ipci_idle_shutdown(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_audio_shared_iommu_group"]
    pub fn pld_ipci_is_audio_shared_iommu_group(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_device_awake"]
    pub fn pld_ipci_is_device_awake(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_direct_link_supported"]
    pub fn pld_ipci_is_direct_link_supported(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_fw_down"]
    pub fn pld_ipci_is_fw_down(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_is_pci_ep_awake"]
    pub fn pld_ipci_is_pci_ep_awake(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_mhi_state"]
    pub fn pld_ipci_mhi_state(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_power_off"]
    pub fn pld_ipci_power_off(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_power_on"]
    pub fn pld_ipci_power_on(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_prevent_l1"]
    pub fn pld_ipci_prevent_l1(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_qmi_send"]
    pub fn pld_ipci_qmi_send(dev: *mut device, r#type: i32, cmd: *mut core::ffi::c_void, cmd_len: i32, cb_ctx: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_register_qmi_ind"]
    pub fn pld_ipci_register_qmi_ind(dev: *mut device, cb_ctx: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_request_bus_bandwidth"]
    pub fn pld_ipci_request_bus_bandwidth(dev: *mut device, bandwidth: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_set_fw_log_mode"]
    pub fn pld_ipci_set_fw_log_mode(dev: *mut device, fw_log_mode: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_smmu_get_domain"]
    pub fn pld_ipci_smmu_get_domain(dev: *mut device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_smmu_map"]
    pub fn pld_ipci_smmu_map(dev: *mut device, paddr: u64, iova_addr: *mut u32, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_smmu_unmap"]
    pub fn pld_ipci_smmu_unmap(dev: *mut device, iova_addr: u32, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_thermal_register"]
    pub fn pld_ipci_thermal_register(dev: *mut device, max_state: u64, mon_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_ipci_thermal_unregister"]
    pub fn pld_ipci_thermal_unregister(dev: *mut device, mon_id: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pci_get_thermal_state"]
    pub fn pld_pci_get_thermal_state(dev: *mut device, thermal_state: *mut u64, mon_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pci_thermal_register"]
    pub fn pld_pci_thermal_register(dev: *mut device, max_state: u64, mon_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pci_thermal_unregister"]
    pub fn pld_pci_thermal_unregister(dev: *mut device, mon_id: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_allow_l1"]
    pub fn pld_pcie_allow_l1(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_athdiag_read"]
    pub fn pld_pcie_athdiag_read(dev: *mut device, offset: u32, memtype: u32, datalen: u32, output: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_athdiag_write"]
    pub fn pld_pcie_athdiag_write(dev: *mut device, offset: u32, memtype: u32, datalen: u32, input: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_audio_is_direct_link_supported"]
    pub fn pld_pcie_audio_is_direct_link_supported(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_audio_smmu_map"]
    pub fn pld_pcie_audio_smmu_map(dev: *mut device, paddr: u64, iova: u64, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_audio_smmu_unmap"]
    pub fn pld_pcie_audio_smmu_unmap(dev: *mut device, iova: u64, size: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_auto_resume"]
    pub fn pld_pcie_auto_resume(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_auto_suspend"]
    pub fn pld_pcie_auto_suspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_collect_rddm"]
    pub fn pld_pcie_collect_rddm(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_device_crashed"]
    pub fn pld_pcie_device_crashed(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_device_self_recovery"]
    pub fn pld_pcie_device_self_recovery(dev: *mut device, reason: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_assert_target"]
    pub fn pld_pcie_force_assert_target(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_wake_release"]
    pub fn pld_pcie_force_wake_release(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_wake_request"]
    pub fn pld_pcie_force_wake_request(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_force_wake_request_sync"]
    pub fn pld_pcie_force_wake_request_sync(dev: *mut device, timeout_us: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_disable_irq"]
    pub fn pld_pcie_fw_sim_disable_irq(dev: *mut device, irq: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_enable_irq"]
    pub fn pld_pcie_fw_sim_enable_irq(dev: *mut device, irq: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_exit_power_save"]
    pub fn pld_pcie_fw_sim_exit_power_save(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_free_irq"]
    pub fn pld_pcie_fw_sim_free_irq(dev: *mut device, ce_id: u32, ctx: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_irq"]
    pub fn pld_pcie_fw_sim_get_irq(dev: *mut device, ce_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_msi_address"]
    pub fn pld_pcie_fw_sim_get_msi_address(dev: *mut device, msi_addr_low: *mut u32, msi_addr_high: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_msi_irq"]
    pub fn pld_pcie_fw_sim_get_msi_irq(dev: *mut device, vector: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_platform_cap"]
    pub fn pld_pcie_fw_sim_get_platform_cap(dev: *mut device, cap: *mut pld_platform_cap) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_soc_info"]
    pub fn pld_pcie_fw_sim_get_soc_info(dev: *mut device, info: *mut pld_soc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_thermal_state"]
    pub fn pld_pcie_fw_sim_get_thermal_state(dev: *mut device, therm_state: *mut u64, mon_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_get_user_msi_assignment"]
    pub fn pld_pcie_fw_sim_get_user_msi_assignment(dev: *mut device, user_name: *mut u8, num_vectors: *mut i32, base_data: *mut u32, base_vector: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_idle_restart"]
    pub fn pld_pcie_fw_sim_idle_restart(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_idle_shutdown"]
    pub fn pld_pcie_fw_sim_idle_shutdown(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_read_config_word"]
    pub fn pld_pcie_fw_sim_read_config_word(dev: *mut device, offset: i32, val: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_register_driver"]
    pub fn pld_pcie_fw_sim_register_driver() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_request_irq"]
    pub fn pld_pcie_fw_sim_request_irq(dev: *mut device, irq: i32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_thermal_register"]
    pub fn pld_pcie_fw_sim_thermal_register(dev: *mut device, max_state: u64, mon_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_thermal_unregister"]
    pub fn pld_pcie_fw_sim_thermal_unregister(dev: *mut device, mon_id: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_unregister_driver"]
    pub fn pld_pcie_fw_sim_unregister_driver();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_wlan_disable"]
    pub fn pld_pcie_fw_sim_wlan_disable(dev: *mut device, mode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_fw_sim_wlan_enable"]
    pub fn pld_pcie_fw_sim_wlan_enable(dev: *mut device, cfg: *mut pld_wlan_enable_cfg, mode: u32, host_version: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_ce_id"]
    pub fn pld_pcie_get_ce_id(dev: *mut device, irq: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_direct_link_sid"]
    pub fn pld_pcie_get_direct_link_sid(dev: *mut device, sid: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_dump_inprogress"]
    pub fn pld_pcie_get_dump_inprogress(dev: *mut device, val: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_fw_files_for_target"]
    pub fn pld_pcie_get_fw_files_for_target(dev: *mut device, pfw_files: *mut pld_fw_files, target_type: u32, target_version: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_fw_lpass_shared_mem"]
    pub fn pld_pcie_get_fw_lpass_shared_mem(dev: *mut device, iova: *mut u64, size: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_fw_ptr"]
    pub fn pld_pcie_get_fw_ptr(dev: *mut device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_msi_address"]
    pub fn pld_pcie_get_msi_address(dev: *mut device, msi_addr_low: *mut u32, msi_addr_high: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_msi_irq"]
    pub fn pld_pcie_get_msi_irq(dev: *mut device, vector: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_pci_slot"]
    pub fn pld_pcie_get_pci_slot(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_platform_cap"]
    pub fn pld_pcie_get_platform_cap(dev: *mut device, cap: *mut pld_platform_cap) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_reg_dump"]
    pub fn pld_pcie_get_reg_dump(dev: *mut device, buf: *mut u8, len: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_sha_hash"]
    pub fn pld_pcie_get_sha_hash(dev: *mut device, data: *const u8, data_len: u32, hash_idx: *mut u8, out: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_soc_info"]
    pub fn pld_pcie_get_soc_info(dev: *mut device, info: *mut pld_soc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_user_msi_assignment"]
    pub fn pld_pcie_get_user_msi_assignment(dev: *mut device, user_name: *mut u8, num_vectors: *mut i32, user_base_data: *mut u32, base_vector: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_virt_ramdump_mem"]
    pub fn pld_pcie_get_virt_ramdump_mem(dev: *mut device, size: *mut u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_get_wifi_kobj"]
    pub fn pld_pcie_get_wifi_kobj(dev: *mut device) -> *mut kobject;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_idle_restart"]
    pub fn pld_pcie_idle_restart(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_idle_shutdown"]
    pub fn pld_pcie_idle_shutdown(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_intr_notify_q6"]
    pub fn pld_pcie_intr_notify_q6(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_audio_shared_iommu_group"]
    pub fn pld_pcie_is_audio_shared_iommu_group(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_device_awake"]
    pub fn pld_pcie_is_device_awake(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_direct_link_supported"]
    pub fn pld_pcie_is_direct_link_supported(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_drv_connected"]
    pub fn pld_pcie_is_drv_connected(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_fw_down"]
    pub fn pld_pcie_is_fw_down(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_ipa_shared_smmu_enable"]
    pub fn pld_pcie_is_ipa_shared_smmu_enable(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_is_one_msi"]
    pub fn pld_pcie_is_one_msi(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_link_down"]
    pub fn pld_pcie_link_down(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_lock_reg_window"]
    pub fn pld_pcie_lock_reg_window(dev: *mut device, flags: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_platform_driver_support"]
    pub fn pld_pcie_platform_driver_support() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_prevent_l1"]
    pub fn pld_pcie_prevent_l1(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_qmi_send"]
    pub fn pld_pcie_qmi_send(dev: *mut device, r#type: i32, cmd: *mut core::ffi::c_void, cmd_len: i32, cb_ctx: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_qmi_send_get"]
    pub fn pld_pcie_qmi_send_get(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_qmi_send_put"]
    pub fn pld_pcie_qmi_send_put(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_register_driver"]
    pub fn pld_pcie_register_driver() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_register_qmi_ind"]
    pub fn pld_pcie_register_qmi_ind(dev: *mut device, cb_ctx: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_release_virt_ramdump_mem"]
    pub fn pld_pcie_release_virt_ramdump_mem(address: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_remove_pm_qos"]
    pub fn pld_pcie_remove_pm_qos(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_request_bus_bandwidth"]
    pub fn pld_pcie_request_bus_bandwidth(dev: *mut device, bandwidth: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_request_pm_qos"]
    pub fn pld_pcie_request_pm_qos(dev: *mut device, qos_val: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_reset_tsf_sync_period"]
    pub fn pld_pcie_reset_tsf_sync_period(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_schedule_recovery_work"]
    pub fn pld_pcie_schedule_recovery_work(dev: *mut device, reason: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_fw_log_mode"]
    pub fn pld_pcie_set_fw_log_mode(dev: *mut device, fw_log_mode: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_gen_speed"]
    pub fn pld_pcie_set_gen_speed(dev: *mut device, pcie_gen_speed: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_tsf_sync_period"]
    pub fn pld_pcie_set_tsf_sync_period(dev: *mut device, val: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_set_wfc_mode"]
    pub fn pld_pcie_set_wfc_mode(dev: *mut device, wfc_mode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_smmu_get_domain"]
    pub fn pld_pcie_smmu_get_domain(dev: *mut device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_smmu_map"]
    pub fn pld_pcie_smmu_map(dev: *mut device, paddr: u64, iova_addr: *mut u32, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_smmu_unmap"]
    pub fn pld_pcie_smmu_unmap(dev: *mut device, iova_addr: u32, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_unlock_reg_window"]
    pub fn pld_pcie_unlock_reg_window(dev: *mut device, flags: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_unregister_driver"]
    pub fn pld_pcie_unregister_driver();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_disable"]
    pub fn pld_pcie_wlan_disable(dev: *mut device, mode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_enable"]
    pub fn pld_pcie_wlan_enable(dev: *mut device, config: *mut pld_wlan_enable_cfg, mode: u32, host_version: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_hw_enable"]
    pub fn pld_pcie_wlan_hw_enable() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_pcie_wlan_pm_control"]
    pub fn pld_pcie_wlan_pm_control(dev: *mut device, vote: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_device_crashed"]
    pub fn pld_sdio_device_crashed(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_device_self_recovery"]
    pub fn pld_sdio_device_self_recovery(dev: *mut device);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_get_fw_files_for_target"]
    pub fn pld_sdio_get_fw_files_for_target(pfw_files: *mut pld_fw_files, target_type: u32, target_version: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_get_virt_ramdump_mem"]
    pub fn pld_sdio_get_virt_ramdump_mem(dev: *mut device, size: *mut u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_is_fw_dump_skipped"]
    pub fn pld_sdio_is_fw_dump_skipped() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_platform_driver_support"]
    pub fn pld_sdio_platform_driver_support() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_register_driver"]
    pub fn pld_sdio_register_driver() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_release_virt_ramdump_mem"]
    pub fn pld_sdio_release_virt_ramdump_mem(address: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_unregister_driver"]
    pub fn pld_sdio_unregister_driver();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_sdio_wlan_enable"]
    pub fn pld_sdio_wlan_enable(dev: *mut device, config: *mut pld_wlan_enable_cfg, mode: u32, host_version: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_athdiag_read"]
    pub fn pld_snoc_athdiag_read(dev: *mut device, offset: u32, memtype: u32, datalen: u32, output: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_athdiag_write"]
    pub fn pld_snoc_athdiag_write(dev: *mut device, offset: u32, memtype: u32, datalen: u32, input: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_ce_free_irq"]
    pub fn pld_snoc_ce_free_irq(dev: *mut device, ce_id: u32, ctx: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_ce_request_irq"]
    pub fn pld_snoc_ce_request_irq(dev: *mut device, ce_id: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, ctx: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_disable_irq"]
    pub fn pld_snoc_disable_irq(dev: *mut device, ce_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_enable_irq"]
    pub fn pld_snoc_enable_irq(dev: *mut device, ce_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_force_assert_target"]
    pub fn pld_snoc_force_assert_target(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_ce_free_irq"]
    pub fn pld_snoc_fw_sim_ce_free_irq(dev: *mut device, ce_id: u32, ctx: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_ce_request_irq"]
    pub fn pld_snoc_fw_sim_ce_request_irq(dev: *mut device, ce_id: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, ctx: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_disable_irq"]
    pub fn pld_snoc_fw_sim_disable_irq(dev: *mut device, ce_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_enable_irq"]
    pub fn pld_snoc_fw_sim_enable_irq(dev: *mut device, ce_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_get_ce_id"]
    pub fn pld_snoc_fw_sim_get_ce_id(dev: *mut device, irq: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_get_irq"]
    pub fn pld_snoc_fw_sim_get_irq(dev: *mut device, ce_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_get_soc_info"]
    pub fn pld_snoc_fw_sim_get_soc_info(dev: *mut device, info: *mut pld_soc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_idle_restart"]
    pub fn pld_snoc_fw_sim_idle_restart(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_idle_shutdown"]
    pub fn pld_snoc_fw_sim_idle_shutdown(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_is_fw_down"]
    pub fn pld_snoc_fw_sim_is_fw_down(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_register_driver"]
    pub fn pld_snoc_fw_sim_register_driver() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_unregister_driver"]
    pub fn pld_snoc_fw_sim_unregister_driver();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_wlan_disable"]
    pub fn pld_snoc_fw_sim_wlan_disable(dev: *mut device, mode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_fw_sim_wlan_enable"]
    pub fn pld_snoc_fw_sim_wlan_enable(dev: *mut device, cfg: *mut pld_wlan_enable_cfg, mode: u32, host_version: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_ce_id"]
    pub fn pld_snoc_get_ce_id(dev: *mut device, irq: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_device_config"]
    pub fn pld_snoc_get_device_config() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_irq"]
    pub fn pld_snoc_get_irq(dev: *mut device, ce_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_get_soc_info"]
    pub fn pld_snoc_get_soc_info(dev: *mut device, info: *mut pld_soc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_idle_restart"]
    pub fn pld_snoc_idle_restart(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_idle_shutdown"]
    pub fn pld_snoc_idle_shutdown(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_fw_down"]
    pub fn pld_snoc_is_fw_down(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_fw_rejuvenate"]
    pub fn pld_snoc_is_fw_rejuvenate() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_pdr"]
    pub fn pld_snoc_is_pdr() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_is_qmi_disable"]
    pub fn pld_snoc_is_qmi_disable(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_power_off"]
    pub fn pld_snoc_power_off(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_power_on"]
    pub fn pld_snoc_power_on(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_register_driver"]
    pub fn pld_snoc_register_driver() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_set_fw_log_mode"]
    pub fn pld_snoc_set_fw_log_mode(dev: *mut device, fw_log_mode: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_smmu_get_domain"]
    pub fn pld_snoc_smmu_get_domain(dev: *mut device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_smmu_map"]
    pub fn pld_snoc_smmu_map(dev: *mut device, paddr: u64, iova_addr: *mut u32, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_smmu_unmap"]
    pub fn pld_snoc_smmu_unmap(dev: *mut device, iova_addr: u32, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_socinfo_get_serial_number"]
    pub fn pld_snoc_socinfo_get_serial_number(dev: *mut device) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_unregister_driver"]
    pub fn pld_snoc_unregister_driver();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_wlan_disable"]
    pub fn pld_snoc_wlan_disable(dev: *mut device, mode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_snoc_wlan_enable"]
    pub fn pld_snoc_wlan_enable(dev: *mut device, config: *mut pld_wlan_enable_cfg, mode: u32, host_version: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_athdiag_read"]
    pub fn pld_usb_athdiag_read(dev: *mut device, offset: u32, memtype: u32, datalen: u32, output: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_athdiag_write"]
    pub fn pld_usb_athdiag_write(dev: *mut device, offset: u32, memtype: u32, datalen: u32, input: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_get_fw_files_for_target"]
    pub fn pld_usb_get_fw_files_for_target(pfw_files: *mut pld_fw_files, target_type: u32, target_version: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_is_fw_down"]
    pub fn pld_usb_is_fw_down(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_register_driver"]
    pub fn pld_usb_register_driver() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_unregister_driver"]
    pub fn pld_usb_unregister_driver();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_pld_usb_wlan_enable"]
    pub fn pld_usb_wlan_enable(dev: *mut device, config: *mut pld_wlan_enable_cfg, mode: u32, host_version: *const u8) -> i32;
    pub fn pmo_get_wow_suspend_type(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn pmo_register_get_beacon_interval_callback(psoc: *mut wlan_objmgr_psoc, handler: Option<unsafe extern "C" fn(u8, *mut u16) -> u32>) -> u32;
    pub fn pmo_register_get_dtim_period_callback(psoc: *mut wlan_objmgr_psoc, handler: Option<unsafe extern "C" fn(u8, *mut u8) -> u32>) -> u32;
    pub fn pmo_register_get_pause_bitmap(psoc: *mut wlan_objmgr_psoc, handler: Option<unsafe extern "C" fn(u8) -> u16>) -> u32;
    pub fn pmo_register_is_device_in_low_pwr_mode(psoc: *mut wlan_objmgr_psoc, handler: Option<unsafe extern "C" fn(u8) -> bool>) -> u32;
    pub fn pmo_register_pause_bitmap_notifier(psoc: *mut wlan_objmgr_psoc, handler: Option<unsafe extern "C" fn(u8, u16)>) -> u32;
    pub fn pmo_unregister_get_beacon_interval_callback(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn pmo_unregister_get_dtim_period_callback(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn pmo_unregister_get_pause_bitmap(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn pmo_unregister_is_device_in_low_pwr_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn pmo_unregister_pause_bitmap_notifier(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_dump_channel_list(len: u32, pcl_channels: *mut u32, pcl_weight: *mut u8) -> bool;
    pub fn policy_mgr_find_if_fw_supports_dbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_find_if_hwlist_has_dbs(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_get_dynamic_mcc_adaptive_sch(psoc: *mut wlan_objmgr_psoc, dynamic_mcc_adaptive_sched: *mut bool) -> u32;
    pub fn policy_mgr_get_hw_mode_from_idx(psoc: *mut wlan_objmgr_psoc, idx: u32, hw_mode: *mut policy_mgr_hw_mode_params) -> u32;
    pub fn policy_mgr_get_max_conc_cxns(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_sap_go_count_on_mac(psoc: *mut wlan_objmgr_psoc, list: *mut u32, mac_id: u8) -> u32;
    pub fn policy_mgr_get_sbs_cfg(psoc: *mut wlan_objmgr_psoc, sbs: *mut bool) -> u32;
    pub fn policy_mgr_get_valid_chan_weights(psoc: *mut wlan_objmgr_psoc, weight: *mut policy_mgr_pcl_chan_weights, mode: u32, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn policy_mgr_hw_mode_transition_cb(old_hw_mode_index: u32, new_hw_mode_index: u32, num_vdev_mac_entries: u32, vdev_mac_map: *mut policy_mgr_vdev_mac_map, num_mac_freq: u32, mac_freq_range: *mut policy_mgr_pdev_mac_freq_map, context: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_init_dbs_config(psoc: *mut wlan_objmgr_psoc, scan_config: u32, fw_config: u32);
    pub fn policy_mgr_init_dbs_hw_mode(psoc: *mut wlan_objmgr_psoc, num_dbs_hw_modes: u32, ev_wlan_dbs_hw_mode_list: *mut u32);
    pub fn policy_mgr_init_sbs_fw_config(psoc: *mut wlan_objmgr_psoc, fw_config: u32);
    pub fn policy_mgr_is_6ghz_conc_mode_supported(psoc: *mut wlan_objmgr_psoc, mode: u32) -> bool;
    pub fn policy_mgr_is_dbs_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_dual_mac_disabled_in_ini(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_emlsr_sta_concurrency_present(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_dbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hwmode_offload_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_chan_valid_for_connect_and_roam(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn policy_mgr_is_vdev_ll_lt_sap(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> bool;
    pub fn policy_mgr_ml_link_vdev_need_to_be_disabled(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, peer_assoc: bool) -> bool;
    pub fn policy_mgr_set_ch_select_plcy(psoc: *mut wlan_objmgr_psoc, ch_select_policy: u32) -> u32;
    pub fn policy_mgr_set_dual_mac_feature(psoc: *mut wlan_objmgr_psoc, dual_mac_feature: u8) -> u32;
    pub fn policy_mgr_set_max_conc_cxns(psoc: *mut wlan_objmgr_psoc, max_conc_cxns: u32) -> u32;
    pub fn policy_mgr_update_dbs_fw_config(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_update_dbs_req_config(psoc: *mut wlan_objmgr_psoc, scan_config: u32, fw_mode_config: u32);
    pub fn policy_mgr_update_dbs_scan_config(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_update_hw_mode_index(psoc: *mut wlan_objmgr_psoc, new_hw_mode_index: u32);
    pub fn policy_mgr_update_hw_mode_list(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    pub fn policy_mgr_update_new_hw_mode_index(psoc: *mut wlan_objmgr_psoc, new_hw_mode_index: u32);
    pub fn policy_mgr_update_old_hw_mode_index(psoc: *mut wlan_objmgr_psoc, old_hw_mode_index: u32);
    pub fn policy_mgr_update_sbs_freq(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn qdf_aligned_malloc_fl(size: *mut u32, vaddr_unaligned: *mut *mut core::ffi::c_void, paddr_unaligned: *mut u64, paddr_aligned: *mut u64, align: u32, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_alloc_high_prior_ordered_workqueue"]
    pub fn qdf_alloc_high_prior_ordered_workqueue(name: *mut u8) -> *mut workqueue_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_dec"]
    pub fn qdf_atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_dec_return"]
    pub fn qdf_atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_inc"]
    pub fn qdf_atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_inc_return"]
    pub fn qdf_atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_init"]
    pub fn qdf_atomic_init(v: *mut atomic_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_read"]
    pub fn qdf_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_set"]
    pub fn qdf_atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_sub"]
    pub fn qdf_atomic_sub(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_test_bit"]
    pub fn qdf_atomic_test_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_cancel_work"]
    pub fn qdf_cancel_work(work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_copy_macaddr"]
    pub fn qdf_copy_macaddr(dst_addr: *mut qdf_mac_addr, src_addr: *const qdf_mac_addr);
    pub fn qdf_cpumask_clear(dstp: *mut cpumask);
    pub fn qdf_cpumask_copy(dstp: *mut cpumask, srcp: *const cpumask);
    pub fn qdf_cpumask_empty(srcp: *const cpumask) -> bool;
    pub fn qdf_cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_create_work"]
    pub fn qdf_create_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_destroy_work"]
    pub fn qdf_destroy_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_destroy_workqueue"]
    pub fn qdf_destroy_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_disable_work"]
    pub fn qdf_disable_work(work: *mut __qdf_work_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_do_div_rem"]
    pub fn qdf_do_div_rem(dividend: u64, divisor: u32) -> u64;
    pub fn qdf_ether_addr_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void);
    pub fn qdf_event_create(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_destroy(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_reset(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set(event: *mut qdf_evt) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_flush_work"]
    pub fn qdf_flush_work(work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_flush_workqueue"]
    pub fn qdf_flush_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_cpu"]
    pub fn qdf_get_cpu() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_log_timestamp"]
    pub fn qdf_get_log_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_lower_32_bits"]
    pub fn qdf_get_lower_32_bits(addr: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_monotonic_boottime"]
    pub fn qdf_get_monotonic_boottime() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_system_uptime"]
    pub fn qdf_get_system_uptime() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_upper_32_bits"]
    pub fn qdf_get_upper_32_bits(addr: u64) -> u32;
    pub fn qdf_is_drv_connected() -> bool;
    pub fn qdf_is_fw_down() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_broadcast"]
    pub fn qdf_is_macaddr_broadcast(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_equal"]
    pub fn qdf_is_macaddr_equal(mac_addr1: *const qdf_mac_addr, mac_addr2: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_group"]
    pub fn qdf_is_macaddr_group(mac_addr: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_zero"]
    pub fn qdf_is_macaddr_zero(mac_addr: *const qdf_mac_addr) -> bool;
    pub fn qdf_is_recovering() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_list_create"]
    pub fn qdf_list_create(list: *mut qdf_list_s, max_size: u32);
    pub fn qdf_list_insert_back(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_peek_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_peek_next(list: *mut qdf_list_s, node: *mut list_head, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_node(list: *mut qdf_list_s, node_to_remove: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_list_size"]
    pub fn qdf_list_size(list: *mut qdf_list_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_log_timestamp_to_usecs"]
    pub fn qdf_log_timestamp_to_usecs(time: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_lro_deinit"]
    pub fn qdf_lro_deinit(lro_ctx: *mut qdf_lro_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_lro_init"]
    pub fn qdf_lro_init() -> *mut qdf_lro_s;
    pub fn qdf_mc_timer_destroy(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_get_system_ticks() -> u64;
    pub fn qdf_mc_timer_get_system_time() -> u64;
    pub fn qdf_mc_timer_init(timer: *mut qdf_mc_timer_s, timer_type: u32, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data: *mut core::ffi::c_void) -> u32;
    pub fn qdf_mc_timer_start(timer: *mut qdf_mc_timer_s, expiration_time: u32) -> u32;
    pub fn qdf_mc_timer_stop(timer: *mut qdf_mc_timer_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_mdelay"]
    pub fn qdf_mdelay(msecs: i32);
    pub fn qdf_mem_cmp(left: *const core::ffi::c_void, right: *const core::ffi::c_void, size: u64) -> i32;
    pub fn qdf_mem_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_dma_sync_single_for_device(osdev: *mut __qdf_device, bus_addr: u64, size: u64, direction: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_mem_map_nbytes_single"]
    pub fn qdf_mem_map_nbytes_single(osdev: *mut __qdf_device, buf: *mut core::ffi::c_void, dir: u32, nbytes: i32, phy_addr: *mut u64) -> u32;
    pub fn qdf_mem_move(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_set(ptr: *mut core::ffi::c_void, num_bytes: u32, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_mem_unmap_nbytes_single"]
    pub fn qdf_mem_unmap_nbytes_single(osdev: *mut __qdf_device, phy_addr: u64, dir: u32, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_mem_zero"]
    pub fn qdf_mem_zero(ptr: *mut core::ffi::c_void, num_bytes: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_minidump_log"]
    pub fn qdf_minidump_log(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_minidump_remove"]
    pub fn qdf_minidump_remove(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    pub fn qdf_mutex_acquire(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_create(lock: *mut qdf_lock_s, func: *const u8, line: i32) -> u32;
    pub fn qdf_mutex_destroy(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_release(lock: *mut qdf_lock_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_alloc_fl"]
    pub fn qdf_nbuf_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, prio: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data"]
    pub fn qdf_nbuf_data(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_arp_subtype"]
    pub fn qdf_nbuf_data_get_arp_subtype(data: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_dhcp_subtype"]
    pub fn qdf_nbuf_data_get_dhcp_subtype(data: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_eapol_subtype"]
    pub fn qdf_nbuf_data_get_eapol_subtype(data: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_icmp_subtype"]
    pub fn qdf_nbuf_data_get_icmp_subtype(data: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_icmpv6_subtype"]
    pub fn qdf_nbuf_data_get_icmpv6_subtype(data: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_ipv4_proto"]
    pub fn qdf_nbuf_data_get_ipv4_proto(data: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_ipv6_proto"]
    pub fn qdf_nbuf_data_get_ipv6_proto(data: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_is_ipv4_dhcp_pkt"]
    pub fn qdf_nbuf_data_is_ipv4_dhcp_pkt(data: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_dma_clean_range"]
    pub fn qdf_nbuf_dma_clean_range(buf_start: *const core::ffi::c_void, buf_end: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_dma_inv_range"]
    pub fn qdf_nbuf_dma_inv_range(buf_start: *const core::ffi::c_void, buf_end: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_free"]
    pub fn qdf_nbuf_free(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_get_frag_is_wordstream"]
    pub fn qdf_nbuf_get_frag_is_wordstream(buf: *mut sk_buff, frag_num: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_get_frag_len"]
    pub fn qdf_nbuf_get_frag_len(buf: *mut sk_buff, frag_num: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_get_frag_paddr"]
    pub fn qdf_nbuf_get_frag_paddr(buf: *mut sk_buff, frag_num: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_len"]
    pub fn qdf_nbuf_len(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_map_single"]
    pub fn qdf_nbuf_map_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_next"]
    pub fn qdf_nbuf_next(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_pull_head"]
    pub fn qdf_nbuf_pull_head(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_push_head"]
    pub fn qdf_nbuf_push_head(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_put_tail"]
    pub fn qdf_nbuf_put_tail(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_set_next"]
    pub fn qdf_nbuf_set_next(this_buf: *mut sk_buff, next_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_set_pktlen"]
    pub fn qdf_nbuf_set_pktlen(buf: *mut sk_buff, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_set_protocol"]
    pub fn qdf_nbuf_set_protocol(buf: *mut sk_buff, proto: u16);
    pub fn qdf_nbuf_set_state(nbuf: *mut sk_buff, current_state: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_trim_tail"]
    pub fn qdf_nbuf_trim_tail(buf: *mut sk_buff, size: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_unmap_single"]
    pub fn qdf_nbuf_unmap_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_queue_work"]
    pub fn qdf_queue_work(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct, work: *mut __qdf_work_t) -> bool;
    pub fn qdf_register_debug_callback(module_id: u32, qdf_state_infocb: Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>);
    pub fn qdf_runtime_lock_deinit(lock: *mut qdf_runtime_lock);
    pub fn qdf_runtime_pm_allow_suspend(lock: *mut qdf_runtime_lock) -> u32;
    pub fn qdf_runtime_pm_prevent_suspend(lock: *mut qdf_runtime_lock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_sched_work"]
    pub fn qdf_sched_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_set_dma_coherent_mask"]
    pub fn qdf_set_dma_coherent_mask(dev: *mut device, addr_bits: u8) -> i32;
    pub fn qdf_sleep(ms_interval: u32);
    pub fn qdf_sleep_uninterruptible(ms_interval: u32);
    pub fn qdf_sleep_us(us_interval: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_lock"]
    pub fn qdf_spin_lock(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_lock_bh"]
    pub fn qdf_spin_lock_bh(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_unlock"]
    pub fn qdf_spin_unlock(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_spin_unlock_bh"]
    pub fn qdf_spin_unlock_bh(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_acquire(lock: *mut qdf_spinlock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_spinlock_create"]
    pub fn qdf_spinlock_create(lock: *mut qdf_spinlock, func: *const u8, line: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_spinlock_destroy"]
    pub fn qdf_spinlock_destroy(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_release(lock: *mut qdf_spinlock) -> u32;
    pub fn qdf_ssr_driver_dump_register_region(region_name: *mut u8, region_buffer: *mut core::ffi::c_void, region_size: u64) -> u32;
    pub fn qdf_ssr_driver_dump_unregister_region(region_name: *mut u8) -> u32;
    pub fn qdf_status_from_os_return(rc: i32) -> u32;
    pub fn qdf_status_to_os_return(status: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_msecs_to_ticks"]
    pub fn qdf_system_msecs_to_ticks(msecs: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_ticks"]
    pub fn qdf_system_ticks() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_ticks_to_msecs"]
    pub fn qdf_system_ticks_to_msecs(clock_ticks: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_time_after_eq"]
    pub fn qdf_system_time_after_eq(a: u64, b: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_time_before"]
    pub fn qdf_system_time_before(a: u64, b: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_time_sched_clock"]
    pub fn qdf_time_sched_clock() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_free"]
    pub fn qdf_timer_free(timer: *mut __qdf_timer_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_init"]
    pub fn qdf_timer_init(hdl: *mut core::ffi::c_void, timer: *mut __qdf_timer_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, r#type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_mod"]
    pub fn qdf_timer_mod(timer: *mut __qdf_timer_t, msec: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_start"]
    pub fn qdf_timer_start(timer: *mut __qdf_timer_t, msec: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_timer_stop"]
    pub fn qdf_timer_stop(timer: *mut __qdf_timer_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_topology_physical_package_id"]
    pub fn qdf_topology_physical_package_id(cpu: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_trace_dp_ce_tasklet_sched_latency"]
    pub fn qdf_trace_dp_ce_tasklet_sched_latency(ce_id: u8, sched_latency: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_trace_dp_del_reg_write"]
    pub fn qdf_trace_dp_del_reg_write(srng_id: u8, enq_val: u32, deq_val: u32, enq_time: u64, deq_time: u64);
    pub fn qdf_trace_hex_dump(module: u32, level: u32, data: *mut core::ffi::c_void, buf_len: i32);
    pub fn qdf_trace_msg(module: u32, level: u32, str_format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_qdf_udelay"]
    pub fn qdf_udelay(usecs: i32);
    pub fn qdf_wait_for_event_completion(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wake_lock_acquire(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_release(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_timeout_acquire(lock: *mut qdf_wake_lock, msec: u32) -> u32;
    pub fn qdf_wow_wakeup_host_event(wow_wakeup_cause: u8);
    pub fn scheduler_post_message_debug(src_id: u32, dest_id: u32, que_id: u32, msg: *mut scheduler_msg, line: i32, func: *const u8) -> u32;
    pub fn scheduler_post_msg_by_priority(qid: u32, msg: *mut scheduler_msg, is_high_priority: bool) -> u32;
    pub fn sme_post_pe_message(mac_ctx: *mut mac_context, msg: *mut scheduler_msg) -> u32;
    pub fn target_if_alloc_psoc_tgt_info(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn target_if_cm_roam_event(scn: *mut core::ffi::c_void, event: *mut u8, len: u32) -> i32;
    pub fn target_if_cm_roam_vdev_disconnect_event_handler(scn: *mut core::ffi::c_void, event: *mut u8, len: u32) -> i32;
    pub fn target_if_flush_psoc_vdev_timers(psoc: *mut wlan_objmgr_psoc);
    pub fn target_if_free_psoc_tgt_info(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn target_if_fwol_notify_thermal_throttle(psoc: *mut wlan_objmgr_psoc, info: *mut thermal_throttle_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_conc_scan_config_bits"]
    pub fn target_if_get_conc_scan_config_bits(tgt_hdl: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_fw_config_bits"]
    pub fn target_if_get_fw_config_bits(tgt_hdl: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_fw_version"]
    pub fn target_if_get_fw_version(target_psoc_info: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_ht_cap_info"]
    pub fn target_if_get_ht_cap_info(target_psoc_info: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_max_frag_entry"]
    pub fn target_if_get_max_frag_entry(target_psoc_info: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_num_rf_chains"]
    pub fn target_if_get_num_rf_chains(target_psoc_info: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_phy_capability"]
    pub fn target_if_get_phy_capability(target_psoc_info: *mut target_psoc_info) -> i32;
    pub fn target_if_get_psoc_from_scn_hdl(scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_vht_cap_info"]
    pub fn target_if_get_vht_cap_info(target_psoc_info: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_get_wmi_fw_sub_feat_caps"]
    pub fn target_if_get_wmi_fw_sub_feat_caps(target_psoc_info: *mut target_psoc_info) -> i32;
    pub fn target_if_green_ap_register_egap_event_handler(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn target_if_green_ap_register_ll_ps_event_handler(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn target_if_mc_cp_get_mac_id(vdev_mlme: *mut vdev_mlme_obj) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_mgmt_rx_srng_update_support"]
    pub fn target_if_mgmt_rx_srng_update_support(psoc: *mut wlan_objmgr_psoc, wmi_handle: *mut wmi_unified);
    pub fn target_if_nan_rsp_handler(scn: *mut core::ffi::c_void, data: *mut u8, len: u32) -> i32;
    pub fn target_if_nlo_complete_handler(scn: *mut core::ffi::c_void, data: *mut u8, len: u32) -> i32;
    pub fn target_if_nlo_match_event_handler(scn: *mut core::ffi::c_void, data: *mut u8, len: u32) -> i32;
    pub fn target_if_phy_ch_width_to_wmi_chan_width(ch_width: u32) -> u32;
    pub fn target_if_pmkid_request_event_handler(scn: *mut core::ffi::c_void, event: *mut u8, len: u32) -> i32;
    pub fn target_if_pmo_gtk_offload_status_event(scn_handle: *mut core::ffi::c_void, event: *mut u8, len: u32) -> i32;
    pub fn target_if_register_legacy_service_ready_cb(service_ready_cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>) -> u32;
    pub fn target_if_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_roam_offload_register_events(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn target_if_roam_register_common_events(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_set_max_frag_entry"]
    pub fn target_if_set_max_frag_entry(target_psoc_info: *mut target_psoc_info, max_frag_entry: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_set_phy_capability"]
    pub fn target_if_set_phy_capability(target_psoc_info: *mut target_psoc_info, phy_capability: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_if_spectral_process_phyerr"]
    pub fn target_if_spectral_process_phyerr(pdev: *mut wlan_objmgr_pdev, data: *mut u8, datalen: u32, p_rfqual: *mut target_if_spectral_rfqual_info, p_chaninfo: *mut target_if_spectral_chan_info, tsf64: u64, acs_stats: *mut target_if_spectral_acs_stats);
    pub fn target_if_store_pdev_target_if_ctx(pdev_hdl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut wlan_objmgr_pdev>) -> u32;
    pub fn target_if_vdev_level_dcs_is_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn target_if_wmi_chan_width_to_phy_ch_width(ch_width: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_pdev_set_wmi_handle"]
    pub fn target_pdev_set_wmi_handle(pdev_info: *mut target_pdev_info, wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_dbr_ring_caps"]
    pub fn target_psoc_get_dbr_ring_caps(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_dbr_ring_caps;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_mac_phy_cap"]
    pub fn target_psoc_get_mac_phy_cap(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_mac_phy_caps;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_mac_phy_cap_ext2"]
    pub fn target_psoc_get_mac_phy_cap_ext2(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_mac_phy_caps_ext2;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_mac_phy_cap_ext2_for_mode"]
    pub fn target_psoc_get_mac_phy_cap_ext2_for_mode(psoc_info: *mut target_psoc_info, mode: u8) -> *mut wlan_psoc_host_mac_phy_caps_ext2;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_num_dbr_ring_caps"]
    pub fn target_psoc_get_num_dbr_ring_caps(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_num_hw_modes"]
    pub fn target_psoc_get_num_hw_modes(tgt_hdl: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_service_bitmap"]
    pub fn target_psoc_get_service_bitmap(psoc_info: *mut target_psoc_info) -> *mut u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_service_ext2_param"]
    pub fn target_psoc_get_service_ext2_param(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_service_ext2_param;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_service_ext_param"]
    pub fn target_psoc_get_service_ext_param(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_service_ext_param;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_target_caps"]
    pub fn target_psoc_get_target_caps(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_target_capability_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_total_mac_phy_cnt"]
    pub fn target_psoc_get_total_mac_phy_cnt(psoc_info: *mut target_psoc_info) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_wlan_res_cfg"]
    pub fn target_psoc_get_wlan_res_cfg(psoc_info: *mut target_psoc_info) -> *mut target_resource_config;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_device_mode"]
    pub fn target_psoc_set_device_mode(psoc_info: *mut target_psoc_info, device_mode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_htc_hdl"]
    pub fn target_psoc_set_htc_hdl(psoc_info: *mut target_psoc_info, htc_hdl: *mut opaque_htc_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_num_radios"]
    pub fn target_psoc_set_num_radios(psoc_info: *mut target_psoc_info, num_radios: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_target_type"]
    pub fn target_psoc_set_target_type(psoc_info: *mut target_psoc_info, target_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_set_wmi_hdl"]
    pub fn target_psoc_set_wmi_hdl(psoc_info: *mut target_psoc_info, wmi_hdl: *mut wmi_unified);
    pub fn tgt_send_mc_cp_stats_req(psoc: *mut wlan_objmgr_psoc, r#type: u32, req: *mut request_info) -> u32;
    pub fn ucfg_coex_psoc_get_btc_chain_mode(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_coex_send_btc_chain_mode(vdev: *mut wlan_objmgr_vdev, mode: u32) -> u32;
    pub fn ucfg_config_dcs_enable(psoc: *mut wlan_objmgr_psoc, mac_id: u32, interference_type: u8);
    pub fn ucfg_config_dcs_event_data(psoc: *mut wlan_objmgr_psoc, mac_id: u32, dcs_algorithm_process: bool);
    pub fn ucfg_dp_get_haps_config(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_dp_get_per_link_peer_stats(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, peer_stats: *mut cdp_peer_stats, peer_type: u32, num_link: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_dp_is_local_pkt_capture_enabled"]
    pub fn ucfg_dp_is_local_pkt_capture_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_ftm_time_sync_set_enable"]
    pub fn ucfg_ftm_time_sync_set_enable(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn ucfg_fwol_update_fw_cap_info(psoc: *mut wlan_objmgr_psoc, caps: *mut wlan_fwol_capability_info);
    pub fn ucfg_get_enable_sifs_burst(psoc: *mut wlan_objmgr_psoc, enable_sifs_burst: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_ipa_is_enabled"]
    pub fn ucfg_ipa_is_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_is_ftm_time_sync_enable"]
    pub fn ucfg_is_ftm_time_sync_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mc_cp_set_big_data_fw_support(psoc: *mut wlan_objmgr_psoc, enable: bool);
    pub fn ucfg_mc_cp_stats_get_psoc_wake_lock_stats(psoc: *mut wlan_objmgr_psoc, stats: *mut wake_lock_stats) -> u32;
    pub fn ucfg_mc_cp_stats_get_vdev_wake_lock_stats(vdev: *mut wlan_objmgr_vdev, stats: *mut wake_lock_stats) -> u32;
    pub fn ucfg_mc_cp_stats_inc_wake_lock_stats(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, reason: u32) -> u32;
    pub fn ucfg_mc_cp_stats_inc_wake_lock_stats_by_dst_addr(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dest_mac: *mut u8) -> u32;
    pub fn ucfg_mc_cp_stats_inc_wake_lock_stats_by_protocol(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, protocol: u32) -> u32;
    pub fn ucfg_mc_cp_stats_set_rate_flags(vdev: *mut wlan_objmgr_vdev, flags: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_mlme_get_connection_roaming_ini_present"]
    pub fn ucfg_mlme_get_connection_roaming_ini_present(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_mlme_get_delay_before_vdev_stop(psoc: *mut wlan_objmgr_psoc, val: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_mlme_get_peer_unmap_conf"]
    pub fn ucfg_mlme_get_peer_unmap_conf(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_mlme_get_sta_keepalive_method(psoc: *mut wlan_objmgr_psoc, val: *mut u32) -> u32;
    pub fn ucfg_mlme_set_mrsno_support(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_mlme_set_tgt_adaptive_11r_cap(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn ucfg_nan_is_vdev_creation_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_register_wma_callbacks(psoc: *mut wlan_objmgr_psoc, cb_obj: *mut nan_callbacks) -> i32;
    pub fn ucfg_nan_set_vdev_creation_supp_by_fw(psoc: *mut wlan_objmgr_psoc, set: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_ocb_config_channel"]
    pub fn ucfg_ocb_config_channel(pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_get_mode"]
    pub fn ucfg_pkt_capture_get_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_get_pktcap_mode"]
    pub fn ucfg_pkt_capture_get_pktcap_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_mgmt_tx"]
    pub fn ucfg_pkt_capture_mgmt_tx(pdev: *mut wlan_objmgr_pdev, nbuf: *mut sk_buff, chan_freq: u16, preamble_type: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_mgmt_tx_completion"]
    pub fn ucfg_pkt_capture_mgmt_tx_completion(pdev: *mut wlan_objmgr_pdev, desc_id: u32, status: u32, params: *mut mgmt_offload_event_params);
    pub fn ucfg_pmo_get_active_mc_bc_apf_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_active_uc_apf_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_apf_instruction_size(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_auto_power_fail_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_go_mode_bus_suspend(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_get_max_ps_poll(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_moddtim_user(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_pmo_get_moddtim_user_active(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_pmo_get_moddtim_user_enable(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_pmo_get_num_packet_filters(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_pmo_get_num_wow_filters(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_sap_mode_bus_suspend(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_get_sta_dynamic_dtim(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_sta_min_teles_dtim(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_sta_mod_dtim(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_sta_teles_dtim(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn ucfg_pmo_get_wow_bus_suspend(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_apf_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_configure_apf_per_screen_state(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_is_mc_addr_list_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_pmo_psoc_set_caps(psoc: *mut wlan_objmgr_psoc, caps: *mut pmo_device_caps) -> u32;
    pub fn ucfg_pmo_psoc_wakeup_host_event_received(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_pmo_set_moddtim_user_enable(vdev: *mut wlan_objmgr_vdev, value: bool);
    pub fn ucfg_reg_get_band(pdev: *mut wlan_objmgr_pdev, band_bitmap: *mut u32) -> u32;
    pub fn ucfg_wlan_dcs_cmd(psoc: *mut wlan_objmgr_psoc, mac_id: u32, is_host_pdev_id: bool) -> u32;
    pub fn ucfg_wlan_dcs_cmd_for_vdev(psoc: *mut wlan_objmgr_psoc, mac_id: u32, vdev_id: u8) -> u32;
    pub fn util_parse_bw_ind(bw_ind: *mut wlan_ie_bw_ind, ccfs0: *mut u8, ccfs1: *mut u8, ch_width: *mut u32, puncture_bitmap: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_utils_is_dfs_chan_for_freq"]
    pub fn utils_is_dfs_chan_for_freq(pdev: *mut wlan_objmgr_pdev, chan_freq: u32) -> bool;
    pub fn vdev_mgr_down_send(mlme_obj: *mut vdev_mlme_obj) -> u32;
    pub fn vdev_mgr_stop_send(mlme_obj: *mut vdev_mlme_obj) -> u32;
    pub fn vdev_mgr_up_send(mlme_obj: *mut vdev_mlme_obj) -> u32;
    pub fn wbuff_buff_get(hdl: *mut wbuff_mod_handle, pool_id: u8, len: u32, func_name: *const u8, line_num: u32) -> *mut sk_buff;
    pub fn wbuff_buff_put(buf: *mut sk_buff) -> *mut sk_buff;
    pub fn wbuff_module_deregister(hdl: *mut wbuff_mod_handle) -> u32;
    pub fn wbuff_module_register(req: *mut wbuff_alloc_request, num_pools: u8, reserve: i32, align: i32, module_id: u32) -> *mut wbuff_mod_handle;
    pub fn wifi_pos_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_wifi_pos_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wifi_pos_init_cir_cfr_rings"]
    pub fn wifi_pos_init_cir_cfr_rings(psoc: *mut wlan_objmgr_psoc, hal_soc: *mut core::ffi::c_void, num_mac: u8, buf: *mut core::ffi::c_void) -> u32;
    pub fn wifi_pos_register_get_fw_phy_mode_for_freq_cb(psoc: *mut wlan_objmgr_psoc, handler: Option<unsafe extern "C" fn(u32, u32, *mut u32)>) -> u32;
    pub fn wifi_pos_register_get_phy_mode_cb(psoc: *mut wlan_objmgr_psoc, handler: Option<unsafe extern "C" fn(u32, u32, *mut u32)>) -> u32;
    pub fn wlan_acquire_peer_key_wakelock(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut u8);
    pub fn wlan_cdp_set_peer_freq(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut u8, freq: u32, vdev_id: u8);
    pub fn wlan_cm_bss_peer_delete_ind(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_cm_bss_peer_delete_rsp(vdev: *mut wlan_objmgr_vdev, status: u32) -> u32;
    pub fn wlan_cm_check_mlo_roam_auth_status(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_cm_host_roam_start"]
    pub fn wlan_cm_host_roam_start(msg: *mut scheduler_msg) -> u32;
    pub fn wlan_cm_is_roam_sync_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_is_vdev_connected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_roam_started(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_roam_sync_inprogress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_roaming(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_roam_send_set_vdev_pcl(psoc: *mut wlan_objmgr_psoc, pcl_req: *mut set_pcl_req) -> u32;
    pub fn wlan_cm_set_sae_auth_ta(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, sae_auth_ta: qdf_mac_addr) -> u32;
    pub fn wlan_cm_store_mlo_roam_peer_address(pdev: *mut wlan_objmgr_pdev, auth_event: *mut auth_offload_event);
    pub fn wlan_cm_update_offload_ssid_from_candidate(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ap_bssid: *mut qdf_mac_addr) -> u32;
    pub fn wlan_cm_update_roam_states(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, value: u32, states: u32) -> u32;
    pub fn wlan_crypto_add_mmie(vdev: *mut wlan_objmgr_vdev, bfrm: *mut u8, len: u32) -> *mut u8;
    pub fn wlan_crypto_get_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_index: u8) -> *mut wlan_crypto_key;
    pub fn wlan_crypto_get_param(vdev: *mut wlan_objmgr_vdev, param: u32) -> i32;
    pub fn wlan_crypto_is_mmie_valid(vdev: *mut wlan_objmgr_vdev, frm: *mut u8, efrm: *mut u8) -> bool;
    pub fn wlan_crypto_set_peer_param(peer: *mut wlan_objmgr_peer, param: u32, value: u32) -> u32;
    pub fn wlan_dp_set_fisa_dynamic_aggr_size_support(dynamic_aggr_size_support: bool);
    pub fn wlan_dp_set_fst_in_cmem(fst_in_cmem: bool);
    pub fn wlan_dp_update_def_link(psoc: *mut wlan_objmgr_psoc, intf_mac: *mut qdf_mac_addr, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_dp_update_peer_map_unmap_version(version: *mut u8);
    pub fn wlan_get_mlo_link_agnostic_flag(vdev: *mut wlan_objmgr_vdev, dest_addr: *mut u8) -> bool;
    pub fn wlan_get_operation_chan_freq_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_get_opmode_from_vdev_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_global_lmac_if_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_global_lmac_if_set_txops_registration_cb(dev_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_is_valid_dnw"]
    pub fn wlan_is_valid_dnw(pdev: *mut wlan_objmgr_pdev, ch_freq: u32, old_ch_width: u32, new_ch_width: u32) -> bool;
    pub fn wlan_is_vdev_id_up(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> bool;
    pub fn wlan_ll_lt_sap_extract_ll_sap_cap(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_lmac_if_get_dfs_rx_ops"]
    pub fn wlan_lmac_if_get_dfs_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_dfs_rx_ops;
    pub fn wlan_lmac_if_set_umac_txops_registration_cb(handler: Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>) -> u32;
    pub fn wlan_mgmt_txrx_mgmt_frame_tx(peer: *mut wlan_objmgr_peer, context: *mut core::ffi::c_void, buf: *mut sk_buff, tx_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>, tx_ota_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>, comp_id: u32, mgmt_tx_params: *mut core::ffi::c_void) -> u32;
    pub fn wlan_mgmt_txrx_vdev_drain(vdev: *mut wlan_objmgr_vdev, mgmt_fill_peer_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut sk_buff) -> u32>, status: *mut core::ffi::c_void) -> u32;
    pub fn wlan_mlme_convert_vht_op_bw_to_phy_ch_width(channel_width: u8, chan_id: u8, ccfs0: u8, ccfs1: u8) -> u32;
    pub fn wlan_mlme_get_eht_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn wlan_mlme_get_feature_info(psoc: *mut wlan_objmgr_psoc, mlme_feature_set: *mut wlan_mlme_features);
    pub fn wlan_mlme_get_frag_threshold(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn wlan_mlme_get_last_delba_sent_time(vdev: *mut wlan_objmgr_vdev) -> u64;
    pub fn wlan_mlme_get_max_amsdu_num(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn wlan_mlme_get_max_curr_bw(pdev: *mut wlan_objmgr_pdev, curr_op_freq: u32, chan_bw: u32) -> u32;
    pub fn wlan_mlme_get_rts_threshold(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn wlan_mlme_get_sap_emlsr_mode_enabled(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_sap_ps_with_twt(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_get_self_gen_frm_pwr(psoc: *mut wlan_objmgr_psoc, value: *mut u32) -> u32;
    pub fn wlan_mlme_get_sta_keep_alive_period(psoc: *mut wlan_objmgr_psoc, keep_alive_period: *mut u32) -> u32;
    pub fn wlan_mlme_get_sta_mlo_conn_max_num(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_mlme_get_sta_mlo_simultaneous_links(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_mlme_get_tx_chainmask_cck(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn wlan_mlme_get_wlm_multi_client_ll_caps(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_is_ba_2k_jump_iot_ap(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_mlme_is_multipass_sap(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_psoc_peer_tbl_trans_add_entry(psoc: *mut wlan_objmgr_psoc, peer_trans_entry: *mut wlan_peer_tbl_trans_entry) -> u32;
    pub fn wlan_mlme_register_common_events(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlme_reset_sta_keepalive_period(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_mlme_send_csa_event_status_ind(vdev: *mut wlan_objmgr_vdev, csa_status: u8) -> u32;
    pub fn wlan_mlme_set_assoc_sta_limit(psoc: *mut wlan_objmgr_psoc, value: i32) -> u32;
    pub fn wlan_mlme_set_keepalive_period(vdev: *mut wlan_objmgr_vdev, keep_alive_period: u16);
    pub fn wlan_mlme_set_last_delba_sent_time(vdev: *mut wlan_objmgr_vdev, delba_sent_time: u64) -> u32;
    pub fn wlan_mlme_set_vdev_mac_id(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, mac_id: u32);
    pub fn wlan_mlme_update_aux_dev_caps(psoc: *mut wlan_objmgr_psoc, wlan_mlme_aux_dev_caps: *mut wlan_mlme_aux_dev_caps);
    pub fn wlan_mlme_update_cfg_with_tgt_caps(psoc: *mut wlan_objmgr_psoc, tgt_caps: *mut mlme_tgt_caps);
    pub fn wlan_mlo_get_mlpeer(ml_dev: *mut wlan_mlo_dev_context, ml_addr: *mut qdf_mac_addr) -> *mut wlan_mlo_peer_context;
    pub fn wlan_mlo_get_mlpeer_by_aid(ml_dev: *mut wlan_mlo_dev_context, assoc_id: u16) -> *mut wlan_mlo_peer_context;
    pub fn wlan_mlo_get_mlpeer_by_peer_mladdr(mldaddr: *mut qdf_mac_addr, mldev: *mut *mut wlan_mlo_dev_context) -> *mut wlan_mlo_peer_context;
    pub fn wlan_mlo_link_peer_delete(peer: *mut wlan_objmgr_peer) -> u32;
    pub fn wlan_nan_get_vdev_id_from_bssid(pdev: *mut wlan_objmgr_pdev, bssid: *mut u8, dbg_id: u32) -> u8;
    pub fn wlan_nan_handle_pasn_peer_create_rsp(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, peer_mac: *mut qdf_mac_addr, peer_create_status: u8);
    pub fn wlan_nan_is_beamforming_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_pasn_peer_handle_del_rsp(psoc: *mut wlan_objmgr_psoc, peer_mac: *mut u8, vdev_id: u8);
    pub fn wlan_nan_vdev_delete_all_pasn_peers(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_objmgr_get_pdev_by_id(psoc: *mut wlan_objmgr_psoc, id: u8, dbg_id: u32) -> *mut wlan_objmgr_pdev;
    pub fn wlan_objmgr_get_peer(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, macaddr: *const u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_peer_by_mac(psoc: *mut wlan_objmgr_psoc, macaddr: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_vdev_by_id_from_pdev(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_id_from_psoc(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_iterate_peerobj_list(vdev: *mut wlan_objmgr_vdev, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_attach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_detach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_pdev_get_comp_private_obj(pdev: *mut wlan_objmgr_pdev, id: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_objmgr_pdev_get_pdev_id"]
    pub fn wlan_objmgr_pdev_get_pdev_id(pdev: *mut wlan_objmgr_pdev) -> u8;
    pub fn wlan_objmgr_pdev_get_roam_vdev(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_pdev_release_ref(pdev: *mut wlan_objmgr_pdev, id: u32);
    pub fn wlan_objmgr_pdev_try_get_ref(pdev: *mut wlan_objmgr_pdev, id: u32) -> u32;
    pub fn wlan_objmgr_peer_get_comp_private_obj(peer: *mut wlan_objmgr_peer, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_peer_obj_create(vdev: *mut wlan_objmgr_vdev, r#type: u32, macaddr: *mut u8) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_peer_obj_delete(peer: *mut wlan_objmgr_peer) -> u32;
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
    pub fn wlan_objmgr_unregister_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_release_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_try_get_bsspeer(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_vdev_try_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_pdev_get_psoc"]
    pub fn wlan_pdev_get_psoc(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_macaddr"]
    pub fn wlan_peer_get_macaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_pdev_id"]
    pub fn wlan_peer_get_pdev_id(peer: *mut wlan_objmgr_peer) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_peer_type"]
    pub fn wlan_peer_get_peer_type(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_phymode"]
    pub fn wlan_peer_get_phymode(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_psoc"]
    pub fn wlan_peer_get_psoc(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_vdev"]
    pub fn wlan_peer_get_vdev(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_flag_ext_set"]
    pub fn wlan_peer_mlme_flag_ext_set(peer: *mut wlan_objmgr_peer, flag: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_get_mldaddr"]
    pub fn wlan_peer_mlme_get_mldaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_is_assoc_peer"]
    pub fn wlan_peer_mlme_is_assoc_peer(peer: *mut wlan_objmgr_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_set_assoc_peer"]
    pub fn wlan_peer_mlme_set_assoc_peer(peer: *mut wlan_objmgr_peer, is_assoc_link: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_mlme_set_mldaddr"]
    pub fn wlan_peer_mlme_set_mldaddr(peer: *mut wlan_objmgr_peer, mldaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_obj_lock"]
    pub fn wlan_peer_obj_lock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_obj_unlock"]
    pub fn wlan_peer_obj_unlock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_set_peer_type"]
    pub fn wlan_peer_set_peer_type(peer: *mut wlan_objmgr_peer, r#type: u32);
    pub fn wlan_peer_set_phymode(peer: *mut wlan_objmgr_peer, phymode: u32);
    pub fn wlan_pmo_enable_ssr_on_page_fault(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_pmo_get_go_mode_bus_suspend(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_pmo_get_interval_for_pagefault_wakeup_counts(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_pmo_get_listen_interval(vdev: *mut wlan_objmgr_vdev, listen_interval: *mut u32) -> u32;
    pub fn wlan_pmo_get_min_pagefault_wakeups_for_action(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_pmo_get_ps_params(vdev: *mut wlan_objmgr_vdev, ps_params: *mut pmo_ps_params) -> u32;
    pub fn wlan_pmo_get_sap_mode_bus_suspend(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_pmo_no_op_on_page_fault(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_get_qdf_dev"]
    pub fn wlan_psoc_get_qdf_dev(psoc: *mut wlan_objmgr_psoc) -> *mut __qdf_device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_get_tgt_if_handle"]
    pub fn wlan_psoc_get_tgt_if_handle(psoc: *mut wlan_objmgr_psoc) -> *mut target_psoc_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_nif_fw_ext_cap_get"]
    pub fn wlan_psoc_nif_fw_ext_cap_get(psoc: *mut wlan_objmgr_psoc, ext_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_nif_fw_ext_cap_set"]
    pub fn wlan_psoc_nif_fw_ext_cap_set(psoc: *mut wlan_objmgr_psoc, ext_cap: u32);
    pub fn wlan_reg_chan_band_to_freq(pdev: *mut wlan_objmgr_pdev, chan: u8, band_mask: u8) -> u32;
    pub fn wlan_reg_extract_puncture_by_bw(ori_bw: u32, ori_puncture_bitmap: u16, freq: u32, cen320_freq: u32, new_bw: u32, new_puncture_bitmap: *mut u16) -> u32;
    pub fn wlan_reg_freq_to_chan(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_get_bw_value(bw: u32) -> u16;
    pub fn wlan_reg_get_channel_reg_power_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_is_24ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_5ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_6ghz_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_op_class(pdev: *mut wlan_objmgr_pdev, op_class: u8) -> bool;
    pub fn wlan_reg_is_6ghz_psc_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_dsrc_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_ext_tpc_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_legacy_chan_to_freq(pdev: *mut wlan_objmgr_pdev, chan_num: u8) -> u32;
    pub fn wlan_reg_set_channel_params_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, sec_ch_2g_freq: u32, ch_params: *mut ch_params, in_6g_pwr_mode: i32);
    pub fn wlan_register_spectral_wmi_ops(psoc: *mut wlan_objmgr_psoc, wmi_ops: *mut spectral_wmi_ops) -> u32;
    pub fn wlan_release_peer_key_wakelock(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut u8);
    pub fn wlan_roam_debug_log(vdev_id: u8, op: u8, peer_id: u16, mac_addr: *mut core::ffi::c_void, peer_obj: *mut core::ffi::c_void, arg1: u32, arg2: u32);
    pub fn wlan_scan_get_feature_info(psoc: *mut wlan_objmgr_psoc, scan_feature_set: *mut wlan_scan_features);
    pub fn wlan_scan_is_snr_monitor_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_son_deliver_vdev_stop"]
    pub fn wlan_son_deliver_vdev_stop(vdev: *mut wlan_objmgr_vdev) -> i32;
    pub fn wlan_tdls_get_features_info(psoc: *mut wlan_objmgr_psoc, tdls_feature_set: *mut wlan_tdls_features);
    pub fn wlan_tdls_is_fw_11be_mlo_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_twt_get_feature_info(psoc: *mut wlan_objmgr_psoc, twt_feature_set: *mut wlan_twt_features);
    pub fn wlan_util_vdev_peer_set_param_send(vdev: *mut wlan_objmgr_vdev, peer_mac_addr: *mut u8, param_id: u32, param_value: u32) -> u32;
    pub fn wlan_vdev_get_active_channel(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_get_bss_peer_mac(vdev: *mut wlan_objmgr_vdev, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_id"]
    pub fn wlan_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_link_id"]
    pub fn wlan_vdev_get_link_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_pdev"]
    pub fn wlan_vdev_get_pdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_psoc"]
    pub fn wlan_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_bss_chan"]
    pub fn wlan_vdev_mlme_get_bss_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_cmpt_obj(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_mlme_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_des_chan"]
    pub fn wlan_vdev_mlme_get_des_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_ext_hdl(vdev: *mut wlan_objmgr_vdev) -> *mut mlme_legacy_priv;
    pub fn wlan_vdev_mlme_get_is_mlo_link(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_vdev_mlme_get_is_mlo_vdev(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_macaddr"]
    pub fn wlan_vdev_mlme_get_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_mldaddr"]
    pub fn wlan_vdev_mlme_get_mldaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_opmode"]
    pub fn wlan_vdev_mlme_get_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_is_active(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_is_init_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_is_mlo_ap"]
    pub fn wlan_vdev_mlme_is_mlo_ap(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_is_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_is_mlo_link_vdev"]
    pub fn wlan_vdev_mlme_is_mlo_link_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_is_mlo_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_op_flags_clear"]
    pub fn wlan_vdev_mlme_op_flags_clear(vdev: *mut wlan_objmgr_vdev, flag: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_op_flags_get"]
    pub fn wlan_vdev_mlme_op_flags_get(vdev: *mut wlan_objmgr_vdev, flag: u32) -> u8;
    pub fn wlan_vdev_mlme_sm_deliver_evt(vdev: *mut wlan_objmgr_vdev, event: u32, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_d0_wow_is_supported"]
    pub fn wma_d0_wow_is_supported() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_get_vdev_rate_flag"]
    pub fn wma_get_vdev_rate_flag(vdev: *mut wlan_objmgr_vdev, rate_flag: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_is_eht_phymode_supported"]
    pub fn wma_is_eht_phymode_supported(bss_phymode: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_is_epm_supported_cfg"]
    pub fn wma_is_epm_supported_cfg(handle: *mut core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_is_peer_eht_capable"]
    pub fn wma_is_peer_eht_capable(params: *mut tAddStaParams) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_is_peer_he_capable"]
    pub fn wma_is_peer_he_capable(params: *mut tAddStaParams) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_ndp_get_eventid_from_tlvtag"]
    pub fn wma_ndp_get_eventid_from_tlvtag(tag: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_ndp_wow_event_callback"]
    pub fn wma_ndp_wow_event_callback(handle: *mut core::ffi::c_void, event: *mut core::ffi::c_void, len: u32, event_id: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_ocb_register_callbacks"]
    pub fn wma_ocb_register_callbacks(wma_handle: *mut t_wma_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_update_hdd_cfg_ndp"]
    pub fn wma_update_hdd_cfg_ndp(wma_handle: *mut t_wma_handle, tgt_cfg: *mut wma_tgt_cfg);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_clear_pause_bit"]
    pub fn wma_vdev_clear_pause_bit(vdev_id: u8, bit_pos: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_get_beacon_interval"]
    pub fn wma_vdev_get_beacon_interval(vdev_id: u8, value: *mut u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_get_dtim_period"]
    pub fn wma_vdev_get_dtim_period(vdev_id: u8, value: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_get_pause_bitmap"]
    pub fn wma_vdev_get_pause_bitmap(vdev_id: u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_is_device_in_low_pwr_mode"]
    pub fn wma_vdev_is_device_in_low_pwr_mode(vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_set_pause_bit"]
    pub fn wma_vdev_set_pause_bit(vdev_id: u8, bit_pos: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_wma_vdev_update_pause_bitmap"]
    pub fn wma_vdev_update_pause_bitmap(vdev_id: u8, value: u16);
    pub fn wmi_buf_alloc_fl(wmi_handle: *mut wmi_unified, len: u32, func: *const u8, line: u32) -> *mut sk_buff;
    pub fn wmi_buf_free(net_buf: *mut sk_buff);
    pub fn wmi_crash_inject(wmi_handle: *mut wmi_unified, param: *mut crash_inject) -> u32;
    pub fn wmi_critical_events_in_flight(wmi: *mut wmi_unified) -> u32;
    pub fn wmi_diag_connect_pdev_htc_service(wmi_handle: *mut wmi_unified, htc_handle: *mut opaque_htc_handle) -> u32;
    pub fn wmi_extract_apf_read_memory_resp_event(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, read_mem_evt: *mut wmi_apf_read_memory_resp_event_params) -> u32;
    pub fn wmi_extract_comb_phyerr(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, datalen: u16, buf_offset: *mut u16, phyerr: *mut _wmi_host_phyerr) -> u32;
    pub fn wmi_extract_fips_event_data(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut wmi_host_fips_event_param) -> u32;
    pub fn wmi_extract_mgmt_rx_ml_cu_params(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, cu_params: *mut mlo_mgmt_ml_info) -> u32;
    pub fn wmi_extract_mgmt_rx_params(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, hdr: *mut mgmt_rx_event_params, bufp: *mut *mut u8) -> u32;
    pub fn wmi_extract_rcpi_response_event(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, res: *mut rcpi_res) -> u32;
    pub fn wmi_extract_roam_scan_stats_res_evt(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, vdev_id: *mut u32, res_param: *mut *mut wmi_roam_scan_stats_res) -> u32;
    pub fn wmi_extract_single_phyerr(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, datalen: u16, buf_offset: *mut u16, phyerr: *mut _wmi_host_phyerr) -> u32;
    pub fn wmi_feature_set_cmd_send(wmi_handle: *mut wmi_unified, feature_set: *mut target_feature_set) -> u32;
    pub fn wmi_get_ch_width_from_phy_mode(wmi_handle: *mut wmi_unified, phymode: u32) -> u32;
    pub fn wmi_get_max_msg_len(wmi_handle: *mut wmi_unified) -> u16;
    pub fn wmi_get_runtime_pm_inprogress(wmi_handle: *mut wmi_unified) -> bool;
    pub fn wmi_host_to_fw_phymode(host_phymode: u32) -> u32;
    pub fn wmi_mgmt_unified_cmd_send(wmi_handle: *mut wmi_unified, param: *mut wmi_mgmt_params) -> u32;
    pub fn wmi_mtrace(message_id: u32, vdev_id: u16, data: u32);
    pub fn wmi_process_unified_ll_stats_get_sta_cmd(wmi_handle: *mut wmi_unified, get_req: *const ll_stats_get_params) -> u32;
    pub fn wmi_service_enabled(wmi_handle: *mut wmi_unified, service_id: u32) -> bool;
    pub fn wmi_set_peer_param_send(wmi_handle: *mut wmi_unified, peer_addr: *mut u8, param: *mut peer_set_params) -> u32;
    pub fn wmi_set_tgt_assert(wmi_handle: *mut wmi_unified, val: bool);
    pub fn wmi_stop(wmi_handle: *mut wmi_unified) -> i32;
    pub fn wmi_tlv_init();
    pub fn wmi_unified_add_ts_cmd(wmi_handle: *mut wmi_unified, msg: *mut add_ts_param) -> u32;
    pub fn wmi_unified_addba_send_cmd_send(wmi_handle: *mut wmi_unified, macaddr: *mut u8, param: *mut addba_send_params) -> u32;
    pub fn wmi_unified_aggr_qos_cmd(wmi_handle: *mut wmi_unified, aggr_qos_rsp_msg: *mut aggr_add_ts_param) -> u32;
    pub fn wmi_unified_ani_level_cmd_send(wmi_handle: *mut wmi_unified, freqs: *mut u32, num_freqs: u8) -> u32;
    pub fn wmi_unified_ap_ps_cmd_send(wmi_handle: *mut wmi_unified, peer_addr: *mut u8, param: *mut ap_ps_params) -> u32;
    pub fn wmi_unified_attach(scn_handle: *mut core::ffi::c_void, param: *mut wmi_unified_attach_params) -> *mut core::ffi::c_void;
    pub fn wmi_unified_bcn_buf_ll_cmd(wmi_handle: *mut wmi_unified, param: *mut wmi_bcn_send_from_host) -> u32;
    pub fn wmi_unified_beacon_tmpl_send_cmd(wmi_handle: *mut wmi_unified, param: *mut beacon_tmpl_params) -> u32;
    pub fn wmi_unified_cfg_action_frm_tb_ppdu_cmd(wmi_handle: *mut wmi_unified, cfg_info: *mut cfg_action_frm_tb_ppdu_param) -> u32;
    pub fn wmi_unified_cmd_send_fl(wmi_handle: *mut wmi_unified, buf: *mut sk_buff, len: u32, cmd_id: u32, func: *const u8, line: u32) -> u32;
    pub fn wmi_unified_congestion_request_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_connect_htc_service(wmi_handle: *mut wmi_unified, htc_handle: *mut opaque_htc_handle) -> u32;
    pub fn wmi_unified_csa_offload_enable(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_dbglog_cmd_send(wmi_handle: *mut wmi_unified, dbglog_param: *mut dbglog_params) -> u32;
    pub fn wmi_unified_del_ts_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, ac: u8) -> u32;
    pub fn wmi_unified_detach(wmi_handle: *mut wmi_unified);
    pub fn wmi_unified_dfs_phyerr_offload_en_cmd(wmi_handle: *mut wmi_unified, pdev_id: u32) -> u32;
    pub fn wmi_unified_enable_specific_fw_logs_cmd(wmi_handle: *mut wmi_unified, start_log: *mut wmi_wifi_start_log) -> u32;
    pub fn wmi_unified_extract_ani_level(wmi_handle: *mut wmi_unified, data: *mut u8, info: *mut *mut wmi_host_ani_level_event, num_channels: *mut u32) -> u32;
    pub fn wmi_unified_extract_obss_color_collision_info(wmi_handle: *mut wmi_unified, data: *mut u8, info: *mut wmi_obss_color_collision_info) -> u32;
    pub fn wmi_unified_extract_obss_detection_info(wmi_handle: *mut wmi_unified, data: *mut u8, info: *mut wmi_obss_detect_info) -> u32;
    pub fn wmi_unified_extract_sar2_result_event(handle: *mut core::ffi::c_void, event: *mut u8, len: u32) -> u32;
    pub fn wmi_unified_extract_sar_limit_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, event: *mut sar_limit_event) -> u32;
    pub fn wmi_unified_flush_logs_to_fw_cmd(wmi_handle: *mut wmi_unified) -> u32;
    pub fn wmi_unified_fw_profiling_data_cmd(wmi_handle: *mut wmi_unified, cmd: u32, value1: u32, value2: u32) -> u32;
    pub fn wmi_unified_fw_test_cmd(wmi_handle: *mut wmi_unified, wmi_fwtest: *mut set_fwtest_params) -> u32;
    pub fn wmi_unified_get_arp_stats_req(wmi_handle: *mut wmi_unified, req_buf: *mut get_arp_stats) -> u32;
    pub fn wmi_unified_get_link_speed_cmd(wmi_handle: *mut wmi_unified, peer_macaddr: _wmi_mac_addr) -> u32;
    pub fn wmi_unified_get_roam_scan_ch_list(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_get_sar_limit_cmd(wmi_handle: *mut wmi_unified) -> u32;
    pub fn wmi_unified_get_temperature(wmi_handle: *mut wmi_unified) -> u32;
    pub fn wmi_unified_green_ap_ps_send(wmi_handle: *mut wmi_unified, value: u32, pdev_id: u8) -> u32;
    pub fn wmi_unified_invoke_neighbor_report_cmd(wmi_handle: *mut wmi_unified, params: *mut wmi_invoke_neighbor_report_params) -> u32;
    pub fn wmi_unified_link_status_req_cmd(wmi_handle: *mut wmi_unified, params: *mut link_status_params) -> u32;
    pub fn wmi_unified_log_supported_evt_cmd(wmi_handle: *mut wmi_unified, event: *mut u8, len: u32) -> u32;
    pub fn wmi_unified_multiple_pdev_param_send(wmi_handle: *mut wmi_unified, params: *mut set_multiple_pdev_vdev_param) -> u32;
    pub fn wmi_unified_multiple_vdev_param_send(wmi_handle: *mut wmi_unified, params: *mut set_multiple_pdev_vdev_param) -> u32;
    pub fn wmi_unified_nat_keepalive_en_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_p2p_go_set_beacon_ie_cmd(wmi_handle: *mut wmi_unified, vdev_id: u32, p2p_ie: *mut u8) -> u32;
    pub fn wmi_unified_pdev_fips_cmd_send(wmi_handle: *mut wmi_unified, param: *mut fips_params) -> u32;
    pub fn wmi_unified_pdev_param_send(wmi_handle: *mut wmi_unified, param: *mut pdev_params, mac_id: u8) -> u32;
    pub fn wmi_unified_pdev_set_dual_mac_config_cmd(wmi_handle: *mut wmi_unified, msg: *mut policy_mgr_dual_mac_config) -> u32;
    pub fn wmi_unified_pdev_set_pcl_cmd(wmi_handle: *mut wmi_unified, msg: *mut wmi_pcl_chan_weights) -> u32;
    pub fn wmi_unified_peer_assoc_send(wmi_handle: *mut wmi_unified, param: *mut peer_assoc_params) -> u32;
    pub fn wmi_unified_peer_create_send(wmi_handle: *mut wmi_unified, param: *mut peer_create_params) -> u32;
    pub fn wmi_unified_peer_delete_send(wmi_handle: *mut wmi_unified, peer_addr: *mut u8, param: *mut peer_delete_cmd_params) -> u32;
    pub fn wmi_unified_peer_flush_tids_send(wmi_handle: *mut wmi_unified, peer_addr: *mut u8, param: *mut peer_flush_params) -> u32;
    pub fn wmi_unified_peer_txq_flush_config_send(wmi_handle: *mut wmi_unified, pr: *mut peer_txq_flush_config_params) -> u32;
    pub fn wmi_unified_peer_unmap_conf_send(wmi_handle: *mut wmi_unified, vdev_id: u8, peer_id_cnt: u32, peer_id_list: *mut u16) -> u32;
    pub fn wmi_unified_plm_start_cmd(wmi_handle: *mut wmi_unified, plm: *const plm_req_params) -> u32;
    pub fn wmi_unified_plm_stop_cmd(wmi_handle: *mut wmi_unified, plm: *const plm_req_params) -> u32;
    pub fn wmi_unified_probe_rsp_tmpl_send_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, probe_rsp_info: *mut wmi_probe_resp_params) -> u32;
    pub fn wmi_unified_process_add_periodic_tx_ptrn_cmd(wmi_handle: *mut wmi_unified, pattern: *mut periodic_tx_pattern, vdev_id: u8) -> u32;
    pub fn wmi_unified_process_ch_avoid_update_cmd(wmi_handle: *mut wmi_unified) -> u32;
    pub fn wmi_unified_process_del_periodic_tx_ptrn_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, pattern_id: u8) -> u32;
    pub fn wmi_unified_process_dhcp_ind(wmi_handle: *mut wmi_unified, ta_dhcp_ind: *mut wmi_peer_set_param_cmd_fixed_param) -> u32;
    pub fn wmi_unified_process_ll_stats_clear_cmd(wmi_handle: *mut wmi_unified, clear_req: *const ll_stats_clear_params) -> u32;
    pub fn wmi_unified_process_ll_stats_get_cmd(wmi_handle: *mut wmi_unified, get_req: *const ll_stats_get_params) -> u32;
    pub fn wmi_unified_process_ll_stats_set_cmd(wmi_handle: *mut wmi_unified, set_req: *const ll_stats_set_params) -> u32;
    pub fn wmi_unified_process_set_ie_info_cmd(wmi_handle: *mut wmi_unified, ie_info: *mut vdev_ie_info_param) -> u32;
    pub fn wmi_unified_process_update_edca_param(wmi_handle: *mut wmi_unified, vdev_id: u8, mu_edca_param: bool, wmm_vparams: *mut wmi_host_wme_vparams) -> u32;
    pub fn wmi_unified_register_event_handler(wmi_handle: *mut wmi_unified, event_id: u32, handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, rx_ctx: u8) -> u32;
    pub fn wmi_unified_remove_work(wmi_handle: *mut wmi_unified);
    pub fn wmi_unified_roam_send_hlp_cmd(wmi_handle: *mut wmi_unified, req_buf: *mut hlp_params) -> u32;
    pub fn wmi_unified_save_fw_version_cmd(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void) -> u32;
    pub fn wmi_unified_scan_chan_list_cmd_send(wmi_handle: *mut wmi_unified, param: *mut scan_chan_list_params) -> u32;
    pub fn wmi_unified_scan_probe_setoui_cmd(wmi_handle: *mut wmi_unified, psetoui: *mut scan_mac_oui) -> u32;
    pub fn wmi_unified_send_adapt_dwelltime_params_cmd(wmi_handle: *mut wmi_unified, dwelltime_params: *mut wmi_adaptive_dwelltime_params) -> u32;
    pub fn wmi_unified_send_apf_enable_cmd(wmi: *mut wmi_unified, vdev_id: u32, enable: bool) -> u32;
    pub fn wmi_unified_send_apf_read_work_memory_cmd(wmi: *mut wmi_unified, read_params: *mut wmi_apf_read_memory_params) -> u32;
    pub fn wmi_unified_send_apf_write_work_memory_cmd(wmi: *mut wmi_unified, write_params: *mut wmi_apf_write_memory_params) -> u32;
    pub fn wmi_unified_send_bss_color_change_enable_cmd(wmi_handle: *mut wmi_unified, vdev_id: u32, enable: bool) -> u32;
    pub fn wmi_unified_send_coex_config_cmd(wmi_handle: *mut wmi_unified, param: *mut coex_config_params) -> u32;
    pub fn wmi_unified_send_dbs_scan_sel_params_cmd(wmi_handle: *mut wmi_unified, dbs_scan_params: *mut wmi_dbs_scan_sel_params) -> u32;
    pub fn wmi_unified_send_limit_off_chan_cmd(wmi_handle: *mut wmi_unified, limit_off_chan_param: *mut wmi_limit_off_chan_param) -> u32;
    pub fn wmi_unified_send_mws_coex_req_cmd(wmi_handle: *mut wmi_unified, vdev_id: u32, cmd_id: u32) -> u32;
    pub fn wmi_unified_send_obss_color_collision_cfg_cmd(wmi_handle: *mut wmi_unified, cfg: *mut wmi_obss_color_collision_cfg_param) -> u32;
    pub fn wmi_unified_send_obss_detection_cfg_cmd(wmi_handle: *mut wmi_unified, obss_cfg_param: *mut wmi_obss_detection_cfg_param) -> u32;
    pub fn wmi_unified_send_power_dbg_cmd(wmi_handle: *mut wmi_unified, param: *mut wmi_power_dbg_params) -> u32;
    pub fn wmi_unified_send_regdomain_info_to_fw_cmd(wmi_handle: *mut wmi_unified, reg_dmn: u32, regdmn2G: u16, regdmn5G: u16, ctl2G: u8, ctl5G: u8) -> u32;
    pub fn wmi_unified_send_request_get_rcpi_cmd(wmi_handle: *mut wmi_unified, get_rcpi_param: *mut rcpi_req) -> u32;
    pub fn wmi_unified_send_roam_preauth_status(wmi_handle: *mut wmi_unified, params: *mut wmi_roam_auth_status_params) -> u32;
    pub fn wmi_unified_send_roam_scan_stats_cmd(wmi_handle: *mut wmi_unified, params: *mut wmi_roam_scan_stats_req) -> u32;
    pub fn wmi_unified_send_sar_limit_cmd(wmi_handle: *mut wmi_unified, params: *mut sar_limit_cmd_params) -> u32;
    pub fn wmi_unified_send_tx_power_per_mcs_cmd(wmi_handle: *mut wmi_unified, params: *mut tx_power_per_mcs_rate) -> u32;
    pub fn wmi_unified_set_active_apf_mode_cmd(wmi: *mut wmi_unified, vdev_id: u8, ucast_mode: u32, mcast_bcast_mode: u32) -> u32;
    pub fn wmi_unified_set_arp_stats_req(wmi_handle: *mut wmi_unified, req_buf: *mut set_arp_stats) -> u32;
    pub fn wmi_unified_set_base_macaddr_indicate_cmd(wmi_handle: *mut wmi_unified, custom_addr: *mut u8) -> u32;
    pub fn wmi_unified_set_del_pmkid_cache(wmi_handle: *mut wmi_unified, req_buf: *mut wmi_unified_pmk_cache) -> u32;
    pub fn wmi_unified_set_enable_disable_mcc_adaptive_scheduler_cmd(wmi_handle: *mut wmi_unified, mcc_adaptive_scheduler: u32, pdev_id: u32) -> u32;
    pub fn wmi_unified_set_gateway_params_cmd(wmi_handle: *mut wmi_unified, req: *mut gateway_update_req_param) -> u32;
    pub fn wmi_unified_set_mcc_channel_time_latency_cmd(wmi_handle: *mut wmi_unified, mcc_channel_freq: u32, mcc_channel_time_latency: u32) -> u32;
    pub fn wmi_unified_set_mcc_channel_time_quota_cmd(wmi_handle: *mut wmi_unified, adapter_1_chan_freq: u32, adapter_1_quota: u32, adapter_2_chan_freq: u32) -> u32;
    pub fn wmi_unified_set_mimops(wmi_handle: *mut wmi_unified, vdev_id: u8, value: i32) -> u32;
    pub fn wmi_unified_set_ric_req_cmd(wmi_handle: *mut wmi_unified, msg: *mut core::ffi::c_void, is_add_ts: u8) -> u32;
    pub fn wmi_unified_set_rssi_monitoring_cmd(wmi_handle: *mut wmi_unified, req: *mut rssi_monitor_param) -> u32;
    pub fn wmi_unified_set_smps_params(wmi_handle: *mut wmi_unified, vdev_id: u8, value: i32) -> u32;
    pub fn wmi_unified_set_sta_keep_alive_cmd(wmi_handle: *mut wmi_unified, params: *mut sta_keep_alive_params) -> u32;
    pub fn wmi_unified_set_sta_ps_mode(wmi_handle: *mut wmi_unified, vdev_id: u32, val: u8) -> u32;
    pub fn wmi_unified_set_sta_sa_query_param_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, max_retries: u32, retry_interval: u32) -> u32;
    pub fn wmi_unified_set_sta_uapsd_auto_trig_cmd(wmi_handle: *mut wmi_unified, param: *mut sta_uapsd_trig_params) -> u32;
    pub fn wmi_unified_set_thermal_mgmt_cmd(wmi_handle: *mut wmi_unified, thermal_info: *mut thermal_cmd_params) -> u32;
    pub fn wmi_unified_snr_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_soc_set_hw_mode_cmd(wmi_handle: *mut wmi_unified, hw_mode_index: u32) -> u32;
    pub fn wmi_unified_sta_ps_cmd_send(wmi_handle: *mut wmi_unified, param: *mut sta_ps_params) -> u32;
    pub fn wmi_unified_start_oemv2_data_cmd(wmi_handle: *mut wmi_unified, params: *mut oem_data) -> u32;
    pub fn wmi_unified_stats_ext_req_cmd(wmi_handle: *mut wmi_unified, preq: *mut stats_ext_params) -> u32;
    pub fn wmi_unified_thermal_mitigation_param_cmd_send(wmi_handle: *mut wmi_unified, param: *mut thermal_mitigation_params) -> u32;
    pub fn wmi_unified_unit_test_cmd(wmi_handle: *mut wmi_unified, wmi_utest: *mut wmi_unit_test_cmd) -> u32;
    pub fn wmi_unified_unregister_event_handler(wmi_handle: *mut wmi_unified, event_id: u32) -> u32;
    pub fn wmi_unified_update_edca_pifs_param(wmi_handle: *mut wmi_unified, edca_pifs_param: *mut edca_pifs_vparam) -> u32;
    pub fn wmi_unified_update_tdls_peer_state_cmd(wmi_handle: *mut wmi_unified, peer_state: *mut tdls_peer_update_state, ch_mhz: *mut u32) -> u32;
    pub fn wmi_unified_vdev_config_ratemask_cmd_send(wmi_handle: *mut wmi_unified, param: *mut config_ratemask_params) -> u32;
    pub fn wmi_unified_vdev_nss_chain_params_send(wmi_handle: *mut wmi_unified, vdev_id: u8, user_cfg: *mut vdev_nss_chains) -> u32;
    pub fn wmi_unified_vdev_set_gtx_cfg_cmd(wmi_handle: *mut wmi_unified, if_id: u32, gtx_info: *mut wmi_gtx_config) -> u32;
    pub fn wmi_unified_vdev_set_param_send(wmi_handle: *mut wmi_unified, param: *mut vdev_set_params) -> u32;
    pub fn wmi_unified_vdev_spectral_configure_cmd_send(wmi_handle: *mut wmi_unified, param: *mut vdev_spectral_configure_params) -> u32;
    pub fn wmi_unified_vdev_spectral_enable_cmd_send(wmi_handle: *mut wmi_unified, param: *mut vdev_spectral_enable_params) -> u32;
    pub fn wmi_unified_wlm_latency_level_cmd(wmi_handle: *mut wmi_unified, param: *mut wlm_latency_level_param) -> u32;
    pub fn wmi_unified_wow_timer_pattern_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, cookie: u32, time: u32) -> u32;
    pub fn wmitlv_check_and_pad_event_tlvs(os_handle: *mut core::ffi::c_void, param_struc_ptr: *mut core::ffi::c_void, param_buf_len: u32, wmi_cmd_event_id: u32, wmi_cmd_struct_ptr: *mut *mut core::ffi::c_void) -> i32;
    pub fn wmitlv_free_allocated_event_tlvs(cmd_event_id: u32, wmi_cmd_struct_ptr: *mut *mut core::ffi::c_void);
    // --- subsystem: string (3 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: sync (8 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
    // --- external kernel globals ---
    pub static mut __cpu_online_mask: cpumask;
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
    pub static mut nr_cpu_ids: u32;
}
