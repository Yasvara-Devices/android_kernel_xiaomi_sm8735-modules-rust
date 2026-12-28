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

// Kernel ABI Surface Summary (1160 total, 362 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 1 symbols
//   [log       ] 2 symbols
//   [mm        ] 1 symbols
//   [other     ] 1148 symbols
//   [string    ] 5 symbols
//   [sync      ] 3 symbols

extern "C" {
    // --- subsystem: driver (1 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_device_mode_to_string"]
    pub fn device_mode_to_string(idx: u32) -> *const u8;
    // --- subsystem: log (2 symbols) ---
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: other (1148 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_GET_WMI_HDL_FROM_PSOC"]
    pub fn GET_WMI_HDL_FROM_PSOC(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    pub fn __cds_get_context(module_id: u32, func: *const u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    pub fn __hdd_objmgr_get_vdev_by_user(link_info: *mut wlan_hdd_link_info, id: u32, func: *const u8) -> *mut wlan_objmgr_vdev;
    pub fn __hdd_objmgr_put_vdev_by_user(vdev: *mut wlan_objmgr_vdev, id: u32, func: *const u8);
    pub fn __osif_vdev_sync_create_and_trans(dev: *mut device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    pub fn __osif_vdev_sync_trans_start(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    pub fn __osif_vdev_sync_trans_start_wait(net_dev: *mut net_device, out_vdev_sync: *mut *mut osif_vdev_sync, desc: *const u8) -> i32;
    pub fn __qdf_delayed_work_create(dwork: *mut qdf_delayed_work, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, context: *mut core::ffi::c_void, func: *const u8, line: u32) -> u32;
    pub fn __qdf_delayed_work_destroy(dwork: *mut qdf_delayed_work, func: *const u8, line: u32);
    pub fn __qdf_delayed_work_start(dwork: *mut qdf_delayed_work, msec: u32) -> bool;
    pub fn __qdf_mem_alloc_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, paddr: *mut u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_free(ptr: *mut core::ffi::c_void);
    pub fn __qdf_mem_free_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, vaddr: *mut core::ffi::c_void, paddr: u64, memctx: u64);
    pub fn __qdf_mem_malloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_op_protect(out_sync: *mut *mut qdf_op_sync, func: *const u8) -> i32;
    pub fn __qdf_op_unprotect(sync: *mut qdf_op_sync, func: *const u8);
    pub fn __qdf_runtime_lock_init(lock: *mut qdf_runtime_lock, name: *const u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3___qdf_test_and_clear_bit"]
    pub fn __qdf_test_and_clear_bit(nr: u32, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3___qdf_test_bit"]
    pub fn __qdf_test_bit(nr: u32, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3___qdf_trace_noop"]
    pub fn __qdf_trace_noop(module: u32, format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3___qdf_trace_noop_ret"]
    pub fn __qdf_trace_noop_ret(module: u32, format: *const u8, ...) -> bool;
    pub fn __qdf_trigger_self_recovery(psoc: *mut core::ffi::c_void, reason: u32, func: *const u8, line: u32);
    pub fn __qdf_wake_lock_create(lock: *mut qdf_wake_lock, name: *const u8, func: *const u8, line: u32) -> u32;
    pub fn __qdf_wake_lock_destroy(lock: *mut qdf_wake_lock, func: *const u8, line: u32);
    pub fn __wlan_hdd_validate_context(hdd_ctx: *mut hdd_context, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_action_oui_psoc_get_priv"]
    pub fn action_oui_psoc_get_priv(psoc: *mut wlan_objmgr_psoc) -> *mut action_oui_psoc_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_acquire"]
    pub fn bs_lock_acquire(bs_ctx: *mut bearer_switch_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_create"]
    pub fn bs_lock_create(bs_ctx: *mut bearer_switch_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_destroy"]
    pub fn bs_lock_destroy(bs_ctx: *mut bearer_switch_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_bs_lock_release"]
    pub fn bs_lock_release(bs_ctx: *mut bearer_switch_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_bs_sm_transition_to"]
    pub fn bs_sm_transition_to(bs_ctx: *mut bearer_switch_info, state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cdp_peer_map_attach"]
    pub fn cdp_peer_map_attach(soc: *mut cdp_soc_t, max_peers: u32, max_ast_index: u32, peer_map_unmap_v: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cdp_soc_set_param"]
    pub fn cdp_soc_set_param(soc: *mut cdp_soc_t, param: u32, value: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cdp_txrx_set_peer_param"]
    pub fn cdp_txrx_set_peer_param(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cdp_txrx_set_psoc_param"]
    pub fn cdp_txrx_set_psoc_param(soc: *mut cdp_soc_t, r#type: u32, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cdp_vdev_attach"]
    pub fn cdp_vdev_attach(soc: *mut cdp_soc_t, pdev_id: u8, vdev_info: *mut cdp_vdev_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cdp_vdev_detach"]
    pub fn cdp_vdev_detach(soc: *mut cdp_soc_t, vdev_id: u8, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, cb_context: *mut core::ffi::c_void) -> u32;
    pub fn cds_copy_hlp_info(input_dst_mac: *mut qdf_mac_addr, input_src_mac: *mut qdf_mac_addr, input_hlp_data_len: u16, input_hlp_data: *mut u8, output_dst_mac: *mut qdf_mac_addr, output_src_mac: *mut qdf_mac_addr, output_hlp_data_len: *mut u16, output_hlp_data: *mut u8);
    pub fn cds_flush_logs(is_fatal: u32, indicator: u32, reason_code: u32, dump_mac_trace: bool, recovery_needed: bool) -> u32;
    pub fn cfg80211_chandef_create(chandef: *mut cfg80211_chan_def, channel: *mut ieee80211_channel, chantype: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_mgmt_tx_status"]
    pub fn cfg80211_mgmt_tx_status(wdev: *mut wireless_dev, cookie: u64, buf: *const u8, len: u64, ack: bool, gfp: u32);
    pub fn cfg80211_ready_on_channel(wdev: *mut wireless_dev, cookie: u64, chan: *mut ieee80211_channel, duration: u32, gfp: u32);
    pub fn cfg80211_remain_on_channel_expired(wdev: *mut wireless_dev, cookie: u64, chan: *mut ieee80211_channel, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_rx_mgmt"]
    pub fn cfg80211_rx_mgmt(wdev: *mut wireless_dev, freq: i32, sig_dbm: i32, buf: *const u8, len: u64, flags: u32) -> bool;
    pub fn cfg80211_tdls_oper_request(dev: *mut net_device, peer: *const u8, oper: u32, reason_code: u16, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_vendor_event"]
    pub fn cfg80211_vendor_event(skb: *mut sk_buff, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cfg80211_vendor_event_alloc"]
    pub fn cfg80211_vendor_event_alloc(wiphy: *mut wiphy, wdev: *mut wireless_dev, approxlen: i32, event_idx: i32, gfp: u32) -> *mut sk_buff;
    pub fn cfg_nan_is_roam_config_disabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn cfg_psoc_get_values(psoc: *mut wlan_objmgr_psoc) -> *mut cfg_values;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_bss_select_ind_rsp"]
    pub fn cm_bss_select_ind_rsp(vdev: *mut wlan_objmgr_vdev, status: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_connect_rsp_get_mld_addr_or_bssid"]
    pub fn cm_connect_rsp_get_mld_addr_or_bssid(resp: *mut wlan_cm_connect_resp, bssid: *mut qdf_mac_addr);
    pub fn cm_csr_connect_done_ind(vdev: *mut wlan_objmgr_vdev, rsp: *mut wlan_cm_connect_resp) -> u32;
    pub fn cm_csr_connect_rsp(vdev: *mut wlan_objmgr_vdev, rsp: *mut cm_vdev_join_rsp) -> u32;
    pub fn cm_csr_disconnect_done_ind(vdev: *mut wlan_objmgr_vdev, rsp: *mut wlan_cm_discon_rsp) -> u32;
    pub fn cm_csr_get_vdev_dot11_mode(vdev_id: u8) -> u16;
    pub fn cm_csr_handle_diconnect_req(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_vdev_discon_req) -> u32;
    pub fn cm_csr_handle_join_req(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_vdev_connect_req, join_req: *mut cm_vdev_join_req, reassoc: bool) -> u32;
    pub fn cm_csr_is_ss_wait_for_key(vdev_id: u8) -> bool;
    pub fn cm_csr_send_set_ie(vdev: *mut wlan_objmgr_vdev);
    pub fn cm_csr_set_joined(vdev_id: u8);
    pub fn cm_csr_set_ss_none(vdev_id: u8);
    pub fn cm_csr_set_ss_wait_for_key(vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_ext_hdl_create"]
    pub fn cm_ext_hdl_create(vdev: *mut wlan_objmgr_vdev, ext_cm_ptr: *mut *mut cm_ext_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_ext_hdl_destroy"]
    pub fn cm_ext_hdl_destroy(vdev: *mut wlan_objmgr_vdev, ext_cm_ptr: *mut cm_ext_obj) -> u32;
    pub fn cm_handle_auth_offload(auth_event: *mut auth_offload_event) -> u32;
    pub fn cm_handle_disconnect_reason(data: *mut vdev_disconnect_event_data) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_handle_reassoc_req"]
    pub fn cm_handle_reassoc_req(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_vdev_reassoc_req) -> u32;
    pub fn cm_handle_roam_reason_better_ap(vdev_id: u8, rssi: u32);
    pub fn cm_handle_roam_reason_bmiss(vdev_id: u8, rssi: u32);
    pub fn cm_handle_roam_reason_btm(vdev_id: u8);
    pub fn cm_handle_roam_reason_deauth(vdev_id: u8, notif_params: u32, deauth_disassoc_frame: *mut u8, frame_len: u32);
    pub fn cm_handle_roam_reason_ho_failed(vdev_id: u8, bssid: qdf_mac_addr, hw_mode_trans_ind: *mut cm_hw_mode_trans_ind);
    pub fn cm_handle_roam_reason_invoke_roam_fail(vdev_id: u8, notif_params: u32, trans_ind: *mut cm_hw_mode_trans_ind);
    pub fn cm_handle_roam_reason_suitable_ap(vdev_id: u8, rssi: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_handle_roam_start"]
    pub fn cm_handle_roam_start(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_cm_roam_req) -> u32;
    pub fn cm_handle_roam_sync_update_hw_mode(trans_ind: *mut cm_hw_mode_trans_ind);
    pub fn cm_handle_scan_ch_list_data(data: *mut cm_roam_scan_ch_resp) -> u32;
    pub fn cm_invalid_roam_reason_handler(vdev_id: u32, notif: u32, reason: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_host_roam_enabled"]
    pub fn cm_is_host_roam_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_cmd"]
    pub fn cm_is_link_switch_cmd(cm_id: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_connect_req"]
    pub fn cm_is_link_switch_connect_req(req: *mut cm_connect_req) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_connect_resp"]
    pub fn cm_is_link_switch_connect_resp(resp: *mut wlan_cm_connect_resp) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_disconnect_req"]
    pub fn cm_is_link_switch_disconnect_req(req: *mut cm_disconnect_req) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_disconnect_resp"]
    pub fn cm_is_link_switch_disconnect_resp(resp: *mut wlan_cm_discon_rsp) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_nontx_scan_params_valid"]
    pub fn cm_is_nontx_scan_params_valid(cm_req: *mut cm_connect_req) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_is_open_mode"]
    pub fn cm_is_open_mode(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_acquire"]
    pub fn cm_lock_acquire(cm_ctx: *mut cnx_mgr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_create"]
    pub fn cm_lock_create(cm_ctx: *mut cnx_mgr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_destroy"]
    pub fn cm_lock_destroy(cm_ctx: *mut cnx_mgr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_lock_release"]
    pub fn cm_lock_release(cm_ctx: *mut cnx_mgr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_peer_create_on_bss_select_ind_resp"]
    pub fn cm_peer_create_on_bss_select_ind_resp(cm_ctx: *mut cnx_mgr, cm_id: *mut u32) -> u32;
    pub fn cm_process_join_req(join_req: *mut cm_vdev_join_req) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_reassoc_complete"]
    pub fn cm_reassoc_complete(cm_ctx: *mut cnx_mgr, resp: *mut wlan_cm_connect_resp) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_reassoc_hw_mode_change_resp"]
    pub fn cm_reassoc_hw_mode_change_resp(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, cm_id: u32, status: u32);
    pub fn cm_remove_force_bss_on_join_fail(join_req: *mut cm_vdev_join_req) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_add"]
    pub fn cm_req_history_add(cm_ctx: *mut cnx_mgr, cm_req: *mut cm_req);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_deinit"]
    pub fn cm_req_history_deinit(cm_ctx: *mut cnx_mgr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_del"]
    pub fn cm_req_history_del(cm_ctx: *mut cnx_mgr, cm_req: *mut cm_req, del_type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_init"]
    pub fn cm_req_history_init(cm_ctx: *mut cnx_mgr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_roam_bss_peer_create_rsp"]
    pub fn cm_roam_bss_peer_create_rsp(vdev: *mut wlan_objmgr_vdev, status: u32, peer_mac: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_roam_disconnect_rsp"]
    pub fn cm_roam_disconnect_rsp(vdev: *mut wlan_objmgr_vdev, resp: *mut wlan_cm_discon_rsp) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_roam_mlo_setup_info"]
    pub fn cm_roam_mlo_setup_info(vdev: *mut wlan_objmgr_vdev, frame_data: *mut roam_frame_info) -> u32;
    pub fn cm_roam_pe_sync_callback(sync_ind: *mut roam_offload_synch_ind, vdev_id: u8, ie_len: u16) -> u32;
    pub fn cm_roam_update_vdev(vdev: *mut wlan_objmgr_vdev, sync_ind: *mut roam_offload_synch_ind) -> u32;
    pub fn cm_rso_cmd_status_event_handler(vdev_id: u8, notif: u32) -> i32;
    pub fn cm_send_bss_peer_delete_req(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn cm_send_ies_for_roam_invoke(vdev: *mut wlan_objmgr_vdev, dot11_mode: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_ser_get_blocking_cmd"]
    pub fn cm_ser_get_blocking_cmd() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_sm_deliver_event_sync"]
    pub fn cm_sm_deliver_event_sync(cm_ctx: *mut cnx_mgr, event: u32, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_sm_history_print"]
    pub fn cm_sm_history_print(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_sm_transition_to"]
    pub fn cm_sm_transition_to(cm_ctx: *mut cnx_mgr, state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_preauth_entry"]
    pub fn cm_subst_preauth_entry(ctx: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_preauth_event"]
    pub fn cm_subst_preauth_event(ctx: *mut core::ffi::c_void, event: u16, data_len: u16, data: *mut core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_preauth_exit"]
    pub fn cm_subst_preauth_exit(ctx: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_reassoc_entry"]
    pub fn cm_subst_reassoc_entry(ctx: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_reassoc_event"]
    pub fn cm_subst_reassoc_event(ctx: *mut core::ffi::c_void, event: u16, data_len: u16, data: *mut core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_subst_reassoc_exit"]
    pub fn cm_subst_reassoc_exit(ctx: *mut core::ffi::c_void);
    pub fn cm_update_phymode_on_roam(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_cm_utf_set_mlme_ops"]
    pub fn cm_utf_set_mlme_ops(ext_ops: *mut mlme_ext_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn csr_mlme_get_concurrent_operation_freq() -> u32;
    pub fn csr_mlme_vdev_disconnect_all_p2p_client_event(vdev_id: u8) -> u32;
    pub fn csr_mlme_vdev_stop_bss(vdev_id: u8) -> u32;
    pub fn csr_send_csa_restart_req(vdev_id: u8) -> u32;
    pub fn direct_buf_rx_deinit() -> u32;
    pub fn direct_buf_rx_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_force_mode_to_string"]
    pub fn force_mode_to_string(mode: u32) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn get_random_bytes(buf: *mut core::ffi::c_void, len: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_get_wmi_unified_hdl_from_pdev"]
    pub fn get_wmi_unified_hdl_from_pdev(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_get_wmi_unified_hdl_from_psoc"]
    pub fn get_wmi_unified_hdl_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    pub fn hdd_adapter_dev_hold_debug(adapter: *mut hdd_adapter, dbgid: u32);
    pub fn hdd_adapter_dev_put_debug(adapter: *mut hdd_adapter, dbgid: u32);
    pub fn hdd_close_adapter(hdd_ctx: *mut hdd_context, adapter: *mut hdd_adapter, rtnl_held: bool);
    pub fn hdd_get_adapter(hdd_ctx: *mut hdd_context, mode: u32) -> *mut hdd_adapter;
    pub fn hdd_get_adapter_by_iface_name(hdd_ctx: *mut hdd_context, iface_name: *const u8) -> *mut hdd_adapter;
    pub fn hdd_get_front_adapter_no_lock(hdd_ctx: *mut hdd_context, out_adapter: *mut *mut hdd_adapter) -> u32;
    pub fn hdd_get_next_adapter_no_lock(hdd_ctx: *mut hdd_context, current_adapter: *mut hdd_adapter, out_adapter: *mut *mut hdd_adapter) -> u32;
    pub fn hdd_map_nl_chan_width(ch_width: u32) -> u32;
    pub fn hdd_open_adapter(hdd_ctx: *mut hdd_context, session_type: u8, iface_name: *const u8, mac_addr: *mut u8, name_assign_type: u8, rtnl_held: bool, params: *mut hdd_adapter_create_param) -> *mut hdd_adapter;
    pub fn hdd_softap_set_channel_change(link_info: *mut wlan_hdd_link_info, target_chan_freq: i32, ccfs1: u32, target_bw: u32, punct_bitmap: u32, forced: bool, allow_blocking: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_hdd_son_deliver_cac_status_event"]
    pub fn hdd_son_deliver_cac_status_event(adapter: *mut hdd_adapter, freq: u32, radar_detected: bool) -> i32;
    pub fn hdd_start_adapter(adapter: *mut hdd_adapter, rtnl_held: bool) -> i32;
    pub fn hdd_stop_adapter(hdd_ctx: *mut hdd_context, adapter: *mut hdd_adapter) -> u32;
    pub fn hdd_validate_next_adapter(curr: *mut *mut hdd_adapter, next: *mut *mut hdd_adapter, dbg_id: u32);
    pub fn host_diag_event_report_payload(event_Id: u16, length: u16, pPayload: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ieee80211_get_channel"]
    pub fn ieee80211_get_channel(wiphy: *mut wiphy, freq: i32) -> *mut ieee80211_channel;
    pub fn ieee80211_hdrlen(fc: u16) -> u32;
    pub fn if_mgr_deliver_event(vdev: *mut wlan_objmgr_vdev, event: u32, event_data: *mut if_mgr_event_data) -> u32;
    pub fn if_mgr_enable_roaming(pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, requestor: u32) -> u32;
    pub fn init_deinit_aux_dev_cap_free(tgt_psoc_info: *mut target_psoc_info) -> u32;
    pub fn init_deinit_chainmask_config(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info);
    pub fn init_deinit_chainmask_table_alloc(ser_ext_par: *mut wlan_psoc_host_service_ext_param) -> u32;
    pub fn init_deinit_chainmask_table_free(ser_ext_par: *mut wlan_psoc_host_service_ext_param) -> u32;
    pub fn init_deinit_dbr_ring_cap_free(tgt_psoc_info: *mut target_psoc_info) -> u32;
    pub fn init_deinit_is_preferred_hw_mode_supported(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> bool;
    pub fn init_deinit_is_service_ext_msg(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    pub fn init_deinit_msdu_idx_qtype_map_free(tgt_psoc_info: *mut target_psoc_info) -> u32;
    pub fn init_deinit_populate_aux_dev_cap_ext2(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_chainmask_tables(handle: *mut wmi_unified, evt: *mut u8, param: *mut wlan_psoc_host_chainmask_table) -> i32;
    pub fn init_deinit_populate_dbr_ring_cap(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_dbr_ring_cap_ext2(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_dbs_or_sbs_cap_ext2(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_fw_version_cmd(wmi_handle: *mut wmi_unified, event: *mut u8) -> i32;
    pub fn init_deinit_populate_hal_reg_cap_ext2(wmi_handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_hw_mode_capability(wmi_handle: *mut wmi_unified, event: *mut u8, tgt_hdl: *mut target_psoc_info) -> i32;
    pub fn init_deinit_populate_mac_phy_cap_ext2(wmi_handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_msdu_idx_qtype_map_ext2(wmi_handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_phy_reg_cap(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info, service_ready: bool) -> i32;
    pub fn init_deinit_populate_rcc_aoa_cap_ext2(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_sap_coex_capability(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8) -> i32;
    pub fn init_deinit_populate_scan_radio_cap_ext2(wmi_handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_service_bitmap(wmi_handle: *mut wmi_unified, event: *mut u8, service_bitmap: *mut u32) -> i32;
    pub fn init_deinit_populate_service_ready_ext2_param(handle: *mut wmi_unified, evt: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_service_ready_ext_param(handle: *mut wmi_unified, evt: *mut u8, param: *mut wlan_psoc_host_service_ext_param) -> i32;
    pub fn init_deinit_populate_spectral_bin_scale_params(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_populate_target_cap(wmi_handle: *mut wmi_unified, event: *mut u8, cap: *mut wlan_psoc_target_capability_info) -> i32;
    pub fn init_deinit_populate_twt_cap_ext2(psoc: *mut wlan_objmgr_psoc, handle: *mut wmi_unified, event: *mut u8, info: *mut tgt_info) -> i32;
    pub fn init_deinit_rcc_aoa_cap_ext2_free(tgt_psoc_info: *mut target_psoc_info) -> u32;
    pub fn init_deinit_scan_radio_cap_free(tgt_psoc_info: *mut target_psoc_info) -> u32;
    pub fn init_deinit_spectral_scaling_params_free(tgt_psoc_info: *mut target_psoc_info) -> u32;
    pub fn init_deinit_validate_160_80p80_fw_caps(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    pub fn init_deinit_wakeup_host_wait(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info);
    pub fn is_multi_link_roam(sync_ind: *mut roam_offload_synch_ind) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_is_p2p_oui"]
    pub fn is_p2p_oui(frm: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn kstrtou8(s: *const u8, base: u32, res: *mut u8) -> i32;
    pub fn lim_ap_mlme_vdev_disconnect_peers(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_ap_mlme_vdev_restart_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_ap_mlme_vdev_start_req_failed(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_ap_mlme_vdev_start_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_ap_mlme_vdev_stop_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_ap_mlme_vdev_up_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_ap_mlme_vdev_update_beacon(vdev_mlme: *mut vdev_mlme_obj, op: u32, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_handle_mlo_sta_csa_param(vdev: *mut wlan_objmgr_vdev, csa_params: *mut csa_offload_params);
    pub fn lim_is_csa_tx_pending(vdev_id: u8) -> bool;
    pub fn lim_ll_sap_continue_vdev_restart(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn lim_ll_sap_notify_chan_switch_started(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn lim_ll_sap_send_ecsa_action_frame(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8) -> u32;
    pub fn lim_mlo_ap_sta_assoc_fail(peer: *mut wlan_objmgr_peer);
    pub fn lim_mlo_ap_sta_assoc_suc(peer: *mut wlan_objmgr_peer);
    pub fn lim_mlo_cleanup_partner_peer(peer: *mut wlan_objmgr_peer);
    pub fn lim_mlo_proc_assoc_req_frm(vdev: *mut wlan_objmgr_vdev, ml_peer: *mut wlan_mlo_peer_context, link_addr: *mut qdf_mac_addr, buf: *mut sk_buff) -> u32;
    pub fn lim_mon_mlme_vdev_start_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_process_mlm_del_all_sta_rsp(vdev_mlme: *mut vdev_mlme_obj, rsp: *mut peer_delete_all_response) -> u32;
    pub fn lim_send_csa_tx_complete(vdev_id: u8);
    pub fn lim_set_tpc_power(mac_ctx: *mut mac_context, session: *mut pe_session, bss_desc: *mut bss_description) -> bool;
    pub fn lim_sta_mlme_vdev_disconnect_bss(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_sta_mlme_vdev_req_fail(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_sta_mlme_vdev_restart_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_sta_mlme_vdev_sta_disconnect_start(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_sta_mlme_vdev_start_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn lim_sta_mlme_vdev_stop_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ll_sap_get_cur_freq_unused_cu"]
    pub fn ll_sap_get_cur_freq_unused_cu(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ll_sap_get_vdev_priv_obj"]
    pub fn ll_sap_get_vdev_priv_obj(vdev: *mut wlan_objmgr_vdev) -> *mut ll_sap_vdev_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ll_sap_set_cur_freq_unused_cu"]
    pub fn ll_sap_set_cur_freq_unused_cu(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, unused_cu: u32) -> u32;
    pub fn ml_is_nlink_service_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ml_nlink_clr_emlsr_mode_disable_req(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, req_source: u32) -> u32;
    pub fn ml_nlink_clr_force_state(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn ml_nlink_conn_change_notify(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, evt: u32, data: *mut ml_nlink_change_event) -> u32;
    pub fn ml_nlink_convert_link_bitmap_to_ids(link_bitmap: u32, link_id_sz: u8, link_ids: *mut u8) -> u32;
    pub fn ml_nlink_convert_linkid_bitmap_to_vdev_bitmap(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, link_bitmap: u32, associated_bitmap: *mut u32, vdev_id_bitmap_sz: *mut u32, vdev_id_bitmap: *mut u32, vdev_id_num: *mut u8, vdev_ids: *mut u8);
    pub fn ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, vdev_id_bitmap_sz: u32, vdev_id_bitmap: *mut u32, link_bitmap: *mut u32, associated_bitmap: *mut u32);
    pub fn ml_nlink_convert_vdev_ids_to_link_bitmap(psoc: *mut wlan_objmgr_psoc, mlo_vdev_lst: *mut u8, num_ml_vdev: u8) -> u32;
    pub fn ml_nlink_get_curr_force_state(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, force_cmd: *mut ml_link_force_state);
    pub fn ml_nlink_get_dynamic_inactive_links(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, dynamic_link_bitmap: *mut u16, force_link_bitmap: *mut u16);
    pub fn ml_nlink_get_emlsr_mode_disable_req(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ml_nlink_get_standby_link_bitmap(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ml_nlink_get_standby_link_freq(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, standby_link_bmap: u32) -> u32;
    pub fn ml_nlink_init_concurrency_link_request(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev);
    pub fn ml_nlink_populate_disallow_modes(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, req: *mut mlo_link_set_active_req, link_control_flags: u32);
    pub fn ml_nlink_set_curr_force_active_num_state(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, link_num: u8, link_bitmap: u16);
    pub fn ml_nlink_set_curr_force_active_state(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, link_bitmap: u16, ctrl: u32);
    pub fn ml_nlink_set_curr_force_inactive_num_state(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, link_num: u8, link_bitmap: u16);
    pub fn ml_nlink_set_curr_force_inactive_state(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, link_bitmap: u16, ctrl: u32);
    pub fn ml_nlink_set_dynamic_inactive_links(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, dynamic_link_bitmap: u16);
    pub fn ml_nlink_update_force_link_request(psoc: *mut wlan_objmgr_psoc, vdev: *mut wlan_objmgr_vdev, req: *mut set_link_req, source: u32);
    pub fn ml_nlink_vendor_command_set_link(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, link_control_mode: u32, reason: u32, mode: u32, link_num: u8, link_bitmap: u16, link_bitmap2: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlme_check_index_setparam"]
    pub fn mlme_check_index_setparam(param: *mut dev_set_param, paramid: u32, paramvalue: u32, index: u8, n_params: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlme_cm_osif_perfd_reset_cpufreq"]
    pub fn mlme_cm_osif_perfd_reset_cpufreq();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_cmd_mutex_acquire"]
    pub fn mlme_vdev_cmd_mutex_acquire(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_cmd_mutex_release"]
    pub fn mlme_vdev_cmd_mutex_release(vdev_mlme: *mut vdev_mlme_obj);
    pub fn mlme_vdev_sm_deliver_event(vdev_mlme: *mut vdev_mlme_obj, event: u32, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_sm_spin_lock"]
    pub fn mlme_vdev_sm_spin_lock(vdev_mlme: *mut vdev_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlme_vdev_sm_spin_unlock"]
    pub fn mlme_vdev_sm_spin_unlock(vdev_mlme: *mut vdev_mlme_obj);
    pub fn mlo_add_all_link_probe_rsp_to_scan_db(psoc: *mut wlan_objmgr_psoc, rcvd_frame: *mut roam_scan_candidate_frame) -> u32;
    pub fn mlo_ap_get_vdev_list(vdev: *mut wlan_objmgr_vdev, vdev_count: *mut u16, wlan_vdev_list: *mut *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlo_ap_get_vdev_list_no_flag"]
    pub fn mlo_ap_get_vdev_list_no_flag(vdev: *mut wlan_objmgr_vdev, vdev_count: *mut u16, wlan_vdev_list: *mut *mut wlan_objmgr_vdev);
    pub fn mlo_check_if_all_links_up(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_check_if_all_vdev_up(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_check_is_given_vdevs_on_same_mld(psoc: *mut wlan_objmgr_psoc, vdev_id_1: u8, vdev_id_2: u8) -> bool;
    pub fn mlo_cm_roam_sync_cb(vdev: *mut wlan_objmgr_vdev, event: *mut core::ffi::c_void, event_data_len: u32) -> u32;
    pub fn mlo_defer_set_keys(vdev: *mut wlan_objmgr_vdev, link_id: u8, value: bool);
    pub fn mlo_disconnect(vdev: *mut wlan_objmgr_vdev, source: u32, reason_code: u32, bssid: *mut qdf_mac_addr) -> u32;
    pub fn mlo_enable_rso(pdev: *mut wlan_objmgr_pdev, vdev: *mut wlan_objmgr_vdev, rsp: *mut wlan_cm_connect_resp) -> u32;
    pub fn mlo_fw_roam_sync_req(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, event: *mut core::ffi::c_void, event_data_len: u32) -> u32;
    pub fn mlo_get_curr_link_combination(vdev: *mut wlan_objmgr_vdev) -> u8;
    pub fn mlo_get_ml_vdev_list(vdev: *mut wlan_objmgr_vdev, vdev_count: *mut u16, wlan_vdev_list: *mut *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlo_get_sta_ctx_bss_mld_addr"]
    pub fn mlo_get_sta_ctx_bss_mld_addr(vdev: *mut wlan_objmgr_vdev) -> *mut qdf_mac_addr;
    pub fn mlo_internal_disconnect_links(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_is_any_link_disconnecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_is_ml_connection_in_progress(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlo_is_mld_connecting(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_is_mld_sta(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_is_mld_vdevs_active(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_is_set_key_defered(vdev: *mut wlan_objmgr_vdev, link_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlo_is_sta_bridge_vdev"]
    pub fn mlo_is_sta_bridge_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_is_sta_inactivity_allowed_with_quiet(psoc: *mut wlan_objmgr_psoc, vdev_id_list: *mut u8, num_mlo: u8, mlo_idx: *mut u8, affected_links: u8, affected_list: *mut u8) -> bool;
    pub fn mlo_mgr_check_if_all_partner_links_rejected(vdev: *mut wlan_objmgr_vdev, resp: *mut wlan_cm_connect_resp);
    pub fn mlo_mgr_get_ap_link(vdev: *mut wlan_objmgr_vdev) -> *mut mlo_link_info;
    pub fn mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: i32) -> *mut mlo_link_info;
    pub fn mlo_mgr_if_freq_n_inactive_links_freq_same(vdev: *mut wlan_objmgr_vdev, freq: u32) -> bool;
    pub fn mlo_mgr_is_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn mlo_mgr_link_switch_connect_done(vdev: *mut wlan_objmgr_vdev, status: u32);
    pub fn mlo_mgr_link_switch_disconnect_done(vdev: *mut wlan_objmgr_vdev, discon_status: u32, is_link_switch_resp: bool) -> u32;
    pub fn mlo_mgr_register_link_switch_notifier(comp_id: u32, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_link_switch_req, u32) -> u32>) -> u32;
    pub fn mlo_mgr_reset_ap_link_info(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_mgr_roam_update_ap_link_info(vdev: *mut wlan_objmgr_vdev, src_link_info: *mut ml_setup_link_param, channel: *mut wlan_channel);
    pub fn mlo_mgr_unregister_link_switch_notifier(comp_id: u32) -> u32;
    pub fn mlo_mgr_update_ap_channel_info(vdev: *mut wlan_objmgr_vdev, link_id: u8, ap_link_addr: *mut u8, channel: wlan_channel);
    pub fn mlo_reg_mlme_ext_cb(ctx: *mut mlo_mgr_context, ops: *mut mlo_mlme_ext_ops) -> u32;
    pub fn mlo_release_vdev_ref(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_roam_connect_complete(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_roam_copy_partner_info(partner_info: *mut mlo_partner_info, sync_ind: *mut roam_offload_synch_ind, skip_vdev_id: u8, fill_all_links: bool);
    pub fn mlo_roam_copy_reassoc_rsp(vdev: *mut wlan_objmgr_vdev, reassoc_rsp: *mut wlan_cm_connect_resp, auth_status: u32) -> u32;
    pub fn mlo_roam_free_copied_reassoc_rsp(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_roam_get_link_freq_from_mac_addr(sync_ind: *mut roam_offload_synch_ind, link_mac_addr: *mut u8) -> u32;
    pub fn mlo_roam_get_link_id(vdev_id: u8, sync_ind: *mut roam_offload_synch_ind) -> u32;
    pub fn mlo_roam_is_auth_status_connected(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> bool;
    pub fn mlo_roam_set_link_id(vdev: *mut wlan_objmgr_vdev, sync_ind: *mut roam_offload_synch_ind);
    pub fn mlo_roam_update_connected_links(vdev: *mut wlan_objmgr_vdev, connect_rsp: *mut wlan_cm_connect_resp);
    pub fn mlo_ser_set_link_req(req: *mut mlo_link_set_active_req) -> u32;
    pub fn mlo_set_chan_switch_in_progress(vdev: *mut wlan_objmgr_vdev, val: bool) -> u32;
    pub fn mlo_set_single_link_ml_roaming(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, is_single_link_ml_roaming: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlo_set_sta_ctx_bss_mld_addr"]
    pub fn mlo_set_sta_ctx_bss_mld_addr(vdev: *mut wlan_objmgr_vdev, bss_mld_addr: *mut qdf_mac_addr);
    pub fn mlo_sta_link_connect_notify(vdev: *mut wlan_objmgr_vdev, rsp: *mut wlan_cm_connect_resp);
    pub fn mlo_sta_link_disconn_notify(vdev: *mut wlan_objmgr_vdev, resp: *mut wlan_cm_discon_rsp);
    pub fn mlo_sta_save_quiet_status(mlo_dev_ctx: *mut wlan_mlo_dev_context, link_id: u8, quiet_status: bool) -> u32;
    pub fn mlo_sta_set_all_vdevs_connect_req_bmap(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_sta_stop_reconfig_timer(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_sta_stop_reconfig_timer_by_vdev(vdev: *mut wlan_objmgr_vdev);
    pub fn mlo_unreg_mlme_ext_cb(ctx: *mut mlo_mgr_context) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_mlo_update_connected_links"]
    pub fn mlo_update_connected_links(vdev: *mut wlan_objmgr_vdev, value: u8);
    pub fn mlo_update_tsf_sync_support(psoc: *mut wlan_objmgr_psoc, tsf_sync_enable: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    pub fn osif_request_alloc(params: *const osif_request_params) -> *mut osif_request;
    pub fn osif_request_complete(request: *mut osif_request);
    pub fn osif_request_cookie(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_get(cookie: *mut core::ffi::c_void) -> *mut osif_request;
    pub fn osif_request_priv(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_put(request: *mut osif_request);
    pub fn osif_request_wait_for_response(request: *mut osif_request) -> i32;
    pub fn osif_vdev_mgr_get_p2p_wdev() -> *mut wireless_dev;
    pub fn osif_vdev_sync_destroy(vdev_sync: *mut osif_vdev_sync);
    pub fn osif_vdev_sync_register(net_dev: *mut net_device, vdev_sync: *mut osif_vdev_sync);
    pub fn osif_vdev_sync_trans_stop(vdev_sync: *mut osif_vdev_sync);
    pub fn osif_vdev_sync_unregister(net_dev: *mut net_device) -> *mut osif_vdev_sync;
    pub fn osif_vdev_sync_wait_for_ops(vdev_sync: *mut osif_vdev_sync);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_p2p_is_vdev_wfd_r2_mode"]
    pub fn p2p_is_vdev_wfd_r2_mode(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_pcl_type_to_string"]
    pub fn pcl_type_to_string(idx: u32) -> *const u8;
    pub fn pe_find_session_by_vdev_id(mac: *mut mac_context, vdev_id: u8) -> *mut pe_session;
    pub fn pld_exit_power_save(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_pld_get_wlan_unsafe_channel"]
    pub fn pld_get_wlan_unsafe_channel(dev: *mut device, unsafe_ch_list: *mut u16, ch_count: *mut u16, buf_len: u16) -> i32;
    pub fn pmo_register_resume_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn pmo_register_suspend_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn pmo_tgt_gtk_rsp_evt(psoc: *mut wlan_objmgr_psoc, rsp_param: *mut pmo_gtk_rsp_params) -> u32;
    pub fn pmo_tgt_lphb_rsp_evt(psoc: *mut wlan_objmgr_psoc, rsp_param: *mut pmo_lphb_rsp) -> u32;
    pub fn pmo_unregister_resume_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32;
    pub fn pmo_unregister_suspend_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_policy_mgr_is_3vifs_mcc_to_scc_enabled"]
    pub fn policy_mgr_is_3vifs_mcc_to_scc_enabled(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_clear_bit"]
    pub fn qdf_atomic_clear_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_dec"]
    pub fn qdf_atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_dec_and_test"]
    pub fn qdf_atomic_dec_and_test(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_dec_return"]
    pub fn qdf_atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_inc"]
    pub fn qdf_atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_inc_return"]
    pub fn qdf_atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_init"]
    pub fn qdf_atomic_init(v: *mut atomic_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_read"]
    pub fn qdf_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_set"]
    pub fn qdf_atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_set_bit"]
    pub fn qdf_atomic_set_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_test_and_set_bit"]
    pub fn qdf_atomic_test_and_set_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_test_bit"]
    pub fn qdf_atomic_test_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_copy_macaddr"]
    pub fn qdf_copy_macaddr(dst_addr: *mut qdf_mac_addr, src_addr: *const qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_create_work"]
    pub fn qdf_create_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_do_div"]
    pub fn qdf_do_div(dividend: u64, divisor: u32) -> u64;
    pub fn qdf_event_create(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_destroy(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_reset(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set_all(event: *mut qdf_evt) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_flush_work"]
    pub fn qdf_flush_work(work: *mut __qdf_work_t);
    pub fn qdf_get_current_task() -> *mut task_struct;
    pub fn qdf_get_hash(r#type: *mut u8, element_cnt: u8, addr: *mut *mut u8, addr_len: *mut u32, hash: *mut i8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_get_log_timestamp"]
    pub fn qdf_get_log_timestamp() -> u64;
    pub fn qdf_get_pidx() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_get_random_bytes"]
    pub fn qdf_get_random_bytes(buf: *mut core::ffi::c_void, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_get_system_timestamp"]
    pub fn qdf_get_system_timestamp() -> u64;
    pub fn qdf_get_time_of_the_day_ms() -> u64;
    pub fn qdf_get_time_of_the_day_us() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_hex_str_to_binary"]
    pub fn qdf_hex_str_to_binary(dst: *mut u8, src: *const u8, count: u64) -> i32;
    pub fn qdf_idr_alloc(idp: *mut __qdf_idr_s, ptr: *mut core::ffi::c_void, id: *mut i32) -> u32;
    pub fn qdf_idr_create(idp: *mut __qdf_idr_s) -> u32;
    pub fn qdf_idr_destroy(idp: *mut __qdf_idr_s) -> u32;
    pub fn qdf_idr_find(idp: *mut __qdf_idr_s, id: i32, ptr: *mut *mut core::ffi::c_void) -> u32;
    pub fn qdf_idr_remove(idp: *mut __qdf_idr_s, id: i32) -> u32;
    pub fn qdf_is_driver_state_module_stop() -> bool;
    pub fn qdf_is_driver_unloading() -> bool;
    pub fn qdf_is_drv_supported() -> bool;
    pub fn qdf_is_fw_down() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_is_macaddr_broadcast"]
    pub fn qdf_is_macaddr_broadcast(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_is_macaddr_equal"]
    pub fn qdf_is_macaddr_equal(mac_addr1: *const qdf_mac_addr, mac_addr2: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_is_macaddr_group"]
    pub fn qdf_is_macaddr_group(mac_addr: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_is_macaddr_zero"]
    pub fn qdf_is_macaddr_zero(mac_addr: *const qdf_mac_addr) -> bool;
    pub fn qdf_is_recovering() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_ktime_get"]
    pub fn qdf_ktime_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_ktime_to_us"]
    pub fn qdf_ktime_to_us(ktime: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_list_create"]
    pub fn qdf_list_create(list: *mut qdf_list_s, max_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_list_destroy"]
    pub fn qdf_list_destroy(list: *mut qdf_list_s);
    pub fn qdf_list_empty(list: *mut qdf_list_s) -> bool;
    pub fn qdf_list_insert_after(list: *mut qdf_list_s, new_node: *mut list_head, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_back(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_before(list: *mut qdf_list_s, new_node: *mut list_head, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_front(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_list_max_size"]
    pub fn qdf_list_max_size(list: *mut qdf_list_s) -> u32;
    pub fn qdf_list_peek_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_peek_next(list: *mut qdf_list_s, node: *mut list_head, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_back(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_node(list: *mut qdf_list_s, node_to_remove: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_list_size"]
    pub fn qdf_list_size(list: *mut qdf_list_s) -> u32;
    pub fn qdf_logging_flush_logs();
    pub fn qdf_mc_timer_destroy(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_get_current_state(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_get_system_ticks() -> u64;
    pub fn qdf_mc_timer_get_system_time() -> u64;
    pub fn qdf_mc_timer_init(timer: *mut qdf_mc_timer_s, timer_type: u32, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data: *mut core::ffi::c_void) -> u32;
    pub fn qdf_mc_timer_start(timer: *mut qdf_mc_timer_s, expiration_time: u32) -> u32;
    pub fn qdf_mc_timer_stop(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mc_timer_stop_sync(timer: *mut qdf_mc_timer_s) -> u32;
    pub fn qdf_mem_cmp(left: *const core::ffi::c_void, right: *const core::ffi::c_void, size: u64) -> i32;
    pub fn qdf_mem_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_malloc_atomic_fl(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn qdf_mem_set(ptr: *mut core::ffi::c_void, num_bytes: u32, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_mem_zero"]
    pub fn qdf_mem_zero(ptr: *mut core::ffi::c_void, num_bytes: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_mtrace"]
    pub fn qdf_mtrace(src_module: u32, dst_module: u32, message_id: u16, vdev_id: u8, data: u32);
    pub fn qdf_mutex_acquire(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_create(lock: *mut qdf_lock_s, func: *const u8, line: i32) -> u32;
    pub fn qdf_mutex_destroy(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_release(lock: *mut qdf_lock_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_alloc_fl"]
    pub fn qdf_nbuf_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, prio: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_data"]
    pub fn qdf_nbuf_data(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_free"]
    pub fn qdf_nbuf_free(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_put_tail"]
    pub fn qdf_nbuf_put_tail(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_set_protocol"]
    pub fn qdf_nbuf_set_protocol(buf: *mut sk_buff, proto: u16);
    pub fn qdf_print_set_category_verbose(idx: u32, category: u32, verbose: u32, is_set: bool) -> u32;
    pub fn qdf_runtime_lock_deinit(lock: *mut qdf_runtime_lock);
    pub fn qdf_runtime_pm_allow_suspend(lock: *mut qdf_runtime_lock) -> u32;
    pub fn qdf_runtime_pm_prevent_suspend(lock: *mut qdf_runtime_lock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_sched_work"]
    pub fn qdf_sched_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_set_macaddr_broadcast"]
    pub fn qdf_set_macaddr_broadcast(mac_addr: *mut qdf_mac_addr);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_spin_lock"]
    pub fn qdf_spin_lock(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_spin_lock_bh"]
    pub fn qdf_spin_lock_bh(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_spin_unlock"]
    pub fn qdf_spin_unlock(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_spin_unlock_bh"]
    pub fn qdf_spin_unlock_bh(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_spinlock_create"]
    pub fn qdf_spinlock_create(lock: *mut qdf_spinlock, func: *const u8, line: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_spinlock_destroy"]
    pub fn qdf_spinlock_destroy(lock: *mut qdf_spinlock);
    pub fn qdf_status_from_os_return(rc: i32) -> u32;
    pub fn qdf_status_to_os_return(status: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_cmp"]
    pub fn qdf_str_cmp(str1: *const u8, str2: *const u8) -> i32;
    pub fn qdf_str_copy_all_before_char(str: *mut u8, str_len: u32, dst: *mut u8, dst_len: u32, c: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_lcopy"]
    pub fn qdf_str_lcopy(dest: *mut u8, src: *const u8, dest_size: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_left_trim"]
    pub fn qdf_str_left_trim(str: *const u8) -> *const u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_len"]
    pub fn qdf_str_len(str: *const u8) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_trim"]
    pub fn qdf_str_trim(str: *mut u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_system_time_after"]
    pub fn qdf_system_time_after(a: u64, b: u64) -> bool;
    pub fn qdf_trace_hex_dump(module: u32, level: u32, data: *mut core::ffi::c_void, buf_len: i32);
    pub fn qdf_trace_msg(module: u32, level: u32, str_format: *const u8, ...);
    pub fn qdf_uint16_array_parse(in_str: *const u8, out_array: *mut u16, array_size: u64, out_size: *mut u64) -> u32;
    pub fn qdf_uint32_array_parse(in_str: *const u8, out_array: *mut u32, array_size: u64, out_size: *mut u64) -> u32;
    pub fn qdf_uint64_parse(int_str: *const u8, out_int: *mut u64) -> u32;
    pub fn qdf_uint8_array_parse(in_str: *const u8, out_array: *mut u8, array_size: u64, out_size: *mut u64) -> u32;
    pub fn qdf_wait_for_event_completion(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wait_single_event(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wake_lock_acquire(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_release(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_timeout_acquire(lock: *mut qdf_wake_lock, msec: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_qdf_zero_macaddr"]
    pub fn qdf_zero_macaddr(mac_addr: *mut qdf_mac_addr);
    pub fn rtnl_trylock() -> i32;
    pub fn rtnl_unlock();
    pub fn sap_clear_global_dfs_param(mac_handle: *mut opaque_mac_handle, sap_ctx: *mut sap_context) -> u32;
    pub fn scheduler_post_message_debug(src_id: u32, dest_id: u32, que_id: u32, msg: *mut scheduler_msg, line: i32, func: *const u8) -> u32;
    pub fn scm_get_mld_addr_by_link_addr(pdev: *mut wlan_objmgr_pdev, link_addr: *mut qdf_mac_addr, mld_mac_addr: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn sme_get_vdev_type_nss(dev_mode: u32, nss_2g: *mut u8, nss_5g: *mut u8);
    pub fn sme_vdev_del_resp(vdev_id: u8);
    pub fn sme_vdev_self_peer_delete_resp(del_vdev_req: *mut del_vdev_params) -> u32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_add_11ax_modes"]
    pub fn target_if_add_11ax_modes(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_alloc_pdevs"]
    pub fn target_if_alloc_pdevs(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    pub fn target_if_allow_pm_after_roam_sync(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_atf_cfg_enable"]
    pub fn target_if_atf_cfg_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_btcoex_cfg_enable"]
    pub fn target_if_btcoex_cfg_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_cfr_support_enable"]
    pub fn target_if_cfr_support_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    pub fn target_if_cfr_tx_ops_register(tx_ops: *mut wlan_lmac_if_tx_ops);
    pub fn target_if_coap_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_coex_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_cp_stats_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_crypto_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_dbam_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_dcs_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_direct_buf_rx_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_eapol_minrate_enable"]
    pub fn target_if_eapol_minrate_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_ext_res_cfg_enable"]
    pub fn target_if_ext_res_cfg_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    pub fn target_if_ftm_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_get_conc_scan_config_bits"]
    pub fn target_if_get_conc_scan_config_bits(tgt_hdl: *mut target_psoc_info) -> i32;
    pub fn target_if_gpio_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_is_vdev_valid"]
    pub fn target_if_is_vdev_valid(vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_lteu_cfg_enable"]
    pub fn target_if_lteu_cfg_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_mesh_support_enable"]
    pub fn target_if_mesh_support_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    pub fn target_if_mlo_register_trace_link_set_active_cb(psoc: *mut wlan_objmgr_psoc, trace_link_set_active_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_set_active_param, *mut mlo_link_set_active_resp)>);
    pub fn target_if_mlo_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_peer_cfg_enable"]
    pub fn target_if_peer_cfg_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    pub fn target_if_phy_ch_width_to_wmi_chan_width(ch_width: u32) -> u32;
    pub fn target_if_prevent_pm_during_roam_sync(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_print_service_ready_ext_param"]
    pub fn target_if_print_service_ready_ext_param(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_reg_set_afc_dev_type"]
    pub fn target_if_reg_set_afc_dev_type(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    pub fn target_if_register_dfs_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_register_green_ap_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_res_cfg_get_num_max_mlo_link"]
    pub fn target_if_res_cfg_get_num_max_mlo_link(tgt_hdl: *mut target_psoc_info) -> u16;
    pub fn target_if_scan_set_max_active_scans(psoc: *mut wlan_objmgr_psoc, max_active_scans: u32) -> u32;
    pub fn target_if_scan_tx_ops_register(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_num_max_mlo_link"]
    pub fn target_if_set_num_max_mlo_link(psoc: *mut wlan_objmgr_psoc, info: *mut tgt_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_pktlog_checksum"]
    pub fn target_if_set_pktlog_checksum(pdev: *mut wlan_objmgr_pdev, tgt_hdl: *mut target_psoc_info, checksum: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_regulatory_eirp_preferred_support"]
    pub fn target_if_set_regulatory_eirp_preferred_support(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_reo_shared_qref_feature"]
    pub fn target_if_set_reo_shared_qref_feature(psoc: *mut wlan_objmgr_psoc, info: *mut tgt_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_twt_ap_pdev_count"]
    pub fn target_if_set_twt_ap_pdev_count(info: *mut tgt_info, tgt_hdl: *mut target_psoc_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_smart_antenna_enable"]
    pub fn target_if_smart_antenna_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    pub fn target_if_spatial_reuse_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops);
    pub fn target_if_sptrl_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_sw_version_check"]
    pub fn target_if_sw_version_check(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8) -> u32;
    pub fn target_if_twt_fill_tgt_caps(psoc: *mut wlan_objmgr_psoc, wmi_handle: *mut wmi_unified) -> u32;
    pub fn target_if_twt_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_twt_set_twt_ack_support(psoc: *mut wlan_objmgr_psoc, val: bool) -> u32;
    pub fn target_if_twt_set_wake_dur_and_wake_intvl(psoc: *mut wlan_objmgr_psoc, min_wake_dur: u16, max_wake_dur: u16, min_wake_intvl: u16, max_wake_intvl: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_update_pdev_tgt_info"]
    pub fn target_if_update_pdev_tgt_info(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_vdev_mgr_get_rx_ops"]
    pub fn target_if_vdev_mgr_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlme_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_vdev_mgr_get_tx_ops"]
    pub fn target_if_vdev_mgr_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlme_tx_ops;
    pub fn target_if_vdev_mgr_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops) -> u32;
    pub fn target_if_vdev_mgr_rsp_timer_start(psoc: *mut wlan_objmgr_psoc, vdev_rsp: *mut vdev_response_timer, set_bit: u32) -> u32;
    pub fn target_if_vdev_mgr_rsp_timer_stop(psoc: *mut wlan_objmgr_psoc, vdev_rsp: *mut vdev_response_timer, clear_bit: u32) -> u32;
    pub fn target_if_wifi_pos_register_tx_ops(tx_ops: *mut wlan_lmac_if_tx_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_if_wifi_radar_support_enable"]
    pub fn target_if_wifi_radar_support_enable(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, evt_buf: *mut u8);
    pub fn target_if_wmi_chan_width_to_phy_ch_width(ch_width: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_is_multipass_sap"]
    pub fn target_is_multipass_sap(psoc_info: *mut target_psoc_info) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_pdev_get_feature_ptr"]
    pub fn target_pdev_get_feature_ptr(pdev_info: *mut target_pdev_info) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_pdev_get_phy_idx"]
    pub fn target_pdev_get_phy_idx(pdev_info: *mut target_pdev_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_pdev_get_wmi_handle"]
    pub fn target_pdev_get_wmi_handle(pdev_info: *mut target_pdev_info) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_feature_ptr"]
    pub fn target_psoc_get_feature_ptr(psoc_info: *mut target_psoc_info) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_hif_hdl"]
    pub fn target_psoc_get_hif_hdl(psoc_info: *mut target_psoc_info) -> *mut hif_opaque_softc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_htc_hdl"]
    pub fn target_psoc_get_htc_hdl(psoc_info: *mut target_psoc_info) -> *mut opaque_htc_handle;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_mac_phy_cap"]
    pub fn target_psoc_get_mac_phy_cap(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_mac_phy_caps;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_mlo_sap_support_link"]
    pub fn target_psoc_get_mlo_sap_support_link(tgt_hdl: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_num_radios"]
    pub fn target_psoc_get_num_radios(psoc_info: *mut target_psoc_info) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_num_radios_for_mode"]
    pub fn target_psoc_get_num_radios_for_mode(psoc_info: *mut target_psoc_info, mode: u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_num_scan_radio_caps"]
    pub fn target_psoc_get_num_scan_radio_caps(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_preferred_hw_mode"]
    pub fn target_psoc_get_preferred_hw_mode(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_sap_coex_fixed_chan_cap"]
    pub fn target_psoc_get_sap_coex_fixed_chan_cap(psoc_info: *mut target_psoc_info) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_scan_radio_caps"]
    pub fn target_psoc_get_scan_radio_caps(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_scan_radio_caps;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_service_ext_param"]
    pub fn target_psoc_get_service_ext_param(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_host_service_ext_param;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_cap_flags"]
    pub fn target_psoc_get_target_cap_flags(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_caps"]
    pub fn target_psoc_get_target_caps(psoc_info: *mut target_psoc_info) -> *mut wlan_psoc_target_capability_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_dp_peer_meta_data_ver"]
    pub fn target_psoc_get_target_dp_peer_meta_data_ver(psoc_info: *mut target_psoc_info) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_rev"]
    pub fn target_psoc_get_target_rev(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_type"]
    pub fn target_psoc_get_target_type(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_ver"]
    pub fn target_psoc_get_target_ver(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_wlan_res_cfg"]
    pub fn target_psoc_get_wlan_res_cfg(psoc_info: *mut target_psoc_info) -> *mut target_resource_config;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_wmi_hdl"]
    pub fn target_psoc_get_wmi_hdl(psoc_info: *mut target_psoc_info) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_set_htc_hdl"]
    pub fn target_psoc_set_htc_hdl(psoc_info: *mut target_psoc_info, htc_hdl: *mut opaque_htc_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_set_num_radios"]
    pub fn target_psoc_set_num_radios(psoc_info: *mut target_psoc_info, num_radios: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_set_preferred_hw_mode"]
    pub fn target_psoc_set_preferred_hw_mode(psoc_info: *mut target_psoc_info, preferred_hw_mode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_tgt_dfs_is_stadfs_enabled"]
    pub fn tgt_dfs_is_stadfs_enabled(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn tgt_dfs_radar_enable(pdev: *mut wlan_objmgr_pdev, no_cac: i32, opmode: u32, enable: bool) -> u32;
    pub fn tgt_dfs_set_current_channel_for_freq(pdev: *mut wlan_objmgr_pdev, dfs_chan_freq: u16, dfs_chan_flags: u64, dfs_chan_flagext: u16, dfs_chan_ieee: u8, dfs_chan_vhtop_freq_seg1: u8, dfs_chan_vhtop_freq_seg2: u8, dfs_chan_mhz_freq_seg1: u16, dfs_chan_mhz_freq_seg2: u16, dfs_chan_punc_pattern: u16, is_channel_updated: *mut bool) -> u32;
    pub fn tgt_disa_encrypt_decrypt_resp(psoc: *mut wlan_objmgr_psoc, resp: *mut disa_encrypt_decrypt_resp_params) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_tgt_if_set_reg_afc_configure"]
    pub fn tgt_if_set_reg_afc_configure(tgt_hdl: *mut target_psoc_info, psoc: *mut wlan_objmgr_psoc);
    pub fn tgt_set_pdev_stats_update_period(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, val: u32) -> u32;
    pub fn ucfg_dp_set_dfs_cac_tx(vdev: *mut wlan_objmgr_vdev, tx_block: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_ipa_set_dfs_cac_tx"]
    pub fn ucfg_ipa_set_dfs_cac_tx(pdev: *mut wlan_objmgr_pdev, tx_block: bool);
    pub fn ucfg_is_nan_conc_control_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_is_nan_dbs_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_mc_cp_stats_get_channel_status(pdev: *mut wlan_objmgr_pdev, chan_freq: u32) -> *mut channel_status;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_get_band_capability"]
    pub fn ucfg_mlme_get_band_capability(psoc: *mut wlan_objmgr_psoc, band_capability: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_get_connection_roaming_ini_present"]
    pub fn ucfg_mlme_get_connection_roaming_ini_present(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_get_p2p_gc_keep_awake_during_noa"]
    pub fn ucfg_mlme_get_p2p_gc_keep_awake_during_noa(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_get_p2p_go_cancel_one_shot_noa"]
    pub fn ucfg_mlme_get_p2p_go_cancel_one_shot_noa(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_set_p2p_gc_keep_awake_during_noa"]
    pub fn ucfg_mlme_set_p2p_gc_keep_awake_during_noa(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_set_p2p_go_cancel_one_shot_noa"]
    pub fn ucfg_mlme_set_p2p_go_cancel_one_shot_noa(psoc: *mut wlan_objmgr_psoc, value: bool) -> u32;
    pub fn ucfg_mlo_get_active_vdev_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    pub fn ucfg_mlo_get_assoc_link_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    pub fn ucfg_mlo_is_mld_disconnected(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn ucfg_nan_disable_concurrency(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_p2p_is_fw_cancel_one_shot_noa_supported"]
    pub fn ucfg_p2p_is_fw_cancel_one_shot_noa_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_pkt_capture_get_pktcap_mode"]
    pub fn ucfg_pkt_capture_get_pktcap_mode(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_ucfg_pkt_capture_record_channel"]
    pub fn ucfg_pkt_capture_record_channel(vdev: *mut wlan_objmgr_vdev);
    pub fn ucfg_reg_get_band(pdev: *mut wlan_objmgr_pdev, band_bitmap: *mut u32) -> u32;
    pub fn ucfg_reg_get_hal_reg_cap(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_psoc_host_hal_reg_capabilities_ext;
    pub fn ucfg_scan_register_event_handler(pdev: *mut wlan_objmgr_pdev, event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn util_gen_link_assoc_rsp(frame: *mut u8, frame_len: u64, isreassoc: bool, link_id: u8, link_addr: qdf_mac_addr, link_frame: *mut u8, link_frame_maxsize: u64, link_frame_len: *mut u64) -> u32;
    pub fn util_get_bvmlie_eml_cap(mlieseq: *mut u8, mlieseqlen: u64, eml_cap_found: *mut bool, eml_cap: *mut u16) -> u32;
    pub fn util_is_bssid_non_tx(psoc: *mut wlan_objmgr_psoc, bssid: *mut qdf_mac_addr, freq: u32) -> bool;
    pub fn util_is_rsnxe_h2e_capable(rsnxe: *const u8) -> bool;
    pub fn util_is_scan_completed(event: *mut scan_event, success: *mut bool) -> bool;
    pub fn util_is_scan_entry_non_tx_bssid(scan_entry: *mut scan_cache_entry) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_copy_cache_entry"]
    pub fn util_scan_copy_cache_entry(scan_entry: *mut scan_cache_entry) -> *mut scan_cache_entry;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_ehtcap"]
    pub fn util_scan_entry_ehtcap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_esp_info"]
    pub fn util_scan_entry_esp_info(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_hecap"]
    pub fn util_scan_entry_hecap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_htcap"]
    pub fn util_scan_entry_htcap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_ie_data"]
    pub fn util_scan_entry_ie_data(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_ie_len"]
    pub fn util_scan_entry_ie_len(scan_entry: *mut scan_cache_entry) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_is_hidden_ap"]
    pub fn util_scan_entry_is_hidden_ap(scan_entry: *mut scan_cache_entry) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_mbo_oce"]
    pub fn util_scan_entry_mbo_oce(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_mldaddr"]
    pub fn util_scan_entry_mldaddr(scan_entry: *mut scan_cache_entry) -> *mut qdf_mac_addr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_qbssload"]
    pub fn util_scan_entry_qbssload(scan_entry: *mut scan_cache_entry) -> *mut u8;
    pub fn util_scan_entry_renew_timestamp(pdev: *mut wlan_objmgr_pdev, scan_entry: *mut scan_cache_entry);
    pub fn util_scan_entry_rsnxe_by_gen(scan_entry: *mut scan_cache_entry, rsno_gen: u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_rsnxo"]
    pub fn util_scan_entry_rsnxo(scan_entry: *mut scan_cache_entry) -> *mut u8;
    pub fn util_scan_entry_sae_h2e_capable(scan_entry: *mut scan_cache_entry) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_self_linkid"]
    pub fn util_scan_entry_self_linkid(scan_entry: *mut scan_cache_entry) -> u8;
    pub fn util_scan_entry_single_pmk(psoc: *mut wlan_objmgr_psoc, scan_entry: *mut scan_cache_entry) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_vhtcap"]
    pub fn util_scan_entry_vhtcap(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_wifi6_rsno"]
    pub fn util_scan_entry_wifi6_rsno(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_wifi7_rsno"]
    pub fn util_scan_entry_wifi7_rsno(scan_entry: *mut scan_cache_entry) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_free_cache_entry"]
    pub fn util_scan_free_cache_entry(scan_entry: *mut scan_cache_entry);
    pub fn util_scan_get_6g_oper_channel(he_op_ie: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_get_ml_info"]
    pub fn util_scan_get_ml_info(scan_params: *mut scan_cache_entry, log_str: *mut u8, str_len: u32, len: u32) -> u32;
    pub fn util_scan_get_phymode(pdev: *mut wlan_objmgr_pdev, scan_params: *mut scan_cache_entry) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_util_scan_is_null_ssid"]
    pub fn util_scan_is_null_ssid(ssid: *mut wlan_ssid) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_utils_dfs_agile_sm_deliver_evt"]
    pub fn utils_dfs_agile_sm_deliver_evt(pdev: *mut wlan_objmgr_pdev, event: u32);
    pub fn utils_dfs_cancel_precac_timer(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn utils_dfs_is_freq_in_nol(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn utils_is_dfs_cfreq2_ch(pdev: *mut wlan_objmgr_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_utils_is_dfs_chan_for_freq"]
    pub fn utils_is_dfs_chan_for_freq(pdev: *mut wlan_objmgr_pdev, chan_freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_vdev_mgr_fetch_ratecode"]
    pub fn vdev_mgr_fetch_ratecode(mlme_obj: *mut vdev_mlme_obj) -> u32;
    pub fn wifi_pos_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_wifi_pos_rx_ops;
    pub fn wifi_pos_set_rsta_11az_ranging_cap(val: u32);
    pub fn wifi_pos_set_rsta_sec_ltf_cap(val: bool);
    pub fn wlan_abort_scan(pdev: *mut wlan_objmgr_pdev, pdev_id: u32, vdev_id: u32, scan_id: u32, sync: bool) -> u32;
    pub fn wlan_cfg80211_mc_cp_stats_free_stats_event(stats: *mut stats_event);
    pub fn wlan_cfg80211_mc_cp_stats_get_peer_rssi(vdev: *mut wlan_objmgr_vdev, mac_addr: *mut u8, errno: *mut i32) -> *mut stats_event;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_cfg80211_nla_parse"]
    pub fn wlan_cfg80211_nla_parse(tb: *mut *mut nlattr, maxtype: i32, head: *const nlattr, len: i32, policy: *const nla_policy) -> i32;
    pub fn wlan_cm_ese_populate_additional_ies(pdev: *mut wlan_objmgr_pdev, mlme_obj: *mut wlan_mlme_psoc_ext_obj, vdev_id: u8, rso_mode_cfg: *mut wlan_roam_scan_offload_params);
    pub fn wlan_cm_get_rrm_cap_ie_data() -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_cm_is_vdev_roam_preauth_state"]
    pub fn wlan_cm_is_vdev_roam_preauth_state(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_cm_is_vdev_roam_reassoc_state"]
    pub fn wlan_cm_is_vdev_roam_reassoc_state(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_cm_reassoc_rsp"]
    pub fn wlan_cm_reassoc_rsp(vdev: *mut wlan_objmgr_vdev, resp: *mut wlan_cm_connect_resp) -> u32;
    pub fn wlan_cm_send_beacon_miss(vdev_id: u8, rssi: i32);
    pub fn wlan_cp_stats_cstats_write_to_buff(r#type: u32, to_be_sent: *mut core::ffi::c_void, plen: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_cp_stats_get_vdev_stats_obj"]
    pub fn wlan_cp_stats_get_vdev_stats_obj(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_cp_stats;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_cp_stats_vdev_obj_lock"]
    pub fn wlan_cp_stats_vdev_obj_lock(vdev: *mut vdev_cp_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_cp_stats_vdev_obj_unlock"]
    pub fn wlan_cp_stats_vdev_obj_unlock(vdev: *mut vdev_cp_stats);
    pub fn wlan_crypto_aquire_lock();
    pub fn wlan_crypto_create_fils_rik(rrk: *mut u8, rrk_len: u8, rik: *mut u8, rik_len: *mut u32) -> u32;
    pub fn wlan_crypto_free_key_by_link_id(psoc: *mut wlan_objmgr_psoc, link_addr: *mut qdf_mac_addr, link_id: u8);
    pub fn wlan_crypto_free_vdev_key(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_crypto_get_cipher(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, pairwise: bool, key_index: u8) -> u32;
    pub fn wlan_crypto_get_default_key_idx(vdev: *mut wlan_objmgr_vdev, igtk: bool) -> i8;
    pub fn wlan_crypto_get_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_index: u8) -> *mut wlan_crypto_key;
    pub fn wlan_crypto_get_param(vdev: *mut wlan_objmgr_vdev, param: u32) -> i32;
    pub fn wlan_crypto_get_peer_param(peer: *mut wlan_objmgr_peer, param: u32) -> i32;
    pub fn wlan_crypto_get_pmksa(vdev: *mut wlan_objmgr_vdev, bssid: *mut qdf_mac_addr) -> *mut wlan_crypto_pmksa;
    pub fn wlan_crypto_get_secure_akm_available(akm: u32) -> u32;
    pub fn wlan_crypto_key_event_handler(psoc: *mut wlan_objmgr_psoc, keys: *mut wlan_crypto_key_entry, num_keys: u8) -> u32;
    pub fn wlan_crypto_parse_rsnxe_ie(rsnxe_ie: *const u8, cap_len: *mut u8) -> *const u8;
    pub fn wlan_crypto_release_lock();
    pub fn wlan_crypto_save_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_index: u8, crypto_key: *mut wlan_crypto_key) -> u32;
    pub fn wlan_crypto_selective_clear_sae_single_pmk_entries(vdev: *mut wlan_objmgr_vdev, conn_bssid: *mut qdf_mac_addr);
    pub fn wlan_crypto_set_del_pmksa(vdev: *mut wlan_objmgr_vdev, pmksa: *mut wlan_crypto_pmksa, set: bool) -> u32;
    pub fn wlan_crypto_set_key_req(vdev: *mut wlan_objmgr_vdev, req: *mut wlan_crypto_key, key_type: u32) -> u32;
    pub fn wlan_crypto_set_sae_single_pmk_bss_cap(vdev: *mut wlan_objmgr_vdev, bssid: *mut qdf_mac_addr, single_pmk_capable_bss: bool);
    pub fn wlan_crypto_set_sae_single_pmk_info(vdev: *mut wlan_objmgr_vdev, roam_sync_pmksa: *mut wlan_crypto_pmksa);
    pub fn wlan_crypto_set_vdev_param(vdev: *mut wlan_objmgr_vdev, param: u32, value: u32) -> u32;
    pub fn wlan_crypto_update_pmk_cache_ft(vdev: *mut wlan_objmgr_vdev, pmksa: *mut wlan_crypto_pmksa) -> u32;
    pub fn wlan_crypto_validate_key_params(cipher: u32, key_index: u8, key_len: u8, seq_len: u8) -> u32;
    pub fn wlan_crypto_vdev_get_crypto_params(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_crypto_params;
    pub fn wlan_crypto_vdev_has_mgmtcipher(vdev: *mut wlan_objmgr_vdev, mgmtcipher: u32) -> bool;
    pub fn wlan_dcs_get_trnsprt_switch_rjt_th_cu(psoc: *mut wlan_objmgr_psoc, pdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_add_bssid_to_reject_list"]
    pub fn wlan_dlm_add_bssid_to_reject_list(pdev: *mut wlan_objmgr_pdev, ap_info: *mut reject_ap_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_dump_denylist_bssid"]
    pub fn wlan_dlm_dump_denylist_bssid(pdev: *mut wlan_objmgr_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_get_bssid_reject_list"]
    pub fn wlan_dlm_get_bssid_reject_list(pdev: *mut wlan_objmgr_pdev, reject_list: *mut reject_ap_config_params, max_bssid_to_be_filled: u8, reject_ap_type: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_get_max_allowed_11be_failure"]
    pub fn wlan_dlm_get_max_allowed_11be_failure(pdev: *mut wlan_objmgr_pdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_get_rssi_denylist_threshold"]
    pub fn wlan_dlm_get_rssi_denylist_threshold(pdev: *mut wlan_objmgr_pdev) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_is_bssid_in_reject_list"]
    pub fn wlan_dlm_is_bssid_in_reject_list(pdev: *mut wlan_objmgr_pdev, bssid: *mut qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dlm_update_bssid_connect_params"]
    pub fn wlan_dlm_update_bssid_connect_params(pdev: *mut wlan_objmgr_pdev, bssid: qdf_mac_addr, con_state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_dp_is_local_pkt_capture_active"]
    pub fn wlan_dp_is_local_pkt_capture_active(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_dp_notify_vdev_mac_id_migration(vdev: *mut wlan_objmgr_vdev, old_mac_id: u32, new_mac_id: u32);
    pub fn wlan_get_connected_vdev_by_bssid(pdev: *mut wlan_objmgr_pdev, bssid: *mut u8, vdev_id: *mut u8) -> bool;
    pub fn wlan_get_connected_vdev_by_mld_addr(psoc: *mut wlan_objmgr_psoc, mld_mac: *mut u8, vdev_id: *mut u8) -> bool;
    pub fn wlan_get_connected_vdev_from_psoc_by_bssid(psoc: *mut wlan_objmgr_psoc, bssid: *mut u8, vdev_id: *mut u8) -> bool;
    pub fn wlan_get_crypto_params_from_rsn_ie(crypto_params: *mut wlan_crypto_params, ie_ptr: *const u8, ie_len: u16) -> u32;
    pub fn wlan_get_crypto_params_from_wapi_ie(crypto_params: *mut wlan_crypto_params, ie_ptr: *const u8, ie_len: u16) -> u32;
    pub fn wlan_get_crypto_params_from_wpa_ie(crypto_params: *mut wlan_crypto_params, ie_ptr: *const u8, ie_len: u16) -> u32;
    pub fn wlan_get_diag_tx_status(tx_status: u32) -> u32;
    pub fn wlan_get_ext_ie_ptr_from_ext_id(oui: *const u8, oui_size: u8, ie: *const u8, ie_len: u16) -> *const u8;
    pub fn wlan_get_ie_ptr_from_eid(eid: u8, ie: *const u8, ie_len: i32) -> *const u8;
    pub fn wlan_get_next_lower_bandwidth(ch_width: u32) -> u32;
    pub fn wlan_get_pdev_id_from_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> u32;
    pub fn wlan_get_rsnxe_data_from_ie_ptr(ie_ptr: *const u8, ie_len: i32) -> *const u8;
    pub fn wlan_get_self_macaddr_from_vdev_id(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32, self_mac_addr: *mut qdf_mac_addr) -> u32;
    pub fn wlan_get_t2lm_mapping_status(vdev: *mut wlan_objmgr_vdev, t2lm: *mut wlan_t2lm_info) -> u32;
    pub fn wlan_get_vendor_ie_ptr_from_oui(oui: *const u8, oui_size: u8, ie: *const u8, ie_len: u16) -> *const u8;
    pub fn wlan_hdd_cfg80211_start_bss(link_info: *mut wlan_hdd_link_info, params: *mut cfg80211_beacon_data, ssid: *const u8, ssid_len: u64, hidden_ssid: u32, check_for_concurrency: bool) -> i32;
    pub fn wlan_hdd_get_intf_addr(hdd_ctx: *mut hdd_context, interface_type: u32) -> *mut u8;
    pub fn wlan_hdd_get_link_info_from_vdev(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> *mut wlan_hdd_link_info;
    pub fn wlan_hdd_is_tdls_allowed(hdd_ctx: *mut hdd_context, vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_hdd_release_intf_addr(hdd_ctx: *mut hdd_context, releaseAddr: *mut u8);
    pub fn wlan_hdd_set_channel(link_info: *mut wlan_hdd_link_info, wiphy: *mut wiphy, dev: *mut net_device, chandef: *mut cfg80211_chan_def, channel_type: u32) -> i32;
    pub fn wlan_hdd_set_sap_csa_reason(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, reason: u8);
    pub fn wlan_hdd_stop_sap(link_info: *mut wlan_hdd_link_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_ipa_set_fw_cap_opt_dp_ctrl"]
    pub fn wlan_ipa_set_fw_cap_opt_dp_ctrl(soc: *mut core::ffi::c_void, fw_cap: bool) -> u32;
    pub fn wlan_is_mlo_sta_nan_ndi_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_is_twt_session_present(psoc: *mut wlan_objmgr_psoc, peer_macaddr: *mut u8) -> bool;
    pub fn wlan_key_get_link_vdev(adapter: *mut hdd_adapter, id: u32, link_id: i32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_key_put_link_vdev(link_vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_mgmt_is_rmf_mgmt_action_frame(action_category: u8) -> bool;
    pub fn wlan_mgmt_txrx_deregister_rx_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, frm_cb_info: *mut mgmt_txrx_mgmt_frame_cb_info, num_entries: u8) -> u32;
    pub fn wlan_mgmt_txrx_mgmt_frame_tx(peer: *mut wlan_objmgr_peer, context: *mut core::ffi::c_void, buf: *mut sk_buff, tx_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>, tx_ota_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>, comp_id: u32, mgmt_tx_params: *mut core::ffi::c_void) -> u32;
    pub fn wlan_mgmt_txrx_register_rx_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, frm_cb_info: *mut mgmt_txrx_mgmt_frame_cb_info, num_entries: u8) -> u32;
    pub fn wlan_minidump_log(start_addr: *mut core::ffi::c_void, size: u64, psoc_obj: *mut core::ffi::c_void, r#type: u32, name: *const u8);
    pub fn wlan_minidump_remove(start_addr: *mut core::ffi::c_void, size: u64, psoc_obj: *mut core::ffi::c_void, r#type: u32, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlme_get_mlo_sap_support_link"]
    pub fn wlan_mlme_get_mlo_sap_support_link(psoc: *mut wlan_objmgr_psoc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlme_psoc_init_peer_trans_history"]
    pub fn wlan_mlme_psoc_init_peer_trans_history(psoc_mlme: *mut psoc_mlme_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlme_set_mlo_sap_support_link"]
    pub fn wlan_mlme_set_mlo_sap_support_link(psoc: *mut wlan_objmgr_psoc, value: u8) -> u32;
    pub fn wlan_mlo_get_assoc_link_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    pub fn wlan_mlo_get_mlpeer_by_peer_mladdr(mldaddr: *mut qdf_mac_addr, mldev: *mut *mut wlan_mlo_dev_context) -> *mut wlan_mlo_peer_context;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlo_get_pdev_hw_link_id"]
    pub fn wlan_mlo_get_pdev_hw_link_id(pdev: *mut wlan_objmgr_pdev) -> u16;
    pub fn wlan_mlo_get_tdls_link_vdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlo_mgr_is_link_switch_in_progress"]
    pub fn wlan_mlo_mgr_is_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlo_mgr_link_switch_defer_disconnect_req"]
    pub fn wlan_mlo_mgr_link_switch_defer_disconnect_req(vdev: *mut wlan_objmgr_vdev, source: u32, reason: u32) -> u32;
    pub fn wlan_mlo_peer_create(vdev: *mut wlan_objmgr_vdev, link_peer: *mut wlan_objmgr_peer, ml_info: *mut mlo_partner_info, frm_buf: *mut sk_buff, aid: u16) -> u32;
    pub fn wlan_mlo_update_action_frame_from_user(vdev: *mut wlan_objmgr_vdev, frame: *mut u8, frame_len: u32);
    pub fn wlan_nan_get_24ghz_social_ch_freq(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_nan_get_5ghz_social_ch_freq(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_nan_get_connection_info(psoc: *mut wlan_objmgr_psoc, conn_info: *mut policy_mgr_vdev_entry_info) -> u32;
    pub fn wlan_nan_get_disc_24g_ch_freq(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_nan_get_sap_conc_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_handle_delete_all_pasn_peers(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    pub fn wlan_nan_is_disc_active(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_is_sta_p2p_ndp_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_nan_is_sta_sap_nan_allowed(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_objmgr_get_mlo_ctx() -> *mut mlo_mgr_context;
    pub fn wlan_objmgr_get_pdev_by_id(psoc: *mut wlan_objmgr_psoc, id: u8, dbg_id: u32) -> *mut wlan_objmgr_pdev;
    pub fn wlan_objmgr_get_peer(psoc: *mut wlan_objmgr_psoc, pdev_id: u8, macaddr: *const u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_peer_by_mac(psoc: *mut wlan_objmgr_psoc, macaddr: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_vdev_by_id_from_pdev(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_id_from_psoc(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc: *mut wlan_objmgr_psoc, opmode: u32, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_iterate_obj_list(psoc: *mut wlan_objmgr_psoc, obj_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, lock_free_op: u8, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_iterate_peerobj_list(vdev: *mut wlan_objmgr_vdev, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_attach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_detach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_pdev_get_comp_private_obj(pdev: *mut wlan_objmgr_pdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_pdev_get_first_vdev(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_objmgr_pdev_get_pdev_id"]
    pub fn wlan_objmgr_pdev_get_pdev_id(pdev: *mut wlan_objmgr_pdev) -> u8;
    pub fn wlan_objmgr_pdev_iterate_obj_list(pdev: *mut wlan_objmgr_pdev, obj_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, lock_free_op: u8, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_release_ref(pdev: *mut wlan_objmgr_pdev, id: u32);
    pub fn wlan_objmgr_pdev_try_get_ref(pdev: *mut wlan_objmgr_pdev, id: u32) -> u32;
    pub fn wlan_objmgr_peer_component_obj_attach(peer: *mut wlan_objmgr_peer, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_peer_component_obj_detach(peer: *mut wlan_objmgr_peer, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_peer_get_comp_private_obj(peer: *mut wlan_objmgr_peer, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_peer_release_ref(peer: *mut wlan_objmgr_peer, id: u32);
    pub fn wlan_objmgr_peer_try_get_ref(peer: *mut wlan_objmgr_peer, id: u32) -> u32;
    pub fn wlan_objmgr_psoc_component_obj_attach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_psoc_component_obj_detach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_psoc_get_comp_private_obj(psoc: *mut wlan_objmgr_psoc, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_psoc_get_ref(psoc: *mut wlan_objmgr_psoc, id: u32);
    pub fn wlan_objmgr_psoc_release_ref(psoc: *mut wlan_objmgr_psoc, id: u32);
    pub fn wlan_objmgr_register_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_peer_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_peer_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_status_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_status_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_peer_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_peer_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_status_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_status_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_attach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_detach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_get_comp_private_obj(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_vdev_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_release_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_try_get_bsspeer(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_vdev_try_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_ap_tx_pwr_ie"]
    pub fn wlan_parse_oce_ap_tx_pwr_ie(mbo_oce_ie: *mut u8, ap_tx_pwr_dbm: *mut i8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_assoc_disallowed_ie"]
    pub fn wlan_parse_oce_assoc_disallowed_ie(mbo_oce_ie: *mut u8, reason: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_reduced_wan_metrics_ie"]
    pub fn wlan_parse_oce_reduced_wan_metrics_ie(mbo_oce_ie: *mut u8, wan_metrics: *mut oce_reduced_wan_metrics) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_subnet_id_ie"]
    pub fn wlan_parse_oce_subnet_id_ie(mbo_oce_ie: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_get_max_vdev_count"]
    pub fn wlan_pdev_get_max_vdev_count(pdev: *mut wlan_objmgr_pdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_get_psoc"]
    pub fn wlan_pdev_get_psoc(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_get_tgt_if_handle"]
    pub fn wlan_pdev_get_tgt_if_handle(pdev: *mut wlan_objmgr_pdev) -> *mut target_pdev_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_nif_feat_cap_get"]
    pub fn wlan_pdev_nif_feat_cap_get(pdev: *mut wlan_objmgr_pdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_set_hw_macaddr"]
    pub fn wlan_pdev_set_hw_macaddr(pdev: *mut wlan_objmgr_pdev, macaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_set_max_peer_count"]
    pub fn wlan_pdev_set_max_peer_count(pdev: *mut wlan_objmgr_pdev, count: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_set_tgt_if_handle"]
    pub fn wlan_pdev_set_tgt_if_handle(pdev: *mut wlan_objmgr_pdev, tgt_if_handle: *mut target_pdev_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_get_macaddr"]
    pub fn wlan_peer_get_macaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    pub fn wlan_peer_get_next_active_peer_of_vdev(vdev: *mut wlan_objmgr_vdev, peer_list: *mut qdf_list_s, peer: *mut wlan_objmgr_peer, dbg_id: u32) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_get_peer_type"]
    pub fn wlan_peer_get_peer_type(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_get_phymode"]
    pub fn wlan_peer_get_phymode(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_get_vdev"]
    pub fn wlan_peer_get_vdev(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_mlme_get_auth_state"]
    pub fn wlan_peer_mlme_get_auth_state(peer: *mut wlan_objmgr_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_mlme_get_mldaddr"]
    pub fn wlan_peer_mlme_get_mldaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_mlme_get_next_seq_num"]
    pub fn wlan_peer_mlme_get_next_seq_num(seq_num: *mut u16) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_obj_lock"]
    pub fn wlan_peer_obj_lock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_obj_unlock"]
    pub fn wlan_peer_obj_unlock(peer: *mut wlan_objmgr_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_dp_handle"]
    pub fn wlan_psoc_get_dp_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_id"]
    pub fn wlan_psoc_get_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_lmac_if_rxops"]
    pub fn wlan_psoc_get_lmac_if_rxops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_lmac_if_txops"]
    pub fn wlan_psoc_get_lmac_if_txops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_max_peer_count"]
    pub fn wlan_psoc_get_max_peer_count(psoc: *mut wlan_objmgr_psoc) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_qdf_dev"]
    pub fn wlan_psoc_get_qdf_dev(psoc: *mut wlan_objmgr_psoc) -> *mut __qdf_device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_tdls_soc_obj"]
    pub fn wlan_psoc_get_tdls_soc_obj(psoc: *mut wlan_objmgr_psoc) -> *mut tdls_soc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_tgt_if_handle"]
    pub fn wlan_psoc_get_tgt_if_handle(psoc: *mut wlan_objmgr_psoc) -> *mut target_psoc_info;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_feat_cap_set"]
    pub fn wlan_psoc_nif_feat_cap_set(psoc: *mut wlan_objmgr_psoc, feat_cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext2_cap_get"]
    pub fn wlan_psoc_nif_fw_ext2_cap_get(psoc: *mut wlan_objmgr_psoc, ext2_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext2_cap_set"]
    pub fn wlan_psoc_nif_fw_ext2_cap_set(psoc: *mut wlan_objmgr_psoc, ext2_cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext_cap_clear"]
    pub fn wlan_psoc_nif_fw_ext_cap_clear(psoc: *mut wlan_objmgr_psoc, ext_cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext_cap_get"]
    pub fn wlan_psoc_nif_fw_ext_cap_get(psoc: *mut wlan_objmgr_psoc, ext_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext_cap_set"]
    pub fn wlan_psoc_nif_fw_ext_cap_set(psoc: *mut wlan_objmgr_psoc, ext_cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_op_flag_set"]
    pub fn wlan_psoc_nif_op_flag_set(psoc: *mut wlan_objmgr_psoc, flag: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_obj_lock"]
    pub fn wlan_psoc_obj_lock(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_obj_unlock"]
    pub fn wlan_psoc_obj_unlock(psoc: *mut wlan_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_set_hw_macaddr"]
    pub fn wlan_psoc_set_hw_macaddr(psoc: *mut wlan_objmgr_psoc, macaddr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_set_max_peer_count"]
    pub fn wlan_psoc_set_max_peer_count(psoc: *mut wlan_objmgr_psoc, max_peer_count: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_set_tgt_if_handle"]
    pub fn wlan_psoc_set_tgt_if_handle(psoc: *mut wlan_objmgr_psoc, tgt_if_handle: *mut target_psoc_info);
    pub fn wlan_rec_debug_log(rec_type: u32, vdev_id: u8, op: u8, peer_id: u16, mac_addr: *const core::ffi::c_void, peer_obj: *mut core::ffi::c_void, arg1: u32, arg2: u32);
    pub fn wlan_reg_band_bitmap_to_band_info(band_bitmap: u32) -> u32;
    pub fn wlan_reg_chan_band_to_freq(pdev: *mut wlan_objmgr_pdev, chan: u8, band_mask: u8) -> u32;
    pub fn wlan_reg_chan_opclass_to_freq(chan: u8, op_class: u8, global_tbl_lookup: bool) -> u16;
    pub fn wlan_reg_country_chan_opclass_to_freq(pdev: *mut wlan_objmgr_pdev, country: *mut u8, chan: u8, op_class: u8, strict: bool) -> u32;
    pub fn wlan_reg_dmn_get_opclass_from_channel(country: *mut u8, channel: u8, offset: u8) -> u16;
    pub fn wlan_reg_extract_puncture_by_bw(ori_bw: u32, ori_puncture_bitmap: u16, freq: u32, cen320_freq: u32, new_bw: u32, new_puncture_bitmap: *mut u16) -> u32;
    pub fn wlan_reg_fill_channel_list_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, sec_ch_2g_freq: u32, ch_width: u32, band_center_320: u32, chan_list: *mut reg_channel_list, in_6g_pwr_type: i32, treat_nol_chan_as_disabled: bool);
    pub fn wlan_reg_freq_to_band(freq: u32) -> u32;
    pub fn wlan_reg_freq_to_chan(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_freq_width_to_chan_op_class(pdev: *mut wlan_objmgr_pdev, freq: u32, chan_width: u16, global_tbl_lookup: bool, behav_limit: u16, op_class: *mut u8, chan_num: *mut u8);
    pub fn wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, ch_params: *mut ch_params, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_6g_chan_ap_power(pdev: *mut wlan_objmgr_pdev, chan_freq: u32, is_psd: *mut bool, tx_power: *mut i16, eirp_psd_power: *mut i16) -> u32;
    pub fn wlan_reg_get_band_channel_list_for_pwrmode(pdev: *mut wlan_objmgr_pdev, band_mask: u8, channel_list: *mut regulatory_channel, in_6g_pwr_type: i32, treat_nol_as_enabled: bool) -> u16;
    pub fn wlan_reg_get_bonded_chan_entry(freq: u32, chwidth: u32, cen320_freq: u32) -> *const bonded_channel_freq;
    pub fn wlan_reg_get_bw_value(bw: u32) -> u16;
    pub fn wlan_reg_get_cc_and_src(psoc: *mut wlan_objmgr_psoc, alpha: *mut u8) -> u32;
    pub fn wlan_reg_get_chan_enum_for_freq(freq: u32) -> u32;
    pub fn wlan_reg_get_channel_reg_power_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u8;
    pub fn wlan_reg_get_channel_state_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_type: i32) -> u32;
    pub fn wlan_reg_get_channel_state_from_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u32;
    pub fn wlan_reg_get_cur_6g_ap_pwr_type(pdev: *mut wlan_objmgr_pdev, reg_cur_6g_ap_pwr_type: *mut u32) -> u32;
    pub fn wlan_reg_get_current_chan_list(pdev: *mut wlan_objmgr_pdev, chan_list: *mut regulatory_channel) -> u32;
    pub fn wlan_reg_get_dfs_region(pdev: *mut wlan_objmgr_pdev, dfs_reg: *mut u32) -> u32;
    pub fn wlan_reg_get_keep_6ghz_sta_cli_connection(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_get_max_chwidth(pdev: *mut wlan_objmgr_pdev, freq: u32) -> u16;
    pub fn wlan_reg_get_num_rules_of_ap_pwr_type(pdev: *mut wlan_objmgr_pdev, ap_pwr_type: u32) -> u8;
    pub fn wlan_reg_get_op_class_width(pdev: *mut wlan_objmgr_pdev, op_class: u8, global_tbl_lookup: bool) -> u16;
    pub fn wlan_reg_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_reg_tx_ops;
    pub fn wlan_reg_is_24ghz_ch_freq(freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_reg_is_49ghz_freq"]
    pub fn wlan_reg_is_49ghz_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_5ghz_ch_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_5ghz_unii3_chan_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_6ghz_band_set(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_is_6ghz_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_op_class(pdev: *mut wlan_objmgr_pdev, op_class: u8) -> bool;
    pub fn wlan_reg_is_6ghz_psc_chan_freq(freq: u16) -> bool;
    pub fn wlan_reg_is_6ghz_supported(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_reg_is_6ghz_unii5_chan_freq(freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_reg_is_afc_power_event_received"]
    pub fn wlan_reg_is_afc_power_event_received(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_reg_is_dfs_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_dfs_in_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_disable_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_disable_in_secondary_list_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_dsrc_freq(freq: u32) -> bool;
    pub fn wlan_reg_is_etsi_srd_chan_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_freq_idx_enabled(pdev: *mut wlan_objmgr_pdev, freq_idx: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_freq_indoor(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_freq_indoor_in_secondary_list(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_passive_for_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_is_passive_or_disable_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, in_6g_pwr_mode: i32) -> bool;
    pub fn wlan_reg_is_same_band_freqs(freq1: u32, freq2: u32) -> bool;
    pub fn wlan_reg_is_vlp_depriority_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_reg_legacy_chan_to_freq(pdev: *mut wlan_objmgr_pdev, chan_num: u8) -> u32;
    pub fn wlan_reg_max_24ghz_chan_freq() -> u32;
    pub fn wlan_reg_max_5ghz_chan_freq() -> u32;
    pub fn wlan_reg_max_6ghz_chan_freq() -> u16;
    pub fn wlan_reg_min_24ghz_chan_freq() -> u32;
    pub fn wlan_reg_min_5ghz_chan_freq() -> u32;
    pub fn wlan_reg_min_6ghz_chan_freq() -> u16;
    pub fn wlan_reg_modify_indoor_concurrency(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, freq: u32, width: u32, add: bool) -> u32;
    pub fn wlan_reg_read_current_country(psoc: *mut wlan_objmgr_psoc, country: *mut u8) -> u32;
    pub fn wlan_reg_read_default_country(psoc: *mut wlan_objmgr_psoc, country: *mut u8) -> u32;
    pub fn wlan_reg_recompute_current_chan_list(psoc: *mut wlan_objmgr_psoc, pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_reg_register_chan_change_callback(psoc: *mut wlan_objmgr_psoc, cbk: *mut core::ffi::c_void, arg: *mut core::ffi::c_void);
    pub fn wlan_reg_set_channel_params_for_pwrmode(pdev: *mut wlan_objmgr_pdev, freq: u32, sec_ch_2g_freq: u32, ch_params: *mut ch_params, in_6g_pwr_mode: i32);
    pub fn wlan_reg_set_create_punc_bitmap(ch_params: *mut ch_params, is_create_punc_bitmap: bool);
    pub fn wlan_reg_unregister_chan_change_callback(psoc: *mut wlan_objmgr_psoc, cbk: *mut core::ffi::c_void);
    pub fn wlan_register_txrx_packetdump(pdev_id: u8);
    pub fn wlan_roam_debug_log(vdev_id: u8, op: u8, peer_id: u16, mac_addr: *mut core::ffi::c_void, peer_obj: *mut core::ffi::c_void, arg1: u32, arg2: u32);
    pub fn wlan_scan_cancel(req: *mut scan_cancel_request) -> u32;
    pub fn wlan_scan_cfg_get_active_6g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: *mut u32) -> u32;
    pub fn wlan_scan_cfg_get_min_dwelltime_6g(psoc: *mut wlan_objmgr_psoc, min_dwell_time_6ghz: *mut u32);
    pub fn wlan_scan_cfg_get_passive_6g_dwelltime(psoc: *mut wlan_objmgr_psoc, dwell_time: *mut u32) -> u32;
    pub fn wlan_scan_cfg_skip_6g_and_indoor_freq(psoc: *mut wlan_objmgr_psoc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_entries_contain_cmn_akm"]
    pub fn wlan_scan_entries_contain_cmn_akm(entry1: *mut scan_cache_entry, entry2: *mut scan_cache_entry) -> bool;
    pub fn wlan_scan_get_entry_by_bssid(pdev: *mut wlan_objmgr_pdev, bssid: *mut qdf_mac_addr) -> *mut scan_cache_entry;
    pub fn wlan_scan_get_mld_addr_by_link_addr(pdev: *mut wlan_objmgr_pdev, link_addr: *mut qdf_mac_addr, mld_mac_addr: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_get_result"]
    pub fn wlan_scan_get_result(pdev: *mut wlan_objmgr_pdev, filter: *mut scan_filter) -> *mut qdf_list_s;
    pub fn wlan_scan_get_scan_entry_by_mac_freq(pdev: *mut wlan_objmgr_pdev, bssid: *mut qdf_mac_addr, freq: u16) -> *mut scan_cache_entry;
    pub fn wlan_scan_get_scan_id(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_scan_init_default_params(vdev: *mut wlan_objmgr_vdev, req: *mut scan_start_request) -> u32;
    pub fn wlan_scan_process_bcn_probe_rx_sync(psoc: *mut wlan_objmgr_psoc, buf: *mut sk_buff, rx_param: *mut mgmt_rx_event_params, frm_type: i32, is_gen_entry: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_purge_results"]
    pub fn wlan_scan_purge_results(scan_list: *mut qdf_list_s) -> u32;
    pub fn wlan_scan_register_requester(psoc: *mut wlan_objmgr_psoc, name: *mut u8, event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u16;
    pub fn wlan_scan_start(req: *mut scan_start_request) -> u32;
    pub fn wlan_scan_unregister_requester(psoc: *mut wlan_objmgr_psoc, requester: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_update_mlme_by_bssinfo"]
    pub fn wlan_scan_update_mlme_by_bssinfo(pdev: *mut wlan_objmgr_pdev, bss_info: *mut bss_info, mlme_info: *mut mlme_info) -> u32;
    pub fn wlan_ser_is_non_scan_cmd_type_in_vdev_queue(vdev: *mut wlan_objmgr_vdev, cmd_type: u32) -> bool;
    pub fn wlan_ser_is_vdev_queue_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_serialization_cancel_request(req: *mut wlan_serialization_queued_cmd_info) -> u32;
    pub fn wlan_serialization_get_vdev_active_cmd_type(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_serialization_is_cmd_present_in_active_queue(psoc: *mut wlan_objmgr_psoc, cmd: *mut wlan_serialization_command) -> bool;
    pub fn wlan_serialization_is_cmd_present_in_pending_queue(psoc: *mut wlan_objmgr_psoc, cmd: *mut wlan_serialization_command) -> bool;
    pub fn wlan_serialization_register_comp_info_cb(psoc: *mut wlan_objmgr_psoc, comp_id: u32, cmd_type: u32, cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>) -> u32;
    pub fn wlan_serialization_remove_cmd(cmd_info: *mut wlan_serialization_queued_cmd_info);
    pub fn wlan_serialization_request(cmd: *mut wlan_serialization_command) -> u32;
    pub fn wlan_serialization_update_timer(cmd: *mut wlan_serialization_command) -> u32;
    pub fn wlan_sm_create(name: *const u8, ctx: *mut core::ffi::c_void, init_state: u8, state_info: *mut wlan_sm_state_info, num_states: u8, event_names: *mut *const u8, num_event_names: u32) -> *mut wlan_sm;
    pub fn wlan_sm_delete(sm: *mut wlan_sm);
    pub fn wlan_sm_dispatch(sm: *mut wlan_sm, event: u16, event_data_len: u16, event_data: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_sm_print_history"]
    pub fn wlan_sm_print_history(sm: *mut wlan_sm);
    pub fn wlan_spatial_reuse_osif_event(vdev: *mut wlan_objmgr_vdev, sr_osif_oper: u32, sr_osif_rc: u32);
    pub fn wlan_t2lm_clear_all_tid_mapping(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_t2lm_validate_candidate(scan_entry: *mut scan_cache_entry) -> u32;
    pub fn wlan_twt_get_wake_dur_and_interval(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, peer_mac: *mut qdf_mac_addr, dialog_id: *mut u32, wake_dur: *mut u32, wake_interval: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_update_mlo_reject_ap_info"]
    pub fn wlan_update_mlo_reject_ap_info(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, ap_info: *mut reject_ap_info);
    pub fn wlan_update_peer_phy_mode(des_chan: *mut wlan_channel, vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_update_t2lm_mapping(vdev: *mut wlan_objmgr_vdev, rx_t2lm: *mut wlan_t2lm_context, tsf: u64) -> u32;
    pub fn wlan_util_get_peer_count_for_mode(pdev: *mut wlan_objmgr_pdev, mode: u32) -> u16;
    pub fn wlan_util_is_vdev_active(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> u32;
    pub fn wlan_util_is_vdev_in_cac_wait(pdev: *mut wlan_objmgr_pdev, dbg_id: u32) -> bool;
    pub fn wlan_vdev_get_active_channel(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_get_bss_peer_mac(vdev: *mut wlan_objmgr_vdev, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_vdev_get_bss_peer_mac_for_pmksa(vdev: *mut wlan_objmgr_vdev, bss_peer_mac: *mut qdf_mac_addr) -> u32;
    pub fn wlan_vdev_get_bss_peer_mld_mac(vdev: *mut wlan_objmgr_vdev, mld_mac: *mut qdf_mac_addr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_bsspeer"]
    pub fn wlan_vdev_get_bsspeer(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_id"]
    pub fn wlan_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_link_id"]
    pub fn wlan_vdev_get_link_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_mlo_external_sae_auth_conversion"]
    pub fn wlan_vdev_get_mlo_external_sae_auth_conversion(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_ospriv"]
    pub fn wlan_vdev_get_ospriv(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_pdev"]
    pub fn wlan_vdev_get_pdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_peer_count"]
    pub fn wlan_vdev_get_peer_count(vdev: *mut wlan_objmgr_vdev) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_psoc"]
    pub fn wlan_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_rsno_gen_supported"]
    pub fn wlan_vdev_get_rsno_gen_supported(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_scan_obj"]
    pub fn wlan_vdev_get_scan_obj(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_scan_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_tdls_soc_obj"]
    pub fn wlan_vdev_get_tdls_soc_obj(vdev: *mut wlan_objmgr_vdev) -> *mut tdls_soc_priv_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_tdls_vdev_obj"]
    pub fn wlan_vdev_get_tdls_vdev_obj(vdev: *mut wlan_objmgr_vdev) -> *mut tdls_vdev_priv_obj;
    pub fn wlan_vdev_is_up(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_cap_get"]
    pub fn wlan_vdev_mlme_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    pub fn wlan_vdev_mlme_clear_mlo_vdev(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_vdev_mlme_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_feat_cap_get"]
    pub fn wlan_vdev_mlme_feat_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_feat_ext2_cap_clear"]
    pub fn wlan_vdev_mlme_feat_ext2_cap_clear(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_feat_ext2_cap_get"]
    pub fn wlan_vdev_mlme_feat_ext2_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_feat_ext2_cap_set"]
    pub fn wlan_vdev_mlme_feat_ext2_cap_set(vdev: *mut wlan_objmgr_vdev, cap: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_feat_ext_cap_get"]
    pub fn wlan_vdev_mlme_feat_ext_cap_get(vdev: *mut wlan_objmgr_vdev, cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_bss_chan"]
    pub fn wlan_vdev_mlme_get_bss_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_des_chan"]
    pub fn wlan_vdev_mlme_get_des_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_he_spr_enabled"]
    pub fn wlan_vdev_mlme_get_he_spr_enabled(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_macaddr"]
    pub fn wlan_vdev_mlme_get_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_mldaddr"]
    pub fn wlan_vdev_mlme_get_mldaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_non_srg_pd_offset"]
    pub fn wlan_vdev_mlme_get_non_srg_pd_offset(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_nss"]
    pub fn wlan_vdev_mlme_get_nss(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_opmode"]
    pub fn wlan_vdev_mlme_get_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_sr_ctrl"]
    pub fn wlan_vdev_mlme_get_sr_ctrl(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_srg_pd_offset"]
    pub fn wlan_vdev_mlme_get_srg_pd_offset(vdev: *mut wlan_objmgr_vdev, srg_max_pd_offset: *mut u8, srg_min_pd_offset: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_ssid"]
    pub fn wlan_vdev_mlme_get_ssid(vdev: *mut wlan_objmgr_vdev, ssid: *mut u8, ssid_len: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_state"]
    pub fn wlan_vdev_mlme_get_state(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_substate"]
    pub fn wlan_vdev_mlme_get_substate(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wlan_vdev_mlme_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_assoc_sta_vdev"]
    pub fn wlan_vdev_mlme_is_assoc_sta_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_link_sta_vdev"]
    pub fn wlan_vdev_mlme_is_link_sta_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_mlo_bridge_vdev"]
    pub fn wlan_vdev_mlme_is_mlo_bridge_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_mlo_link_vdev"]
    pub fn wlan_vdev_mlme_is_mlo_link_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_is_mlo_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_sap_go_move_before_sta"]
    pub fn wlan_vdev_mlme_is_sap_go_move_before_sta(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_sr_disable_due_conc"]
    pub fn wlan_vdev_mlme_is_sr_disable_due_conc(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wlan_vdev_mlme_notify_set_mac_addr_response(vdev: *mut wlan_objmgr_vdev, resp_status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_op_flags_get"]
    pub fn wlan_vdev_mlme_op_flags_get(vdev: *mut wlan_objmgr_vdev, flag: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_current_non_srg_pd_threshold"]
    pub fn wlan_vdev_mlme_set_current_non_srg_pd_threshold(vdev: *mut wlan_objmgr_vdev, non_srg_pd_threshold: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_current_srg_pd_threshold"]
    pub fn wlan_vdev_mlme_set_current_srg_pd_threshold(vdev: *mut wlan_objmgr_vdev, srg_pd_threshold: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_he_spr_enabled"]
    pub fn wlan_vdev_mlme_set_he_spr_enabled(vdev: *mut wlan_objmgr_vdev, enable_he_spr: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_macaddr"]
    pub fn wlan_vdev_mlme_set_macaddr(vdev: *mut wlan_objmgr_vdev, macaddr: *mut u8);
    pub fn wlan_vdev_mlme_set_mlo_vdev(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_non_srg_pd_offset"]
    pub fn wlan_vdev_mlme_set_non_srg_pd_offset(vdev: *mut wlan_objmgr_vdev, non_srg_pd_max_offset: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_sap_go_move_before_sta"]
    pub fn wlan_vdev_mlme_set_sap_go_move_before_sta(vdev: *mut wlan_objmgr_vdev, sap_go_moved_before_sta: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_sr_ctrl"]
    pub fn wlan_vdev_mlme_set_sr_ctrl(vdev: *mut wlan_objmgr_vdev, sr_ctrl: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_sr_disable_due_conc"]
    pub fn wlan_vdev_mlme_set_sr_disable_due_conc(vdev: *mut wlan_objmgr_vdev, he_spr_disabled_due_conc: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_ssid"]
    pub fn wlan_vdev_mlme_set_ssid(vdev: *mut wlan_objmgr_vdev, ssid: *const u8, ssid_len: u8) -> u32;
    pub fn wlan_vdev_mlme_set_user_dis_eht_flag(vdev: *mut wlan_objmgr_vdev, flag: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_obj_lock"]
    pub fn wlan_vdev_obj_lock(vdev: *mut wlan_objmgr_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_obj_unlock"]
    pub fn wlan_vdev_obj_unlock(vdev: *mut wlan_objmgr_vdev);
    pub fn wlan_vdev_peer_list_peek_active_head(vdev: *mut wlan_objmgr_vdev, peer_list: *mut qdf_list_s, dbg_id: u32) -> *mut wlan_objmgr_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_set_link_id"]
    pub fn wlan_vdev_set_link_id(vdev: *mut wlan_objmgr_vdev, link_id: u8);
    pub fn wlansap_free_chan_info(ch_param: *mut sap_sel_ch_info);
    pub fn wlansap_get_chan_width(sap_ctx: *mut sap_context) -> u32;
    pub fn wlansap_get_max_bw_by_phymode(sap_ctx: *mut sap_context) -> u32;
    pub fn wlansap_get_user_config_acs_ch_list(vdev_id: u8, filter: *mut scan_filter) -> u32;
    pub fn wlansap_sort_channel_list(vdev_id: u8, list: *mut qdf_list_s, ch_info: *mut sap_sel_ch_info) -> u32;
    pub fn wma_ap_mlme_vdev_down_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_ap_mlme_vdev_start_continue(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_ap_mlme_vdev_stop_start_send(vdev_mlme: *mut vdev_mlme_obj, r#type: u32, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_check_and_set_wake_timer(time: u32);
    pub fn wma_cli_set_command(vdev_id: i32, param_id: i32, sval: u32, vpdev: i32) -> i32;
    pub fn wma_get_caps_for_phyidx_hwmode(caps_per_phy: *mut wma_caps_per_phy, hw_mode: u32, band: u32) -> u32;
    pub fn wma_get_eht_ch_width() -> u32;
    pub fn wma_get_fw_wlan_feat_caps(feature: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_wma_get_mlo_sap_emlsr"]
    pub fn wma_get_mlo_sap_emlsr(wmi_handle: *mut wmi_unified) -> bool;
    pub fn wma_get_vht_ch_width() -> u32;
    pub fn wma_map_pcl_weights(pcl_weight: u32) -> u32;
    pub fn wma_mlme_vdev_notify_down_complete(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_mlme_vdev_stop_continue(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_mon_mlme_vdev_down_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_mon_mlme_vdev_start_continue(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_mon_mlme_vdev_stop_resp(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn wma_mon_mlme_vdev_stop_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_mon_mlme_vdev_up_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_objmgr_peer_exist(wma: *mut t_wma_handle, peer_addr: *mut u8, peer_vdev_id: *mut u8) -> bool;
    pub fn wma_send_multi_pdev_vdev_set_params(param_type: u32, dev_id: u8, param: *mut dev_set_param, n_params: u8) -> u32;
    pub fn wma_sta_mlme_vdev_start_continue(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_sta_vdev_up_send(vdev_mlme: *mut vdev_mlme_obj, data_len: u16, data: *mut core::ffi::c_void) -> u32;
    pub fn wma_update_frag_params(wma: *mut t_wma_handle, value: u32);
    pub fn wma_update_rts_params(wma: *mut t_wma_handle, value: u32);
    pub fn wma_validate_txrx_chain_mask(id: u32, value: u32) -> u32;
    pub fn wma_vdev_detach(pdel_vdev_req_param: *mut del_vdev_params) -> u32;
    pub fn wma_vdev_detach_callback(rsp: *mut vdev_delete_response) -> u32;
    pub fn wma_vdev_self_peer_create(vdev_mlme: *mut vdev_mlme_obj) -> u32;
    pub fn wma_vdev_start_resp_handler(vdev_mlme: *mut vdev_mlme_obj, rsp: *mut vdev_start_response) -> u32;
    pub fn wma_vdev_stop_resp_handler(vdev_mlme: *mut vdev_mlme_obj, rsp: *mut vdev_stop_response) -> u32;
    pub fn wmi_buf_alloc_fl(wmi_handle: *mut wmi_unified, len: u32, func: *const u8, line: u32) -> *mut sk_buff;
    pub fn wmi_buf_free(net_buf: *mut sk_buff);
    pub fn wmi_check_and_update_fw_version(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void) -> u32;
    pub fn wmi_extract_auth_offload_event(wmi_handle: *mut wmi_unified, event: *mut u8, data_len: u32, auth_event: *mut auth_offload_event) -> u32;
    pub fn wmi_extract_btm_denylist_event(wmi_handle: *mut wmi_unified, event: *mut u8, data_len: u32, dst_list: *mut *mut roam_denylist_event) -> u32;
    pub fn wmi_extract_encrypt_decrypt_resp_params(wmi_hdl: *mut core::ffi::c_void, evt_buf: *mut core::ffi::c_void, param: *mut disa_encrypt_decrypt_resp_params) -> u32;
    pub fn wmi_extract_fw_abi_version(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, fw_ver: *mut wmi_host_fw_abi_ver) -> u32;
    pub fn wmi_extract_gtk_rsp_event(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, gtk_rsp_param: *mut pmo_gtk_rsp_params, len: u32) -> u32;
    pub fn wmi_extract_host_mem_req_from_service_ready(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, mem_reqs: *mut host_mem_req, num_active_peers: u32, num_peers: u32, fw_prio: u32, idx: u16) -> u32;
    pub fn wmi_extract_mac_addr_rx_filter_evt_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut p2p_set_mac_filter_evt) -> u32;
    pub fn wmi_extract_mcc_quota_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut mcc_quota_info) -> u32;
    pub fn wmi_extract_num_mem_reqs_from_service_ready(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void) -> u32;
    pub fn wmi_extract_p2p_ap_assist_dfs_group_bmiss(wmi_handle: *mut wmi_unified, ev_buf: *mut core::ffi::c_void, data: *mut u8) -> u32;
    pub fn wmi_extract_p2p_lo_stop_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut p2p_lo_event) -> u32;
    pub fn wmi_extract_p2p_noa_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut p2p_noa_info) -> u32;
    pub fn wmi_extract_ready_event_params(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, ev_param: *mut wmi_host_ready_ev_param) -> u32;
    pub fn wmi_extract_reg_11d_new_cc_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, reg_11d_new_cc: *mut reg_11d_new_country, len: u32) -> u32;
    pub fn wmi_extract_reg_ch_avoid_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, ch_avoid_ind: *mut ch_avoid_ind_type, len: u32) -> u32;
    pub fn wmi_extract_reg_chan_list_ext_update_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, reg_info: *mut cur_regulatory_info, len: u32) -> u32;
    pub fn wmi_extract_reg_chan_list_update_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, reg_info: *mut cur_regulatory_info, len: u32) -> u32;
    pub fn wmi_extract_roam_candidate_frame_event(wmi_handle: *mut wmi_unified, event: *mut u8, len: u32, data: *mut roam_scan_candidate_frame) -> u32;
    pub fn wmi_extract_roam_event(wmi_handle: *mut wmi_unified, event: *mut u8, data_len: u32, roam_event: *mut roam_offload_roam_event) -> u32;
    pub fn wmi_extract_roam_pmkid_request(wmi_handle: *mut wmi_unified, event: *mut u8, data_len: u32, list: *mut *mut roam_pmkid_req_event) -> u32;
    pub fn wmi_extract_roam_scan_chan_list(wmi_handle: *mut wmi_unified, event: *mut u8, data_len: u32, data: *mut *mut cm_roam_scan_ch_resp) -> u32;
    pub fn wmi_extract_roam_stats_event(wmi_handle: *mut wmi_unified, event: *mut u8, data_len: u32, stats_info: *mut *mut roam_stats_event) -> u32;
    pub fn wmi_extract_roam_sync_event(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, len: u32, sync_ind: *mut *mut roam_offload_synch_ind) -> u32;
    pub fn wmi_extract_roam_sync_frame_event(wmi_handle: *mut wmi_unified, event: *mut core::ffi::c_void, len: u32, frame_ptr: *mut roam_synch_frame_ind) -> u32;
    pub fn wmi_extract_roam_synch_key_event(wmi_handle: *mut wmi_unified, event: *mut u8, len: u32, keys: *mut *mut wlan_crypto_key_entry, num_keys: *mut u8, mld_addr: *mut qdf_mac_addr) -> u32;
    pub fn wmi_extract_roam_vendor_control_param_event(wmi_handle: *mut wmi_unified, event: *mut u8, len: u32, data: *mut *mut roam_vendor_handoff_params) -> u32;
    pub fn wmi_extract_tgtr2p_table_event(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, update_status: *mut r2p_table_update_status_obj, len: u32) -> u32;
    pub fn wmi_extract_twt_session_stats_data(wmi_handle: *mut wmi_unified, evt_buf: *mut u8, params: *mut twt_session_stats_event_param, session: *mut twt_session_stats_info, idx: u32) -> u32;
    pub fn wmi_extract_vdev_disconnect_event(wmi_handle: *mut wmi_unified, event: *mut u8, data_len: u32, data: *mut vdev_disconnect_event_data) -> u32;
    pub fn wmi_extract_vdev_tdls_ev_param(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, param: *mut tdls_event_info) -> u32;
    pub fn wmi_get_host_credits(wmi_handle: *mut wmi_unified) -> i32;
    pub fn wmi_get_pending_cmds(wmi_handle: *mut wmi_unified) -> i32;
    pub fn wmi_get_runtime_pm_inprogress(wmi_handle: *mut wmi_unified) -> bool;
    pub fn wmi_is_target_suspended(wmi_handle: *mut wmi_unified) -> bool;
    pub fn wmi_ready_extract_init_status(wmi_handle: *mut wmi_unified, ev: *mut core::ffi::c_void) -> u32;
    pub fn wmi_ready_extract_mac_addr(wmi_handle: *mut wmi_unified, ev: *mut core::ffi::c_void, macaddr: *mut u8) -> u32;
    pub fn wmi_ready_extract_mac_addr_list(wmi_handle: *mut wmi_unified, ev: *mut core::ffi::c_void, num_mac_addr: *mut u8) -> *mut wmi_host_mac_addr;
    pub fn wmi_save_ext_service_bitmap(wmi_handle: *mut wmi_unified, evt_buf: *mut core::ffi::c_void, bitmap_buf: *mut core::ffi::c_void) -> u32;
    pub fn wmi_send_csa_event_status_ind(wmi_hdl: *mut wmi_unified, params: csa_event_status_ind) -> u32;
    pub fn wmi_send_peer_vlan_config(wmi_handle: *mut wmi_unified, macaddr: *mut u8, param: peer_vlan_config_param) -> u32;
    pub fn wmi_send_time_stamp_sync_cmd_tlv(wmi_handle: *mut wmi_unified);
    pub fn wmi_service_enabled(wmi_handle: *mut wmi_unified, service_id: u32) -> bool;
    pub fn wmi_set_is_wow_bus_suspended(wmi_handle: *mut wmi_unified, val: bool);
    pub fn wmi_set_runtime_pm_inprogress(wmi_handle: *mut wmi_unified, val: bool);
    pub fn wmi_set_target_suspend(wmi_handle: *mut wmi_unified, val: bool);
    pub fn wmi_set_target_suspend_acked(wmi_handle: *mut wmi_unified, val: bool);
    pub fn wmi_set_wow_enable_ack_failed(wmi_handle: *mut wmi_unified);
    pub fn wmi_unified_action_frame_patterns_cmd(wmi_handle: *mut wmi_unified, action_params: *mut pmo_action_wakeup_set_params) -> u32;
    pub fn wmi_unified_add_clear_mcbc_filter_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, multicast_addr: qdf_mac_addr, clear_list: bool) -> u32;
    pub fn wmi_unified_add_wow_wakeup_event_cmd(wmi_handle: *mut wmi_unified, vdev_id: u32, bitmap: *mut u32, enable: bool) -> u32;
    pub fn wmi_unified_cmd_send_fl(wmi_handle: *mut wmi_unified, buf: *mut sk_buff, len: u32, cmd_id: u32, func: *const u8, line: u32) -> u32;
    pub fn wmi_unified_conf_hw_filter_cmd(wmi_handle: *mut wmi_unified, req: *mut pmo_hw_filter_params) -> u32;
    pub fn wmi_unified_config_icmp_offload_cmd(wmi_handle: *mut wmi_unified, pmo_icmp_req: *mut pmo_icmp_offload) -> u32;
    pub fn wmi_unified_config_packet_filter_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, rcv_filter_param: *mut pmo_rcv_pkt_fltr_cfg, filter_id: u8, enable: bool) -> u32;
    pub fn wmi_unified_enable_arp_ns_offload_cmd(wmi_handle: *mut wmi_unified, arp_offload_req: *mut pmo_arp_offload_params, ns_offload_req: *mut pmo_ns_offload_params, vdev_id: u8) -> u32;
    pub fn wmi_unified_enable_disable_packet_filter_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, enable: bool) -> u32;
    pub fn wmi_unified_enable_enhance_multicast_offload_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, action: bool) -> u32;
    pub fn wmi_unified_encrypt_decrypt_send_cmd(wmi_hdl: *mut core::ffi::c_void, params: *mut disa_encrypt_decrypt_req_params) -> u32;
    pub fn wmi_unified_init_cmd_send(wmi_handle: *mut wmi_unified, param: *mut wmi_init_cmd_param) -> u32;
    pub fn wmi_unified_lphb_config_hbenable_cmd(wmi_handle: *mut wmi_unified, params: *mut wmi_hb_set_enable_cmd_fixed_param) -> u32;
    pub fn wmi_unified_lphb_config_tcp_params_cmd(wmi_handle: *mut wmi_unified, lphb_conf_req: *mut wmi_hb_set_tcp_params_cmd_fixed_param) -> u32;
    pub fn wmi_unified_lphb_config_tcp_pkt_filter_cmd(wmi_handle: *mut wmi_unified, g_hb_tcp_filter_fp: *mut wmi_hb_set_tcp_pkt_filter_cmd_fixed_param) -> u32;
    pub fn wmi_unified_lphb_config_udp_params_cmd(wmi_handle: *mut wmi_unified, lphb_conf_req: *mut wmi_hb_set_udp_params_cmd_fixed_param) -> u32;
    pub fn wmi_unified_lphb_config_udp_pkt_filter_cmd(wmi_handle: *mut wmi_unified, lphb_conf_req: *mut wmi_hb_set_udp_pkt_filter_cmd_fixed_param) -> u32;
    pub fn wmi_unified_multiple_add_clear_mcbc_filter_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, filter_param: *mut pmo_mcast_filter_params) -> u32;
    pub fn wmi_unified_multiple_vdev_param_send(wmi_handle: *mut wmi_unified, params: *mut set_multiple_pdev_vdev_param) -> u32;
    pub fn wmi_unified_offload_11k_cmd(wmi_handle: *mut wmi_unified, params: *mut wlan_roam_11k_offload_params) -> u32;
    pub fn wmi_unified_p2p_lo_start_cmd(wmi_handle: *mut wmi_unified, param: *mut p2p_lo_start) -> u32;
    pub fn wmi_unified_p2p_lo_stop_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_p2p_send_ap_assist_dfs_group_params(wmi_handle: *mut wmi_unified, params: *mut p2p_ap_assist_dfs_group_params) -> u32;
    pub fn wmi_unified_process_gtk_offload_getinfo_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, offload_req_opcode: u64) -> u32;
    pub fn wmi_unified_register_event(wmi_handle: *mut wmi_unified, event_id: u32, handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>) -> u32;
    pub fn wmi_unified_register_event_handler(wmi_handle: *mut wmi_unified, event_id: u32, handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, rx_ctx: u8) -> u32;
    pub fn wmi_unified_resume_send(wmi_handle: *mut wmi_unified, mac_id: u8) -> u32;
    pub fn wmi_unified_roam_invoke_cmd(wmi_handle: *mut wmi_unified, roaminvoke: *mut roam_invoke_req) -> u32;
    pub fn wmi_unified_roam_mawc_params_cmd(wmi_handle: *mut wmi_unified, params: *mut wlan_roam_mawc_params) -> u32;
    pub fn wmi_unified_roam_mlo_config_cmd(wmi_handle: *mut wmi_unified, req: *mut wlan_roam_mlo_config) -> u32;
    pub fn wmi_unified_roam_scan_filter_cmd(wmi_handle: *mut wmi_unified, roam_req: *mut roam_scan_filter_params) -> u32;
    pub fn wmi_unified_roam_scan_offload_chan_list_cmd(wmi_handle: *mut wmi_unified, rso_ch_info: *mut wlan_roam_scan_channel_list) -> u32;
    pub fn wmi_unified_roam_scan_offload_cmd(wmi_handle: *mut wmi_unified, command: u32, vdev_id: u32) -> u32;
    pub fn wmi_unified_roam_scan_offload_mode_cmd(wmi_handle: *mut wmi_unified, rso_cfg: *mut wlan_roam_scan_offload_params) -> u32;
    pub fn wmi_unified_roam_scan_offload_rssi_change_cmd(wmi_handle: *mut wmi_unified, params: *mut wlan_roam_rssi_change_params) -> u32;
    pub fn wmi_unified_roam_scan_offload_rssi_thresh_cmd(wmi_handle: *mut wmi_unified, roam_req: *mut wlan_roam_offload_scan_rssi_params) -> u32;
    pub fn wmi_unified_roam_scan_offload_scan_period(wmi_handle: *mut wmi_unified, param: *mut wlan_roam_scan_period_params) -> u32;
    pub fn wmi_unified_roam_set_param_send(wmi_handle: *mut wmi_unified, roam_param: *mut vdev_set_params) -> u32;
    pub fn wmi_unified_roam_synch_complete_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8) -> u32;
    pub fn wmi_unified_roam_vendor_handoff_req_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, param_id: u32) -> u32;
    pub fn wmi_unified_send_action_oui_cmd(wmi_handle: *mut wmi_unified, req: *mut action_oui_request) -> u32;
    pub fn wmi_unified_send_bss_load_config(wmi_handle: *mut wmi_unified, params: *mut wlan_roam_bss_load_config) -> u32;
    pub fn wmi_unified_send_btm_config(wmi_handle: *mut wmi_unified, params: *mut wlan_roam_btm_config) -> u32;
    pub fn wmi_unified_send_disconnect_roam_params(wmi_handle: *mut wmi_unified, req: *mut wlan_roam_disconnect_params) -> u32;
    pub fn wmi_unified_send_gtk_offload_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, params: *mut pmo_gtk_req, enable_offload: bool, gtk_offload_opcode: u32) -> u32;
    pub fn wmi_unified_send_idle_roam_params(wmi_handle: *mut wmi_unified, req: *mut wlan_roam_idle_params) -> u32;
    pub fn wmi_unified_send_idle_trigger_monitor(wmi_handle: *mut wmi_unified, val: u8) -> u32;
    pub fn wmi_unified_send_igmp_offload_cmd(wmi_handle: *mut wmi_unified, pmo_igmp_req: *mut pmo_igmp_offload_req) -> u32;
    pub fn wmi_unified_send_regdomain_info_to_fw_cmd(wmi_handle: *mut wmi_unified, reg_dmn: u32, regdmn2G: u16, regdmn5G: u16, ctl2G: u8, ctl5G: u8) -> u32;
    pub fn wmi_unified_send_reject_ap_list(wmi_handle: *mut wmi_unified, reject_params: *mut reject_ap_params) -> u32;
    pub fn wmi_unified_send_roam_scan_offload_ap_cmd(wmi_handle: *mut wmi_unified, ap_profile: *mut ap_profile_params) -> u32;
    pub fn wmi_unified_send_set_tpc_power_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, param: *mut reg_tpc_power_info) -> u32;
    pub fn wmi_unified_send_start_11d_scan_cmd(wmi_handle: *mut wmi_unified, start_11d_scan: *mut reg_start_11d_scan_req) -> u32;
    pub fn wmi_unified_send_stop_11d_scan_cmd(wmi_handle: *mut wmi_unified, stop_11d_scan: *mut reg_stop_11d_scan_req) -> u32;
    pub fn wmi_unified_set_country_cmd_send(wmi_handle: *mut wmi_unified, param: *mut set_country) -> u32;
    pub fn wmi_unified_set_mac_addr_rx_filter(wmi_handle: *mut wmi_unified, params: *mut set_rx_mac_filter) -> u32;
    pub fn wmi_unified_set_p2pgo_noa_req_cmd(wmi_handle: *mut wmi_unified, noa: *mut p2p_ps_params) -> u32;
    pub fn wmi_unified_set_p2pgo_oppps_req(wmi_handle: *mut wmi_unified, oppps: *mut p2p_ps_params) -> u32;
    pub fn wmi_unified_set_per_roam_config(wmi_handle: *mut wmi_unified, req_buf: *mut wlan_per_roam_config_req) -> u32;
    pub fn wmi_unified_set_roam_triggers(wmi_handle: *mut wmi_unified, triggers: *mut wlan_roam_triggers) -> u32;
    pub fn wmi_unified_set_tdls_offchan_mode_cmd(wmi_handle: *mut wmi_unified, chan_switch_params: *mut tdls_channel_switch_params) -> u32;
    pub fn wmi_unified_set_user_country_code_cmd_send(wmi_handle: *mut wmi_unified, pdev_id: u8, rd: *mut cc_regdmn_s) -> u32;
    pub fn wmi_unified_sta_ps_cmd_send(wmi_handle: *mut wmi_unified, param: *mut sta_ps_params) -> u32;
    pub fn wmi_unified_suspend_send(wmi_handle: *mut wmi_unified, param: *mut suspend_params, mac_id: u8) -> u32;
    pub fn wmi_unified_unregister_event(wmi_handle: *mut wmi_unified, event_id: u32) -> u32;
    pub fn wmi_unified_unregister_event_handler(wmi_handle: *mut wmi_unified, event_id: u32) -> u32;
    pub fn wmi_unified_update_fw_tdls_state_cmd(wmi_handle: *mut wmi_unified, tdls_param: *mut tdls_info, tdls_state: u32) -> u32;
    pub fn wmi_unified_vdev_set_param_send(wmi_handle: *mut wmi_unified, param: *mut vdev_set_params) -> u32;
    pub fn wmi_unified_vdev_set_pcl_cmd(wmi_handle: *mut wmi_unified, params: *mut set_pcl_cmd_params) -> u32;
    pub fn wmi_unified_wfa_test_cmd(wmi_handle: *mut wmi_unified, wmi_wfatest: *mut set_wfatest_params) -> u32;
    pub fn wmi_unified_wow_delete_pattern_cmd(wmi_handle: *mut wmi_unified, ptrn_id: u8, vdev_id: u8) -> u32;
    pub fn wmi_unified_wow_enable_send(wmi_handle: *mut wmi_unified, param: *mut wow_cmd_params, mac_id: u8) -> u32;
    pub fn wmi_unified_wow_patterns_to_fw_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, ptrn_id: u8, ptrn: *const u8, ptrn_len: u8, ptrn_offset: u8, mask: *const u8, mask_len: u8, user: bool, default_patterns: u8) -> u32;
    pub fn wmi_unified_wow_sta_ra_filter_cmd(wmi_handle: *mut wmi_unified, vdev_id: u8, default_pattern: u8, rate_limit_interval: u16) -> u32;
    // --- subsystem: string (5 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strchr(arg0: *const u8, c: i32) -> *mut u8;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (3 symbols) ---
    pub fn complete(arg0: *mut completion);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
    pub static param_ops_bool: kernel_param_ops;
    pub static mut wlan_lmac_if_umac_tx_ops_register: Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>;
}
