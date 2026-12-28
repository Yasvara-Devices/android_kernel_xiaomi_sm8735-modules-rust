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

// Kernel ABI Surface Summary (1097 total, 565 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 1 symbols
//   [irq_work  ] 2 symbols
//   [log       ] 4 symbols
//   [mm        ] 1 symbols
//   [other     ] 1078 symbols
//   [string    ] 1 symbols
//   [sync      ] 3 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 6 symbols

extern "C" {
    // --- subsystem: driver (1 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_device_mode_to_string"]
    pub fn device_mode_to_string(idx: u32) -> *const u8;
    // --- subsystem: irq_work (2 symbols) ---
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn dump_stack();
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: other (1078 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_GET_WMI_HDL_FROM_PDEV"]
    pub fn GET_WMI_HDL_FROM_PDEV(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_GET_WMI_HDL_FROM_PSOC"]
    pub fn GET_WMI_HDL_FROM_PSOC(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn __compiletime_assert_1160();
    pub fn __compiletime_assert_1168();
    pub fn __compiletime_assert_1182();
    pub fn __compiletime_assert_1185();
    pub fn __compiletime_assert_1188();
    pub fn __compiletime_assert_1206();
    pub fn __compiletime_assert_1209();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___pmo_spinlock_bh_safe"]
    pub fn __pmo_spinlock_bh_safe(psoc_ctx: *mut pmo_psoc_priv_obj) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___qdf_bitmap_empty"]
    pub fn __qdf_bitmap_empty(addr: *mut u64, nbits: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___qdf_clear_bit"]
    pub fn __qdf_clear_bit(nr: u32, addr: *mut u64);
    pub fn __qdf_mem_free(ptr: *mut core::ffi::c_void);
    pub fn __qdf_mem_malloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_runtime_lock_init(lock: *mut qdf_runtime_lock, name: *const u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___qdf_set_bit"]
    pub fn __qdf_set_bit(nr: u32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___qdf_test_bit"]
    pub fn __qdf_test_bit(nr: u32, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___qdf_trace_noop"]
    pub fn __qdf_trace_noop(module: u32, format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___qdf_trace_noop_ret"]
    pub fn __qdf_trace_noop_ret(module: u32, format: *const u8, ...) -> bool;
    pub fn __qdf_trigger_self_recovery(psoc: *mut core::ffi::c_void, reason: u32, func: *const u8, line: u32);
    pub fn __qdf_wake_lock_create(lock: *mut qdf_wake_lock, name: *const u8, func: *const u8, line: u32) -> u32;
    pub fn __qdf_wake_lock_destroy(lock: *mut qdf_wake_lock, func: *const u8, line: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_arch_irqs_disabled_flags"]
    pub fn arch_irqs_disabled_flags(flags: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_arch_local_save_flags"]
    pub fn arch_local_save_flags() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_bmi_cleanup"]
    pub fn bmi_cleanup(scn: *mut ol_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_bmi_done"]
    pub fn bmi_done(ol_ctx: *mut ol_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_bmi_download_firmware"]
    pub fn bmi_download_firmware(ol_ctx: *mut ol_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_bmi_target_ready"]
    pub fn bmi_target_ready(scn: *mut hif_opaque_softc, cfg_ctx: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ccmp256_register"]
    pub fn ccmp256_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ccmp_register"]
    pub fn ccmp_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_attach"]
    pub fn cdp_cfg_attach(soc: *mut cdp_soc_t, osdev: *mut __qdf_device, cfg_param: *mut core::ffi::c_void) -> *mut cdp_cfg;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_get"]
    pub fn cdp_cfg_get(soc: *mut cdp_soc_t, cfg: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_flow_control_parameters"]
    pub fn cdp_cfg_set_flow_control_parameters(soc: *mut cdp_soc_t, cfg_pdev: *mut cdp_cfg, param: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_flow_steering"]
    pub fn cdp_cfg_set_flow_steering(soc: *mut cdp_soc_t, cfg_pdev: *mut cdp_cfg, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_packet_log_enabled"]
    pub fn cdp_cfg_set_packet_log_enabled(soc: *mut cdp_soc_t, cfg_pdev: *mut cdp_cfg, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_ptp_rx_opt_enabled"]
    pub fn cdp_cfg_set_ptp_rx_opt_enabled(soc: *mut cdp_soc_t, cfg_pdev: *mut cdp_cfg, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_rx_fwd_disabled"]
    pub fn cdp_cfg_set_rx_fwd_disabled(soc: *mut cdp_soc_t, cfg_pdev: *mut cdp_cfg, disable_rx_fwd: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfr_clr_dbg_stats"]
    pub fn cdp_cfr_clr_dbg_stats(soc: *mut cdp_soc_t, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfr_filter"]
    pub fn cdp_cfr_filter(soc: *mut cdp_soc_t, pdev_id: u8, enable: bool, filter_val: *mut cdp_monitor_filter, cfr_enable_monitor_mode: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_display_txrx_hw_info"]
    pub fn cdp_display_txrx_hw_info(soc: *mut cdp_soc_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_drain_txrx"]
    pub fn cdp_drain_txrx(soc: *mut cdp_soc_t, rx_only: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_enable_mon_reap_timer"]
    pub fn cdp_enable_mon_reap_timer(soc: *mut cdp_soc_t, source: u32, enable: bool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_fc_vdev_unpause"]
    pub fn cdp_fc_vdev_unpause(soc: *mut cdp_soc_t, vdev_id: u8, reason: u32, pause_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_get_cfr_dbg_stats"]
    pub fn cdp_get_cfr_dbg_stats(soc: *mut cdp_soc_t, pdev_id: u8, buf: *mut cdp_cfr_rcc_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_get_cfr_rcc"]
    pub fn cdp_get_cfr_rcc(soc: *mut cdp_soc_t, pdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_host_get_vdev_stats"]
    pub fn cdp_host_get_vdev_stats(soc: *mut cdp_soc_t, vdev_id: u8, buf: *mut cdp_vdev_stats, is_aggregate: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_attach"]
    pub fn cdp_mlo_dev_ctxt_attach(soc: *mut cdp_soc_t, vdev_id: u8, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_create"]
    pub fn cdp_mlo_dev_ctxt_create(soc: *mut cdp_soc_t, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_destroy"]
    pub fn cdp_mlo_dev_ctxt_destroy(soc: *mut cdp_soc_t, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_detach"]
    pub fn cdp_mlo_dev_ctxt_detach(soc: *mut cdp_soc_t, vdev_id: u8, mld_mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_deinit"]
    pub fn cdp_pdev_deinit(soc: *mut cdp_soc_t, pdev_id: u8, force: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_init"]
    pub fn cdp_pdev_init(soc: *mut cdp_soc_t, htc_handle: *mut opaque_htc_handle, qdf_dev: *mut __qdf_device, pdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_post_attach"]
    pub fn cdp_pdev_post_attach(soc: *mut cdp_soc_t, pdev_id: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_pre_detach"]
    pub fn cdp_pdev_pre_detach(soc: *mut cdp_soc_t, pdev_id: u8, force: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_pkt_log_con_service"]
    pub fn cdp_pkt_log_con_service(soc: *mut cdp_soc_t, pdev_id: u8, scn: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_pkt_log_exit"]
    pub fn cdp_pkt_log_exit(soc: *mut cdp_soc_t, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_process_target_suspend_req"]
    pub fn cdp_process_target_suspend_req(soc: *mut cdp_soc_t, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_process_wow_ack_rsp"]
    pub fn cdp_process_wow_ack_rsp(soc: *mut cdp_soc_t, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_rx_get_pending"]
    pub fn cdp_rx_get_pending(soc: *mut cdp_soc_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_set_cfr_rcc"]
    pub fn cdp_set_cfr_rcc(soc: *mut cdp_soc_t, pdev_id: u8, enable: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_set_rtpm_tput_policy_requirement"]
    pub fn cdp_set_rtpm_tput_policy_requirement(soc: *mut cdp_soc_t, is_high_tput: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_txrx_intr_attach"]
    pub fn cdp_txrx_intr_attach(soc: *mut cdp_soc_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_txrx_intr_detach"]
    pub fn cdp_txrx_intr_detach(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_wdi_event_sub"]
    pub fn cdp_wdi_event_sub(soc: *mut cdp_soc_t, pdev_id: u8, event_cb_sub: *mut wdi_event_subscribe_t, event: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cdp_wdi_event_unsub"]
    pub fn cdp_wdi_event_unsub(soc: *mut cdp_soc_t, pdev_id: u8, event_cb_sub: *mut wdi_event_subscribe_t, event: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_close_rx_thread"]
    pub fn cds_close_rx_thread() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_in_bad_state"]
    pub fn cds_is_driver_in_bad_state() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_recovering"]
    pub fn cds_is_driver_recovering() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_state_module_stop"]
    pub fn cds_is_driver_state_module_stop() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_unloading"]
    pub fn cds_is_driver_unloading() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_is_load_or_unload_in_progress"]
    pub fn cds_is_load_or_unload_in_progress() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_is_packet_log_enabled"]
    pub fn cds_is_packet_log_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_set_assert_target_in_progress"]
    pub fn cds_set_assert_target_in_progress(value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cds_set_recovery_in_progress"]
    pub fn cds_set_recovery_in_progress(value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_testmode_alloc_event_skb"]
    pub fn cfg80211_testmode_alloc_event_skb(wiphy: *mut wiphy, approxlen: i32, gfp: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_testmode_event"]
    pub fn cfg80211_testmode_event(skb: *mut sk_buff, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_vendor_cmd_alloc_reply_skb"]
    pub fn cfg80211_vendor_cmd_alloc_reply_skb(wiphy: *mut wiphy, approxlen: i32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_vendor_event"]
    pub fn cfg80211_vendor_event(skb: *mut sk_buff, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfg80211_vendor_event_alloc"]
    pub fn cfg80211_vendor_event_alloc(wiphy: *mut wiphy, wdev: *mut wireless_dev, approxlen: i32, event_idx: i32, gfp: u32) -> *mut sk_buff;
    pub fn cfg_nan_get_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_p2p_is_roam_config_disabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_psoc_get_values(psoc: *mut wlan_objmgr_psoc) -> *mut cfg_values;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfr_adrastea_deinit_pdev"]
    pub fn cfr_adrastea_deinit_pdev(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfr_adrastea_init_pdev"]
    pub fn cfr_adrastea_init_pdev(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_cfr_streamfs_init"]
    pub fn cfr_streamfs_init(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn cm_cleanup_mlo_link(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn cm_fw_ho_fail_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, bssid: qdf_mac_addr);
    pub fn cm_fw_roam_abort_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn cm_fw_roam_sync_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, event: *mut core::ffi::c_void, event_data_len: u32) -> u32;
    pub fn cm_get_cm_ctx_fl(vdev: *mut wlan_objmgr_vdev, func: *const u8, line: u32) -> *mut cnx_mgr;
    pub fn cm_roam_start_init_on_connect(pdev: *mut wlan_objmgr_pdev, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_acquire"]
    pub fn copied_conn_req_lock_acquire(sta_ctx: *mut wlan_mlo_sta);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_create"]
    pub fn copied_conn_req_lock_create(sta_ctx: *mut wlan_mlo_sta);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_destroy"]
    pub fn copied_conn_req_lock_destroy(sta_ctx: *mut wlan_mlo_sta);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_copied_conn_req_lock_release"]
    pub fn copied_conn_req_lock_release(sta_ctx: *mut wlan_mlo_sta);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_disa_psoc_get_priv"]
    pub fn disa_psoc_get_priv(psoc: *mut wlan_objmgr_psoc) -> *mut disa_psoc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_disa_psoc_get_ref"]
    pub fn disa_psoc_get_ref(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_disa_psoc_put_ref"]
    pub fn disa_psoc_put_ref(psoc: *mut wlan_objmgr_psoc);
    pub fn dispatcher_disable() -> u32;
    pub fn dispatcher_enable() -> u32;
    pub fn dispatcher_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn dispatcher_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn dispatcher_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn dispatcher_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn dot11f_unpack_ie_wmm_params(pCtx: *mut core::ffi::c_void, pBuf: *mut u8, ielen: u8, pDst: *mut sDot11fIEWMMParams, append_ie: bool) -> u32;
    pub fn dp_get_tx_inqueue(soc: *mut cdp_soc_t) -> u32;
    pub fn dp_prealloc_get_coherent(size: *mut u32, base_vaddr_unaligned: *mut *mut core::ffi::c_void, paddr_unaligned: *mut u64, paddr_aligned: *mut u64, align: u32, ring_type: u32) -> *mut core::ffi::c_void;
    pub fn dp_prealloc_get_context_memory(ctxt_type: u32, ctxt_size: u64) -> *mut core::ffi::c_void;
    pub fn dp_prealloc_get_multi_pages(desc_type: u32, element_size: u64, element_num: u16, pages: *mut qdf_mem_multi_page_t, cacheable: bool);
    pub fn dp_prealloc_get_page_pool(r#type: u32, pool_size: u32) -> *mut dp_page_pool_t;
    pub fn dp_prealloc_page_pool_init(ctrl_psoc: *mut cdp_ctrl_objmgr_psoc);
    pub fn dp_prealloc_put_coherent(size: u64, vaddr_unligned: *mut core::ffi::c_void, paddr: u64);
    pub fn dp_prealloc_put_context_memory(ctxt_type: u32, vaddr: *mut core::ffi::c_void) -> u32;
    pub fn dp_prealloc_put_multi_pages(desc_type: u32, pages: *mut qdf_mem_multi_page_t);
    pub fn dp_prealloc_put_page_pool(pp: *mut page_pool, r#type: u32);
    pub fn dp_rx_tm_get_pending(soc: *mut cdp_soc_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_acquire"]
    pub fn epcs_dev_lock_acquire(epcs_ctx: *mut wlan_epcs_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_create"]
    pub fn epcs_dev_lock_create(epcs_ctx: *mut wlan_epcs_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_destroy"]
    pub fn epcs_dev_lock_destroy(epcs_ctx: *mut wlan_epcs_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_release"]
    pub fn epcs_dev_lock_release(epcs_ctx: *mut wlan_epcs_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_acquire"]
    pub fn epcs_dev_peer_lock_acquire(epcs_info: *mut wlan_mlo_peer_epcs_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_create"]
    pub fn epcs_dev_peer_lock_create(epcs_info: *mut wlan_mlo_peer_epcs_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_destroy"]
    pub fn epcs_dev_peer_lock_destroy(epcs_info: *mut wlan_mlo_peer_epcs_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_release"]
    pub fn epcs_dev_peer_lock_release(epcs_info: *mut wlan_mlo_peer_epcs_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_fils_register"]
    pub fn fils_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_free_mgmt_rx_event_params"]
    pub fn free_mgmt_rx_event_params(rx_params: *mut mgmt_rx_event_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_fwol_set_sap_wds_config"]
    pub fn fwol_set_sap_wds_config(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_gcmp256_register"]
    pub fn gcmp256_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_gcmp_register"]
    pub fn gcmp_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_get_target_if_spectral_handle_from_psoc"]
    pub fn get_target_if_spectral_handle_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut target_if_psoc_spectral;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_get_wmi_unified_hdl_from_pdev"]
    pub fn get_wmi_unified_hdl_from_pdev(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_get_wmi_unified_hdl_from_psoc"]
    pub fn get_wmi_unified_hdl_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_gpio_get_psoc_priv_obj"]
    pub fn gpio_get_psoc_priv_obj(psoc: *mut wlan_objmgr_psoc) -> *mut gpio_psoc_priv_obj;
    pub fn hdd_component_psoc_disable(psoc: *mut wlan_objmgr_psoc);
    pub fn hdd_component_psoc_enable(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_hdd_enable_fastpath"]
    pub fn hdd_enable_fastpath(hdd_ctx: *mut hdd_context, context: *mut core::ffi::c_void);
    pub fn hdd_get_conparam() -> u32;
    pub fn hdd_svc_fw_shutdown_ind(dev: *mut device);
    pub fn hdd_tsf_is_rx_set(hdd: *mut hdd_context) -> bool;
    pub fn hdd_tsf_is_tx_set(hdd: *mut hdd_context) -> bool;
    pub fn hdd_update_tgt_cfg(hdd_handle: *mut opaque_hdd_handle, cfg: *mut wma_tgt_cfg) -> i32;
    pub fn hdd_wlan_update_target_info(hdd_ctx: *mut hdd_context, context: *mut core::ffi::c_void);
    pub fn hif_disable_grp_irqs(scn: *mut hif_opaque_softc) -> i32;
    pub fn hif_disable_isr(hif_hdl: *mut hif_opaque_softc);
    pub fn hif_display_ctrl_traffic_pipes_state(hif_ctx: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_hif_display_latest_desc_hist"]
    pub fn hif_display_latest_desc_hist(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_enable_grp_irqs(scn: *mut hif_opaque_softc) -> i32;
    pub fn hif_get_target_info_handle(hif_ctx: *mut hif_opaque_softc) -> *mut hif_target_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_hif_latency_detect_timer_start"]
    pub fn hif_latency_detect_timer_start(hif_ctx: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_hif_latency_detect_timer_stop"]
    pub fn hif_latency_detect_timer_stop(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_pm_get_wake_irq_type(hif_ctx: *mut hif_opaque_softc) -> u32;
    pub fn hif_pre_runtime_resume();
    pub fn hif_pre_runtime_suspend(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_process_runtime_resume_linkup();
    pub fn hif_process_runtime_resume_success();
    pub fn hif_process_runtime_suspend_failure();
    pub fn hif_process_runtime_suspend_success();
    pub fn hif_reset_soc(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_rtpm_check_and_request_resume(suspend_in_progress: bool);
    pub fn hif_rtpm_get_autosuspend_delay() -> i32;
    pub fn hif_rtpm_print_prevent_list();
    pub fn hif_rtpm_restore_autosuspend_delay() -> u32;
    pub fn hif_rtpm_suspend_lock();
    pub fn hif_rtpm_suspend_unlock();
    pub fn hif_runtime_resume(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_runtime_suspend(hif_ctx: *mut hif_opaque_softc) -> i32;
    pub fn hif_set_ep_intermediate_vote_access(hif_ctx: *mut hif_opaque_softc) -> u32;
    pub fn hif_set_ep_vote_access(hif_ctx: *mut hif_opaque_softc, r#type: u8, access: u8);
    pub fn hif_try_prevent_ep_vote_access(hif_ctx: *mut hif_opaque_softc) -> u32;
    pub fn host_diag_event_report_payload(event_Id: u16, length: u16, pPayload: *mut core::ffi::c_void);
    pub fn htc_can_suspend_link(htc_handle: *mut opaque_htc_handle) -> bool;
    pub fn htc_create(ol_sc: *mut core::ffi::c_void, pInfo: *mut htc_init_info, osdev: *mut __qdf_device, con_mode: u32) -> *mut opaque_htc_handle;
    pub fn htc_destroy(HTCHandle: *mut opaque_htc_handle);
    pub fn htc_dump_counter_info(HTCHandle: *mut opaque_htc_handle);
    pub fn htc_log_link_user_votes();
    pub fn htc_print_credit_history(htc: *mut opaque_htc_handle, count: u32, print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, print_priv: *mut core::ffi::c_void);
    pub fn htc_runtime_resume(htc_ctx: *mut opaque_htc_handle) -> i32;
    pub fn htc_runtime_suspend(htc_ctx: *mut opaque_htc_handle) -> i32;
    pub fn htc_start(HTCHandle: *mut opaque_htc_handle) -> u32;
    pub fn htc_stop(HTCHandle: *mut opaque_htc_handle);
    pub fn htc_system_resume(htc: *mut opaque_htc_handle);
    pub fn htc_wait_target(HTCHandle: *mut opaque_htc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ieee80211_hdrsize"]
    pub fn ieee80211_hdrsize(data: *const core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ieee80211_hdrspace"]
    pub fn ieee80211_hdrspace(pdev: *mut wlan_objmgr_pdev, data: *const core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_init_160mhz_delivery_state_machine"]
    pub fn init_160mhz_delivery_state_machine(spectral: *mut target_if_spectral);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_is_ch_width_160_or_80p80"]
    pub fn is_ch_width_160_or_80p80(ch_width: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_is_primaryseg_expected"]
    pub fn is_primaryseg_expected(spectral: *mut target_if_spectral, smode: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_is_primaryseg_rx_inprog"]
    pub fn is_primaryseg_rx_inprog(spectral: *mut target_if_spectral, smode: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_is_secondaryseg_expected"]
    pub fn is_secondaryseg_expected(spectral: *mut target_if_spectral, smode: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_is_secondaryseg_rx_inprog"]
    pub fn is_secondaryseg_rx_inprog(spectral: *mut target_if_spectral, smode: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_is_wme_param"]
    pub fn is_wme_param(frm: *const u8) -> bool;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn lim_send_eht_caps_ie(mac_ctx: *mut mac_context, device_mode: u32, vdev_id: u8) -> u32;
    pub fn lim_send_epcs_action_req_frame(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut u8, args: *mut wlan_action_frame_args) -> u32;
    pub fn lim_send_epcs_action_rsp_frame(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut u8, args: *mut wlan_action_frame_args) -> u32;
    pub fn lim_send_epcs_action_teardown_frame(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut u8, args: *mut wlan_action_frame_args) -> u32;
    pub fn lim_send_epcs_restore_edca_params(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn lim_send_epcs_update_edca_params(vdev: *mut wlan_objmgr_vdev, edca: *mut sSirMacEdcaParamRecord, mu_edca: bool) -> u32;
    pub fn lim_send_t2lm_action_req_frame(vdev: *mut wlan_objmgr_vdev, peer_mac: *mut u8, args: *mut wlan_action_frame_args, t2lm_neg: *mut wlan_t2lm_onging_negotiation_info, token: u8) -> u32;
    pub fn lim_send_ttlm_action_rsp_frame(token: u8, status_code: u32, peer_mac: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_link_evt_to_string"]
    pub fn link_evt_to_string(evt: u32) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    pub fn lmac_get_pdev_wmi_handle(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    pub fn mac_close(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn mac_open(psoc: *mut wlan_objmgr_psoc, mac_handle: *mut *mut opaque_mac_handle, hdd_handle: *mut opaque_hdd_handle, cds_cfg: *mut cds_config_info) -> u32;
    pub fn mac_start(mac_handle: *mut opaque_mac_handle, params: *mut mac_start_params) -> u32;
    pub fn mac_stop(mac_handle: *mut opaque_mac_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mgmt_txrx_get_peer"]
    pub fn mgmt_txrx_get_peer(pdev: *mut wlan_objmgr_pdev, desc_id: u32) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mgmt_txrx_tx_completion_handler"]
    pub fn mgmt_txrx_tx_completion_handler(pdev: *mut wlan_objmgr_pdev, desc_id: u32, status: u32, params: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_might_fault"]
    pub fn might_fault();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_acquire"]
    pub fn ml_aid_lock_acquire(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_create"]
    pub fn ml_aid_lock_create(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_destroy"]
    pub fn ml_aid_lock_destroy(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_release"]
    pub fn ml_aid_lock_release(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_acquire"]
    pub fn ml_link_lock_acquire(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_create"]
    pub fn ml_link_lock_create(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_destroy"]
    pub fn ml_link_lock_destroy(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_link_lock_release"]
    pub fn ml_link_lock_release(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_acquire"]
    pub fn ml_peerid_lock_acquire(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_create"]
    pub fn ml_peerid_lock_create(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_destroy"]
    pub fn ml_peerid_lock_destroy(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerid_lock_release"]
    pub fn ml_peerid_lock_release(mlo_ctx: *mut mlo_mgr_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerlist_lock_acquire"]
    pub fn ml_peerlist_lock_acquire(ml_peerlist: *mut wlan_mlo_peer_list);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerlist_lock_create"]
    pub fn ml_peerlist_lock_create(ml_peerlist: *mut wlan_mlo_peer_list);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerlist_lock_destroy"]
    pub fn ml_peerlist_lock_destroy(ml_peerlist: *mut wlan_mlo_peer_list);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ml_peerlist_lock_release"]
    pub fn ml_peerlist_lock_release(ml_peerlist: *mut wlan_mlo_peer_list);
    pub fn mlme_cm_osif_roam_get_scan_params(vdev: *mut wlan_objmgr_vdev, scan_ie: *mut element_info, dot11mode_filter: *mut u32) -> u32;
    pub fn mlme_get_bss_11be_allowed(psoc: *mut wlan_objmgr_psoc, bssid: *mut qdf_mac_addr, ie_data: *mut u8, ie_length: u32) -> bool;
    pub fn mlme_get_psoc_ext_obj_fl(psoc: *mut wlan_objmgr_psoc, func: *const u8, line: u32) -> *mut wlan_mlme_psoc_ext_obj;
    pub fn mlme_get_roam_state(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn mlme_get_single_link_mlo_roaming(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlme_max_chan_switch_is_set(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn mlme_psoc_ext_disable_cb(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn mlme_psoc_ext_enable_cb(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn mlme_set_rso_disabled_bitmap(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, reqs: u32, clear: bool);
    pub fn mlme_set_rso_pending_disable_req_bitmap(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, reqs: u32, clear: bool);
    pub fn mlme_set_single_link_mlo_roaming(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_chan_switch_disable_notify_dfs"]
    pub fn mlme_vdev_chan_switch_disable_notify_dfs(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_cmd_mutex_create"]
    pub fn mlme_vdev_cmd_mutex_create(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_cmd_mutex_destroy"]
    pub fn mlme_vdev_cmd_mutex_destroy(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_dfs_cac_timer_stop"]
    pub fn mlme_vdev_dfs_cac_timer_stop(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_dfs_cac_wait_notify"]
    pub fn mlme_vdev_dfs_cac_wait_notify(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_disconnect_peers"]
    pub fn mlme_vdev_disconnect_peers(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void, discon_legacy_only: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_down_cmpl_notify_mlo_mgr"]
    pub fn mlme_vdev_down_cmpl_notify_mlo_mgr(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_down_send"]
    pub fn mlme_vdev_down_send(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_init_down"]
    pub fn mlme_vdev_init_down(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_is_newchan_no_cac"]
    pub fn mlme_vdev_is_newchan_no_cac(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn mlme_vdev_mgr_notify_set_mac_addr_response(vdev_id: u8, resp_status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_down_complete"]
    pub fn mlme_vdev_notify_down_complete(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_mlo_sync_wait_entry"]
    pub fn mlme_vdev_notify_mlo_sync_wait_entry(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_roam_start"]
    pub fn mlme_vdev_notify_roam_start(vdev_mlme: *mut vdev_mlme_obj, event_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_start_state_exit"]
    pub fn mlme_vdev_notify_start_state_exit(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_notify_up_complete"]
    pub fn mlme_vdev_notify_up_complete(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    pub fn mlme_vdev_ops_ext_hdl_create(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn mlme_vdev_ops_ext_hdl_destroy(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn mlme_vdev_ops_ext_hdl_post_create(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn mlme_vdev_ops_send_set_mac_address(mac_addr: qdf_mac_addr, mld_addr: qdf_mac_addr, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn mlme_vdev_reconfig_timer_cb(arg: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_restart_send"]
    pub fn mlme_vdev_restart_send(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sm_spinlock_create"]
    pub fn mlme_vdev_sm_spinlock_create(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sm_spinlock_destroy"]
    pub fn mlme_vdev_sm_spinlock_destroy(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sta_conn_start"]
    pub fn mlme_vdev_sta_conn_start(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_sta_disconn_start"]
    pub fn mlme_vdev_sta_disconn_start(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_continue"]
    pub fn mlme_vdev_start_continue(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_req_failed"]
    pub fn mlme_vdev_start_req_failed(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_rsp_notify_mlo_mgr"]
    pub fn mlme_vdev_start_rsp_notify_mlo_mgr(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_start_send"]
    pub fn mlme_vdev_start_send(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_stop_continue"]
    pub fn mlme_vdev_stop_continue(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_stop_send"]
    pub fn mlme_vdev_stop_send(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_stop_start_send"]
    pub fn mlme_vdev_stop_start_send(vdev_mlme: *mut vdev_mlme_obj, restart: u8, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_up_active_notify_mlo_mgr"]
    pub fn mlme_vdev_up_active_notify_mlo_mgr(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_up_notify_mlo_mgr"]
    pub fn mlme_vdev_up_notify_mlo_mgr(vdev_mlme: *mut vdev_mlme_obj) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_up_send"]
    pub fn mlme_vdev_up_send(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_update_beacon"]
    pub fn mlme_vdev_update_beacon(vdev_mlme: *mut vdev_mlme_obj, op: u32, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlme_vdev_validate_basic_params"]
    pub fn mlme_vdev_validate_basic_params(vdev_mlme: *mut vdev_mlme_obj, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_acquire"]
    pub fn mlo_ap_lock_acquire(ap_ctx: *mut wlan_mlo_ap);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_create"]
    pub fn mlo_ap_lock_create(ap_ctx: *mut wlan_mlo_ap);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_destroy"]
    pub fn mlo_ap_lock_destroy(ap_ctx: *mut wlan_mlo_ap);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_lock_release"]
    pub fn mlo_ap_lock_release(ap_ctx: *mut wlan_mlo_ap);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_ap_ml_ptqm_peerid_free"]
    pub fn mlo_ap_ml_ptqm_peerid_free(ml_dev: *mut wlan_mlo_dev_context, mlo_peer_id: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_clear_connect_req_links_bmap"]
    pub fn mlo_clear_connect_req_links_bmap(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_acquire"]
    pub fn mlo_dev_lock_acquire(mldev: *mut wlan_mlo_dev_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_create"]
    pub fn mlo_dev_lock_create(mldev: *mut wlan_mlo_dev_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_destroy"]
    pub fn mlo_dev_lock_destroy(mldev: *mut wlan_mlo_dev_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_dev_lock_release"]
    pub fn mlo_dev_lock_release(mldev: *mut wlan_mlo_dev_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_mgr_is_link_switch_supported"]
    pub fn mlo_mgr_is_link_switch_supported(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_mlme_peer_process_auth"]
    pub fn mlo_mlme_peer_process_auth(auth_param: *mut mlpeer_auth_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_acquire"]
    pub fn mlo_peer_lock_acquire(mlpeer: *mut wlan_mlo_peer_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_create"]
    pub fn mlo_peer_lock_create(mlpeer: *mut wlan_mlo_peer_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_destroy"]
    pub fn mlo_peer_lock_destroy(mlpeer: *mut wlan_mlo_peer_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_lock_release"]
    pub fn mlo_peer_lock_release(mlpeer: *mut wlan_mlo_peer_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_populate_mesh_params"]
    pub fn mlo_peer_populate_mesh_params(ml_peer: *mut wlan_mlo_peer_context, ml_info: *mut mlo_partner_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_peer_populate_nawds_params"]
    pub fn mlo_peer_populate_nawds_params(ml_peer: *mut wlan_mlo_peer_context, ml_info: *mut mlo_partner_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_setup_deinit"]
    pub fn mlo_setup_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_update_connect_req_links"]
    pub fn mlo_update_connect_req_links(vdev: *mut wlan_objmgr_vdev, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_update_connected_links"]
    pub fn mlo_update_connected_links(vdev: *mut wlan_objmgr_vdev, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_mlo_vdevs_check_single_soc"]
    pub fn mlo_vdevs_check_single_soc(wlan_vdev_list: *mut *mut wlan_objmgr_vdev, vdev_count: u8) -> bool;
    pub fn netlink_broadcast(ssk: *mut sock, skb: *mut sk_buff, portid: u32, group: u32, allocation: u32) -> i32;
    pub fn nl_srv_ucast(skb: *mut sk_buff, dst_pid: i32, flag: i32, app_id: i32, mcgroup_id: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_put_flag"]
    pub fn nla_put_flag(skb: *mut sk_buff, attrtype: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_put_u16"]
    pub fn nla_put_u16(skb: *mut sk_buff, attrtype: i32, value: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ol_target_failure"]
    pub fn ol_target_failure(instance: *mut core::ffi::c_void, status: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_omac1_aes_128"]
    pub fn omac1_aes_128(key: *const u8, data: *const u8, data_len: u64, mac: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_omac1_aes_256"]
    pub fn omac1_aes_256(key: *const u8, data: *const u8, data_len: u64, mac: *mut u8) -> i32;
    pub fn osif_request_alloc(params: *const osif_request_params) -> *mut osif_request;
    pub fn osif_request_complete(request: *mut osif_request);
    pub fn osif_request_cookie(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_get(cookie: *mut core::ffi::c_void) -> *mut osif_request;
    pub fn osif_request_priv(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_put(request: *mut osif_request);
    pub fn osif_request_wait_for_response(request: *mut osif_request) -> i32;
    pub fn pe_mc_process_handler(msg: *mut scheduler_msg) -> u32;
    pub fn pld_force_assert_target(dev: *mut device) -> i32;
    pub fn pld_force_collect_target_dump(dev: *mut device) -> i32;
    pub fn pld_get_bus_reg_dump(dev: *mut device, buf: *mut u8, len: u32);
    pub fn pld_get_dump_inprogress(dev: *mut device, val: *mut u8) -> i32;
    pub fn pld_get_platform_cap(dev: *mut device, cap: *mut pld_platform_cap) -> i32;
    pub fn pld_is_drv_connected(dev: *mut device) -> i32;
    pub fn pld_is_fw_down(dev: *mut device) -> i32;
    pub fn pld_qmi_indication(dev: *mut device, cb_ctx: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> i32;
    pub fn pld_qmi_send(dev: *mut device, r#type: i32, cmd: *mut core::ffi::c_void, cmd_len: i32, cb_ctx: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> i32;
    pub fn pld_schedule_recovery_work(dev: *mut device, reason: u32);
    pub fn pld_smmu_get_domain(dev: *mut device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_vdev_op_mode"]
    pub fn pmo_core_get_vdev_op_mode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_bus_suspend"]
    pub fn pmo_core_get_wow_bus_suspend(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_initial_wake_up"]
    pub fn pmo_core_get_wow_initial_wake_up(psoc_ctx: *mut pmo_psoc_priv_obj) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_nack"]
    pub fn pmo_core_get_wow_nack(psoc_ctx: *mut pmo_psoc_priv_obj) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_reason_code"]
    pub fn pmo_core_get_wow_reason_code(psoc_ctx: *mut pmo_psoc_priv_obj) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_state"]
    pub fn pmo_core_get_wow_state(pmo_ctx: *mut pmo_psoc_priv_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_configure_apf_per_screen_state"]
    pub fn pmo_core_is_configure_apf_per_screen_state(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_extscan_in_progress"]
    pub fn pmo_core_is_extscan_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_lpass_enabled"]
    pub fn pmo_core_is_lpass_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_p2plo_in_progress"]
    pub fn pmo_core_is_p2plo_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_wow_enabled"]
    pub fn pmo_core_is_wow_enabled(psoc_ctx: *mut pmo_psoc_priv_obj) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_get_dp_handle"]
    pub fn pmo_core_psoc_get_dp_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_get_htc_handle"]
    pub fn pmo_core_psoc_get_htc_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_update_dp_handle"]
    pub fn pmo_core_psoc_update_dp_handle(psoc: *mut wlan_objmgr_psoc, dp_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_update_htc_handle"]
    pub fn pmo_core_psoc_update_htc_handle(psoc: *mut wlan_objmgr_psoc, htc_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_update_power_save_mode"]
    pub fn pmo_core_psoc_update_power_save_mode(psoc: *mut wlan_objmgr_psoc, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_set_wow_nack"]
    pub fn pmo_core_set_wow_nack(psoc_ctx: *mut pmo_psoc_priv_obj, value: bool, reason_code: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_extscan_in_progress"]
    pub fn pmo_core_update_extscan_in_progress(vdev: *mut wlan_objmgr_vdev, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_p2plo_in_progress"]
    pub fn pmo_core_update_p2plo_in_progress(vdev: *mut wlan_objmgr_vdev, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_wow_enable"]
    pub fn pmo_core_update_wow_enable(psoc_ctx: *mut pmo_psoc_priv_obj, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_wow_enable_cmd_sent"]
    pub fn pmo_core_update_wow_enable_cmd_sent(psoc_ctx: *mut pmo_psoc_priv_obj, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_wow_initial_wake_up"]
    pub fn pmo_core_update_wow_initial_wake_up(psoc_ctx: *mut pmo_psoc_priv_obj, value: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_moddtim_user"]
    pub fn pmo_core_vdev_get_moddtim_user(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_moddtim_user_active"]
    pub fn pmo_core_vdev_get_moddtim_user_active(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_moddtim_user_enabled"]
    pub fn pmo_core_vdev_get_moddtim_user_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_pause_bitmap"]
    pub fn pmo_core_vdev_get_pause_bitmap(psoc_ctx: *mut pmo_psoc_priv_obj, vdev_id: u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_ps_params"]
    pub fn pmo_core_vdev_get_ps_params(vdev: *mut wlan_objmgr_vdev, ps_params: *mut pmo_ps_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_restore_dtim"]
    pub fn pmo_core_vdev_get_restore_dtim(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_moddtim_user"]
    pub fn pmo_core_vdev_set_moddtim_user(vdev: *mut wlan_objmgr_vdev, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_moddtim_user_active"]
    pub fn pmo_core_vdev_set_moddtim_user_active(vdev: *mut wlan_objmgr_vdev, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_moddtim_user_enabled"]
    pub fn pmo_core_vdev_set_moddtim_user_enabled(vdev: *mut wlan_objmgr_vdev, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_ps_params"]
    pub fn pmo_core_vdev_set_ps_params(vdev: *mut wlan_objmgr_vdev, ps_params: *mut pmo_ps_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_restore_dtim"]
    pub fn pmo_core_vdev_set_restore_dtim(vdev: *mut wlan_objmgr_vdev, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_decrement_wow_default_ptrn"]
    pub fn pmo_decrement_wow_default_ptrn(vdev_ctx: *mut pmo_vdev_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_decrement_wow_user_ptrn"]
    pub fn pmo_decrement_wow_user_ptrn(vdev_ctx: *mut pmo_vdev_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_enable_ssr_on_page_fault"]
    pub fn pmo_enable_ssr_on_page_fault(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_and_increment_wow_default_ptrn"]
    pub fn pmo_get_and_increment_wow_default_ptrn(vdev_ctx: *mut pmo_vdev_priv_obj) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_event_bitmap_idx"]
    pub fn pmo_get_event_bitmap_idx(event: u32, wow_bitmap_size: u32, bit_idx: *mut u32, idx: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_vdev_opmode"]
    pub fn pmo_get_vdev_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_wow_default_ptrn"]
    pub fn pmo_get_wow_default_ptrn(vdev_ctx: *mut pmo_vdev_priv_obj) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_wow_user_ptrn"]
    pub fn pmo_get_wow_user_ptrn(vdev_ctx: *mut pmo_vdev_priv_obj) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_increment_wow_user_ptrn"]
    pub fn pmo_increment_wow_user_ptrn(vdev_ctx: *mut pmo_vdev_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_intersect_apf"]
    pub fn pmo_intersect_apf(psoc_ctx: *mut pmo_psoc_priv_obj) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_intersect_packet_filter"]
    pub fn pmo_intersect_packet_filter(psoc_ctx: *mut pmo_psoc_priv_obj) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_no_op_on_page_fault"]
    pub fn pmo_no_op_on_page_fault(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_psoc_get_priv"]
    pub fn pmo_psoc_get_priv(psoc: *mut wlan_objmgr_psoc) -> *mut pmo_psoc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_set_wow_default_ptrn"]
    pub fn pmo_set_wow_default_ptrn(vdev_ctx: *mut pmo_vdev_priv_obj, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_id"]
    pub fn pmo_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_priv"]
    pub fn pmo_vdev_get_priv(vdev: *mut wlan_objmgr_vdev) -> *mut pmo_vdev_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_ps_opm_mode"]
    pub fn pmo_vdev_get_ps_opm_mode(vdev: *mut wlan_objmgr_vdev, opm_mode: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_psoc"]
    pub fn pmo_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_psoc_priv"]
    pub fn pmo_vdev_get_psoc_priv(vdev: *mut wlan_objmgr_vdev) -> *mut pmo_psoc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_set_ps_opm_mode"]
    pub fn pmo_vdev_set_ps_opm_mode(vdev: *mut wlan_objmgr_vdev, opm_mode: u32) -> u32;
    pub fn policy_mgr_2_freq_always_on_same_mac(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_2_freq_same_mac_in_dbs(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_allow_non_force_link_bitmap(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, no_forced_bitmap: u16, force_inactive_bitmap: u16) -> bool;
    pub fn policy_mgr_are_2_freq_on_same_mac(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_are_sbs_chan(psoc: *mut wlan_objmgr_psoc, freq_1: u32, freq_2: u32) -> bool;
    pub fn policy_mgr_check_2ghz_only_sap_affected_link(psoc: *mut wlan_objmgr_psoc, sap_vdev_id: u8, sap_ch_freq: u32, ml_ch_freq_num: u8, ml_freq_lst: *mut u32) -> bool;
    pub fn policy_mgr_check_concurrent_intf_and_restart_sap(psoc: *mut wlan_objmgr_psoc, is_acs_mode: bool);
    pub fn policy_mgr_check_n_start_opportunistic_timer(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_check_sap_go_force_scc(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, reason_code: u32) -> u32;
    pub fn policy_mgr_concurrent_open_sessions_running(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_get_5g_low_high_cut_freq(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_allow_mcc_go_diff_bi(psoc: *mut wlan_objmgr_psoc, allow_mcc_go_diff_bi: *mut u8) -> u32;
    pub fn policy_mgr_get_conc_ext_flags(vdev: *mut wlan_objmgr_vdev, force_mlo: bool) -> u32;
    pub fn policy_mgr_get_conc_rule1(psoc: *mut wlan_objmgr_psoc, conc_rule1: *mut u8) -> u32;
    pub fn policy_mgr_get_conc_rule2(psoc: *mut wlan_objmgr_psoc, conc_rule2: *mut u8) -> u32;
    pub fn policy_mgr_get_context(psoc: *mut wlan_objmgr_psoc) -> *mut policy_mgr_psoc_priv_obj;
    pub fn policy_mgr_get_legacy_conn_info(psoc: *mut wlan_objmgr_psoc, vdev_lst: *mut u8, freq_lst: *mut u32, mode_lst: *mut u32, lst_sz: u8) -> u8;
    pub fn policy_mgr_get_mcc_scc_switch(psoc: *mut wlan_objmgr_psoc, mcc_scc_switch: *mut u8) -> u32;
    pub fn policy_mgr_get_mcc_to_scc_switch_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_ml_sta_info_psoc(psoc: *mut wlan_objmgr_psoc, num_ml_sta: *mut u8, num_disabled_ml_sta: *mut u8, ml_vdev_lst: *mut u8, ml_freq_lst: *mut u32, num_non_ml: *mut u8, non_ml_vdev_lst: *mut u8, non_ml_freq_lst: *mut u32);
    pub fn policy_mgr_get_mode_specific_conn_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8, mode: u32) -> u32;
    pub fn policy_mgr_get_rd_type(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_get_sap_mode_count(psoc: *mut wlan_objmgr_psoc, list: *mut u32) -> u32;
    pub fn policy_mgr_get_sap_mode_info(psoc: *mut wlan_objmgr_psoc, ch_freq_list: *mut u32, vdev_id: *mut u8) -> u32;
    pub fn policy_mgr_handle_ml_sta_links_on_vdev_down(psoc: *mut wlan_objmgr_psoc, mode: u32, vdev_id: u8);
    pub fn policy_mgr_handle_ml_sta_links_on_vdev_up_csa(psoc: *mut wlan_objmgr_psoc, mode: u32, vdev_id: u8);
    pub fn policy_mgr_is_chan_switch_in_progress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_concurrency_allowed(psoc: *mut wlan_objmgr_psoc, mode: u32, ch_freq: u32, bw: u32, ext_flags: u32, pcl: *mut policy_mgr_pcl_list) -> bool;
    pub fn policy_mgr_is_dp_hw_dbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_emlsr_sta_concurrency_present(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_dbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hw_mode_change_in_progress(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_is_hw_sbs_capable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_hwmode_set_for_given_chnl(psoc: *mut wlan_objmgr_psoc, ch_freq: u32) -> bool;
    pub fn policy_mgr_is_ml_sta_links_in_mcc(psoc: *mut wlan_objmgr_psoc, ml_freq_lst: *mut u32, ml_vdev_lst: *mut u8, ml_linkid_lst: *mut u8, num_ml_sta: u8, affected_linkid_bitmap: *mut u32) -> bool;
    pub fn policy_mgr_is_mlo_in_mode_emlsr(psoc: *mut wlan_objmgr_psoc, mlo_vdev_lst: *mut u8, num_mlo: *mut u8) -> bool;
    pub fn policy_mgr_is_set_link_in_progress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_active_connection_exists(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn policy_mgr_is_sta_chan_valid_for_connect_and_roam(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn policy_mgr_is_vdev_high_tput_or_low_latency(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_is_vdev_ll_lt_sap(psoc: *mut wlan_objmgr_psoc, vdev_id: u32) -> bool;
    pub fn policy_mgr_ll_lt_sap_restart_concurrent_sap(psoc: *mut wlan_objmgr_psoc, event: u32);
    pub fn policy_mgr_mlo_sta_set_link(psoc: *mut wlan_objmgr_psoc, reason: u32, mode: u32, num_mlo_vdev: u8, mlo_vdev_lst: *mut u8) -> u32;
    pub fn policy_mgr_mlo_sta_set_nlink(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, reason: u32, mode: u32, link_num: u8, link_bitmap: u16, link_bitmap2: u16, link_control_flags: u32) -> u32;
    pub fn policy_mgr_mode_specific_connection_count(psoc: *mut wlan_objmgr_psoc, mode: u32, list: *mut u32) -> u32;
    pub fn policy_mgr_mode_specific_get_channel(psoc: *mut wlan_objmgr_psoc, mode: u32) -> u32;
    pub fn policy_mgr_move_vdev_from_connection_to_disabled_tbl(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn policy_mgr_move_vdev_from_disabled_to_connection_tbl(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn policy_mgr_qdf_opmode_to_pm_con_mode(psoc: *mut wlan_objmgr_psoc, device_mode: u32, vdev_id: u8) -> u32;
    pub fn policy_mgr_restart_emlsr_opportunistic_timer(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_set_pcl_for_connected_vdev(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, clear_pcl: bool);
    pub fn policy_mgr_sta_post_disconnect_conc_check(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_stop_emlsr_opportunistic_timer(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs(psoc: *mut wlan_objmgr_psoc);
    pub fn policy_mgr_validate_sta_start(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn policy_mgr_vdev_is_force_inactive(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn policy_mgr_wait_chan_switch_complete_evt(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_wait_for_connection_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn policy_mgr_wait_for_set_link_update(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_preempt_count"]
    pub fn preempt_count() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_add"]
    pub fn qdf_atomic_add(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_dec"]
    pub fn qdf_atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_dec_and_test"]
    pub fn qdf_atomic_dec_and_test(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_inc"]
    pub fn qdf_atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_init"]
    pub fn qdf_atomic_init(v: *mut atomic_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_read"]
    pub fn qdf_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_set"]
    pub fn qdf_atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_set_bit"]
    pub fn qdf_atomic_set_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_test_bit"]
    pub fn qdf_atomic_test_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_copy_macaddr"]
    pub fn qdf_copy_macaddr(dst_addr: *mut qdf_mac_addr, src_addr: *const qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_create_work"]
    pub fn qdf_create_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_create_workqueue"]
    pub fn qdf_create_workqueue(name: *mut u8) -> *mut workqueue_struct;
    pub fn qdf_default_hmac_sha256_kdf(secret: *mut u8, secret_len: u32, label: *mut u8, optional_data: *mut u8, optional_data_len: u32, key: *mut u8, keylen: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_destroy_work"]
    pub fn qdf_destroy_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_destroy_workqueue"]
    pub fn qdf_destroy_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_do_div"]
    pub fn qdf_do_div(dividend: u64, divisor: u32) -> u64;
    pub fn qdf_ether_addr_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void);
    pub fn qdf_event_create(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_destroy(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_reset(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set(event: *mut qdf_evt) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_flush_work"]
    pub fn qdf_flush_work(work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_flush_workqueue"]
    pub fn qdf_flush_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_get_ipa_smmu_enabled"]
    pub fn qdf_get_ipa_smmu_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_get_log_timestamp_usecs"]
    pub fn qdf_get_log_timestamp_usecs() -> u64;
    pub fn qdf_get_pidx() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_get_random_bytes"]
    pub fn qdf_get_random_bytes(buf: *mut core::ffi::c_void, nbytes: i32);
    pub fn qdf_hang_event_register_notifier(nb: *mut qdf_notif_block) -> u32;
    pub fn qdf_hang_event_unregister_notifier(nb: *mut qdf_notif_block) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_cancel"]
    pub fn qdf_hrtimer_cancel(timer: *mut __qdf_hrtimer_data_internal_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_init"]
    pub fn qdf_hrtimer_init(timer: *mut __qdf_hrtimer_data_internal_t, callback: Option<unsafe extern "C" fn(*mut __qdf_hrtimer_data_internal_t) -> u32>, clock: u32, mode: u32, ctx: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_kill"]
    pub fn qdf_hrtimer_kill(timer: *mut __qdf_hrtimer_data_internal_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_hrtimer_start"]
    pub fn qdf_hrtimer_start(timer: *mut __qdf_hrtimer_data_internal_t, interval: i64, mode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_in_atomic"]
    pub fn qdf_in_atomic() -> bool;
    pub fn qdf_iommu_domain_get_attr(domain: *mut iommu_domain, attr: u32, data: *mut core::ffi::c_void) -> i32;
    pub fn qdf_is_drv_connected() -> bool;
    pub fn qdf_is_fw_down() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_broadcast"]
    pub fn qdf_is_macaddr_broadcast(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_equal"]
    pub fn qdf_is_macaddr_equal(mac_addr1: *const qdf_mac_addr, mac_addr2: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_group"]
    pub fn qdf_is_macaddr_group(mac_addr: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_zero"]
    pub fn qdf_is_macaddr_zero(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_get"]
    pub fn qdf_ktime_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_real_get"]
    pub fn qdf_ktime_real_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_to_ms"]
    pub fn qdf_ktime_to_ms(ktime: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_to_ns"]
    pub fn qdf_ktime_to_ns(ktime: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_list_create"]
    pub fn qdf_list_create(list: *mut qdf_list_s, max_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_list_destroy"]
    pub fn qdf_list_destroy(list: *mut qdf_list_s);
    pub fn qdf_list_empty(list: *mut qdf_list_s) -> bool;
    pub fn qdf_list_insert_back(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_front(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_peek_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_peek_next(list: *mut qdf_list_s, node: *mut list_head, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_node(list: *mut qdf_list_s, node_to_remove: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_list_size"]
    pub fn qdf_list_size(list: *mut qdf_list_s) -> u32;
    pub fn qdf_mc_timer_destroy(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_get_current_state(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_init(timer: *mut qdf_mc_timer_s, timer_type: u32, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data: *mut core::ffi::c_void) -> u32;
    pub fn qdf_mc_timer_start(timer: *mut qdf_mc_timer_s, expiration_time: u32) -> u32;
    pub fn qdf_mc_timer_stop(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mem_cmp(left: *const core::ffi::c_void, right: *const core::ffi::c_void, size: u64) -> i32;
    pub fn qdf_mem_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_malloc_atomic_fl(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn qdf_mem_move(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_set(ptr: *mut core::ffi::c_void, num_bytes: u32, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_mem_zero"]
    pub fn qdf_mem_zero(ptr: *mut core::ffi::c_void, num_bytes: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_minidump_log"]
    pub fn qdf_minidump_log(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_minidump_remove"]
    pub fn qdf_minidump_remove(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    pub fn qdf_mutex_acquire(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_create(lock: *mut qdf_lock_s, func: *const u8, line: i32) -> u32;
    pub fn qdf_mutex_destroy(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_release(lock: *mut qdf_lock_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_alloc_fl"]
    pub fn qdf_nbuf_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, prio: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_clone"]
    pub fn qdf_nbuf_clone(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_count_dec"]
    pub fn qdf_nbuf_count_dec(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_data"]
    pub fn qdf_nbuf_data(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_free"]
    pub fn qdf_nbuf_free(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_len"]
    pub fn qdf_nbuf_len(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_put_tail"]
    pub fn qdf_nbuf_put_tail(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_set_protocol"]
    pub fn qdf_nbuf_set_protocol(buf: *mut sk_buff, proto: u16);
    pub fn qdf_nbuf_stop_replenish_timer();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_net_buf_debug_release_skb"]
    pub fn qdf_net_buf_debug_release_skb(net_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_ns_to_ktime"]
    pub fn qdf_ns_to_ktime(ns: u64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_queue_work"]
    pub fn qdf_queue_work(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct, work: *mut __qdf_work_t) -> bool;
    pub fn qdf_register_drv_connected_callback(is_drv_connected: Option<unsafe extern "C" fn() -> bool>);
    pub fn qdf_register_drv_supported_callback(is_drv_supported: Option<unsafe extern "C" fn() -> bool>);
    pub fn qdf_register_fw_down_callback(is_fw_down: Option<unsafe extern "C" fn() -> bool>);
    pub fn qdf_register_get_bus_reg_dump(callback: Option<unsafe extern "C" fn(*mut device, *mut u8, u32)>);
    pub fn qdf_register_get_dump_inprogress_cb(cb: Option<unsafe extern "C" fn(*mut u8) -> u32>);
    pub fn qdf_register_is_driver_state_module_stop_callback(callback: Option<unsafe extern "C" fn() -> bool>);
    pub fn qdf_register_is_driver_unloading_callback(callback: Option<unsafe extern "C" fn() -> bool>);
    pub fn qdf_register_qmi_indication_callback(cds_qmi_indication: Option<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> u32>);
    pub fn qdf_register_recovering_state_query_callback(is_recovering: Option<unsafe extern "C" fn() -> bool>);
    pub fn qdf_register_recovery_reason_update(callback: Option<unsafe extern "C" fn(u32)>);
    pub fn qdf_register_self_recovery_callback(callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *const u8, u32)>);
    pub fn qdf_register_wmi_send_recv_qmi_callback(wmi_send_recv_qmi_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> u32>);
    pub fn qdf_runtime_lock_deinit(lock: *mut qdf_runtime_lock);
    pub fn qdf_runtime_pm_allow_suspend(lock: *mut qdf_runtime_lock) -> u32;
    pub fn qdf_runtime_pm_prevent_suspend(lock: *mut qdf_runtime_lock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_sched_work"]
    pub fn qdf_sched_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_lock"]
    pub fn qdf_spin_lock(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_lock_bh"]
    pub fn qdf_spin_lock_bh(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_unlock"]
    pub fn qdf_spin_unlock(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_unlock_bh"]
    pub fn qdf_spin_unlock_bh(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_acquire(lock: *mut qdf_spinlock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_spinlock_create"]
    pub fn qdf_spinlock_create(lock: *mut qdf_spinlock, func: *const u8, line: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_spinlock_destroy"]
    pub fn qdf_spinlock_destroy(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_release(lock: *mut qdf_spinlock) -> u32;
    pub fn qdf_status_from_os_return(rc: i32) -> u32;
    pub fn qdf_status_to_os_return(status: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_str_lcopy"]
    pub fn qdf_str_lcopy(dest: *mut u8, src: *const u8, dest_size: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_str_len"]
    pub fn qdf_str_len(str: *const u8) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_close"]
    pub fn qdf_streamfs_close(chan: *mut rchan);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_flush"]
    pub fn qdf_streamfs_flush(chan: *mut rchan);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_remove_dir_recursive"]
    pub fn qdf_streamfs_remove_dir_recursive(d: *mut dentry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_write"]
    pub fn qdf_streamfs_write(chan: *mut rchan, data: *const core::ffi::c_void, length: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_system_ticks"]
    pub fn qdf_system_ticks() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_system_ticks_to_msecs"]
    pub fn qdf_system_ticks_to_msecs(clock_ticks: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_time_ms_to_ktime"]
    pub fn qdf_time_ms_to_ktime(ms: u64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_free"]
    pub fn qdf_timer_free(timer: *mut __qdf_timer_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_init"]
    pub fn qdf_timer_init(hdl: *mut core::ffi::c_void, timer: *mut __qdf_timer_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, r#type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_mod"]
    pub fn qdf_timer_mod(timer: *mut __qdf_timer_t, msec: i32) -> bool;
    pub fn qdf_timer_module_deinit();
    pub fn qdf_timer_module_init();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_start"]
    pub fn qdf_timer_start(timer: *mut __qdf_timer_t, msec: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_stop"]
    pub fn qdf_timer_stop(timer: *mut __qdf_timer_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_trace_dump_all"]
    pub fn qdf_trace_dump_all(p_mac: *mut core::ffi::c_void, code: u8, session: u8, count: u32, bitmask_of_module: u32);
    pub fn qdf_trace_hex_dump(module: u32, level: u32, data: *mut core::ffi::c_void, buf_len: i32);
    pub fn qdf_trace_msg(module: u32, level: u32, str_format: *const u8, ...);
    pub fn qdf_uint8_array_parse(in_str: *const u8, out_array: *mut u8, array_size: u64, out_size: *mut u64) -> u32;
    pub fn qdf_wait_for_event_completion(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wait_single_event(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wake_lock_acquire(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_release(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_timeout_acquire(lock: *mut qdf_wake_lock, msec: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_qdf_zero_macaddr"]
    pub fn qdf_zero_macaddr(mac_addr: *mut qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_reg_is_chan_enum_invalid"]
    pub fn reg_is_chan_enum_invalid(chan_enum: u32) -> bool;
    pub fn scheduler_deregister_module(qid: u32) -> u32;
    pub fn scheduler_deregister_sys_legacy_handler() -> u32;
    pub fn scheduler_deregister_wma_legacy_handler() -> u32;
    pub fn scheduler_disable() -> u32;
    pub fn scheduler_get_context() -> *mut scheduler_ctx;
    pub fn scheduler_os_if_mq_handler(msg: *mut scheduler_msg) -> u32;
    pub fn scheduler_post_message_debug(src_id: u32, dest_id: u32, que_id: u32, msg: *mut scheduler_msg, line: i32, func: *const u8) -> u32;
    pub fn scheduler_register_module(qid: u32, callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>) -> u32;
    pub fn scheduler_register_sys_legacy_handler(sys_callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>) -> u32;
    pub fn scheduler_register_wma_legacy_handler(wma_callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>) -> u32;
    pub fn scheduler_scan_mq_handler(msg: *mut scheduler_msg) -> u32;
    pub fn scheduler_target_if_mq_handler(msg: *mut scheduler_msg) -> u32;
    pub fn scheduler_timer_q_mq_handler(msg: *mut scheduler_msg) -> u32;
    pub fn scm_get_chan_meta(psoc: *mut wlan_objmgr_psoc, chan_freq: u32) -> *mut meta_rnr_channel;
    pub fn scm_get_rnr_channel_db(psoc: *mut wlan_objmgr_psoc) -> *mut channel_list_db;
    pub fn scm_rnr_db_flush(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn scm_update_rnr_from_scan_cache(pdev: *mut wlan_objmgr_pdev);
    pub fn sme_close(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_mc_process_handler(msg: *mut scheduler_msg) -> u32;
    pub fn sme_open(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_send_flush_logs_cmd_to_fw() -> u32;
    pub fn sme_start(mac_handle: *mut opaque_mac_handle) -> u32;
    pub fn sme_stop(mac_handle: *mut opaque_mac_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_spectral_get_spectral_ctx_from_pdev"]
    pub fn spectral_get_spectral_ctx_from_pdev(pdev: *mut wlan_objmgr_pdev) -> *mut spectral_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_spectral_get_spectral_ctx_from_psoc"]
    pub fn spectral_get_spectral_ctx_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut spectral_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_spectral_get_spectral_ctx_from_vdev"]
    pub fn spectral_get_spectral_ctx_from_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut spectral_context;
    pub fn sys_mc_process_handler(msg: *mut scheduler_msg) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_acquire"]
    pub fn t2lm_dev_lock_acquire(t2lm_ctx: *mut wlan_t2lm_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_create"]
    pub fn t2lm_dev_lock_create(t2lm_ctx: *mut wlan_t2lm_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_destroy"]
    pub fn t2lm_dev_lock_destroy(t2lm_ctx: *mut wlan_t2lm_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_release"]
    pub fn t2lm_dev_lock_release(t2lm_ctx: *mut wlan_t2lm_context);
    pub fn target_if_dbr_buf_release(pdev: *mut wlan_objmgr_pdev, mod_id: u8, paddr: u64, cookie: u32, srng_id: u8) -> u32;
    pub fn target_if_dbr_cookie_lookup(pdev: *mut wlan_objmgr_pdev, mod_id: u8, paddr: u64, cookie: *mut u32, srng_id: u8) -> u32;
    pub fn target_if_disa_register_tx_ops(disa_tx_ops: *mut wlan_disa_tx_ops);
    pub fn target_if_get_pdev_from_scn_hdl(scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_pdev;
    pub fn target_if_get_psoc_from_scn_hdl(scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_get_spectral_msg_type"]
    pub fn target_if_get_spectral_msg_type(smode: u32, msg_type: *mut u32) -> u32;
    pub fn target_if_lro_hash_config(psoc: *mut cdp_ctrl_objmgr_psoc, pdev_id: u8, lro_hash_cfg: *mut cdp_lro_hash_config) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_mlo_get_rx_ops"]
    pub fn target_if_mlo_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlo_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_mlo_get_tx_ops"]
    pub fn target_if_mlo_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlo_tx_ops;
    pub fn target_if_peer_multi_rx_reorder_queue_setup(psoc: *mut cdp_ctrl_objmgr_psoc, pdev_id: u8, tid_params: *mut multi_rx_reorder_queue_setup_params) -> u32;
    pub fn target_if_peer_rx_reorder_queue_remove(psoc: *mut cdp_ctrl_objmgr_psoc, pdev_id: u8, vdev_id: u8, peer_macaddr: *mut u8, peer_tid_bitmap: u32) -> u32;
    pub fn target_if_peer_rx_reorder_queue_setup(psoc: *mut cdp_ctrl_objmgr_psoc, pdev_id: u8, vdev_id: u8, peer_macaddr: *mut u8, hw_qdesc: u64, tid: i32, queue_no: u16, ba_window_size_valid: u8, ba_window_size: u16) -> u32;
    pub fn target_if_peer_set_default_routing(psoc: *mut cdp_ctrl_objmgr_psoc, pdev_id: u8, peer_macaddr: *mut u8, vdev_id: u8, hash_based: bool, ring_num: u8, lmac_peer_id_msb: u8);
    pub fn target_if_pmo_register_tx_ops(pmo_tx_ops: *mut wlan_pmo_tx_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_populate_fft_bins_info"]
    pub fn target_if_populate_fft_bins_info(spectral: *mut target_if_spectral, smode: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_spectral_get_num_fft_bins"]
    pub fn target_if_spectral_get_num_fft_bins(fft_size: u32, report_mode: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_spectral_is_feature_disabled_pdev"]
    pub fn target_if_spectral_is_feature_disabled_pdev(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_spectral_is_feature_disabled_psoc"]
    pub fn target_if_spectral_is_feature_disabled_psoc(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_ch_width"]
    pub fn target_if_vdev_get_ch_width(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_chan_freq"]
    pub fn target_if_vdev_get_chan_freq(vdev: *mut wlan_objmgr_vdev) -> i16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_chan_freq_seg2"]
    pub fn target_if_vdev_get_chan_freq_seg2(vdev: *mut wlan_objmgr_vdev) -> i16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_if_vdev_get_sec20chan_freq_mhz"]
    pub fn target_if_vdev_get_sec20chan_freq_mhz(vdev: *mut wlan_objmgr_vdev, sec20chan_freq: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_dbr_ring_caps"]
    pub fn target_psoc_get_dbr_ring_caps(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_dbr_ring_caps;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_device_mode"]
    pub fn target_psoc_get_device_mode(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_mac_phy_cap"]
    pub fn target_psoc_get_mac_phy_cap(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_mac_phy_caps;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_num_dbr_ring_caps"]
    pub fn target_psoc_get_num_dbr_ring_caps(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_preferred_hw_mode"]
    pub fn target_psoc_get_preferred_hw_mode(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_service_ext_param"]
    pub fn target_psoc_get_service_ext_param(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_service_ext_param;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_spectral_scaling_params"]
    pub fn target_psoc_get_spectral_scaling_params(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_spectral_scaling_params;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_tgt_mgmt_rx_reo_frame_handler"]
    pub fn tgt_mgmt_rx_reo_frame_handler(pdev: *mut wlan_objmgr_pdev, buf: *mut sk_buff, mgmt_rx_params: *mut mgmt_rx_event_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_tkip_register"]
    pub fn tkip_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_tsf_recalculation_lock_create"]
    pub fn tsf_recalculation_lock_create(mldev: *mut wlan_mlo_dev_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_tsf_recalculation_lock_destroy"]
    pub fn tsf_recalculation_lock_destroy(mldev: *mut wlan_mlo_dev_context);
    pub fn ucfg_dfs_get_agile_precac_enable(pdev: *mut wlan_objmgr_pdev, buff: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_dfs_get_rcac_enable"]
    pub fn ucfg_dfs_get_rcac_enable(pdev: *mut wlan_objmgr_pdev, rcac_en: *mut bool) -> u32;
    pub fn ucfg_dp_is_rx_common_thread_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_dp_recover_mon_conf_flags(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_set_cmn_dp_handle(psoc: *mut wlan_objmgr_psoc, soc: *mut cdp_soc_t);
    pub fn ucfg_dp_set_ipv4_addr(vdev: *mut wlan_objmgr_vdev, ip_addr: *mut u8);
    pub fn ucfg_dp_set_tc_based_dyn_gro(psoc: *mut wlan_objmgr_psoc, value: bool);
    pub fn ucfg_dp_set_tc_ingress_prio(psoc: *mut wlan_objmgr_psoc, value: u32);
    pub fn ucfg_dp_txrx_attach_target(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    pub fn ucfg_dp_txrx_deinit(soc: *mut cdp_soc_t) -> u32;
    pub fn ucfg_dp_txrx_init(soc: *mut cdp_soc_t, pdev_id: u8, config: *mut dp_txrx_config) -> u32;
    pub fn ucfg_dp_txrx_pdev_attach(soc: *mut cdp_soc_t) -> u32;
    pub fn ucfg_dp_txrx_pdev_detach(soc: *mut cdp_soc_t, pdev_id: u8, force: i32) -> u32;
    pub fn ucfg_dp_txrx_set_default_affinity(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_dp_txrx_soc_attach(params: *mut dp_txrx_soc_attach_params, is_wifi3_0_target: *mut bool) -> *mut core::ffi::c_void;
    pub fn ucfg_dp_txrx_soc_detach(soc: *mut cdp_soc_t);
    pub fn ucfg_dp_update_link_mac_addr(vdev: *mut wlan_objmgr_vdev, new_mac_addr: *mut qdf_mac_addr, is_link_switch: bool) -> u32;
    pub fn ucfg_dp_update_num_rx_rings(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_ipa_uc_is_enabled"]
    pub fn ucfg_ipa_uc_is_enabled() -> bool;
    pub fn ucfg_mc_cp_stats_register_pmo_handler();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_mlme_get_listen_interval"]
    pub fn ucfg_mlme_get_listen_interval(psoc: *mut wlan_objmgr_psoc, value: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_mlme_set_sap_listen_interval"]
    pub fn ucfg_mlme_set_sap_listen_interval(psoc: *mut wlan_objmgr_psoc, value: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_mlme_set_sap_max_peers"]
    pub fn ucfg_mlme_set_sap_max_peers(psoc: *mut wlan_objmgr_psoc, value: i32) -> u32;
    pub fn ucfg_nan_check_and_disable_unsupported_ndi(psoc: *mut wlan_objmgr_psoc, force: bool) -> u32;
    pub fn ucfg_nan_disable_concurrency(psoc: *mut wlan_objmgr_psoc);
    pub fn ucfg_nan_is_sta_nan_ndi_4_port_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_is_sta_p2p_ndp_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_nan_is_sta_sap_ndp_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_ocb_set_txrx_pdev_id"]
    pub fn ucfg_ocb_set_txrx_pdev_id(psoc: *mut wlan_objmgr_psoc, pdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_ocb_update_dp_handle"]
    pub fn ucfg_ocb_update_dp_handle(soc: *mut wlan_objmgr_psoc, dp_soc: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_p2p_cleanup_roc_by_psoc(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_ucfg_p2p_is_roam_config_disabled"]
    pub fn ucfg_p2p_is_roam_config_disabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_scan_get_pno_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_scan_get_pno_match(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_tdls_notify_connect_failure(psoc: *mut wlan_objmgr_psoc);
    pub fn umac_stop() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_util_scan_entry_ie_data"]
    pub fn util_scan_entry_ie_data(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_util_scan_entry_ie_len"]
    pub fn util_scan_entry_ie_len(scan_entry: *mut scan_cache_entry) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_util_scan_entry_t2lm"]
    pub fn util_scan_entry_t2lm(scan_entry: *mut scan_cache_entry) -> *mut u8;
    pub fn util_scan_entry_t2lm_len(scan_entry: *mut scan_cache_entry) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_util_scan_get_ml_partner_info"]
    pub fn util_scan_get_ml_partner_info(scan_entry: *mut scan_cache_entry, partner_info: *mut mlo_partner_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wapi_register"]
    pub fn wapi_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wep_register"]
    pub fn wep_register() -> *const wlan_crypto_cipher;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_acquire_vdev_mlo_lock"]
    pub fn wlan_acquire_vdev_mlo_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_cfg80211_nla_parse"]
    pub fn wlan_cfg80211_nla_parse(tb: *mut *mut nlattr, maxtype: i32, head: *const nlattr, len: i32, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_cfg80211_nla_put_u64"]
    pub fn wlan_cfg80211_nla_put_u64(skb: *mut sk_buff, attrtype: i32, value: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_cfg80211_qal_devcfg_send_response"]
    pub fn wlan_cfg80211_qal_devcfg_send_response(skb: *mut sk_buff) -> u32;
    pub fn wlan_cm_add_frame_to_scan_db(psoc: *mut wlan_objmgr_psoc, frame: *mut roam_scan_candidate_frame) -> u32;
    pub fn wlan_cm_deinit(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn wlan_cm_disable_rso(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, requestor: u32, reason: u8) -> u32;
    pub fn wlan_cm_disconnect(vdev: *mut wlan_objmgr_vdev, source: u32, reason_code: u32, bssid: *mut qdf_mac_addr) -> u32;
    pub fn wlan_cm_disconnect_sync(vdev: *mut wlan_objmgr_vdev, source: u32, reason_code: u32) -> u32;
    pub fn wlan_cm_enable_roaming_on_connected_sta(pdev: *mut wlan_objmgr_pdev, vdev_id: u8) -> u32;
    pub fn wlan_cm_enable_rso(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, requestor: u32, reason: u8) -> u32;
    pub fn wlan_cm_free_connect_req(connect_req: *mut wlan_cm_connect_req);
    pub fn wlan_cm_free_connect_req_param(req: *mut wlan_cm_connect_req);
    pub fn wlan_cm_free_connect_resp(connect_rsp: *mut wlan_cm_connect_resp);
    pub fn wlan_cm_get_active_connect_req_param(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_connect_req) -> u32;
    pub fn wlan_cm_get_active_disconnect_req(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_vdev_discon_req) -> bool;
    pub fn wlan_cm_get_rso_config_fl(vdev: *mut wlan_objmgr_vdev, func: *const u8, line: u32) -> *mut rso_config;
    pub fn wlan_cm_init(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn wlan_cm_is_link_switch_connect_resp(resp: *mut wlan_cm_connect_resp) -> bool;
    pub fn wlan_cm_is_link_switch_disconnect_resp(resp: *mut wlan_cm_discon_rsp) -> bool;
    pub fn wlan_cm_is_roam_sync_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_cm_is_vdev_connected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_connecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_disconnected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_disconnecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_idle_due_to_link_switch(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_is_vdev_roaming(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_cm_roam_cfg_get_value(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, roam_cfg_type: u32, dst_config: *mut cm_roam_values_copy) -> u32;
    pub fn wlan_cm_roam_state_change(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, requested_state: u32, reason: u8) -> u32;
    pub fn wlan_cm_same_band_sta_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_cm_start_connect(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_connect_req) -> u32;
    pub fn wlan_cm_trigger_panic_on_cmd_timeout(vdev: *mut wlan_objmgr_vdev, reason: u32);
    pub fn wlan_connectivity_mld_link_status_event(psoc: *mut wlan_objmgr_psoc, src: *mut mlo_link_switch_params);
    pub fn wlan_connectivity_t2lm_req_resp_event(vdev: *mut wlan_objmgr_vdev, token: u8, t2lm_status: u32, tx_status: u32, freq: u32, is_rx: bool, subtype: u8);
    pub fn wlan_cp_stats_peer_rx_pnerr(peer: *mut wlan_objmgr_peer);
    pub fn wlan_cp_stats_vdev_mcast_rx_pnerr(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_create_vdev_mlo_lock"]
    pub fn wlan_create_vdev_mlo_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_crypto_aes_gmac"]
    pub fn wlan_crypto_aes_gmac(key: *const u8, key_len: u64, iv: *mut u8, iv_len: u64, aad: *const u8, aad_len: u64, tag: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_crypto_is_data_protected"]
    pub fn wlan_crypto_is_data_protected(data: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_crypto_put_be16"]
    pub fn wlan_crypto_put_be16(a: *mut u8, val: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_destroy_vdev_mlo_lock"]
    pub fn wlan_destroy_vdev_mlo_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_dlm_add_bssid_to_reject_list"]
    pub fn wlan_dlm_add_bssid_to_reject_list(pdev: *mut wlan_objmgr_pdev, ap_info: *mut reject_ap_info) -> u32;
    pub fn wlan_dp_print_fisa_rx_stats(stats_id: u32);
    pub fn wlan_dp_runtime_resume(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    pub fn wlan_dp_runtime_suspend(soc: *mut cdp_soc_t, pdev_id: u8) -> u32;
    pub fn wlan_dp_stc_peer_event_notify(soc: *mut cdp_soc_t, event: u32, peer_id: u16, vdev_id: u8, peer_mac_addr: *mut u8) -> u32;
    pub fn wlan_flush_host_logs_for_fatal();
    pub fn wlan_get_conc_freq() -> u32;
    pub fn wlan_get_operation_chan_freq(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_get_peer_crypto_obj"]
    pub fn wlan_get_peer_crypto_obj(peer: *mut wlan_objmgr_peer) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_get_vdev_crypto_obj"]
    pub fn wlan_get_vdev_crypto_obj(vdev: *mut wlan_objmgr_vdev) -> *mut core::ffi::c_void;
    pub fn wlan_get_vdev_link_removed_flag_by_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_handle_emlsr_sta_concurrency(psoc: *mut wlan_objmgr_psoc, conc_con_coming_up: bool, emlsr_sta_coming_up: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_ipa_config_is_enabled"]
    pub fn wlan_ipa_config_is_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_ipa_config_is_opt_wifi_dp_enabled"]
    pub fn wlan_ipa_config_is_opt_wifi_dp_enabled() -> bool;
    pub fn wlan_is_mlo_sta_nan_ndi_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_ll_sap_is_bearer_switch_req_on_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn wlan_ll_sap_set_start_bss_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, start_bss: bool) -> u32;
    pub fn wlan_ll_sap_switch_bearer_on_ll_sap_csa(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn wlan_ll_sap_switch_bearer_on_ll_sap_csa_complete(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn wlan_ll_sap_switch_bearer_on_sta_connect_complete(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn wlan_logging_set_fw_flush_complete();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_deinit"]
    pub fn wlan_mgmt_rx_reo_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_init"]
    pub fn wlan_mgmt_rx_reo_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_pdev_obj_create_notification"]
    pub fn wlan_mgmt_rx_reo_pdev_obj_create_notification(pdev: *mut wlan_objmgr_pdev, mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_pdev_obj_destroy_notification"]
    pub fn wlan_mgmt_rx_reo_pdev_obj_destroy_notification(pdev: *mut wlan_objmgr_pdev, mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_psoc_obj_create_notification"]
    pub fn wlan_mgmt_rx_reo_psoc_obj_create_notification(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mgmt_rx_reo_psoc_obj_destroy_notification"]
    pub fn wlan_mgmt_rx_reo_psoc_obj_destroy_notification(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlme_get_epcs_capability(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlme_get_lmac_tx_ops"]
    pub fn wlan_mlme_get_lmac_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlme_tx_ops;
    pub fn wlan_mlme_get_mcc_feature(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn wlan_mlme_get_t2lm_negotiation_supported(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlme_is_aux_emlsr_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_mlme_set_epcs_capability(psoc: *mut wlan_objmgr_psoc, flag: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_get_pdev_hw_link_id"]
    pub fn wlan_mlo_get_pdev_hw_link_id(pdev: *mut wlan_objmgr_pdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_is_link_switch_on_assoc_vdev"]
    pub fn wlan_mlo_mgr_is_link_switch_on_assoc_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_link_rej_set_mac_addr_resp"]
    pub fn wlan_mlo_mgr_link_rej_set_mac_addr_resp(vdev: *mut wlan_objmgr_vdev, resp_status: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_link_switch_get_assoc_vdev"]
    pub fn wlan_mlo_mgr_link_switch_get_assoc_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_link_switch_set_mac_addr_resp"]
    pub fn wlan_mlo_mgr_link_switch_set_mac_addr_resp(vdev: *mut wlan_objmgr_vdev, resp_status: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_mgr_unregister_link_switch_notifier"]
    pub fn wlan_mlo_mgr_unregister_link_switch_notifier(comp_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_get_ref"]
    pub fn wlan_mlo_peer_get_ref(ml_peer: *mut wlan_mlo_peer_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_is_mesh"]
    pub fn wlan_mlo_peer_is_mesh(ml_peer: *mut wlan_mlo_peer_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_is_nawds"]
    pub fn wlan_mlo_peer_is_nawds(ml_peer: *mut wlan_mlo_peer_context) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_peer_release_ref"]
    pub fn wlan_mlo_peer_release_ref(ml_peer: *mut wlan_mlo_peer_context);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_mlo_t2lm_register_link_update_notify_handler"]
    pub fn wlan_mlo_t2lm_register_link_update_notify_handler(ml_dev: *mut wlan_mlo_dev_context) -> u32;
    pub fn wlan_nan_get_24ghz_social_ch_freq(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_nan_get_5ghz_social_ch_freq(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_nan_is_disc_active(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_is_sta_p2p_ndp_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_debug_info_deinit"]
    pub fn wlan_objmgr_debug_info_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_debug_info_init"]
    pub fn wlan_objmgr_debug_info_init();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_notify_destroy"]
    pub fn wlan_objmgr_notify_destroy(obj: *mut core::ffi::c_void, obj_typ: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_notify_log_delete"]
    pub fn wlan_objmgr_notify_log_delete(obj: *mut core::ffi::c_void, obj_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_pdev_get_pdev_id"]
    pub fn wlan_objmgr_pdev_get_pdev_id(pdev: *mut wlan_objmgr_pdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_peer_trace_deinit_lock"]
    pub fn wlan_objmgr_peer_trace_deinit_lock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_peer_trace_del_ref_list"]
    pub fn wlan_objmgr_peer_trace_del_ref_list(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_peer_trace_init_lock"]
    pub fn wlan_objmgr_peer_trace_init_lock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_psoc_get_dev_type"]
    pub fn wlan_objmgr_psoc_get_dev_type(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_init_ml_peer_count"]
    pub fn wlan_objmgr_vdev_init_ml_peer_count(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_trace_deinit_lock"]
    pub fn wlan_objmgr_vdev_trace_deinit_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_trace_del_ref_list"]
    pub fn wlan_objmgr_vdev_trace_del_ref_list(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_trace_init_lock"]
    pub fn wlan_objmgr_vdev_trace_init_lock(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_p2p_check_and_force_scc_go_plus_go(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_p2p_del_random_mac(soc: *mut wlan_objmgr_psoc, vdev_id: u32, rnd_cookie: u64) -> u32;
    pub fn wlan_p2p_extract_ap_assist_dfs_params(vdev: *mut wlan_objmgr_vdev, ie: *const u8, ie_len: u16, is_connected: bool, freq: u32, is_self: bool) -> u32;
    pub fn wlan_p2p_fw_support_ap_assist_dfs_group(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_p2p_get_ap_assist_dfs_params(vdev: *mut wlan_objmgr_vdev, is_dfs_owner: *mut bool, is_valid_ap_assist: *mut bool, is_usr_restrict_csa: *mut bool, ap_bssid: *mut qdf_mac_addr, opclass: *mut u8, chan: *mut u8) -> u32;
    pub fn wlan_p2p_is_vdev_wfd_r2_mode(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_p2p_psoc_priv_get_sta_vdev_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_p2p_set_rand_mac_for_p2p_dev(soc: *mut wlan_objmgr_psoc, vdev_id: u32, freq: u32, rnd_cookie: u64, duration: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_dec_mlo_vdev_count"]
    pub fn wlan_pdev_dec_mlo_vdev_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_decr_peer_count"]
    pub fn wlan_pdev_decr_peer_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_decr_temp_peer_count"]
    pub fn wlan_pdev_decr_temp_peer_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_hw_macaddr"]
    pub fn wlan_pdev_get_hw_macaddr(pdev: *mut wlan_objmgr_pdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_max_beacon_count"]
    pub fn wlan_pdev_get_max_beacon_count(pdev: *mut wlan_objmgr_pdev) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_max_beacon_limit"]
    pub fn wlan_pdev_get_max_beacon_limit(pdev: *mut wlan_objmgr_pdev) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_max_peer_count"]
    pub fn wlan_pdev_get_max_peer_count(pdev: *mut wlan_objmgr_pdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_mgmt_txrx_txops"]
    pub fn wlan_pdev_get_mgmt_txrx_txops(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_lmac_if_mgmt_txrx_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_ospriv"]
    pub fn wlan_pdev_get_ospriv(pdev: *mut wlan_objmgr_pdev) -> *mut pdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_peer_count"]
    pub fn wlan_pdev_get_peer_count(pdev: *mut wlan_objmgr_pdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_psoc"]
    pub fn wlan_pdev_get_psoc(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_temp_peer_count"]
    pub fn wlan_pdev_get_temp_peer_count(pdev: *mut wlan_objmgr_pdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_wlan_beacon_count"]
    pub fn wlan_pdev_get_wlan_beacon_count(pdev: *mut wlan_objmgr_pdev) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_inc_mlo_vdev_count"]
    pub fn wlan_pdev_inc_mlo_vdev_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_dropped_beacon_count"]
    pub fn wlan_pdev_incr_dropped_beacon_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_peer_count"]
    pub fn wlan_pdev_incr_peer_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_temp_peer_count"]
    pub fn wlan_pdev_incr_temp_peer_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_wlan_beacon_count"]
    pub fn wlan_pdev_incr_wlan_beacon_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_init_mlo_bridge_vdev_count"]
    pub fn wlan_pdev_init_mlo_bridge_vdev_count(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_init_mlo_vdev_count"]
    pub fn wlan_pdev_init_mlo_vdev_count(pdev: *mut wlan_objmgr_pdev);
    pub fn wlan_pdev_mlme_get_cmpt_obj(pdev: *mut wlan_objmgr_pdev) -> *mut pdev_mlme_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_cap_get"]
    pub fn wlan_pdev_nif_feat_cap_get(pdev: *mut wlan_objmgr_pdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_ext_cap_clear"]
    pub fn wlan_pdev_nif_feat_ext_cap_clear(pdev: *mut wlan_objmgr_pdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_ext_cap_get"]
    pub fn wlan_pdev_nif_feat_ext_cap_get(pdev: *mut wlan_objmgr_pdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_ext_cap_set"]
    pub fn wlan_pdev_nif_feat_ext_cap_set(pdev: *mut wlan_objmgr_pdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_fw_cap_get"]
    pub fn wlan_pdev_nif_fw_cap_get(pdev: *mut wlan_objmgr_pdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_obj_lock"]
    pub fn wlan_pdev_obj_lock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_obj_unlock"]
    pub fn wlan_pdev_obj_unlock(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_set_psoc"]
    pub fn wlan_pdev_set_psoc(pdev: *mut wlan_objmgr_pdev, psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_set_wlan_beacon_count"]
    pub fn wlan_pdev_set_wlan_beacon_count(pdev: *mut wlan_objmgr_pdev, count: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_vdev_list_peek_head"]
    pub fn wlan_pdev_vdev_list_peek_head(vdev_list: *mut qdf_list_s) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_clear_mlo"]
    pub fn wlan_peer_clear_mlo(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_macaddr"]
    pub fn wlan_peer_get_macaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_next_peer_of_psoc"]
    pub fn wlan_peer_get_next_peer_of_psoc(peer_list: *mut qdf_list_s, peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_next_peer_of_vdev"]
    pub fn wlan_peer_get_next_peer_of_vdev(peer_list: *mut qdf_list_s, peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_pdev_id"]
    pub fn wlan_peer_get_pdev_id(peer: *mut wlan_objmgr_peer) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_peer_type"]
    pub fn wlan_peer_get_peer_type(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_psoc"]
    pub fn wlan_peer_get_psoc(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_psoc_id"]
    pub fn wlan_peer_get_psoc_id(peer: *mut wlan_objmgr_peer) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_rssi"]
    pub fn wlan_peer_get_rssi(peer: *mut wlan_objmgr_peer) -> i8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_vdev"]
    pub fn wlan_peer_get_vdev(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_is_assoc_rejected"]
    pub fn wlan_peer_is_assoc_rejected(peer: *mut wlan_objmgr_peer) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_is_mlo"]
    pub fn wlan_peer_is_mlo(peer: *mut wlan_objmgr_peer) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_get_key_install_flag"]
    pub fn wlan_peer_mlme_get_key_install_flag(peer: *mut wlan_objmgr_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_get_mldaddr"]
    pub fn wlan_peer_mlme_get_mldaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_is_assoc_peer"]
    pub fn wlan_peer_mlme_is_assoc_peer(peer: *mut wlan_objmgr_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_reset_seq_num"]
    pub fn wlan_peer_mlme_reset_seq_num(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_set_key_install_flag"]
    pub fn wlan_peer_mlme_set_key_install_flag(peer: *mut wlan_objmgr_peer, is_key_installed: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_set_state"]
    pub fn wlan_peer_mlme_set_state(peer: *mut wlan_objmgr_peer, state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_obj_lock"]
    pub fn wlan_peer_obj_lock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_obj_unlock"]
    pub fn wlan_peer_obj_unlock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_macaddr"]
    pub fn wlan_peer_set_macaddr(peer: *mut wlan_objmgr_peer, macaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_pdev_id"]
    pub fn wlan_peer_set_pdev_id(peer: *mut wlan_objmgr_peer, pdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_peer_type"]
    pub fn wlan_peer_set_peer_type(peer: *mut wlan_objmgr_peer, r#type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_vdev"]
    pub fn wlan_peer_set_vdev(peer: *mut wlan_objmgr_peer, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_pkt_stats_to_logger_thread(pl_hdr: *mut core::ffi::c_void, pkt_dump: *mut core::ffi::c_void, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_print_pdev_info"]
    pub fn wlan_print_pdev_info(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_print_psoc_info"]
    pub fn wlan_print_psoc_info(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_dp_handle"]
    pub fn wlan_psoc_get_dp_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_gpio_txops"]
    pub fn wlan_psoc_get_gpio_txops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_gpio_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_id"]
    pub fn wlan_psoc_get_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_lmac_if_rxops"]
    pub fn wlan_psoc_get_lmac_if_rxops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_lmac_if_txops"]
    pub fn wlan_psoc_get_lmac_if_txops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_max_peer_count"]
    pub fn wlan_psoc_get_max_peer_count(psoc: *mut wlan_objmgr_psoc) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_max_vdev_count"]
    pub fn wlan_psoc_get_max_vdev_count(psoc: *mut wlan_objmgr_psoc) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_mgmt_txrx_txops"]
    pub fn wlan_psoc_get_mgmt_txrx_txops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mgmt_txrx_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_scan_obj_fl"]
    pub fn wlan_psoc_get_scan_obj_fl(psoc: *mut wlan_objmgr_psoc, func: *const u8, line: u32) -> *mut wlan_scan_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_tgt_if_handle"]
    pub fn wlan_psoc_get_tgt_if_handle(psoc: *mut wlan_objmgr_psoc) -> *mut target_psoc_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_feat_cap_clear"]
    pub fn wlan_psoc_nif_feat_cap_clear(psoc: *mut wlan_objmgr_psoc, feat_cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_feat_cap_get"]
    pub fn wlan_psoc_nif_feat_cap_get(psoc: *mut wlan_objmgr_psoc, feat_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_feat_cap_set"]
    pub fn wlan_psoc_nif_feat_cap_set(psoc: *mut wlan_objmgr_psoc, feat_cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_fw_ext_cap_get"]
    pub fn wlan_psoc_nif_fw_ext_cap_get(psoc: *mut wlan_objmgr_psoc, ext_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_obj_lock"]
    pub fn wlan_psoc_obj_lock(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_obj_unlock"]
    pub fn wlan_psoc_obj_unlock(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_peer_list_peek_head"]
    pub fn wlan_psoc_peer_list_peek_head(peer_list: *mut qdf_list_s) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_set_dev_type"]
    pub fn wlan_psoc_set_dev_type(psoc: *mut wlan_objmgr_psoc, phy_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_set_dp_handle"]
    pub fn wlan_psoc_set_dp_handle(psoc: *mut wlan_objmgr_psoc, dp_handle: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_set_nif_phy_version"]
    pub fn wlan_psoc_set_nif_phy_version(psoc: *mut wlan_objmgr_psoc, phy_ver: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_ptqm_peer_migrate_ctx_alloc"]
    pub fn wlan_ptqm_peer_migrate_ctx_alloc(ml_peer: *mut wlan_mlo_peer_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_ptqm_peer_migrate_ctx_free"]
    pub fn wlan_ptqm_peer_migrate_ctx_free(ml_peer: *mut wlan_mlo_peer_context);
    pub fn wlan_reg_compute_6g_center_freq_from_cfi(ieee_6g_cfi: u8) -> u32;
    pub fn wlan_reg_freq_to_band(freq: u32) -> u32;
    pub fn wlan_reg_freq_to_chan(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u16, bw: u32, bonded_chan_ptr_ptr: *mut *const bonded_channel_freq, in_6g_pwr_mode: i32, input_puncture_bitmap: u16) -> u32;
    pub fn wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, ch_params: *mut ch_params, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_bonded_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, bw: u32, sec_freq: u32, in_6g_pwr_mode: i32) -> u32;
    pub fn wlan_reg_get_bw_value(bw: u32) -> u16;
    pub fn wlan_reg_get_chan_enum_for_freq(freq: u32) -> u32;
    pub fn wlan_reg_get_channel_reg_power_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_get_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_current_chan_list(pdev: *mut wlan_objmgr_pdev, chan_list: *mut regulatory_channel) -> u32;
    pub fn wlan_reg_is_11d_scan_inprogress(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_24ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_5ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_6ghz_band_set(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_is_6ghz_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_psc_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_chwidth_supported(pdev: *mut wlan_objmgr_pdev, ch_width: u32, is_supported: *mut bool) -> u32;
    pub fn wlan_reg_is_dfs_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_freq_indoor(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_same_band_freqs(freq1: u32, freq2: u32) -> bool;
    pub fn wlan_reg_legacy_chan_to_freq(pdev: *mut wlan_objmgr_pdev, chan_num: u8) -> u32;
    pub fn wlan_reg_min_6ghz_chan_freq() -> u16;
    pub fn wlan_reg_phybitmap_support_11be(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_set_channel_params_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, sec_ch_2g_freq: u32, ch_params: *mut ch_params, in_6g_pwr_mode: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_release_vdev_mlo_lock"]
    pub fn wlan_release_vdev_mlo_lock(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_sap_disconnect_all_p2p_client(vdev_id: u8) -> u32;
    pub fn wlan_sap_stop_bss(vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_scan_get_result"]
    pub fn wlan_scan_get_result(pdev: *mut wlan_objmgr_pdev, filter: *mut scan_filter) -> *mut qdf_list_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_scan_purge_results"]
    pub fn wlan_scan_purge_results(scan_list: *mut qdf_list_s) -> u32;
    pub fn wlan_serialization_deregister_comp_info_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, cmd_type: u32) -> u32;
    pub fn wlan_serialization_get_active_cmd(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, cmd_type: u32) -> *mut core::ffi::c_void;
    pub fn wlan_serialization_get_vdev_active_cmd_type(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_serialization_register_comp_info_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, cmd_type: u32, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>) -> u32;
    pub fn wlan_serialization_remove_cmd(cmd_info: *mut wlan_serialization_queued_cmd_info);
    pub fn wlan_serialization_request(cmd: *mut wlan_serialization_command) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_sm_history_delete"]
    pub fn wlan_sm_history_delete(sm: *mut wlan_sm);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_sm_history_init"]
    pub fn wlan_sm_history_init(sm: *mut wlan_sm);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_sm_save_history"]
    pub fn wlan_sm_save_history(sm: *mut wlan_sm, trace_type: u32, initial_state: u8, final_state: u8, event_type: u16);
    pub fn wlan_tdls_check_and_teardown_links_sync(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_tdls_delete_all_peers(vdev: *mut wlan_objmgr_vdev, reason: u32);
    pub fn wlan_tdls_handle_p2p_client_connect(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_tdls_notify_channel_switch_complete(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    pub fn wlan_tdls_notify_channel_switch_start(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_tdls_notify_start_bss(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_tdls_notify_start_bss_failure(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_update_mlo_reject_ap_info"]
    pub fn wlan_update_mlo_reject_ap_info(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ap_info: *mut reject_ap_info);
    pub fn wlan_util_vdev_mgr_get_acs_mode_for_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_util_vdev_mlme_get_param(vdev_mlme: *mut vdev_mlme_obj, param_id: u32, value: *mut u32);
    pub fn wlan_vdev_allow_connect_n_tx(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_chan_config_valid(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_bsspeer"]
    pub fn wlan_vdev_get_bsspeer(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_hw_macaddr"]
    pub fn wlan_vdev_get_hw_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_id"]
    pub fn wlan_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_link_id"]
    pub fn wlan_vdev_get_link_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_max_peer_count"]
    pub fn wlan_vdev_get_max_peer_count(vdev: *mut wlan_objmgr_vdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_mlo_dev_ctx"]
    pub fn wlan_vdev_get_mlo_dev_ctx(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlo_dev_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_next_vdev_of_pdev"]
    pub fn wlan_vdev_get_next_vdev_of_pdev(vdev_list: *mut qdf_list_s, vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_pdev"]
    pub fn wlan_vdev_get_pdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_peer_count"]
    pub fn wlan_vdev_get_peer_count(vdev: *mut wlan_objmgr_vdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_psoc"]
    pub fn wlan_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_psoc_id"]
    pub fn wlan_vdev_get_psoc_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_scan_obj"]
    pub fn wlan_vdev_get_scan_obj(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_scan_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_selfpeer"]
    pub fn wlan_vdev_get_selfpeer(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_init_skip_pumac_cnt"]
    pub fn wlan_vdev_init_skip_pumac_cnt(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_vdev_is_dfs_cac_wait(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_mlo_peer_create_allowed(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_is_restart_progress(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_clear_mlo_link_rejection_in_progress"]
    pub fn wlan_vdev_mlme_clear_mlo_link_rejection_in_progress(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_clear_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_clear_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_cap_get"]
    pub fn wlan_vdev_mlme_feat_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_ext2_cap_clear"]
    pub fn wlan_vdev_mlme_feat_ext2_cap_clear(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_ext2_cap_get"]
    pub fn wlan_vdev_mlme_feat_ext2_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_ext2_cap_set"]
    pub fn wlan_vdev_mlme_feat_ext2_cap_set(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_aid_mgr"]
    pub fn wlan_vdev_mlme_get_aid_mgr(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_vdev_aid_mgr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_bss_chan"]
    pub fn wlan_vdev_mlme_get_bss_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_cmpt_obj(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_mlme_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_des_chan"]
    pub fn wlan_vdev_mlme_get_des_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_ext_hdl(vdev: *mut wlan_objmgr_vdev) -> *mut mlme_legacy_priv;
    pub fn wlan_vdev_mlme_get_is_mlo_link(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_linkaddr"]
    pub fn wlan_vdev_mlme_get_linkaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_macaddr"]
    pub fn wlan_vdev_mlme_get_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_mldaddr"]
    pub fn wlan_vdev_mlme_get_mldaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_opmode"]
    pub fn wlan_vdev_mlme_get_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_rxchainmask"]
    pub fn wlan_vdev_mlme_get_rxchainmask(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_ssid"]
    pub fn wlan_vdev_mlme_get_ssid(vdev: *mut wlan_objmgr_vdev, ssid: *mut u8, ssid_len: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_state"]
    pub fn wlan_vdev_mlme_get_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_substate"]
    pub fn wlan_vdev_mlme_get_substate(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_is_active(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_assoc_sta_vdev"]
    pub fn wlan_vdev_mlme_is_assoc_sta_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_is_init_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_ap"]
    pub fn wlan_vdev_mlme_is_mlo_ap(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_ap_sync_disabled"]
    pub fn wlan_vdev_mlme_is_mlo_ap_sync_disabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_bridge_vdev"]
    pub fn wlan_vdev_mlme_is_mlo_bridge_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_link_rejection_in_progress"]
    pub fn wlan_vdev_mlme_is_mlo_link_rejection_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_link_vdev"]
    pub fn wlan_vdev_mlme_is_mlo_link_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_is_scan_allowed(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_special_vdev"]
    pub fn wlan_vdev_mlme_is_special_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_op_flags_clear"]
    pub fn wlan_vdev_mlme_op_flags_clear(vdev: *mut wlan_objmgr_vdev, flag: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_reset_mldaddr"]
    pub fn wlan_vdev_mlme_reset_mldaddr(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_aid_mgr"]
    pub fn wlan_vdev_mlme_set_aid_mgr(vdev: *mut wlan_objmgr_vdev, aid_mgr: *mut wlan_vdev_aid_mgr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_linkaddr"]
    pub fn wlan_vdev_mlme_set_linkaddr(vdev: *mut wlan_objmgr_vdev, linkaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_macaddr"]
    pub fn wlan_vdev_mlme_set_macaddr(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mataddr"]
    pub fn wlan_vdev_mlme_set_mataddr(vdev: *mut wlan_objmgr_vdev, mataddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mldaddr"]
    pub fn wlan_vdev_mlme_set_mldaddr(vdev: *mut wlan_objmgr_vdev, mldaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mlo_link_rejection_in_progress"]
    pub fn wlan_vdev_mlme_set_mlo_link_rejection_in_progress(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_set_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mlo_sap_sync_disable"]
    pub fn wlan_vdev_mlme_set_mlo_sap_sync_disable(vdev: *mut wlan_objmgr_vdev, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_opmode"]
    pub fn wlan_vdev_mlme_set_opmode(vdev: *mut wlan_objmgr_vdev, mode: u32);
    pub fn wlan_vdev_mlme_sm_deliver_evt(vdev: *mut wlan_objmgr_vdev, event: u32, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_obj_lock"]
    pub fn wlan_vdev_obj_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_obj_unlock"]
    pub fn wlan_vdev_obj_unlock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_peer_list_peek_head"]
    pub fn wlan_vdev_peer_list_peek_head(peer_list: *mut qdf_list_s) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_bsspeer"]
    pub fn wlan_vdev_set_bsspeer(vdev: *mut wlan_objmgr_vdev, peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_link_id"]
    pub fn wlan_vdev_set_link_id(vdev: *mut wlan_objmgr_vdev, link_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_pdev"]
    pub fn wlan_vdev_set_pdev(vdev: *mut wlan_objmgr_vdev, pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_selfpeer"]
    pub fn wlan_vdev_set_selfpeer(vdev: *mut wlan_objmgr_vdev, peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_skip_pumac"]
    pub fn wlan_vdev_skip_pumac(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wma_close() -> u32;
    pub fn wma_crash_inject(wma_handle: *mut core::ffi::c_void, r#type: u32, delay_time_ms: u32) -> u32;
    pub fn wma_dp_send_delba_ind(vdev_id: u8, peer_macaddr: *mut u8, tid: u8, reason_code: u8, cdp_reason_code: u32) -> i32;
    pub fn wma_form_unit_test_cmd_and_send(vdev_id: u32, module_id: u32, arg_count: u32, arg: *mut u32) -> u32;
    pub fn wma_is_roam_in_progress(vdev_id: u32) -> bool;
    pub fn wma_mc_process_handler(msg: *mut scheduler_msg) -> u32;
    pub fn wma_open(psoc: *mut wlan_objmgr_psoc, tgt_cfg_cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut wma_tgt_cfg) -> i32>, cds_cfg: *mut cds_config_info, target_type: u32) -> u32;
    pub fn wma_pre_start() -> u32;
    pub fn wma_rx_invalid_peer_ind(vdev_id: u8, wh: *mut core::ffi::c_void) -> u8;
    pub fn wma_send_adapt_dwelltime_params(handle: *mut core::ffi::c_void, dwelltime_params: *mut adaptive_dwelltime_params) -> u32;
    pub fn wma_send_regdomain_info_to_fw(reg_dmn: u32, regdmn2G: u16, regdmn5G: u16, ctl2G: u8, ctl5G: u8);
    pub fn wma_start() -> u32;
    pub fn wma_stop() -> u32;
    pub fn wma_wait_for_ready_event(handle: *mut core::ffi::c_void) -> u32;
    pub fn wma_wmi_service_close() -> u32;
    pub fn wma_wmi_stop();
    pub fn wma_wmi_work_close() -> u32;
    pub fn wmi_extract_cached_scan_report_ev_params(wmi_handle: *mut wmi_unified, ev_data: *mut core::ffi::c_void, data_len: u32) -> *mut core::ffi::c_void;
    pub fn wmi_extract_cfr_pdev_phase_delta_event(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut wmi_cfr_phase_delta_param) -> u32;
    pub fn wmi_extract_cfr_peer_tx_event_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, peer_tx_event: *mut wmi_cfr_peer_tx_event_param) -> u32;
    pub fn wmi_extract_get_elna_bypass_resp(wmi_handle: *mut wmi_unified, resp_buf: *mut core::ffi::c_void, resp: *mut get_elna_bypass_response) -> u32;
    pub fn wmi_extract_green_ap_egap_status_info(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, egap_status_info_params: *mut wlan_green_ap_egap_status_info) -> u32;
    pub fn wmi_extract_mgmt_rx_mlo_link_removal_info(wmi: *mut wmi_unified, buf: *mut core::ffi::c_void, link_removal_info: *mut mgmt_rx_mlo_link_removal_info, num_link_removal_info: i32) -> u32;
    pub fn wmi_extract_mlo_link_disable_request_evt(wmi: *mut wmi_unified, buf: *mut core::ffi::c_void, params: *mut mlo_link_disable_request_evt_params) -> u32;
    pub fn wmi_extract_mlo_link_removal_evt_fixed_param(wmi: *mut wmi_unified, buf: *mut core::ffi::c_void, params: *mut mlo_link_removal_evt_params) -> u32;
    pub fn wmi_extract_mlo_link_removal_tbtt_update(wmi: *mut wmi_unified, buf: *mut core::ffi::c_void, tbtt_info: *mut mlo_link_removal_tbtt_info) -> u32;
    pub fn wmi_extract_mlo_link_set_active_resp(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, resp: *mut mlo_link_set_active_resp) -> u32;
    pub fn wmi_extract_mlo_link_state_info_event(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, params: *mut ml_link_state_info_event) -> u32;
    pub fn wmi_extract_mlo_link_state_switch_evt(wmi: *mut wmi_unified, buf: *mut core::ffi::c_void, len: u8, info: *mut mlo_link_switch_state_info) -> u32;
    pub fn wmi_extract_mlo_link_switch_request_evt(wmi: *mut wmi_unified, buf: *mut core::ffi::c_void, req: *mut wlan_mlo_link_switch_req) -> u32;
    pub fn wmi_extract_mlo_vdev_tid_to_link_map_event(wmi: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, resp: *mut mlo_vdev_host_tid_to_link_map_resp) -> u32;
    pub fn wmi_extract_nlo_complete_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut scan_event) -> u32;
    pub fn wmi_extract_nlo_match_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut scan_event) -> u32;
    pub fn wmi_extract_pdev_spectral_session_chan_info(wmi_handle: *mut wmi_unified, event: *mut core::ffi::c_void, chan_info: *mut spectral_session_chan_info) -> u32;
    pub fn wmi_extract_pdev_spectral_session_detector_info(wmi_handle: *mut wmi_unified, event: *mut core::ffi::c_void, det_info: *mut spectral_session_det_info, idx: u8) -> u32;
    pub fn wmi_extract_pdev_sscan_fft_bin_index(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, param: *mut spectral_fft_bin_markers_160_165mhz) -> u32;
    pub fn wmi_extract_pdev_sscan_fw_cmd_fixed_param(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, param: *mut spectral_startscan_resp_params) -> u32;
    pub fn wmi_extract_pdev_utf_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, param: *mut wmi_host_pdev_utf_event) -> u32;
    pub fn wmi_extract_spectral_caps_fixed_param(wmi_handle: *mut wmi_unified, event: *mut core::ffi::c_void, param: *mut spectral_capabilities_event_params) -> u32;
    pub fn wmi_extract_spectral_fft_size_caps(wmi_handle: *mut wmi_unified, event: *mut core::ffi::c_void, fft_size_caps: *mut spectral_fft_size_capabilities) -> u32;
    pub fn wmi_extract_spectral_scan_bw_caps(wmi_handle: *mut wmi_unified, event: *mut core::ffi::c_void, bw_caps: *mut spectral_scan_bw_capabilities) -> u32;
    pub fn wmi_extract_thermal_stats(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, temp: *mut u32, level: *mut u32, therm_throt_levels: *mut u32, tt_stats: *mut thermal_throt_level_stats, pdev_id: *mut u32) -> u32;
    pub fn wmi_extract_vdev_scan_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut scan_event) -> u32;
    pub fn wmi_send_link_set_bss_params_cmd(wmi: *mut wmi_unified, params: *mut wmi_host_link_bss_params) -> u32;
    pub fn wmi_send_mlo_link_removal_cmd(wmi: *mut wmi_unified, param: *const mlo_link_removal_cmd_params) -> u32;
    pub fn wmi_send_mlo_link_set_active_cmd(wmi: *mut wmi_unified, param: *mut mlo_link_set_active_param) -> u32;
    pub fn wmi_send_mlo_link_state_request_cmd(wmi: *mut wmi_unified, params: *mut wmi_host_link_state_params) -> u32;
    pub fn wmi_send_mlo_link_switch_req_cnf_cmd(wmi: *mut wmi_unified, params: *mut wlan_mlo_link_switch_cnf) -> u32;
    pub fn wmi_send_mlo_peer_tid_to_link_map_cmd(wmi: *mut wmi_unified, params: *mut wmi_host_tid_to_link_map_params, t2lm_info: bool) -> u32;
    pub fn wmi_send_mlo_vdev_pause(wmi: *mut wmi_unified, info: *mut mlo_vdev_pause) -> u32;
    pub fn wmi_service_enabled(wmi_handle: *mut wmi_unified, service_id: u32) -> bool;
    pub fn wmi_unified_cached_scan_report_cmd_send(wmi_handle: *mut wmi_unified) -> u32;
    pub fn wmi_unified_egap_conf_params_cmd(wmi_handle: *mut wmi_unified, egap_params: *mut wlan_green_ap_egap_params) -> u32;
    pub fn wmi_unified_extract_green_ap_ll_ps_param(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, green_ap_ll_ps_event_param: *mut wlan_green_ap_ll_ps_event_param) -> u32;
    pub fn wmi_unified_gpio_config_cmd_send(wmi_handle: *mut wmi_unified, param: *mut gpio_config_params) -> u32;
    pub fn wmi_unified_gpio_output_cmd_send(wmi_handle: *mut wmi_unified, param: *mut gpio_output_params) -> u32;
    pub fn wmi_unified_green_ap_ll_ps_send(wmi_handle: *mut wmi_unified, ll_ps_params: *mut green_ap_ll_ps_cmd_param) -> u32;
    pub fn wmi_unified_green_ap_ps_send(wmi_handle: *mut wmi_unified, value: u32, pdev_id: u8) -> u32;
    pub fn wmi_unified_nlo_mawc_cmd(wmi_handle: *mut wmi_unified, params: *mut nlo_mawc_params) -> u32;
    pub fn wmi_unified_obss_disable_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_pdev_param_send(wmi_handle: *mut wmi_unified, param: *mut pdev_params, mac_id: u8) -> u32;
    pub fn wmi_unified_pdev_utf_cmd_send(wmi_handle: *mut wmi_unified, param: *mut pdev_utf_params, mac_id: u8) -> u32;
    pub fn wmi_unified_pno_start_cmd(wmi_handle: *mut wmi_unified, pno: *mut pno_scan_req_params) -> u32;
    pub fn wmi_unified_pno_stop_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_register_event(wmi_handle: *mut wmi_unified, event_id: u32, handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>) -> u32;
    pub fn wmi_unified_register_event_handler(wmi_handle: *mut wmi_unified, event_id: u32, handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, rx_ctx: u8) -> u32;
    pub fn wmi_unified_scan_start_cmd_send(wmi_handle: *mut wmi_unified, param: *mut scan_req_params) -> u32;
    pub fn wmi_unified_scan_stop_cmd_send(wmi_handle: *mut wmi_unified, param: *mut scan_cancel_param) -> u32;
    pub fn wmi_unified_send_cfr_rcc_cmd(wmi_handle: *mut wmi_unified, cfg: *mut cfr_rcc_param) -> u32;
    pub fn wmi_unified_send_get_elna_bypass_cmd(wmi_handle: *mut wmi_unified, req: *mut get_elna_bypass_request) -> u32;
    pub fn wmi_unified_send_get_thermal_stats_cmd(wmi_handle: *mut wmi_unified, req_type: u32, temp_offset: u8) -> u32;
    pub fn wmi_unified_send_peer_cfr_capture_cmd(wmi_handle: *mut wmi_unified, param: *mut peer_cfr_params) -> u32;
    pub fn wmi_unified_send_set_elna_bypass_cmd(wmi_handle: *mut wmi_unified, req: *mut set_elna_bypass_request) -> u32;
    pub fn wmi_unified_send_set_mdns_config_cmd(wmi_handle: *mut wmi_unified, mdns_info: *mut mdns_config_info) -> u32;
    pub fn wmi_unified_unregister_event(wmi_handle: *mut wmi_unified, event_id: u32) -> u32;
    pub fn wmi_unified_unregister_event_handler(wmi_handle: *mut wmi_unified, event_id: u32) -> u32;
    pub fn wmi_unified_vdev_set_param_send(wmi_handle: *mut wmi_unified, param: *mut vdev_set_params) -> u32;
    // --- subsystem: string (1 symbols) ---
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (3 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (1 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    // --- subsystem: uaccess (6 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2___uaccess_mask_ptr"]
    pub fn __uaccess_mask_ptr(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_access_ok"]
    pub fn access_ok(addr: *const core::ffi::c_void, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_uaccess_ttbr0_disable"]
    pub fn uaccess_ttbr0_disable() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_uaccess_ttbr0_enable"]
    pub fn uaccess_ttbr0_enable() -> bool;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_goto_qca_cld3_wcn7750_c2_wlan_ioctl_ftm_1(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    // --- external kernel globals ---
    pub static mut jiffies: u64;
}
