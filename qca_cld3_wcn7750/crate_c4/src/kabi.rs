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

// Kernel ABI Surface Summary (1452 total, 1063 static-inline wrappers in kabi_glue.c, 5 asm helpers):
//   [log       ] 8 symbols
//   [mm        ] 1 symbols
//   [net       ] 9 symbols
//   [other     ] 1418 symbols
//   [string    ] 4 symbols
//   [sync      ] 10 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: log (8 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn dump_stack();
    pub fn print_hex_dump(level: *const u8, prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn seq_vprintf(m: *mut seq_file, fmt: *const u8, args: __va_list);
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: net (9 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___skb_dequeue"]
    pub fn __skb_dequeue(list: *mut sk_buff_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___skb_queue_head"]
    pub fn __skb_queue_head(list: *mut sk_buff_head, newsk: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___skb_queue_tail"]
    pub fn __skb_queue_tail(list: *mut sk_buff_head, newsk: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn consume_skb(skb: *mut sk_buff);
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_skb_queue_head_init"]
    pub fn skb_queue_head_init(list: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_skb_queue_len"]
    pub fn skb_queue_len(list_: *const sk_buff_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_skb_queue_purge"]
    pub fn skb_queue_purge(list: *mut sk_buff_head);
    // --- subsystem: other (1418 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_DP_HTT_SEND_HTC_PKT"]
    pub fn DP_HTT_SEND_HTC_PKT(soc: *mut htt_soc, pkt: *mut dp_htt_htc_pkt, cmd: u8, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_GET_WMI_HDL_FROM_PDEV"]
    pub fn GET_WMI_HDL_FROM_PDEV(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_GET_WMI_HDL_FROM_PSOC"]
    pub fn GET_WMI_HDL_FROM_PSOC(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_HAL_IS_DECAP_FORMAT_RAW"]
    pub fn HAL_IS_DECAP_FORMAT_RAW(hal_soc_hdl: *mut hal_soc_handle, rx_tlv_hdr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_HAL_RX_MON_DEST_GET_DESC"]
    pub fn HAL_RX_MON_DEST_GET_DESC(data: *mut u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_REG_IS_6GHZ_FREQ"]
    pub fn REG_IS_6GHZ_FREQ(freq: u16) -> bool;
    pub fn __cds_get_context(module_id: u32, func: *const u8) -> *mut core::ffi::c_void;
    pub fn __compiletime_assert_1168();
    pub fn __compiletime_assert_1171();
    pub fn __compiletime_assert_1174();
    pub fn __compiletime_assert_1182();
    pub fn __compiletime_assert_1185();
    pub fn __compiletime_assert_1208();
    pub fn __compiletime_assert_1213();
    pub fn __compiletime_assert_1214();
    pub fn __compiletime_assert_1215();
    pub fn __compiletime_assert_1217();
    pub fn __compiletime_assert_1220();
    pub fn __compiletime_assert_1223();
    pub fn __compiletime_assert_1226();
    pub fn __compiletime_assert_1229();
    pub fn __compiletime_assert_1232();
    pub fn __compiletime_assert_1235();
    pub fn __compiletime_assert_1238();
    pub fn __compiletime_assert_1241();
    pub fn __compiletime_assert_1244();
    pub fn __compiletime_assert_1247();
    pub fn __compiletime_assert_1250();
    pub fn __compiletime_assert_1253();
    pub fn __compiletime_assert_1256();
    pub fn __compiletime_assert_1259();
    pub fn __compiletime_assert_1262();
    pub fn __compiletime_assert_1265();
    pub fn __compiletime_assert_1269();
    pub fn __compiletime_assert_1272();
    pub fn __compiletime_assert_1275();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___dp_assert_always_internal"]
    pub fn __dp_assert_always_internal(expr: bool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___dp_audio_smmu_map"]
    pub fn __dp_audio_smmu_map(soc: *mut dp_soc, nbuf: *mut sk_buff, size: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___dp_audio_smmu_unmap"]
    pub fn __dp_audio_smmu_unmap(soc: *mut dp_soc, nbuf: *mut sk_buff, size: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___dp_peer_get_ref_by_id"]
    pub fn __dp_peer_get_ref_by_id(soc: *mut dp_soc, peer_id: u16, mod_id: u32) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___dp_rx_add_to_free_desc_list"]
    pub fn __dp_rx_add_to_free_desc_list(head: *mut *mut dp_rx_desc_list_elem_t, tail: *mut *mut dp_rx_desc_list_elem_t, new: *mut dp_rx_desc, func_name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___qdf_bitmap_empty"]
    pub fn __qdf_bitmap_empty(addr: *mut u64, nbits: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___qdf_clear_bit"]
    pub fn __qdf_clear_bit(nr: u32, addr: *mut u64);
    pub fn __qdf_mem_alloc_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, paddr: *mut u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_free(ptr: *mut core::ffi::c_void);
    pub fn __qdf_mem_free_consistent(osdev: *mut __qdf_device, dev: *mut core::ffi::c_void, size: u64, vaddr: *mut core::ffi::c_void, paddr: u64, memctx: u64);
    pub fn __qdf_mem_malloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_valloc(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn __qdf_mem_vfree(ptr: *mut core::ffi::c_void);
    pub fn __qdf_op_protect(out_sync: *mut *mut qdf_op_sync, func: *const u8) -> i32;
    pub fn __qdf_op_unprotect(sync: *mut qdf_op_sync, func: *const u8);
    pub fn __qdf_runtime_lock_init(lock: *mut qdf_runtime_lock, name: *const u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___qdf_set_bit"]
    pub fn __qdf_set_bit(nr: u32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___qdf_test_bit"]
    pub fn __qdf_test_bit(nr: u32, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___qdf_trace_noop"]
    pub fn __qdf_trace_noop(module: u32, format: *const u8, ...);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4___qdf_trace_noop_ret"]
    pub fn __qdf_trace_noop_ret(module: u32, format: *const u8, ...) -> bool;
    pub fn __qdf_trigger_self_recovery(psoc: *mut core::ffi::c_void, reason: u32, func: *const u8, line: u32);
    pub fn __qdf_wake_lock_create(lock: *mut qdf_wake_lock, name: *const u8, func: *const u8, line: u32) -> u32;
    pub fn __qdf_wake_lock_destroy(lock: *mut qdf_wake_lock, func: *const u8, line: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4__dp_srng_test_and_update_nf_params"]
    pub fn _dp_srng_test_and_update_nf_params(soc: *mut dp_soc, srng: *mut dp_srng, max_reap_limit: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_add_entry_alloc_list"]
    pub fn add_entry_alloc_list(soc: *mut dp_soc, rx_tid: *mut dp_rx_tid, peer: *mut dp_peer, hw_qdesc_vaddr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_add_entry_free_list"]
    pub fn add_entry_free_list(soc: *mut dp_soc, rx_tid: *mut dp_rx_tid);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_add_entry_write_list"]
    pub fn add_entry_write_list(soc: *mut dp_soc, peer: *mut dp_peer, tid: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_dump_flow_pool_info"]
    pub fn cdp_dump_flow_pool_info(soc: *mut cdp_soc_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_find_peer_exist"]
    pub fn cdp_find_peer_exist(soc: *mut cdp_soc_t, pdev_id: u8, peer_addr: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_get_arch_type_from_devid"]
    pub fn cdp_get_arch_type_from_devid(devid: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_get_opt_dp_ctrl_refill_cap"]
    pub fn cdp_get_opt_dp_ctrl_refill_cap(soc: *mut cdp_soc_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_global_ctx_deinit"]
    pub fn cdp_global_ctx_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_global_ctx_init"]
    pub fn cdp_global_ctx_init() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_set_key"]
    pub fn cdp_set_key(soc: *mut cdp_soc_t, vdev_id: u8, mac: *mut u8, is_unicast: bool, key: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_set_key_sec_type"]
    pub fn cdp_set_key_sec_type(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, sec_type: u32, is_unicast: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_set_pn_check"]
    pub fn cdp_set_pn_check(soc: *mut cdp_soc_t, vdev_id: u8, peer_mac: *mut u8, sec_type: u32, rx_pn: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_soc_t_to_dp_soc"]
    pub fn cdp_soc_t_to_dp_soc(psoc: *mut cdp_soc_t) -> *mut dp_soc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_soc_t_to_ol_txrx_soc_t"]
    pub fn cdp_soc_t_to_ol_txrx_soc_t(soc: *mut cdp_soc_t) -> *mut ol_txrx_soc_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cdp_txrx_set_vdev_param"]
    pub fn cdp_txrx_set_vdev_param(soc: *mut cdp_soc_t, vdev_id: u8, r#type: u32, val: cdp_config_param_t) -> u32;
    pub fn cds_get_radio_index() -> i32;
    pub fn cds_is_multicast_logging() -> u8;
    pub fn cds_is_pm_fw_debug_enable() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cfg80211_vendor_event"]
    pub fn cfg80211_vendor_event(skb: *mut sk_buff, gfp: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_cfg80211_vendor_event_alloc"]
    pub fn cfg80211_vendor_event_alloc(wiphy: *mut wiphy, wdev: *mut wireless_dev, approxlen: i32, event_idx: i32, gfp: u32) -> *mut sk_buff;
    pub fn cfg_dispatcher_deinit() -> u32;
    pub fn cfg_dispatcher_init() -> u32;
    pub fn cfg_psoc_get_values(psoc: *mut wlan_objmgr_psoc) -> *mut cfg_values;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_check_qwrap_multicast_loopback"]
    pub fn check_qwrap_multicast_loopback(vdev: *mut dp_vdev, nbuf: *mut sk_buff) -> bool;
    pub fn cld80211_oem_rsp_alloc_skb(portid: u32, hdr: *mut *mut core::ffi::c_void, nest: *mut *mut nlattr, flags: *mut i32) -> *mut sk_buff;
    pub fn cld80211_oem_send_reply(msg: *mut sk_buff, hdr: *mut core::ffi::c_void, nest: *mut nlattr, flags: i32);
    pub fn default_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    pub fn deregister_cld_cmd_cb(cmd_id: u8) -> i32;
    pub fn dfs_deinit() -> u32;
    pub fn dfs_init() -> u32;
    pub fn dispatcher_ftm_deinit() -> u32;
    pub fn dispatcher_ftm_init() -> u32;
    pub fn dispatcher_ftm_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn dispatcher_ftm_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_ath_rate_lpf"]
    pub fn dp_ath_rate_lpf(_d: u64, _e: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_audio_smmu_map"]
    pub fn dp_audio_smmu_map(soc: *mut dp_soc, nbuf: *mut sk_buff, size: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_audio_smmu_unmap"]
    pub fn dp_audio_smmu_unmap(soc: *mut dp_soc, nbuf: *mut sk_buff, size: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_calculate_target_pdev_id_from_host_pdev_id"]
    pub fn dp_calculate_target_pdev_id_from_host_pdev_id(soc: *mut dp_soc, mac_for_pdev: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_cc_desc_find"]
    pub fn dp_cc_desc_find(soc: *mut dp_soc, desc_id: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_cc_desc_id_generate"]
    pub fn dp_cc_desc_id_generate(ppt_index: u32, spt_index: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_mlo_setup_vdev_update_evt"]
    pub fn dp_cfg_event_record_mlo_setup_vdev_update_evt(soc: *mut dp_soc, mld_peer: *mut dp_peer, prev_vdev: *mut dp_vdev, new_vdev: *mut dp_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_peer_evt"]
    pub fn dp_cfg_event_record_peer_evt(soc: *mut dp_soc, event: u32, peer: *mut dp_peer, vdev: *mut dp_vdev, is_reuse: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_peer_map_unmap_evt"]
    pub fn dp_cfg_event_record_peer_map_unmap_evt(soc: *mut dp_soc, event: u32, peer: *mut dp_peer, mac_addr: *mut u8, is_ml_peer: u8, peer_id: u16, ml_peer_id: u16, hw_peer_id: u16, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_peer_setup_evt"]
    pub fn dp_cfg_event_record_peer_setup_evt(soc: *mut dp_soc, event: u32, peer: *mut dp_peer, vdev: *mut dp_vdev, vdev_id: u8, peer_setup_info: *mut cdp_peer_setup_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_vdev_evt"]
    pub fn dp_cfg_event_record_vdev_evt(soc: *mut dp_soc, event: u32, vdev: *mut dp_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_check_paddr"]
    pub fn dp_check_paddr(dp_soc: *mut dp_soc, rx_netbuf: *mut *mut sk_buff, paddr: *mut u64, rx_desc_pool: *mut rx_desc_pool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_check_umac_reset_in_progress"]
    pub fn dp_check_umac_reset_in_progress(soc: *mut dp_soc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_clear_peer_internal"]
    pub fn dp_clear_peer_internal(soc: *mut dp_soc, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_config_debug_sniffer"]
    pub fn dp_config_debug_sniffer(pdev: *mut dp_pdev, val: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_convert_enc_to_cdp_enc"]
    pub fn dp_convert_enc_to_cdp_enc(rx_user_status: *mut mon_rx_user_status, user_idx: u8, direction: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_deliver_mgmt_frm"]
    pub fn dp_deliver_mgmt_frm(pdev: *mut dp_pdev, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_desc_pool_get_cmem_base"]
    pub fn dp_desc_pool_get_cmem_base(chip_id: u8, desc_pool_id: u8, desc_type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_dump_srng_high_wm_stats"]
    pub fn dp_dump_srng_high_wm_stats(soc: *mut dp_soc, srng_mask: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_full_mon_attach"]
    pub fn dp_full_mon_attach(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_full_mon_detach"]
    pub fn dp_full_mon_detach(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_be_soc_from_dp_soc"]
    pub fn dp_get_be_soc_from_dp_soc(soc: *mut dp_soc) -> *mut dp_soc_be;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_be_vdev_from_dp_vdev"]
    pub fn dp_get_be_vdev_from_dp_vdev(vdev: *mut dp_vdev) -> *mut dp_vdev_be;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_chip_id"]
    pub fn dp_get_chip_id(soc: *mut dp_soc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_completion_indication_for_stack"]
    pub fn dp_get_completion_indication_for_stack(soc: *mut dp_soc, pdev: *mut dp_pdev, peer: *mut dp_txrx_peer, ts: *mut hal_tx_completion_status, netbuf: *mut sk_buff, time_latency: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_ext_tx_desc_pool_num"]
    pub fn dp_get_ext_tx_desc_pool_num(soc: *mut dp_soc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_host_pdev_id_for_target_pdev_id"]
    pub fn dp_get_host_pdev_id_for_target_pdev_id(soc: *mut dp_soc, pdev_id: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_link_peers_ref_from_mld_peer"]
    pub fn dp_get_link_peers_ref_from_mld_peer(soc: *mut dp_soc, mld_peer: *mut dp_peer, mld_link_peers: *mut dp_mld_link_peers, mod_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_lmac_id_for_pdev_id"]
    pub fn dp_get_lmac_id_for_pdev_id(soc: *mut dp_soc, mac_id: u32, pdev_id: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mac_id_for_pdev"]
    pub fn dp_get_mac_id_for_pdev(mac_id: u32, pdev_id: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mcs_array_index_by_pkt_type_mcs"]
    pub fn dp_get_mcs_array_index_by_pkt_type_mcs(pkt_type: u32, mcs: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mlo_dev_list_obj"]
    pub fn dp_get_mlo_dev_list_obj(be_soc: *mut dp_soc_be) -> *mut dp_soc_be;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mon_mac"]
    pub fn dp_get_mon_mac(pdev: *mut dp_pdev, mac_id: u8) -> *mut dp_mon_mac;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_num_entries"]
    pub fn dp_get_num_entries(pdev: *mut dp_pdev, num_entries: u32, buff_type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_passthru_ampdu_support"]
    pub fn dp_get_passthru_ampdu_support(soc: *mut dp_soc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_pdev_for_lmac_id"]
    pub fn dp_get_pdev_for_lmac_id(soc: *mut dp_soc, lmac_id: u32) -> *mut dp_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_pdev_from_soc_pdev_id_wifi3"]
    pub fn dp_get_pdev_from_soc_pdev_id_wifi3(soc: *mut dp_soc, pdev_id: u8) -> *mut dp_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_peer_hw_link_id"]
    pub fn dp_get_peer_hw_link_id(soc: *mut dp_soc, pdev: *mut dp_pdev) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rtpm_tput_policy_requirement"]
    pub fn dp_get_rtpm_tput_policy_requirement(soc: *mut dp_soc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rx_hash_key_bytes"]
    pub fn dp_get_rx_hash_key_bytes(lro_hash: *mut cdp_lro_hash_config);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rx_reo_queue_info"]
    pub fn dp_get_rx_reo_queue_info(soc_hdl: *mut cdp_soc_t, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rxdma_ring"]
    pub fn dp_get_rxdma_ring(pdev: *mut dp_pdev, lmac_id: i32) -> *mut dp_srng;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_spcl_tx_cookie_t"]
    pub fn dp_get_spcl_tx_cookie_t(soc: *mut dp_soc, pool_id: u8) -> *mut dp_hw_cookie_conversion_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_spcl_tx_desc_pool"]
    pub fn dp_get_spcl_tx_desc_pool(soc: *mut dp_soc, pool_id: u8) -> *mut dp_tx_desc_pool_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_target_pdev_id_for_host_pdev_id"]
    pub fn dp_get_target_pdev_id_for_host_pdev_id(soc: *mut dp_soc, mac_for_pdev: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tgt_peer_from_peer"]
    pub fn dp_get_tgt_peer_from_peer(peer: *mut dp_peer) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_cookie_t"]
    pub fn dp_get_tx_cookie_t(soc: *mut dp_soc, pool_id: u8) -> *mut dp_hw_cookie_conversion_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_desc_pool"]
    pub fn dp_get_tx_desc_pool(soc: *mut dp_soc, pool_id: u8) -> *mut dp_tx_desc_pool_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_desc_pool_wrapper"]
    pub fn dp_get_tx_desc_pool_wrapper(soc: *mut dp_soc) -> *mut dp_tx_desc_pool_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_ext_desc_pool"]
    pub fn dp_get_tx_ext_desc_pool(soc: *mut dp_soc, pool_id: u8) -> *mut dp_tx_ext_desc_pool_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_txrx_peer"]
    pub fn dp_get_txrx_peer(peer: *mut dp_peer) -> *mut dp_txrx_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_get_updated_tx_desc"]
    pub fn dp_get_updated_tx_desc(psoc: *mut cdp_ctrl_objmgr_psoc, pool_num: u8, current_desc: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_handle_tx_capture"]
    pub fn dp_handle_tx_capture(soc: *mut dp_soc, pdev: *mut dp_pdev, mon_mpdu: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_hif_update_pipe_callback"]
    pub fn dp_hif_update_pipe_callback(dp_soc: *mut dp_soc, cb_context: *mut core::ffi::c_void, callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u8) -> u32>, pipe_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_hmwds_ast_add_notify"]
    pub fn dp_hmwds_ast_add_notify(peer: *mut dp_peer, mac_addr: *mut u8, r#type: u32, err: u32, is_peer_map: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_htt_get_mon_htt_ring_id"]
    pub fn dp_htt_get_mon_htt_ring_id(soc: *mut dp_soc, hal_ring_type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_htt_rxdma_ring_wmask_cfg"]
    pub fn dp_htt_rxdma_ring_wmask_cfg(soc: *mut dp_soc, htt_tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_init_tso_stats"]
    pub fn dp_init_tso_stats(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_handle_rx_buf_smmu_mapping"]
    pub fn dp_ipa_handle_rx_buf_smmu_mapping(soc: *mut dp_soc, nbuf: *mut sk_buff, size: u32, create: bool, func: *const u8, line: u32, caller: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_ring_resource_setup"]
    pub fn dp_ipa_ring_resource_setup(soc: *mut dp_soc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_uc_attach"]
    pub fn dp_ipa_uc_attach(soc: *mut dp_soc, pdev: *mut dp_pdev) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_ipa_uc_detach"]
    pub fn dp_ipa_uc_detach(soc: *mut dp_soc, pdev: *mut dp_pdev) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_is_mon_mask_valid"]
    pub fn dp_is_mon_mask_valid(soc: *mut dp_soc, intr_ctx: *mut dp_intr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_is_monitor_mode_using_poll"]
    pub fn dp_is_monitor_mode_using_poll(soc: *mut dp_soc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_is_msi_group_number_invalid"]
    pub fn dp_is_msi_group_number_invalid(soc: *mut dp_soc, msi_group_number: i32, msi_data_count: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_is_rxdma_dst_ring_common"]
    pub fn dp_is_rxdma_dst_ring_common(pdev: *mut dp_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_is_vdev_tx_delay_stats_enabled"]
    pub fn dp_is_vdev_tx_delay_stats_enabled(vdev: *mut dp_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_link_peer_add_mld_peer"]
    pub fn dp_link_peer_add_mld_peer(link_peer: *mut dp_peer, mld_peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_link_peer_del_mld_peer"]
    pub fn dp_link_peer_del_mld_peer(link_peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_local_pkt_capture_tx_config"]
    pub fn dp_local_pkt_capture_tx_config(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_log2_ceil"]
    pub fn dp_log2_ceil(value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_add_link_peer"]
    pub fn dp_mld_peer_add_link_peer(mld_peer: *mut dp_peer, link_peer: *mut dp_peer, is_bridge_peer: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_deinit_link_peers_info"]
    pub fn dp_mld_peer_deinit_link_peers_info(mld_peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_find_hash_find"]
    pub fn dp_mld_peer_find_hash_find(soc: *mut dp_soc, peer_mac_addr: *mut u8, mac_addr_is_aligned: i32, vdev_id: u8, mod_id: u32) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_init_link_peers_info"]
    pub fn dp_mld_peer_init_link_peers_info(mld_peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mlo_get_chip_id"]
    pub fn dp_mlo_get_chip_id(soc: *mut dp_soc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mlo_get_peer_hash_obj"]
    pub fn dp_mlo_get_peer_hash_obj(soc: *mut dp_soc) -> *mut dp_soc_be;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mlo_update_link_to_pdev_unmap"]
    pub fn dp_mlo_update_link_to_pdev_unmap(soc: *mut dp_soc, pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_cdp_ops_get"]
    pub fn dp_mon_cdp_ops_get(soc: *mut dp_soc) -> *mut cdp_mon_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_config_mon_fcs_cap"]
    pub fn dp_mon_config_mon_fcs_cap(soc: *mut dp_soc, pdev: *mut dp_pdev, value: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_enh_tx_capt_wrapper"]
    pub fn dp_mon_enh_tx_capt_wrapper(pdev: *mut dp_pdev, val: cdp_config_param_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_get_context_size_be"]
    pub fn dp_mon_get_context_size_be(context_type: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_invalid_peer_update_pdev_stats"]
    pub fn dp_mon_invalid_peer_update_pdev_stats(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_mac_filter_set"]
    pub fn dp_mon_mac_filter_set(msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_mode_local_pkt_capture"]
    pub fn dp_mon_mode_local_pkt_capture(soc: *mut dp_soc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_ops_get"]
    pub fn dp_mon_ops_get(soc: *mut dp_soc) -> *mut dp_mon_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_ops_register_cmn_2_0"]
    pub fn dp_mon_ops_register_cmn_2_0(mon_soc: *mut dp_mon_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_ops_register_tx_2_0"]
    pub fn dp_mon_ops_register_tx_2_0(mon_soc: *mut dp_mon_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_pdev_filter_init"]
    pub fn dp_mon_pdev_filter_init(mon_pdev: *mut dp_mon_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_pdev_params_rssi_dbm_conv"]
    pub fn dp_mon_pdev_params_rssi_dbm_conv(cdp_soc: *mut cdp_soc_t, params: *mut cdp_rssi_db2dbm_param_dp) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_attach"]
    pub fn dp_mon_peer_attach(peer: *mut dp_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_get_stats"]
    pub fn dp_mon_peer_get_stats(peer: *mut dp_peer, arg: *mut core::ffi::c_void, r#type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_get_stats_param"]
    pub fn dp_mon_peer_get_stats_param(peer: *mut dp_peer, r#type: u32, buf: *mut cdp_peer_stats_buf) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_peer_reset_stats"]
    pub fn dp_mon_peer_reset_stats(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_register_feature_ops"]
    pub fn dp_mon_register_feature_ops(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_config_packet_type_subtype"]
    pub fn dp_mon_rx_config_packet_type_subtype(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter, htt_ring_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_enable_fpmo"]
    pub fn dp_mon_rx_enable_fpmo(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_enable_mpdu_logging"]
    pub fn dp_mon_rx_enable_mpdu_logging(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_enable_pkt_tlv_offset"]
    pub fn dp_mon_rx_enable_pkt_tlv_offset(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_hdr_length_set"]
    pub fn dp_mon_rx_hdr_length_set(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_mac_filter_set"]
    pub fn dp_mon_rx_mac_filter_set(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_packet_length_set"]
    pub fn dp_mon_rx_packet_length_set(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_ppdu_status_reset"]
    pub fn dp_mon_rx_ppdu_status_reset(mon_mac: *mut dp_mon_mac);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_print_advanced_stats"]
    pub fn dp_mon_rx_print_advanced_stats(soc: *mut dp_soc, pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_rx_wmask_subscribe"]
    pub fn dp_mon_rx_wmask_subscribe(soc: *mut dp_soc, msg_word: *mut u32, pdev_id: i32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_set_local_pkt_capture_running"]
    pub fn dp_mon_set_local_pkt_capture_running(mon_pdev: *mut dp_mon_pdev, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_soc_attach_wrapper"]
    pub fn dp_mon_soc_attach_wrapper(soc: *mut dp_soc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_soc_detach_wrapper"]
    pub fn dp_mon_soc_detach_wrapper(soc: *mut dp_soc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_config_debug_sniffer"]
    pub fn dp_monitor_config_debug_sniffer(pdev: *mut dp_pdev, val: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_config_enh_rx_capture"]
    pub fn dp_monitor_config_enh_rx_capture(pdev: *mut dp_pdev, val: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_config_undecoded_metadata_capture"]
    pub fn dp_monitor_config_undecoded_metadata_capture(pdev: *mut dp_pdev, val: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_drop_packets_for_mac"]
    pub fn dp_monitor_drop_packets_for_mac(pdev: *mut dp_pdev, mac_id: u32, quota: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_chan_band"]
    pub fn dp_monitor_get_chan_band(pdev: *mut dp_pdev, mac_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_chan_freq"]
    pub fn dp_monitor_get_chan_freq(vdev: *mut dp_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_chan_num"]
    pub fn dp_monitor_get_chan_num(vdev: *mut dp_vdev) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_link_desc_pages"]
    pub fn dp_monitor_get_link_desc_pages(soc: *mut dp_soc, mac_id: u32) -> *mut qdf_mem_multi_page_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_link_desc_ring"]
    pub fn dp_monitor_get_link_desc_ring(soc: *mut dp_soc, mac_id: u32) -> *mut hal_ring_handle;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_mpdu_status"]
    pub fn dp_monitor_get_mpdu_status(pdev: *mut dp_pdev, soc: *mut dp_soc, rx_tlv_hdr: *mut u8, mac_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_total_link_descs"]
    pub fn dp_monitor_get_total_link_descs(soc: *mut dp_soc, mac_id: u32) -> *mut u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_htt_srng_setup"]
    pub fn dp_monitor_htt_srng_setup(soc: *mut dp_soc, pdev: *mut dp_pdev, mac_id: i32, mac_for_pdev: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_invalid_peer_update_pdev_stats"]
    pub fn dp_monitor_invalid_peer_update_pdev_stats(soc: *mut dp_soc, pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_chan_band_known"]
    pub fn dp_monitor_is_chan_band_known(pdev: *mut dp_pdev, mac_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_enable_mcopy_mode"]
    pub fn dp_monitor_is_enable_mcopy_mode(pdev: *mut dp_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_rx_cap_enabled"]
    pub fn dp_monitor_is_rx_cap_enabled(peer: *mut dp_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_tx_cap_enabled"]
    pub fn dp_monitor_is_tx_cap_enabled(peer: *mut dp_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_vdev_timer_running"]
    pub fn dp_monitor_is_vdev_timer_running(soc: *mut dp_soc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_lite_mon_disable_rx"]
    pub fn dp_monitor_lite_mon_disable_rx(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_lite_mon_is_rx_adv_filter_enable"]
    pub fn dp_monitor_lite_mon_is_rx_adv_filter_enable(pdev: *mut dp_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_modularized_enable"]
    pub fn dp_monitor_modularized_enable() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_neighbour_peer_list_remove"]
    pub fn dp_monitor_neighbour_peer_list_remove(pdev: *mut dp_pdev, vdev: *mut dp_vdev, peer: *mut dp_neighbour_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_attach"]
    pub fn dp_monitor_pdev_attach(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_config_scan_spcl_vap"]
    pub fn dp_monitor_pdev_config_scan_spcl_vap(pdev: *mut dp_pdev, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_deinit"]
    pub fn dp_monitor_pdev_deinit(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_detach"]
    pub fn dp_monitor_pdev_detach(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_get_filter_mcast_data"]
    pub fn dp_monitor_pdev_get_filter_mcast_data(pdev_handle: *mut cdp_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_get_filter_non_data"]
    pub fn dp_monitor_pdev_get_filter_non_data(pdev_handle: *mut cdp_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_get_filter_ucast_data"]
    pub fn dp_monitor_pdev_get_filter_ucast_data(pdev_handle: *mut cdp_pdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_init"]
    pub fn dp_monitor_pdev_init(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_reset_scan_spcl_vap_stats_enable"]
    pub fn dp_monitor_pdev_reset_scan_spcl_vap_stats_enable(pdev: *mut dp_pdev, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_set_mon_vdev"]
    pub fn dp_monitor_pdev_set_mon_vdev(vdev: *mut dp_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_attach"]
    pub fn dp_monitor_peer_attach(soc: *mut dp_soc, peer: *mut dp_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_detach"]
    pub fn dp_monitor_peer_detach(soc: *mut dp_soc, peer: *mut dp_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_get_peerstats_ctx"]
    pub fn dp_monitor_peer_get_peerstats_ctx(soc: *mut dp_soc, peer: *mut dp_peer) -> *mut cdp_peer_rate_stats_ctx;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_reset_stats"]
    pub fn dp_monitor_peer_reset_stats(soc: *mut dp_soc, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tid_peer_id_update"]
    pub fn dp_monitor_peer_tid_peer_id_update(soc: *mut dp_soc, peer: *mut dp_peer, peer_id: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tx_capture_filter_check"]
    pub fn dp_monitor_peer_tx_capture_filter_check(pdev: *mut dp_pdev, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tx_cleanup"]
    pub fn dp_monitor_peer_tx_cleanup(vdev: *mut dp_vdev, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tx_init"]
    pub fn dp_monitor_peer_tx_init(pdev: *mut dp_pdev, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_ppdu_stats_ind_handler"]
    pub fn dp_monitor_ppdu_stats_ind_handler(soc: *mut htt_soc, msg_word: *mut u32, htt_t2h_msg: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_print_pdev_rx_mon_stats"]
    pub fn dp_monitor_print_pdev_rx_mon_stats(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_print_pdev_tx_capture_stats"]
    pub fn dp_monitor_print_pdev_tx_capture_stats(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_print_tx_stats"]
    pub fn dp_monitor_print_tx_stats(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_process"]
    pub fn dp_monitor_process(soc: *mut dp_soc, int_ctx: *mut dp_intr, mac_id: u32, quota: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_deinit"]
    pub fn dp_monitor_reap_timer_deinit(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_init"]
    pub fn dp_monitor_reap_timer_init(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_start"]
    pub fn dp_monitor_reap_timer_start(soc: *mut dp_soc, source: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_stop"]
    pub fn dp_monitor_reap_timer_stop(soc: *mut dp_soc, source: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_suspend"]
    pub fn dp_monitor_reap_timer_suspend(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_atf_stats_enable"]
    pub fn dp_monitor_set_atf_stats_enable(pdev: *mut dp_pdev, value: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_bpr_enable"]
    pub fn dp_monitor_set_bpr_enable(pdev: *mut dp_pdev, val: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_bsscolor"]
    pub fn dp_monitor_set_bsscolor(pdev: *mut dp_pdev, bsscolor: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_chan_band"]
    pub fn dp_monitor_set_chan_band(vdev: *mut dp_vdev, chan_band: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_chan_freq"]
    pub fn dp_monitor_set_chan_freq(vdev: *mut dp_vdev, chan_freq: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_chan_num"]
    pub fn dp_monitor_set_chan_num(vdev: *mut dp_vdev, chan_num: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_filter_neigh_peers"]
    pub fn dp_monitor_set_filter_neigh_peers(pdev: *mut dp_pdev, val: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_pktlog_wifi3"]
    pub fn dp_monitor_set_pktlog_wifi3(pdev: *mut dp_pdev, event: u32, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_attach"]
    pub fn dp_monitor_soc_attach(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_cfg_init"]
    pub fn dp_monitor_soc_cfg_init(soc: *mut dp_soc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_deinit"]
    pub fn dp_monitor_soc_deinit(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_detach"]
    pub fn dp_monitor_soc_detach(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_soc_init"]
    pub fn dp_monitor_soc_init(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_add_to_comp_queue"]
    pub fn dp_monitor_tx_add_to_comp_queue(soc: *mut dp_soc, desc: *mut dp_tx_desc_s, ts: *mut hal_tx_completion_status, peer_id: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_capture_debugfs_init"]
    pub fn dp_monitor_tx_capture_debugfs_init(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_ppdu_stats_attach"]
    pub fn dp_monitor_tx_ppdu_stats_attach(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_ppdu_stats_detach"]
    pub fn dp_monitor_tx_ppdu_stats_detach(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_update_mac_vdev_map"]
    pub fn dp_monitor_update_mac_vdev_map(vdev: *mut dp_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_attach"]
    pub fn dp_monitor_vdev_attach(vdev: *mut dp_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_delete"]
    pub fn dp_monitor_vdev_delete(soc: *mut dp_soc, vdev: *mut dp_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_detach"]
    pub fn dp_monitor_vdev_detach(vdev: *mut dp_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_register_osif"]
    pub fn dp_monitor_vdev_register_osif(vdev: *mut dp_vdev, txrx_ops: *mut ol_txrx_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_set_monitor_mode_buf_rings"]
    pub fn dp_monitor_vdev_set_monitor_mode_buf_rings(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_timer_deinit"]
    pub fn dp_monitor_vdev_timer_deinit(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_timer_init"]
    pub fn dp_monitor_vdev_timer_init(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_timer_start"]
    pub fn dp_monitor_vdev_timer_start(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_clear_tx_delay_stats"]
    pub fn dp_pdev_clear_tx_delay_stats(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_htt_stats_dbgfs_deinit"]
    pub fn dp_pdev_htt_stats_dbgfs_deinit(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_htt_stats_dbgfs_init"]
    pub fn dp_pdev_htt_stats_dbgfs_init(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_iterate_peer_lock_safe"]
    pub fn dp_pdev_iterate_peer_lock_safe(pdev: *mut dp_pdev, func: Option<unsafe extern "C" fn(*mut dp_soc, *mut dp_peer, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, mod_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_mlo_fill_params"]
    pub fn dp_pdev_mlo_fill_params(pdev: *mut dp_pdev, params: *mut cdp_pdev_attach_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_print_tx_delay_stats"]
    pub fn dp_pdev_print_tx_delay_stats(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_rx_buffers_attach_simple"]
    pub fn dp_pdev_rx_buffers_attach_simple(soc: *mut dp_soc, mac_id: u32, rxdma_srng: *mut dp_srng, rx_desc_pool: *mut rx_desc_pool, num_req_buffers: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_set_advance_monitor_filter"]
    pub fn dp_pdev_set_advance_monitor_filter(soc_hdl: *mut cdp_soc_t, pdev_id: u8, filter_val: *mut cdp_monitor_filter) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_to_cdp_pdev"]
    pub fn dp_pdev_to_cdp_pdev(pdev: *mut dp_pdev) -> *mut cdp_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_3_link_tx_flow_info_deinit"]
    pub fn dp_peer_3_link_tx_flow_info_deinit(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_3_link_tx_flow_info_init"]
    pub fn dp_peer_3_link_tx_flow_info_init(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_ast_index_flow_queue_map_create"]
    pub fn dp_peer_ast_index_flow_queue_map_create(soc_hdl: *mut core::ffi::c_void, is_wds: bool, peer_id: u16, peer_mac_addr: *mut u8, ast_info: *mut dp_ast_flow_override_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_defrag_rx_tids_deinit"]
    pub fn dp_peer_defrag_rx_tids_deinit(txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_defrag_rx_tids_init"]
    pub fn dp_peer_defrag_rx_tids_init(txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delay_stats_ctx_alloc"]
    pub fn dp_peer_delay_stats_ctx_alloc(soc: *mut dp_soc, txrx_peer: *mut dp_txrx_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delay_stats_ctx_clr"]
    pub fn dp_peer_delay_stats_ctx_clr(txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delay_stats_ctx_dealloc"]
    pub fn dp_peer_delay_stats_ctx_dealloc(soc: *mut dp_soc, txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delete_ast_entries"]
    pub fn dp_peer_delete_ast_entries(soc: *mut dp_soc, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_find_mac_addr_cmp"]
    pub fn dp_peer_find_mac_addr_cmp(mac_addr1: *mut dp_align_mac_addr, mac_addr2: *mut dp_align_mac_addr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_ref"]
    pub fn dp_peer_get_ref(soc: *mut dp_soc, peer: *mut dp_peer, mod_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_ref_by_id"]
    pub fn dp_peer_get_ref_by_id(soc: *mut dp_soc, peer_id: u16, mod_id: u32) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_tgt_peer_by_id"]
    pub fn dp_peer_get_tgt_peer_by_id(soc: *mut dp_soc, peer_id: u16, mod_id: u32) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_tgt_peer_by_vdev"]
    pub fn dp_peer_get_tgt_peer_by_vdev(soc: *mut dp_soc, vdev: *mut dp_vdev, mod_id: u32) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_tgt_peer_hash_find"]
    pub fn dp_peer_get_tgt_peer_hash_find(soc: *mut dp_soc, peer_mac: *mut u8, mac_addr_is_aligned: i32, vdev_id: u8, mod_id: u32) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_hash_find_wrapper"]
    pub fn dp_peer_hash_find_wrapper(soc: *mut dp_soc, peer_info: *mut cdp_peer_info, mod_id: u32) -> *mut dp_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_is_primary_link_peer"]
    pub fn dp_peer_is_primary_link_peer(peer: *mut dp_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_is_wds_ext_peer"]
    pub fn dp_peer_is_wds_ext_peer(peer: *mut dp_txrx_peer) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_jitter_stats_ctx_alloc"]
    pub fn dp_peer_jitter_stats_ctx_alloc(pdev: *mut dp_pdev, txrx_peer: *mut dp_txrx_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_jitter_stats_ctx_clr"]
    pub fn dp_peer_jitter_stats_ctx_clr(txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_jitter_stats_ctx_dealloc"]
    pub fn dp_peer_jitter_stats_ctx_dealloc(pdev: *mut dp_pdev, txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mec_flush_entries"]
    pub fn dp_peer_mec_flush_entries(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mec_spinlock_create"]
    pub fn dp_peer_mec_spinlock_create(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mec_spinlock_destroy"]
    pub fn dp_peer_mec_spinlock_destroy(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mlo_delete"]
    pub fn dp_peer_mlo_delete(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mlo_setup_err_assert"]
    pub fn dp_peer_mlo_setup_err_assert();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_ppdu_delayed_ba_init"]
    pub fn dp_peer_ppdu_delayed_ba_init(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_reset_flowq_map"]
    pub fn dp_peer_reset_flowq_map(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_bufq_resources_deinit"]
    pub fn dp_peer_rx_bufq_resources_deinit(txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_bufq_resources_init"]
    pub fn dp_peer_rx_bufq_resources_init(txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_reo_shared_qaddr_delete"]
    pub fn dp_peer_rx_reo_shared_qaddr_delete(soc: *mut dp_soc, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_reorder_queue_setup"]
    pub fn dp_peer_rx_reorder_queue_setup(soc: *mut dp_soc, peer: *mut dp_peer, tid_bitmap: u32, ba_window_size: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_reorder_queue_setup_be"]
    pub fn dp_peer_rx_reorder_queue_setup_be(soc: *mut dp_soc, peer: *mut dp_peer, tid_bitmap: u32, ba_window_size: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_ctx_alloc"]
    pub fn dp_peer_sawf_ctx_alloc(soc: *mut dp_soc, peer: *mut dp_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_ctx_free"]
    pub fn dp_peer_sawf_ctx_free(soc: *mut dp_soc, peer: *mut dp_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_stats_ctx_alloc"]
    pub fn dp_peer_sawf_stats_ctx_alloc(soc: *mut dp_soc, txrx_peer: *mut dp_txrx_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_stats_ctx_free"]
    pub fn dp_peer_sawf_stats_ctx_free(soc: *mut dp_soc, txrx_peer: *mut dp_txrx_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_state_cmp"]
    pub fn dp_peer_state_cmp(peer: *mut dp_peer, state: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_tid_queue_cleanup"]
    pub fn dp_peer_tid_queue_cleanup(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_tid_queue_init"]
    pub fn dp_peer_tid_queue_init(peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_cookie_init"]
    pub fn dp_peer_unmap_track_cookie_init(soc: *mut dp_soc, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_deinit"]
    pub fn dp_peer_unmap_track_deinit(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_init"]
    pub fn dp_peer_unmap_track_init(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_resume"]
    pub fn dp_peer_unmap_track_resume(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_suspend"]
    pub fn dp_peer_unmap_track_suspend(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_update"]
    pub fn dp_peer_unmap_track_update(soc: *mut dp_soc, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_update_80211_hdr"]
    pub fn dp_peer_update_80211_hdr(vdev: *mut dp_vdev, peer: *mut dp_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_update_state"]
    pub fn dp_peer_update_state(soc: *mut dp_soc, peer: *mut dp_peer, state: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pkt_get_timestamp"]
    pub fn dp_pkt_get_timestamp(time: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pkt_log_init"]
    pub fn dp_pkt_log_init(soc_hdl: *mut cdp_soc_t, pdev_id: u8, scn: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_pktlogmod_exit"]
    pub fn dp_pktlogmod_exit(handle: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_ppeds_tx_desc_free"]
    pub fn dp_ppeds_tx_desc_free(soc: *mut dp_soc, tx_desc: *mut dp_tx_desc_s) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_print_global_desc_count"]
    pub fn dp_print_global_desc_count();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_print_peer_ast_entries"]
    pub fn dp_print_peer_ast_entries(soc: *mut dp_soc, peer: *mut dp_peer, arg: *mut core::ffi::c_void);
    pub fn dp_print_swlm_stats(soc: *mut dp_soc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_print_tso_stats"]
    pub fn dp_print_tso_stats(soc: *mut dp_soc, level: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_print_txmon_ring_stat_from_hal"]
    pub fn dp_print_txmon_ring_stat_from_hal(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_print_vdev_mlo_mcast_tx_stats"]
    pub fn dp_print_vdev_mlo_mcast_tx_stats(vdev: *mut dp_vdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_release_link_peers_ref"]
    pub fn dp_release_link_peers_ref(mld_link_peers: *mut dp_mld_link_peers, mod_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_deinit"]
    pub fn dp_runtime_deinit();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_get"]
    pub fn dp_runtime_get(soc: *mut dp_soc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_get_refcount"]
    pub fn dp_runtime_get_refcount(soc: *mut dp_soc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_init"]
    pub fn dp_runtime_init(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_pm_mark_last_busy"]
    pub fn dp_runtime_pm_mark_last_busy(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_put"]
    pub fn dp_runtime_put(soc: *mut dp_soc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_add_to_ipa_desc_free_list"]
    pub fn dp_rx_add_to_ipa_desc_free_list(soc: *mut dp_soc, rx_desc: *mut dp_rx_desc, is_ctrl_refill: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buf_smmu_mapping_lock"]
    pub fn dp_rx_buf_smmu_mapping_lock(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buf_smmu_mapping_unlock"]
    pub fn dp_rx_buf_smmu_mapping_unlock(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buffers_is_critical_threshold"]
    pub fn dp_rx_buffers_is_critical_threshold(rx_desc_pool: *mut rx_desc_pool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buffers_lt_replenish_simple"]
    pub fn dp_rx_buffers_lt_replenish_simple(soc: *mut dp_soc, mac_id: u32, rxdma_srng: *mut dp_srng, rx_desc_pool: *mut rx_desc_pool, force_replenish: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buffers_replenish_simple"]
    pub fn dp_rx_buffers_replenish_simple(soc: *mut dp_soc, mac_id: u32, rxdma_srng: *mut dp_srng, rx_desc_pool: *mut rx_desc_pool, num_req_buffers: u32, desc_list: *mut *mut dp_rx_desc_list_elem_t, tail: *mut *mut dp_rx_desc_list_elem_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_can_reap_all_frags"]
    pub fn dp_rx_can_reap_all_frags(soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle, num_pending: u32, num_valid: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_check_ap_bridge"]
    pub fn dp_rx_check_ap_bridge(vdev: *mut dp_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_check_ndi_mdns_fwding"]
    pub fn dp_rx_check_ndi_mdns_fwding(ta_txrx_peer: *mut dp_txrx_peer, nbuf: *mut sk_buff, link_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cksum_offload"]
    pub fn dp_rx_cksum_offload(pdev: *mut dp_pdev, nbuf: *mut sk_buff, rx_tlv_hdr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_link_desc_va"]
    pub fn dp_rx_cookie_2_link_desc_va(soc: *mut dp_soc, buf_info: *mut hal_buf_info) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_mon_link_desc"]
    pub fn dp_rx_cookie_2_mon_link_desc(pdev: *mut dp_pdev, buf_info: *mut hal_buf_info, mac_id: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_va_mon_status"]
    pub fn dp_rx_cookie_2_va_mon_status(soc: *mut dp_soc, cookie: u32) -> *mut dp_rx_desc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_2_va_rxdma_buf"]
    pub fn dp_rx_cookie_2_va_rxdma_buf(soc: *mut dp_soc, cookie: u32) -> *mut dp_rx_desc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_check_and_invalidate"]
    pub fn dp_rx_cookie_check_and_invalidate(ring_desc: *mut hal_ring_desc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_cookie_reset_invalid_bit"]
    pub fn dp_rx_cookie_reset_invalid_bit(ring_desc: *mut hal_ring_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_copy_desc_info_in_nbuf_cb"]
    pub fn dp_rx_copy_desc_info_in_nbuf_cb(soc: *mut dp_soc, ring_desc: *mut hal_ring_desc, nbuf: *mut sk_buff, reo_ring_num: u8, is_ctrl_refill: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_data_is_specific"]
    pub fn dp_rx_data_is_specific(hal_soc_hdl: *mut hal_soc_handle, rx_tlv_hdr: *mut u8, nbuf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_deliver_raw_passthru"]
    pub fn dp_rx_deliver_raw_passthru(soc: *mut dp_soc, vdev: *mut dp_vdev, txrx_peer: *mut dp_txrx_peer, nbuf: *mut sk_buff, rx_pkt_tlvs: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_alloc_dbg_info"]
    pub fn dp_rx_desc_alloc_dbg_info(rx_desc: *mut dp_rx_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_check_magic"]
    pub fn dp_rx_desc_check_magic(rx_desc: *mut dp_rx_desc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_dec_in_use_count"]
    pub fn dp_rx_desc_dec_in_use_count(rx_desc_pool: *mut rx_desc_pool, num_req: u32, num_alloc: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_dump"]
    pub fn dp_rx_desc_dump(rx_desc: *mut dp_rx_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_frag_free"]
    pub fn dp_rx_desc_frag_free(soc: *mut dp_soc, rx_desc_pool: *mut rx_desc_pool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_frag_prep"]
    pub fn dp_rx_desc_frag_prep(rx_desc: *mut dp_rx_desc, nbuf_frag_info_t: *mut dp_rx_nbuf_frag_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_free_dbg_info"]
    pub fn dp_rx_desc_free_dbg_info(rx_desc: *mut dp_rx_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_inc_in_use_count"]
    pub fn dp_rx_desc_inc_in_use_count(rx_desc_pool: *mut rx_desc_pool, count: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_paddr_sanity_check"]
    pub fn dp_rx_desc_paddr_sanity_check(rx_desc: *mut dp_rx_desc, ring_paddr: u64) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_prep"]
    pub fn dp_rx_desc_prep(rx_desc: *mut dp_rx_desc, nbuf_frag_info_t: *mut dp_rx_nbuf_frag_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_sw_cc_check"]
    pub fn dp_rx_desc_sw_cc_check(soc: *mut dp_soc, rx_buf_cookie: u32, r_rx_desc: *mut *mut dp_rx_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_update_dbg_info"]
    pub fn dp_rx_desc_update_dbg_info(rx_desc: *mut dp_rx_desc, func_name: *const u8, flag: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_enable_eol_data_check"]
    pub fn dp_rx_enable_eol_data_check(soc: *mut dp_soc) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_err_cce_drop"]
    pub fn dp_rx_err_cce_drop(soc: *mut dp_soc, vdev: *mut dp_vdev, nbuf: *mut sk_buff, rx_tlv_hdr: *mut u8, is_mld: bool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_err_process_passthru_msdu"]
    pub fn dp_rx_err_process_passthru_msdu(soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle, ring_desc: *mut hal_ring_desc, mpdu_desc_info: *mut hal_rx_mpdu_desc_info, num_bufs_reaped: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_err_send_pktlog"]
    pub fn dp_rx_err_send_pktlog(soc: *mut dp_soc, pdev: *mut dp_pdev, mpdu_desc_info: *mut hal_rx_mpdu_desc_info, nbuf: *mut sk_buff, status: u32, set_pktlen: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_frag_get_more_frag_bit"]
    pub fn dp_rx_frag_get_more_frag_bit(soc: *mut dp_soc, rx_desc_info: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_frag_get_mpdu_frag_number"]
    pub fn dp_rx_frag_get_mpdu_frag_number(soc: *mut dp_soc, rx_desc_info: *mut u8) -> u8;
    pub fn dp_rx_fst_update_cmem_params(soc: *mut dp_soc, num_entries: u16, cmem_ba_lo: u32, cmem_ba_hi: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_defrag_bm_id"]
    pub fn dp_rx_get_defrag_bm_id(soc: *mut dp_soc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_le32"]
    pub fn dp_rx_get_le32(p: *const u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_le32_split"]
    pub fn dp_rx_get_le32_split(b0: u8, b1: u8, b2: u8, b3: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_loop_pkt_limit"]
    pub fn dp_rx_get_loop_pkt_limit(soc: *mut dp_soc) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_mon_desc"]
    pub fn dp_rx_get_mon_desc(soc: *mut dp_soc, cookie: u32) -> *mut dp_rx_desc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_mon_desc_pool"]
    pub fn dp_rx_get_mon_desc_pool(soc: *mut dp_soc, mac_id: u8, pdev_id: u8) -> *mut rx_desc_pool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_num_buffers_required"]
    pub fn dp_rx_get_num_buffers_required(rx_desc_pool: *mut rx_desc_pool, rxdma_entries: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_peer_id_be"]
    pub fn dp_rx_get_peer_id_be(nbuf: *mut sk_buff) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_reo_qdesc_addr_be"]
    pub fn dp_rx_get_reo_qdesc_addr_be(hal_soc: *mut hal_soc_handle, dst_ring_desc: *mut u8, buf: *mut u8, txrx_peer: *mut dp_txrx_peer, tid: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_rx_bm_id"]
    pub fn dp_rx_get_rx_bm_id(soc: *mut dp_soc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_stats_arr_idx_from_link_id"]
    pub fn dp_rx_get_stats_arr_idx_from_link_id(nbuf: *mut sk_buff, txrx_peer: *mut dp_txrx_peer) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_get_txrx_peer_and_vdev"]
    pub fn dp_rx_get_txrx_peer_and_vdev(soc: *mut dp_soc, nbuf: *mut sk_buff, peer_id: u16, txrx_ref_handle: *mut *mut core::ffi::c_void, pkt_capture_offload: bool, vdev: *mut *mut dp_vdev, rx_pdev: *mut *mut dp_pdev, dsf: *mut u32, old_tid: *mut u32) -> *mut dp_txrx_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_handle_local_pkt_capture"]
    pub fn dp_rx_handle_local_pkt_capture(pdev: *mut dp_pdev, ppdu_info: *mut hal_rx_ppdu_info, nbuf: *mut sk_buff, mac_id: u8, tlv_status: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_handle_ppdu_stats"]
    pub fn dp_rx_handle_ppdu_stats(soc: *mut dp_soc, pdev: *mut dp_pdev, ppdu_info: *mut hal_rx_ppdu_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_intrabss_eapol_drop_check"]
    pub fn dp_rx_intrabss_eapol_drop_check(soc: *mut dp_soc, ta_txrx_peer: *mut dp_txrx_peer, rx_tlv_hdr: *mut u8, nbuf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_intrabss_wds_ext_ap_bridge_check"]
    pub fn dp_rx_intrabss_wds_ext_ap_bridge_check(ta_peer: *mut dp_txrx_peer, da_peer: *mut dp_txrx_peer, is_mcast_pkt: bool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_is_list_ready"]
    pub fn dp_rx_is_list_ready(nbuf_head: *mut sk_buff, vdev: *mut dp_vdev, txrx_peer: *mut dp_txrx_peer, peer_id: u16, vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_is_special_frame"]
    pub fn dp_rx_is_special_frame(nbuf: *mut sk_buff, frame_mask: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_is_sw_cookie_valid"]
    pub fn dp_rx_is_sw_cookie_valid(soc: *mut dp_soc, cookie: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mcast_echo_check"]
    pub fn dp_rx_mcast_echo_check(soc: *mut dp_soc, peer: *mut dp_txrx_peer, rx_tlv_hdr: *mut u8, nbuf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mcopy_process_ppdu_info"]
    pub fn dp_rx_mcopy_process_ppdu_info(pdev: *mut dp_pdev, ppdu_info: *mut hal_rx_ppdu_info, tlv_status: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_add_msdu_to_list"]
    pub fn dp_rx_mon_add_msdu_to_list(soc: *mut dp_soc, head_msdu: *mut *mut sk_buff, msdu: *mut sk_buff, last: *mut *mut sk_buff, rx_desc_tlv: *mut core::ffi::c_void, frag_len: u32, l2_hdr_offset: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_add_msdu_to_list_failure_handler"]
    pub fn dp_rx_mon_add_msdu_to_list_failure_handler(rx_tlv_hdr: *mut core::ffi::c_void, pdev: *mut dp_pdev, last: *mut *mut sk_buff, head_msdu: *mut *mut sk_buff, tail_msdu: *mut *mut sk_buff, func_name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_alloc_parent_buffer"]
    pub fn dp_rx_mon_alloc_parent_buffer(head_msdu: *mut *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buf_refill"]
    pub fn dp_rx_mon_buf_refill(int_ctx: *mut dp_intr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buffer_free"]
    pub fn dp_rx_mon_buffer_free(rx_desc: *mut dp_rx_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buffer_set_pktlen"]
    pub fn dp_rx_mon_buffer_set_pktlen(msdu: *mut sk_buff, size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buffer_unmap"]
    pub fn dp_rx_mon_buffer_unmap(soc: *mut dp_soc, rx_desc: *mut dp_rx_desc, size: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_enable"]
    pub fn dp_rx_mon_enable(soc: *mut dp_soc, msg_word: *mut u32, tlv_filter: *mut htt_rx_ring_tlv_filter);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_get_buffer_data"]
    pub fn dp_rx_mon_get_buffer_data(rx_desc: *mut dp_rx_desc) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_get_paddr_from_desc"]
    pub fn dp_rx_mon_get_paddr_from_desc(rx_desc: *mut dp_rx_desc) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_get_rx_pkt_tlv_size"]
    pub fn dp_rx_mon_get_rx_pkt_tlv_size(soc: *mut dp_soc) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_init_dbg_ppdu_stats"]
    pub fn dp_rx_mon_init_dbg_ppdu_stats(ppdu_info: *mut hal_rx_ppdu_info, rx_mon_stats: *mut cdp_pdev_mon_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_init_tail_msdu"]
    pub fn dp_rx_mon_init_tail_msdu(head_msdu: *mut *mut sk_buff, msdu: *mut sk_buff, last: *mut sk_buff, tail_msdu: *mut *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_parse_desc_buffer"]
    pub fn dp_rx_mon_parse_desc_buffer(dp_soc: *mut dp_soc, msdu_info: *mut hal_rx_msdu_desc_info, is_frag_p: *mut bool, total_frag_len_p: *mut u32, frag_len_p: *mut u32, l2_hdr_offset_p: *mut u16, rx_desc_tlv: *mut core::ffi::c_void, first_rx_desc_tlv: *mut *mut core::ffi::c_void, is_frag_non_raw_p: *mut bool, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_remove_raw_frame_fcs_len"]
    pub fn dp_rx_mon_remove_raw_frame_fcs_len(soc: *mut dp_soc, mon_pdev: *mut dp_mon_pdev, ppdu_info: *mut hal_rx_ppdu_info, head_msdu: *mut *mut sk_buff, tail_msdu: *mut *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_dbg_ppdu_stats"]
    pub fn dp_rx_mon_update_dbg_ppdu_stats(ppdu_info: *mut hal_rx_ppdu_info, rx_mon_stats: *mut cdp_pdev_mon_stats);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_pf_tag_to_buf_headroom"]
    pub fn dp_rx_mon_update_pf_tag_to_buf_headroom(soc: *mut dp_soc, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_protocol_flow_tag"]
    pub fn dp_rx_mon_update_protocol_flow_tag(soc: *mut dp_soc, dp_pdev: *mut dp_pdev, msdu: *mut sk_buff, rx_desc: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_update_user_ctrl_frame_stats"]
    pub fn dp_rx_mon_update_user_ctrl_frame_stats(pdev: *mut dp_pdev, ppdu_info: *mut hal_rx_ppdu_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_monitor_link_desc_return"]
    pub fn dp_rx_monitor_link_desc_return(pdev: *mut dp_pdev, p_last_buf_addr_info: *mut hal_buff_addrinfo, mac_id: u8, bm_action: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_free"]
    pub fn dp_rx_nbuf_free(nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_list_deliver"]
    pub fn dp_rx_nbuf_list_deliver(soc: *mut dp_soc, vdev: *mut dp_vdev, txrx_peer: *mut dp_txrx_peer, peer_id: u16, pkt_capture_offload: u8, deliver_list_head: *mut sk_buff, deliver_list_tail: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_set_link_id_from_tlv"]
    pub fn dp_rx_nbuf_set_link_id_from_tlv(soc: *mut dp_soc, tlv_hdr: *mut u8, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_unmap"]
    pub fn dp_rx_nbuf_unmap(soc: *mut dp_soc, rx_desc: *mut dp_rx_desc, reo_ring_num: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_unmap_pool"]
    pub fn dp_rx_nbuf_unmap_pool(soc: *mut dp_soc, rx_desc_pool: *mut rx_desc_pool, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_peer_metadata_peer_id_get"]
    pub fn dp_rx_peer_metadata_peer_id_get(soc: *mut dp_soc, peer_metadata: u32) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_peer_metadata_peer_id_get_be"]
    pub fn dp_rx_peer_metadata_peer_id_get_be(soc: *mut dp_soc, peer_metadata: u32) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_per_core_stats_update"]
    pub fn dp_rx_per_core_stats_update(soc: *mut dp_soc, ring_id: u8, bufs_reaped: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_pkt_tracepoints_enabled"]
    pub fn dp_rx_pkt_tracepoints_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_prefetch_hw_sw_nbuf_32_byte_desc"]
    pub fn dp_rx_prefetch_hw_sw_nbuf_32_byte_desc(soc: *mut dp_soc, hal_soc: *mut hal_soc_handle, num_entries: u32, hal_ring_hdl: *mut hal_ring_handle, last_prefetched_hw_desc: *mut *mut hal_ring_desc, last_prefetched_sw_desc: *mut *mut dp_rx_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_prefetch_nbuf_data_be"]
    pub fn dp_rx_prefetch_nbuf_data_be(nbuf: *mut sk_buff, next: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_process_mcopy_mode"]
    pub fn dp_rx_process_mcopy_mode(soc: *mut dp_soc, pdev: *mut dp_pdev, ppdu_info: *mut hal_rx_ppdu_info, tlv_status: u32, status_nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_put_le32"]
    pub fn dp_rx_put_le32(p: *mut u8, v: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_reap_loop_pkt_limit_hit"]
    pub fn dp_rx_reap_loop_pkt_limit_hit(soc: *mut dp_soc, num_reaped: i32, max_reap_limit: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_replenish_soc_get"]
    pub fn dp_rx_replenish_soc_get(soc: *mut dp_soc, chip_id: u8) -> *mut dp_soc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_reset_roaming_peer"]
    pub fn dp_rx_reset_roaming_peer(soc: *mut dp_soc, vdev_id: u8, peer_mac_addr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_ring_record_entry"]
    pub fn dp_rx_ring_record_entry(soc: *mut dp_soc, ring_num: u8, ring_desc: *mut hal_ring_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_rotl"]
    pub fn dp_rx_rotl(val: u32, bits: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_rotr"]
    pub fn dp_rx_rotr(val: u32, bits: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_schedule_refill_thread"]
    pub fn dp_rx_schedule_refill_thread(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_send_pktlog"]
    pub fn dp_rx_send_pktlog(soc: *mut dp_soc, pdev: *mut dp_pdev, nbuf: *mut sk_buff, status: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_hdr_pad"]
    pub fn dp_rx_set_hdr_pad(nbuf: *mut sk_buff, l3_padding: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_link_id_be"]
    pub fn dp_rx_set_link_id_be(soc: *mut dp_soc, nbuf: *mut sk_buff, peer_mdata: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_mpdu_seq_number_be"]
    pub fn dp_rx_set_mpdu_seq_number_be(nbuf: *mut sk_buff, rx_tlv_hdr: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_nbuf_band"]
    pub fn dp_rx_set_nbuf_band(nbuf: *mut sk_buff, txrx_peer: *mut dp_txrx_peer, link_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_set_reo_ctx_mapping_lock_required"]
    pub fn dp_rx_set_reo_ctx_mapping_lock_required(soc: *mut dp_soc, lock_required: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_srng_access_end"]
    pub fn dp_rx_srng_access_end(int_ctx: *mut dp_intr, soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_srng_access_start"]
    pub fn dp_rx_srng_access_start(int_ctx: *mut dp_intr, soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_update_flow_tag"]
    pub fn dp_rx_update_flow_tag(soc: *mut dp_soc, vdev: *mut dp_vdev, nbuf: *mut sk_buff, rx_tlv_hdr: *mut u8, update_stats: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_update_protocol_tag"]
    pub fn dp_rx_update_protocol_tag(soc: *mut dp_soc, vdev: *mut dp_vdev, nbuf: *mut sk_buff, rx_tlv_hdr: *mut u8, ring_index: u16, is_reo_exception: bool, is_update_stats: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_err_copy_desc_info_in_nbuf"]
    pub fn dp_rx_wbm_err_copy_desc_info_in_nbuf(soc: *mut dp_soc, ring_desc: *mut hal_ring_desc, nbuf: *mut sk_buff, pool_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_err_msdu_continuation_get"]
    pub fn dp_rx_wbm_err_msdu_continuation_get(soc: *mut dp_soc, ring_desc: *mut hal_ring_desc, nbuf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_sg_list_deinit"]
    pub fn dp_rx_wbm_sg_list_deinit(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_sg_list_reset"]
    pub fn dp_rx_wbm_sg_list_reset(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wds_srcport_learn"]
    pub fn dp_rx_wds_srcport_learn(soc: *mut dp_soc, rx_tlv_hdr: *mut u8, txrx_peer: *mut dp_txrx_peer, nbuf: *mut sk_buff, msdu_metadata: hal_rx_msdu_metadata);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_xswap"]
    pub fn dp_rx_xswap(val: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rxdma_get_mon_buf_ring"]
    pub fn dp_rxdma_get_mon_buf_ring(pdev: *mut dp_pdev, mac_for_pdev: u8) -> *mut dp_srng;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_rxdma_get_mon_dst_ring"]
    pub fn dp_rxdma_get_mon_dst_ring(pdev: *mut dp_pdev, mac_for_pdev: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_sawf_tag_valid_get"]
    pub fn dp_sawf_tag_valid_get(nbuf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_send_completion_to_pkt_capture"]
    pub fn dp_send_completion_to_pkt_capture(soc: *mut dp_soc, desc: *mut dp_tx_desc_s, ts: *mut hal_tx_completion_status);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_set_max_page_size"]
    pub fn dp_set_max_page_size(pages: *mut qdf_mem_multi_page_t, max_alloc_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_set_peer_isolation"]
    pub fn dp_set_peer_isolation(txrx_peer: *mut dp_txrx_peer, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_set_rtpm_tput_policy_requirement"]
    pub fn dp_set_rtpm_tput_policy_requirement(soc_hdl: *mut cdp_soc_t, is_high_tput: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_set_rx_queue"]
    pub fn dp_set_rx_queue(nbuf: *mut sk_buff, queue_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_skip_msi_cfg"]
    pub fn dp_skip_msi_cfg(soc: *mut dp_soc, ring_type: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_get_con_mode"]
    pub fn dp_soc_get_con_mode(soc: *mut dp_soc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_get_mon_mask_for_interrupt_mode"]
    pub fn dp_soc_get_mon_mask_for_interrupt_mode(soc: *mut dp_soc, intr_ctx_num: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_get_num_soc_be"]
    pub fn dp_soc_get_num_soc_be(soc: *mut dp_soc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_iterate_peer"]
    pub fn dp_soc_iterate_peer(soc: *mut dp_soc, func: Option<unsafe extern "C" fn(*mut dp_soc, *mut dp_peer, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, mod_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_mlo_fill_params"]
    pub fn dp_soc_mlo_fill_params(soc: *mut dp_soc, params: *mut cdp_soc_attach_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_peer_unmap_track_cookie_init"]
    pub fn dp_soc_peer_unmap_track_cookie_init(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_reset_dpdk_intr_mask"]
    pub fn dp_soc_reset_dpdk_intr_mask(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_sawf_deinit"]
    pub fn dp_soc_sawf_deinit(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_sawf_init"]
    pub fn dp_soc_sawf_init(soc: *mut dp_soc);
    pub fn dp_soc_swlm_attach(soc: *mut dp_soc) -> u32;
    pub fn dp_soc_swlm_detach(soc: *mut dp_soc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_to_cdp_soc"]
    pub fn dp_soc_to_cdp_soc(psoc: *mut dp_soc) -> *mut cdp_soc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_to_cdp_soc_t"]
    pub fn dp_soc_to_cdp_soc_t(psoc: *mut dp_soc) -> *mut cdp_soc_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_umac_reset_deinit"]
    pub fn dp_soc_umac_reset_deinit(txrx_soc: *mut cdp_soc_t, recovery_type: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_umac_reset_init"]
    pub fn dp_soc_umac_reset_init(txrx_soc: *mut cdp_soc_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_access_end"]
    pub fn dp_srng_access_end(int_ctx: *mut dp_intr, dp_soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_access_start"]
    pub fn dp_srng_access_start(int_ctx: *mut dp_intr, dp_soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_configure_nf_interrupt_thresholds"]
    pub fn dp_srng_configure_nf_interrupt_thresholds(soc: *mut dp_soc, ring_params: *mut hal_srng_params, ring_type: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_dst_get_next"]
    pub fn dp_srng_dst_get_next(dp_soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_dst_inv_cached_descs"]
    pub fn dp_srng_dst_inv_cached_descs(dp_soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle, num_entries: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_dst_prefetch_32_byte_desc"]
    pub fn dp_srng_dst_prefetch_32_byte_desc(hal_soc: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, num_entries: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_find_ring_in_mask"]
    pub fn dp_srng_find_ring_in_mask(ring_num: i32, grp_mask: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_get_cpu"]
    pub fn dp_srng_get_cpu() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_get_near_full_irq_mask"]
    pub fn dp_srng_get_near_full_irq_mask(soc: *mut dp_soc, ring_type: u32, ring_num: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_msi2_setup"]
    pub fn dp_srng_msi2_setup(soc: *mut dp_soc, ring_params: *mut hal_srng_params, ring_type: i32, ring_num: i32, nf_msi_grp_num: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_set_msi2_ring_params"]
    pub fn dp_srng_set_msi2_ring_params(soc: *mut dp_soc, ring_params: *mut hal_srng_params, msi2_addr: u64, msi2_data: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_tx_comp_ring_desc_mark_invalid"]
    pub fn dp_srng_tx_comp_ring_desc_mark_invalid(soc: *mut dp_soc, srng: *mut dp_srng);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_stats_tso_segment_histogram_update"]
    pub fn dp_stats_tso_segment_histogram_update(pdev: *mut dp_pdev, _p_cntrs: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_swlm_query_policy"]
    pub fn dp_swlm_query_policy(soc: *mut dp_soc, ring_type: i32, query_data: swlm_data) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_swlm_tcl_pre_check"]
    pub fn dp_swlm_tcl_pre_check(soc: *mut dp_soc, tcl_data: *mut dp_swlm_tcl_data) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_swlm_tcl_reset_session_data"]
    pub fn dp_swlm_tcl_reset_session_data(soc: *mut dp_soc, ring_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tgt_txrx_peer_get_ref_by_id"]
    pub fn dp_tgt_txrx_peer_get_ref_by_id(soc: *mut dp_soc, peer_id: u16, handle: *mut *mut core::ffi::c_void, mod_id: u32) -> *mut dp_txrx_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_trigger_recovery"]
    pub fn dp_trigger_recovery(soc: *mut dp_soc, reason: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_num_seg_alloc"]
    pub fn dp_tso_num_seg_alloc(soc: *mut dp_soc, pool_id: u8) -> *mut qdf_tso_num_seg_elem_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_num_seg_free"]
    pub fn dp_tso_num_seg_free(soc: *mut dp_soc, pool_id: u8, tso_num_seg: *mut qdf_tso_num_seg_elem_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_packet_update"]
    pub fn dp_tso_packet_update(pdev: *mut dp_pdev, stats_idx: u32, msdu: *mut sk_buff, num_segs: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tso_segment_stats_update"]
    pub fn dp_tso_segment_stats_update(pdev: *mut dp_pdev, stats_seg: *mut qdf_tso_seg_elem_t, stats_idx: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_check_if_more_desc_available"]
    pub fn dp_tx_check_if_more_desc_available(num_processed: u32, quota: u32, hal_ring_hdl: *mut hal_ring_handle, hal_soc: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_comp_adjust_peer_id_be"]
    pub fn dp_tx_comp_adjust_peer_id_be(soc: *mut dp_soc, peer_id: u16) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_comp_get_peer_id_be"]
    pub fn dp_tx_comp_get_peer_id_be(soc: *mut dp_soc, tx_comp_hal_desc: *mut core::ffi::c_void) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_comp_process_tx_status_n_desc_wrapper"]
    pub fn dp_tx_comp_process_tx_status_n_desc_wrapper(soc: *mut dp_soc, vdev: *mut dp_vdev, tx_desc: *mut dp_tx_desc_s, ts: *mut hal_tx_completion_status, txrx_peer: *mut dp_txrx_peer, ring_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_check_corruption"]
    pub fn dp_tx_desc_check_corruption(tx_desc: *mut dp_tx_desc_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_clear"]
    pub fn dp_tx_desc_clear(tx_desc: *mut dp_tx_desc_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_find"]
    pub fn dp_tx_desc_find(soc: *mut dp_soc, pool_id: u8, page_id: u16, offset: u16, spcl_pool: bool) -> *mut dp_tx_desc_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_free_list"]
    pub fn dp_tx_desc_free_list(pool: *mut dp_tx_desc_pool_s, head_desc: *mut dp_tx_desc_s, tail_desc: *mut dp_tx_desc_s, fast_desc_count: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_set_ktimestamp"]
    pub fn dp_tx_desc_set_ktimestamp(vdev: *mut dp_vdev, tx_desc: *mut dp_tx_desc_s) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_set_magic"]
    pub fn dp_tx_desc_set_magic(tx_desc: *mut dp_tx_desc_s, magic_pattern: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_thresh_reached"]
    pub fn dp_tx_desc_thresh_reached(soc_hdl: *mut cdp_soc_t, vdev_id: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_update_bcast_flag"]
    pub fn dp_tx_desc_update_bcast_flag(soc: *mut dp_soc, desc: *mut dp_tx_desc_s, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_update_fast_comp_flag"]
    pub fn dp_tx_desc_update_fast_comp_flag(soc: *mut dp_soc, desc: *mut dp_tx_desc_s, allow_fast_comp: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_dump_tx_desc"]
    pub fn dp_tx_dump_tx_desc(tx_desc: *mut dp_tx_desc_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_exception_limit_check"]
    pub fn dp_tx_exception_limit_check(vdev: *mut dp_vdev, xmit_type: u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_ext_desc_alloc"]
    pub fn dp_tx_ext_desc_alloc(soc: *mut dp_soc, desc_pool_id: u8) -> *mut dp_tx_ext_desc_elem_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_ext_desc_free"]
    pub fn dp_tx_ext_desc_free(soc: *mut dp_soc, elem: *mut dp_tx_ext_desc_elem_s, desc_pool_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_fast_send_be"]
    pub fn dp_tx_fast_send_be(soc: *mut cdp_soc_t, vdev_id: u8, nbuf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_flow_pool_member_clean"]
    pub fn dp_tx_flow_pool_member_clean(pool: *mut dp_tx_desc_pool_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_get_hal_ring_hdl"]
    pub fn dp_tx_get_hal_ring_hdl(soc: *mut dp_soc, ring_id: u8) -> *mut hal_ring_handle;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_get_pkt_len"]
    pub fn dp_tx_get_pkt_len(tx_desc: *mut dp_tx_desc_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_get_queue"]
    pub fn dp_tx_get_queue(vdev: *mut dp_vdev, nbuf: *mut sk_buff, queue: *mut dp_tx_queue);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hal_ring_access_end"]
    pub fn dp_tx_hal_ring_access_end(soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hal_ring_access_end_reap"]
    pub fn dp_tx_hal_ring_access_end_reap(soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hal_ring_access_start"]
    pub fn dp_tx_hal_ring_access_start(soc: *mut dp_soc, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hw_desc_update_evt"]
    pub fn dp_tx_hw_desc_update_evt(hal_tx_desc_cached: *mut u8, hal_ring_hdl: *mut hal_ring_handle, soc: *mut dp_soc, ring_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_hw_to_qdf"]
    pub fn dp_tx_hw_to_qdf(status: u16) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_is_desc_id_valid"]
    pub fn dp_tx_is_desc_id_valid(soc: *mut dp_soc, tx_desc_id: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_limit_check"]
    pub fn dp_tx_limit_check(vdev: *mut dp_vdev, nbuf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_me_exit"]
    pub fn dp_tx_me_exit(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_me_free_buf"]
    pub fn dp_tx_me_free_buf(pdev: *mut dp_pdev, buf: *mut dp_tx_me_buf_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_mec_handler"]
    pub fn dp_tx_mec_handler(vdev: *mut dp_vdev, status: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_mon_buf_refill"]
    pub fn dp_tx_mon_buf_refill(int_ctx: *mut dp_intr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_mon_process"]
    pub fn dp_tx_mon_process(soc: *mut dp_soc, int_ctx: *mut dp_intr, mac_id: u32, quota: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_dev_kfree_list"]
    pub fn dp_tx_nbuf_dev_kfree_list(nbuf_queue_head: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_dev_queue_free"]
    pub fn dp_tx_nbuf_dev_queue_free(nbuf_queue_head: *mut sk_buff_head, desc: *mut dp_tx_desc_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_dev_queue_free_no_flag"]
    pub fn dp_tx_nbuf_dev_queue_free_no_flag(nbuf_queue_head: *mut sk_buff_head, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_nbuf_queue_head_init"]
    pub fn dp_tx_nbuf_queue_head_init(nbuf_queue_head: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_outstanding_dec"]
    pub fn dp_tx_outstanding_dec(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_outstanding_inc"]
    pub fn dp_tx_outstanding_inc(pdev: *mut dp_pdev);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_outstanding_sub"]
    pub fn dp_tx_outstanding_sub(pdev: *mut dp_pdev, count: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_pdev_init"]
    pub fn dp_tx_pdev_init(pdev: *mut dp_pdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_pkt_tracepoints_enabled"]
    pub fn dp_tx_pkt_tracepoints_enabled() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_prefetch_hw_sw_nbuf_desc"]
    pub fn dp_tx_prefetch_hw_sw_nbuf_desc(soc: *mut dp_soc, hal_soc: *mut hal_soc_handle, num_avail_for_reap: u32, hal_ring_hdl: *mut hal_ring_handle, last_prefetched_hw_desc: *mut *mut core::ffi::c_void, last_prefetched_sw_desc: *mut *mut dp_tx_desc_s, last_hw_desc: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_send_passthru"]
    pub fn dp_tx_send_passthru(soc_hdl: *mut cdp_soc_t, vdev_id: u8, nbuf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_send_pktlog"]
    pub fn dp_tx_send_pktlog(soc: *mut dp_soc, pdev: *mut dp_pdev, tx_desc: *mut dp_tx_desc_s, nbuf: *mut sk_buff, status: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_set_nbuf_band"]
    pub fn dp_tx_set_nbuf_band(nbuf: *mut sk_buff, txrx_peer: *mut dp_txrx_peer, link_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_spcl_desc_alloc"]
    pub fn dp_tx_spcl_desc_alloc(soc: *mut dp_soc, desc_pool_id: u8) -> *mut dp_tx_desc_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_spcl_desc_free"]
    pub fn dp_tx_spcl_desc_free(soc: *mut dp_soc, tx_desc: *mut dp_tx_desc_s, desc_pool_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_tso_desc_alloc"]
    pub fn dp_tx_tso_desc_alloc(soc: *mut dp_soc, pool_id: u8) -> *mut qdf_tso_seg_elem_t;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_tso_desc_free"]
    pub fn dp_tx_tso_desc_free(soc: *mut dp_soc, pool_id: u8, tso_seg: *mut qdf_tso_seg_elem_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_txrx_clear_tso_stats"]
    pub fn dp_txrx_clear_tso_stats(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_txrx_peer_get_ref_by_id"]
    pub fn dp_txrx_peer_get_ref_by_id(soc: *mut dp_soc, peer_id: u16, handle: *mut *mut core::ffi::c_void, mod_id: u32) -> *mut dp_txrx_peer;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_umac_reset_stats_print"]
    pub fn dp_umac_reset_stats_print(soc: *mut dp_soc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_umac_reset_trigger_pre_reset_notify_cb"]
    pub fn dp_umac_reset_trigger_pre_reset_notify_cb(soc: *mut dp_soc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_update_fw_rsn_cnt"]
    pub fn dp_update_fw_rsn_cnt(soc: *mut dp_soc, ring_id: u8, tx_status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_update_tqm_rsn_cnt"]
    pub fn dp_update_tqm_rsn_cnt(soc: *mut dp_soc, ring_id: u8, reason: u8, buffer_src: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_update_wbm_rsm_stats"]
    pub fn dp_update_wbm_rsm_stats(soc: *mut dp_soc, ring_id: u8, buffer_src: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_get_ref"]
    pub fn dp_vdev_get_ref(soc: *mut dp_soc, vdev: *mut dp_vdev, mod_id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_get_ref_by_id"]
    pub fn dp_vdev_get_ref_by_id(soc: *mut dp_soc, vdev_id: u8, mod_id: u32) -> *mut dp_vdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_is_passthru_mode"]
    pub fn dp_vdev_is_passthru_mode(soc: *mut dp_soc, peer_metadata: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_iterate_peer"]
    pub fn dp_vdev_iterate_peer(vdev: *mut dp_vdev, func: Option<unsafe extern "C" fn(*mut dp_soc, *mut dp_peer, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, mod_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_iterate_peer_lock_safe"]
    pub fn dp_vdev_iterate_peer_lock_safe(vdev: *mut dp_vdev, func: Option<unsafe extern "C" fn(*mut dp_soc, *mut dp_peer, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, mod_id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_peer_stats_update_protocol_cnt_tx"]
    pub fn dp_vdev_peer_stats_update_protocol_cnt_tx(vdev_hdl: *mut dp_vdev, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_dp_wds_ext_peer_init"]
    pub fn dp_wds_ext_peer_init(txrx_peer: *mut dp_txrx_peer);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_extract_mgmt_rx_mlo_link_removal_tlv_count"]
    pub fn extract_mgmt_rx_mlo_link_removal_tlv_count(num_link_removal_tlvs: i32, hdr: *mut mgmt_rx_event_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_get_wmi_unified_hdl_from_pdev"]
    pub fn get_wmi_unified_hdl_from_pdev(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_get_wmi_unified_hdl_from_psoc"]
    pub fn get_wmi_unified_hdl_from_psoc(psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_cmem_write"]
    pub fn hal_cmem_write(hal_soc_hdl: *mut hal_soc_handle, offset: u32, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_compute_reo_remap_ix0"]
    pub fn hal_compute_reo_remap_ix0(hal_soc_hdl: *mut hal_soc_handle, remap0: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_compute_reo_remap_ix2_ix3"]
    pub fn hal_compute_reo_remap_ix2_ix3(hal_soc_hdl: *mut hal_soc_handle, ring: *mut u32, num_rings: u32, remap1: *mut u32, remap2: *mut u32);
    pub fn hal_cookie_conversion_reg_cfg_be(hal_soc_hdl: *mut hal_soc_handle, cc_cfg: *mut hal_hw_cc_config);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_dmac_cmn_src_rxbuf_ring_get"]
    pub fn hal_dmac_cmn_src_rxbuf_ring_get(hal_soc_hdl: *mut hal_soc_handle) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_dump_comp_desc"]
    pub fn hal_dump_comp_desc(hw_desc: *mut core::ffi::c_void);
    pub fn hal_dump_reg_write_srng_stats(hal_soc_hdl: *mut hal_soc_handle);
    pub fn hal_dump_reg_write_stats(hal_soc_hdl: *mut hal_soc_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_ba_aging_timeout"]
    pub fn hal_get_ba_aging_timeout(hal_soc_hdl: *mut hal_soc_handle, ac: u8, value: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_first_wow_wakeup_packet"]
    pub fn hal_get_first_wow_wakeup_packet(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_hw_hptp"]
    pub fn hal_get_hw_hptp(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, headp: *mut u32, tailp: *mut u32, ring_type: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_idle_link_bm_id"]
    pub fn hal_get_idle_link_bm_id(hal_soc_hdl: *mut hal_soc_handle, chip_id: u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_link_desc_align"]
    pub fn hal_get_link_desc_align(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_link_desc_size"]
    pub fn hal_get_link_desc_size(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_reo_qdesc_align"]
    pub fn hal_get_reo_qdesc_align(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_reo_qdesc_size"]
    pub fn hal_get_reo_qdesc_size(hal_soc_hdl: *mut hal_soc_handle, ba_window_size: u32, tid: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_ring_usage"]
    pub fn hal_get_ring_usage(hal_ring_hdl: *mut hal_ring_handle, ring_type: u32, headp: *mut u32, tailp: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_rx_max_ba_window"]
    pub fn hal_get_rx_max_ba_window(hal_soc_hdl: *mut hal_soc_handle, tid: i32) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_rx_status_done"]
    pub fn hal_get_rx_status_done(rx_tlv: *mut u8) -> u32;
    pub fn hal_get_srng_params(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, ring_params: *mut hal_srng_params);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_sw_hptp"]
    pub fn hal_get_sw_hptp(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle, tailp: *mut u32, headp: *mut u32);
    pub fn hal_get_target_type(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_tqm_offset"]
    pub fn hal_get_tqm_offset(hal_soc_hdl: *mut hal_soc_handle, value: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_tsf2_offset"]
    pub fn hal_get_tsf2_offset(hal_soc_hdl: *mut hal_soc_handle, mac_id: u8, value: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_get_wbm_internal_error"]
    pub fn hal_get_wbm_internal_error(hal_soc_hdl: *mut hal_soc_handle, hal_desc: *mut core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_idle_list_num_scatter_bufs"]
    pub fn hal_idle_list_num_scatter_bufs(hal_soc_hdl: *mut hal_soc_handle, total_mem: u32, scatter_buf_size: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_idle_list_scatter_buf_size"]
    pub fn hal_idle_list_scatter_buf_size(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_idle_scatter_buf_num_entries"]
    pub fn hal_idle_scatter_buf_num_entries(hal_soc_hdl: *mut hal_soc_handle, scatter_buf_size: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_num_mpdu_links_per_queue_desc"]
    pub fn hal_num_mpdu_links_per_queue_desc(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_num_mpdus_per_link_desc"]
    pub fn hal_num_mpdus_per_link_desc(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_num_msdus_per_link_desc"]
    pub fn hal_num_msdus_per_link_desc(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_enable_pn_in_dest"]
    pub fn hal_reo_enable_pn_in_dest(hal_soc_hdl: *mut hal_soc_handle) -> u8;
    pub fn hal_reo_init_cmd_ring(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_qdesc_setup"]
    pub fn hal_reo_qdesc_setup(hal_soc_hdl: *mut hal_soc_handle, tid: i32, ba_window_size: u32, start_seq: u32, hw_qdesc_vaddr: *mut core::ffi::c_void, hw_qdesc_paddr: u64, pn_type: i32, vdev_stats_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_send_cmd"]
    pub fn hal_reo_send_cmd(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, cmd: u32, cmd_params: *mut hal_reo_cmd_params) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_set_err_dst_remap"]
    pub fn hal_reo_set_err_dst_remap(hal_soc_hdl: *mut hal_soc_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_setup"]
    pub fn hal_reo_setup(hal_soc_hdl: *mut hal_soc_handle, reoparams: *mut core::ffi::c_void, qref_reset: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_cache_clear"]
    pub fn hal_reo_shared_qaddr_cache_clear(hal_soc_hdl: *mut hal_soc_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_is_enable"]
    pub fn hal_reo_shared_qaddr_is_enable(hal_soc_hdl: *mut hal_soc_handle) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_setup"]
    pub fn hal_reo_shared_qaddr_setup(hal_soc_hdl: *mut hal_soc_handle, reo_qref: *mut reo_queue_ref_table) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_write"]
    pub fn hal_reo_shared_qaddr_write(hal_soc_hdl: *mut hal_soc_handle, peer_id: u16, tid: i32, hw_qdesc_paddr: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_status_update"]
    pub fn hal_reo_status_update(hal_soc_hdl: *mut hal_soc_handle, reo_desc: *mut hal_ring_desc, st_handle: *mut core::ffi::c_void, tlv: u32, num_ref: *mut i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_attn_msdu_done_get"]
    pub fn hal_rx_attn_msdu_done_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_buf_cookie_rbm_get"]
    pub fn hal_rx_buf_cookie_rbm_get(hal_soc_hdl: *mut hal_soc_handle, buf_addr_info: *mut u32, buf_info: *mut hal_buf_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_buffer_addr_info_get_paddr"]
    pub fn hal_rx_buffer_addr_info_get_paddr(buf_addr_info: *mut core::ffi::c_void, buf_info: *mut hal_buf_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_clear_next_msdu_link_desc_buf_addr_info"]
    pub fn hal_rx_clear_next_msdu_link_desc_buf_addr_info(link_desc_va: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_desc_get_80211_hdr"]
    pub fn hal_rx_desc_get_80211_hdr(hal_soc_hdl: *mut hal_soc_handle, hw_desc_addr: *mut core::ffi::c_void) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_desc_is_first_msdu"]
    pub fn hal_rx_desc_is_first_msdu(hal_soc_hdl: *mut hal_soc_handle, hw_desc_addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_dump_pkt_tlvs"]
    pub fn hal_rx_dump_pkt_tlvs(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, dbg_level: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_en_mcast_fp_data_filter"]
    pub fn hal_rx_en_mcast_fp_data_filter(hal_soc_hdl: *mut hal_soc_handle) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_encryption_info_valid"]
    pub fn hal_rx_encryption_info_valid(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_err_status_get"]
    pub fn hal_rx_err_status_get(hal_soc_hdl: *mut hal_soc_handle, rx_desc: *mut hal_ring_desc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_frame_ctrl_field"]
    pub fn hal_rx_get_frame_ctrl_field(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_l3_pad_bytes_be"]
    pub fn hal_rx_get_l3_pad_bytes_be(nbuf: *mut sk_buff, rx_tlv_hdr: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_frame_control_valid"]
    pub fn hal_rx_get_mpdu_frame_control_valid(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_mac_ad4_valid"]
    pub fn hal_rx_get_mpdu_mac_ad4_valid(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_mac_ad4_valid_be"]
    pub fn hal_rx_get_mpdu_mac_ad4_valid_be(buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_mpdu_sequence_control_valid"]
    pub fn hal_rx_get_mpdu_sequence_control_valid(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_next_msdu_link_desc_buf_addr_info"]
    pub fn hal_rx_get_next_msdu_link_desc_buf_addr_info(link_desc_va: *mut core::ffi::c_void, next_addr_info: *mut buffer_addr_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_phy_ppdu_id_size"]
    pub fn hal_rx_get_phy_ppdu_id_size(hal_soc_hdl: *mut hal_soc_handle) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_reo_desc_va"]
    pub fn hal_rx_get_reo_desc_va(reo_desc: *mut core::ffi::c_void) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_reo_error_code"]
    pub fn hal_rx_get_reo_error_code(hal_soc_hdl: *mut hal_soc_handle, rx_desc: *mut hal_ring_desc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_rx_sequence"]
    pub fn hal_rx_get_rx_sequence(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_tlv_size"]
    pub fn hal_rx_get_tlv_size(hal_soc_hdl: *mut hal_soc_handle, rx_pkt_tlv_size: *mut u16, rx_mon_pkt_tlv_size: *mut u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_hw_desc_get_ppduid_get"]
    pub fn hal_rx_hw_desc_get_ppduid_get(hal_soc_hdl: *mut hal_soc_handle, rx_tlv_hdr: *mut core::ffi::c_void, rxdma_dst_ring_desc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_is_buf_addr_info_valid"]
    pub fn hal_rx_is_buf_addr_info_valid(buf_addr_info: *mut buffer_addr_info) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_is_unicast"]
    pub fn hal_rx_is_unicast(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mon_hw_desc_get_mpdu_status"]
    pub fn hal_rx_mon_hw_desc_get_mpdu_status(hal_soc_hdl: *mut hal_soc_handle, hw_desc_addr: *mut core::ffi::c_void, rs: *mut mon_rx_status);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mon_msdu_link_desc_set"]
    pub fn hal_rx_mon_msdu_link_desc_set(hal_soc_hdl: *mut hal_soc_handle, src_srng_desc: *mut core::ffi::c_void, buf_addr_info: *mut hal_buff_addrinfo);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mon_next_link_desc_get"]
    pub fn hal_rx_mon_next_link_desc_get(hal_soc_hdl: *mut hal_soc_handle, rx_msdu_link_desc: *mut core::ffi::c_void, buf_info: *mut hal_buf_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_desc_info_get"]
    pub fn hal_rx_mpdu_desc_info_get(hal_soc_hdl: *mut hal_soc_handle, desc_addr: *mut core::ffi::c_void, mpdu_desc_info: *mut hal_rx_mpdu_desc_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_addr1"]
    pub fn hal_rx_mpdu_get_addr1(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_addr2"]
    pub fn hal_rx_mpdu_get_addr2(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_addr3"]
    pub fn hal_rx_mpdu_get_addr3(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, mac_addr: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_fr_ds"]
    pub fn hal_rx_mpdu_get_fr_ds(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_get_to_ds"]
    pub fn hal_rx_mpdu_get_to_ds(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_info_ampdu_flag_get"]
    pub fn hal_rx_mpdu_info_ampdu_flag_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_start_offset_get"]
    pub fn hal_rx_mpdu_start_offset_get(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_start_tid_get"]
    pub fn hal_rx_mpdu_start_tid_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_mpdu_start_tlv_tag_valid"]
    pub fn hal_rx_mpdu_start_tlv_tag_valid(hal_soc_hdl: *mut hal_soc_handle, rx_tlv_hdr: *mut core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_cce_metadata_get"]
    pub fn hal_rx_msdu_cce_metadata_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_da_is_mcbc_get"]
    pub fn hal_rx_msdu_end_da_is_mcbc_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_da_is_valid_get"]
    pub fn hal_rx_msdu_end_da_is_valid_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_first_msdu_get"]
    pub fn hal_rx_msdu_end_first_msdu_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_is_tkip_mic_err"]
    pub fn hal_rx_msdu_end_is_tkip_mic_err(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_l3_hdr_padding_get"]
    pub fn hal_rx_msdu_end_l3_hdr_padding_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_l3_hdr_padding_set"]
    pub fn hal_rx_msdu_end_l3_hdr_padding_set(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, l3_hdr_pad: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_last_msdu_get"]
    pub fn hal_rx_msdu_end_last_msdu_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_offset_get"]
    pub fn hal_rx_msdu_end_offset_get(hal_soc_hdl: *mut hal_soc_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_sa_idx_get"]
    pub fn hal_rx_msdu_end_sa_idx_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_end_sa_is_valid_get"]
    pub fn hal_rx_msdu_end_sa_is_valid_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_is_wlan_mcast"]
    pub fn hal_rx_msdu_is_wlan_mcast(hal_soc_hdl: *mut hal_soc_handle, nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_link_desc_set"]
    pub fn hal_rx_msdu_link_desc_set(hal_soc_hdl: *mut hal_soc_handle, src_srng_desc: *mut core::ffi::c_void, buf_addr_info: *mut hal_buff_addrinfo, bm_action: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_list_get"]
    pub fn hal_rx_msdu_list_get(hal_soc_hdl: *mut hal_soc_handle, msdu_link_desc: *mut core::ffi::c_void, msdu_list: *mut hal_rx_msdu_list, num_msdus: *mut u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_metadata_get"]
    pub fn hal_rx_msdu_metadata_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, msdu_md: *mut hal_rx_msdu_metadata);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_packet_metadata_get_generic_be"]
    pub fn hal_rx_msdu_packet_metadata_get_generic_be(buf: *mut u8, pkt_msdu_metadata: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_start_msdu_len_get"]
    pub fn hal_rx_msdu_start_msdu_len_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_start_nss_get"]
    pub fn hal_rx_msdu_start_nss_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_start_reception_type_get"]
    pub fn hal_rx_msdu_start_reception_type_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_msdu_stats_tlv_resolve"]
    pub fn hal_rx_msdu_stats_tlv_resolve(hal_soc_hdl: *mut hal_soc_handle, first_msdu_tlv: *mut u8, last_msdu_tlv: *mut u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_pkt_hdr_get"]
    pub fn hal_rx_pkt_hdr_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_print_pn"]
    pub fn hal_rx_print_pn(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_priv_info_get_from_tlv"]
    pub fn hal_rx_priv_info_get_from_tlv(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, wbm_er_info: *mut u8, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_priv_info_set_in_tlv"]
    pub fn hal_rx_priv_info_set_in_tlv(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, priv_data: *mut u8, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_buf_paddr_get"]
    pub fn hal_rx_reo_buf_paddr_get(hal_soc_hdl: *mut hal_soc_handle, rx_desc: *mut hal_ring_desc, buf_info: *mut hal_buf_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_buf_type_get"]
    pub fn hal_rx_reo_buf_type_get(hal_soc_hdl: *mut hal_soc_handle, rx_desc: *mut hal_ring_desc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_buf_paddr_get"]
    pub fn hal_rx_reo_ent_buf_paddr_get(hal_soc_hdl: *mut hal_soc_handle, rx_desc: *mut hal_rxdma_desc, buf_info: *mut hal_buf_info, msdu_cnt: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_get_src_link_id"]
    pub fn hal_rx_reo_ent_get_src_link_id(hal_soc_hdl: *mut hal_soc_handle, rx_desc: *mut hal_rxdma_desc, src_link_id: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_rxdma_error_code_get"]
    pub fn hal_rx_reo_ent_rxdma_error_code_get(reo_ent_desc: *mut hal_rxdma_desc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_ent_rxdma_push_reason_get"]
    pub fn hal_rx_reo_ent_rxdma_push_reason_get(reo_ent_desc: *mut hal_rxdma_desc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_is_2k_jump"]
    pub fn hal_rx_reo_is_2k_jump(error_code: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_is_bar_oor_2k_jump"]
    pub fn hal_rx_reo_is_bar_oor_2k_jump(error_code: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_is_oor_error"]
    pub fn hal_rx_reo_is_oor_error(error_code: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_reo_prev_pn_get"]
    pub fn hal_rx_reo_prev_pn_get(hal_soc_hdl: *mut hal_soc_handle, ring_desc: *mut hal_ring_desc, prev_pn: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_ret_buf_manager_get"]
    pub fn hal_rx_ret_buf_manager_get(hal_soc_hdl: *mut hal_soc_handle, ring_desc: *mut hal_ring_desc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_status_get_next_tlv"]
    pub fn hal_rx_status_get_next_tlv(rx_tlv: *mut u8, is_tlv_hdr_64_bit: bool) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_status_get_tlv_info"]
    pub fn hal_rx_status_get_tlv_info(rx_tlv_hdr: *mut core::ffi::c_void, ppdu_info: *mut core::ffi::c_void, hal_soc_hdl: *mut hal_soc_handle, nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_sw_mon_desc_info_get"]
    pub fn hal_rx_sw_mon_desc_info_get(hal: *mut hal_soc, ring_desc: *mut hal_ring_desc, desc_info: *mut hal_rx_mon_desc_info);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tid_get"]
    pub fn hal_rx_tid_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_bw_get"]
    pub fn hal_rx_tlv_bw_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_decrypt_err_get"]
    pub fn hal_rx_tlv_decrypt_err_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_offload_info"]
    pub fn hal_rx_tlv_get_offload_info(hal_soc_hdl: *mut hal_soc_handle, rx_pkt_tlv: *mut u8, offload_info: *mut hal_offload_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_pkt_type"]
    pub fn hal_rx_tlv_get_pkt_type(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_pn_num"]
    pub fn hal_rx_tlv_get_pn_num(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, pn_num: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_get_tcp_chksum"]
    pub fn hal_rx_tlv_get_tcp_chksum(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_mic_err_get"]
    pub fn hal_rx_tlv_mic_err_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_mpdu_fcs_err_get"]
    pub fn hal_rx_tlv_mpdu_fcs_err_get(hal_soc_hdl: *mut hal_soc_handle, hw_desc_addr: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_msdu_done_get_be"]
    pub fn hal_rx_tlv_msdu_done_get_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_peer_meta_data_get"]
    pub fn hal_rx_tlv_peer_meta_data_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_populate_mpdu_desc_info"]
    pub fn hal_rx_tlv_populate_mpdu_desc_info(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8, mpdu_desc_info_hdl: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_rate_mcs_get"]
    pub fn hal_rx_tlv_rate_mcs_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_tlv_sgi_get"]
    pub fn hal_rx_tlv_sgi_get(hal_soc_hdl: *mut hal_soc_handle, buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_wbm_get_cookie_convert_done"]
    pub fn hal_rx_wbm_get_cookie_convert_done(hal_desc: *mut core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_wbm_get_desc_va"]
    pub fn hal_rx_wbm_get_desc_va(hal_desc: *mut core::ffi::c_void) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rxdma_buff_addr_info_set"]
    pub fn hal_rxdma_buff_addr_info_set(hal_soc_hdl: *mut hal_soc_handle, rxdma_entry: *mut core::ffi::c_void, paddr: u64, cookie: u32, manager: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_rxdma_desc_to_hal_ring_desc"]
    pub fn hal_rxdma_desc_to_hal_ring_desc(ring_desc: *mut hal_rxdma_desc) -> *mut hal_ring_desc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_set_ba_aging_timeout"]
    pub fn hal_set_ba_aging_timeout(hal_soc_hdl: *mut hal_soc_handle, ac: u8, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_set_link_desc_addr"]
    pub fn hal_set_link_desc_addr(hal_soc_hdl: *mut hal_soc_handle, desc: *mut core::ffi::c_void, cookie: u32, link_desc_paddr: u64, bm_id: u8);
    pub fn hal_set_low_threshold(hal_ring_hdl: *mut hal_ring_handle, low_threshold: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_setup_link_idle_list"]
    pub fn hal_setup_link_idle_list(hal_soc_hdl: *mut hal_soc_handle, scatter_bufs_base_paddr: *mut u64, scatter_bufs_base_vaddr: *mut *mut core::ffi::c_void, num_scatter_bufs: u32, scatter_buf_size: u32, last_buf_end_offset: u32, num_entries: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_end"]
    pub fn hal_srng_access_end(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_end_reap"]
    pub fn hal_srng_access_end_reap(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_end_unlocked"]
    pub fn hal_srng_access_end_unlocked(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_start"]
    pub fn hal_srng_access_start(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_start_unlocked"]
    pub fn hal_srng_access_start_unlocked(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_batch_threshold_irq_enabled"]
    pub fn hal_srng_batch_threshold_irq_enabled(hal_ring_hdl: *mut hal_ring_handle) -> bool;
    pub fn hal_srng_cleanup(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle, umac_reset_inprogress: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_dec_tp"]
    pub fn hal_srng_dst_dec_tp(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_get_next"]
    pub fn hal_srng_dst_get_next(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_num_valid"]
    pub fn hal_srng_dst_num_valid(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle, sync_hw_ptr: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_num_valid_locked"]
    pub fn hal_srng_dst_num_valid_locked(hal_soc: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, sync_hw_ptr: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_peek"]
    pub fn hal_srng_dst_peek(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_peek_sync_locked"]
    pub fn hal_srng_dst_peek_sync_locked(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dump_ring_desc"]
    pub fn hal_srng_dump_ring_desc(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle, ring_desc: *mut hal_ring_desc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_clear_event"]
    pub fn hal_srng_get_clear_event(hal_ring_hdl: *mut hal_ring_handle, event: i32) -> i32;
    pub fn hal_srng_get_entrysize(hal_soc: *mut core::ffi::c_void, ring_type: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_hp_addr"]
    pub fn hal_srng_get_hp_addr(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_num_entries"]
    pub fn hal_srng_get_num_entries(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_get_tp_addr"]
    pub fn hal_srng_get_tp_addr(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_inc_flush_cnt"]
    pub fn hal_srng_inc_flush_cnt(hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_initialized"]
    pub fn hal_srng_initialized(hal_ring_hdl: *mut hal_ring_handle) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_is_near_full_irq_supported"]
    pub fn hal_srng_is_near_full_irq_supported(hal_soc: *mut hal_soc_handle, ring_type: i32, ring_num: i32) -> bool;
    pub fn hal_srng_max_entries(hal_soc: *mut core::ffi::c_void, ring_type: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_set_event"]
    pub fn hal_srng_set_event(hal_ring_hdl: *mut hal_ring_handle, event: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_set_flush_last_ts"]
    pub fn hal_srng_set_flush_last_ts(hal_ring_hdl: *mut hal_ring_handle);
    pub fn hal_srng_setup_idx(hal_soc: *mut core::ffi::c_void, ring_type: i32, ring_num: i32, mac_id: i32, ring_params: *mut hal_srng_params, idle_check: bool, idx: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_dec_hp"]
    pub fn hal_srng_src_dec_hp(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_get_cur_hp_n_move_next"]
    pub fn hal_srng_src_get_cur_hp_n_move_next(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_get_hp"]
    pub fn hal_srng_src_get_hp(hal_ring_hdl: *mut hal_ring_handle) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_get_next"]
    pub fn hal_srng_src_get_next(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_num_avail"]
    pub fn hal_srng_src_num_avail(hal_soc: *mut core::ffi::c_void, hal_ring_hdl: *mut hal_ring_handle, sync_hw_ptr: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_peek_n_get_next"]
    pub fn hal_srng_src_peek_n_get_next(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_peek_n_get_next_next"]
    pub fn hal_srng_src_peek_n_get_next_next(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_try_access_start"]
    pub fn hal_srng_try_access_start(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_update_ring_usage_wm_no_lock"]
    pub fn hal_srng_update_ring_usage_wm_no_lock(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_desc_sync"]
    pub fn hal_tx_comp_desc_sync(hw_desc: *mut core::ffi::c_void, comp: *mut hal_tx_desc_comp_s, read_status: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_buffer_source"]
    pub fn hal_tx_comp_get_buffer_source(hal_soc_hdl: *mut hal_soc_handle, hal_desc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_buffer_type"]
    pub fn hal_tx_comp_get_buffer_type(hal_desc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_cookie_convert_done"]
    pub fn hal_tx_comp_get_cookie_convert_done(hal_desc: *mut core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_desc_id"]
    pub fn hal_tx_comp_get_desc_id(hal_desc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_desc_va"]
    pub fn hal_tx_comp_get_desc_va(hal_desc: *mut core::ffi::c_void) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_htt_desc"]
    pub fn hal_tx_comp_get_htt_desc(hw_desc: *mut core::ffi::c_void, htt_desc: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_status"]
    pub fn hal_tx_comp_get_status(desc: *mut core::ffi::c_void, ts: *mut core::ffi::c_void, hal_soc_hdl: *mut hal_soc_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_comp_get_tx_status"]
    pub fn hal_tx_comp_get_tx_status(hal_desc: *mut core::ffi::c_void) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_bank_id"]
    pub fn hal_tx_desc_set_bank_id(desc: *mut core::ffi::c_void, bank_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_buf_addr_be"]
    pub fn hal_tx_desc_set_buf_addr_be(hal_soc_hdl: *mut hal_soc_handle, desc: *mut core::ffi::c_void, paddr: u64, rbm_id: u8, desc_id: u32, r#type: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_buf_length"]
    pub fn hal_tx_desc_set_buf_length(desc: *mut core::ffi::c_void, data_length: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_buf_offset"]
    pub fn hal_tx_desc_set_buf_offset(desc: *mut core::ffi::c_void, offset: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_cache_set_num"]
    pub fn hal_tx_desc_set_cache_set_num(hal_soc_hdl: *mut hal_soc_handle, desc: *mut core::ffi::c_void, cache_num: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_flow_override"]
    pub fn hal_tx_desc_set_flow_override(desc: *mut core::ffi::c_void, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_flow_override_enable"]
    pub fn hal_tx_desc_set_flow_override_enable(desc: *mut core::ffi::c_void, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_fw_metadata"]
    pub fn hal_tx_desc_set_fw_metadata(desc: *mut core::ffi::c_void, metadata: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_hlos_tid"]
    pub fn hal_tx_desc_set_hlos_tid(desc: *mut core::ffi::c_void, hlos_tid: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_l3_checksum_en"]
    pub fn hal_tx_desc_set_l3_checksum_en(desc: *mut core::ffi::c_void, en: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_l4_checksum_en"]
    pub fn hal_tx_desc_set_l4_checksum_en(desc: *mut core::ffi::c_void, en: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_lmac_id_be"]
    pub fn hal_tx_desc_set_lmac_id_be(hal_soc_hdl: *mut hal_soc_handle, desc: *mut core::ffi::c_void, lmac_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_search_index_be"]
    pub fn hal_tx_desc_set_search_index_be(hal_soc_hdl: *mut hal_soc_handle, desc: *mut core::ffi::c_void, search_index: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_to_fw"]
    pub fn hal_tx_desc_set_to_fw(desc: *mut core::ffi::c_void, to_fw: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_tx_notify_frame"]
    pub fn hal_tx_desc_set_tx_notify_frame(desc: *mut core::ffi::c_void, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_vdev_id"]
    pub fn hal_tx_desc_set_vdev_id(desc: *mut core::ffi::c_void, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_set_who_classify_info_sel"]
    pub fn hal_tx_desc_set_who_classify_info_sel(desc: *mut core::ffi::c_void, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_desc_sync"]
    pub fn hal_tx_desc_sync(hal_tx_desc_cached: *mut core::ffi::c_void, hw_desc: *mut core::ffi::c_void, num_bytes: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_get_frag_info"]
    pub fn hal_tx_ext_desc_get_frag_info(desc: *mut core::ffi::c_void, frag_num: u8, iova: *mut u64, len: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_get_tso_enable"]
    pub fn hal_tx_ext_desc_get_tso_enable(hal_tx_ext_desc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_buffer"]
    pub fn hal_tx_ext_desc_set_buffer(desc: *mut core::ffi::c_void, frag_num: u8, paddr_lo: u32, paddr_hi: u16, length: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_ip_id"]
    pub fn hal_tx_ext_desc_set_ip_id(desc: *mut core::ffi::c_void, id: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_msdu_length"]
    pub fn hal_tx_ext_desc_set_msdu_length(desc: *mut core::ffi::c_void, l2_len: u16, ip_len: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_tcp_seq"]
    pub fn hal_tx_ext_desc_set_tcp_seq(desc: *mut core::ffi::c_void, seq_num: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_set_tso_flags"]
    pub fn hal_tx_ext_desc_set_tso_flags(desc: *mut core::ffi::c_void, tso_flags: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_ext_desc_sync"]
    pub fn hal_tx_ext_desc_sync(desc_cached: *mut u8, hw_desc: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_get_num_tcl_banks"]
    pub fn hal_tx_get_num_tcl_banks(hal_soc_hdl: *mut hal_soc_handle) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_get_wbm_sw0_bm_id"]
    pub fn hal_tx_get_wbm_sw0_bm_id() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_init_data_ring"]
    pub fn hal_tx_init_data_ring(hal_soc_hdl: *mut hal_soc_handle, hal_ring_hdl: *mut hal_ring_handle);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_populate_bank_register"]
    pub fn hal_tx_populate_bank_register(hal_soc_hdl: *mut hal_soc_handle, config: *mut hal_tx_bank_config, bank_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_set_dscp_tid_map"]
    pub fn hal_tx_set_dscp_tid_map(hal_soc_hdl: *mut hal_soc_handle, map: *mut u8, id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_set_pcp_tid_map_default"]
    pub fn hal_tx_set_pcp_tid_map_default(hal_soc_hdl: *mut hal_soc_handle, map: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_set_tidmap_prty"]
    pub fn hal_tx_set_tidmap_prty(hal_soc_hdl: *mut hal_soc_handle, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_update_dscp_tid"]
    pub fn hal_tx_update_dscp_tid(hal_soc_hdl: *mut hal_soc_handle, tid: u8, id: u8, dscp: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_update_pcp_tid_map"]
    pub fn hal_tx_update_pcp_tid_map(hal_soc_hdl: *mut hal_soc_handle, pcp: u8, tid: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_vdev_mcast_ctrl_set"]
    pub fn hal_tx_vdev_mcast_ctrl_set(hal_soc_hdl: *mut hal_soc_handle, vdev_id: u8, mcast_ctrl_val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_vdev_mismatch_routing_set"]
    pub fn hal_tx_vdev_mismatch_routing_set(hal_soc_hdl: *mut hal_soc_handle, config: u32);
    pub fn hif_clear_napi_stats(hif_ctx: *mut hif_opaque_softc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hif_config_irq_clear_cpu_affinity"]
    pub fn hif_config_irq_clear_cpu_affinity(scn: *mut hif_opaque_softc, intr_ctxt_id: i32, cpu: i32);
    pub fn hif_configure_ext_group_interrupts(hif_ctx: *mut hif_opaque_softc) -> u32;
    pub fn hif_deconfigure_ext_group_interrupts(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_deregister_exec_group(hif_ctx: *mut hif_opaque_softc, context_name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hif_event_history_deinit"]
    pub fn hif_event_history_deinit(hif_ctx: *mut hif_opaque_softc, id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hif_event_history_init"]
    pub fn hif_event_history_init(hif_ctx: *mut hif_opaque_softc, id: u8);
    pub fn hif_exec_should_yield(hif_ctx: *mut hif_opaque_softc, grp_id: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hif_get_cmem_info"]
    pub fn hif_get_cmem_info(hif_hdl: *mut hif_opaque_softc, cmem_start: *mut u64, cmem_size: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_hif_get_hal_handle"]
    pub fn hif_get_hal_handle(hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void;
    pub fn hif_get_int_ctx_irq_num(softc: *mut hif_opaque_softc, id: u8) -> i32;
    pub fn hif_get_target_status(hif_ctx: *mut hif_opaque_softc) -> u32;
    pub fn hif_is_target_ready(scn: *mut hif_softc) -> bool;
    pub fn hif_print_napi_stats(hif_ctx: *mut hif_opaque_softc);
    pub fn hif_register_ext_group(hif_ctx: *mut hif_opaque_softc, numirq: u32, irq: *mut u32, handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, i32) -> u32>, cb_ctx: *mut core::ffi::c_void, context_name: *const u8, r#type: u32, scale: u32) -> u32;
    pub fn hif_rtpm_get(r#type: u8, id: u32) -> u32;
    pub fn hif_rtpm_put(r#type: u8, id: u32) -> u32;
    pub fn hif_save_htc_htt_config_endpoint(hif_ctx: *mut hif_opaque_softc, htc_htt_tx_endpoint: i32);
    pub fn hif_system_pm_state_check(hif: *mut hif_opaque_softc) -> i32;
    pub fn hif_target_recovery_in_progress(hif_ctx: *mut hif_opaque_softc) -> bool;
    pub fn hif_try_complete_dp_tasks(hif_ctx: *mut hif_opaque_softc) -> u32;
    pub fn htc_ce_tasklet_debug_dump(htc_handle: *mut opaque_htc_handle);
    pub fn htc_connect_service(HTCHandle: *mut opaque_htc_handle, pConnectReq: *mut htc_service_connect_req, pConnectResp: *mut htc_service_connect_resp) -> u32;
    pub fn htc_dec_return_htt_runtime_cnt(htc: *mut opaque_htc_handle) -> i32;
    pub fn htc_dump_counter_info(HTCHandle: *mut opaque_htc_handle);
    pub fn htc_flush_endpoint(HTCHandle: *mut opaque_htc_handle, Endpoint: i32, Tag: u16);
    pub fn htc_get_control_endpoint_tx_host_credits(HTCHandle: *mut opaque_htc_handle, credits: *mut i32);
    pub fn htc_get_tx_queue_depth(htc_handle: *mut opaque_htc_handle, endpoint_id: i32) -> i32;
    pub fn htc_get_wmi_endpoint_count(htc_handle: *mut opaque_htc_handle) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_htc_packet_get_magic_cookie"]
    pub fn htc_packet_get_magic_cookie(htc_pkt: *mut _HTC_PACKET) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_htc_packet_set_magic_cookie"]
    pub fn htc_packet_set_magic_cookie(htc_pkt: *mut _HTC_PACKET, value: u32);
    pub fn htc_pm_runtime_put(htc_handle: *mut opaque_htc_handle) -> i32;
    pub fn htc_send_pkt(htc_handle: *mut opaque_htc_handle, htc_packet: *mut _HTC_PACKET) -> u32;
    pub fn htc_set_async_ep(HTCHandle: *mut opaque_htc_handle, htc_ep_id: i32, value: bool);
    pub fn htc_vote_link_down(htc_handle: *mut opaque_htc_handle, id: u32);
    pub fn htc_vote_link_up(htc_handle: *mut opaque_htc_handle, id: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_htt_event_record"]
    pub fn htt_event_record(h: *mut htt_logger, msg_type: u8, msg_data: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_htt_interface_logging_deinit"]
    pub fn htt_interface_logging_deinit(htt_logger_handle: *mut htt_logger);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_htt_interface_logging_init"]
    pub fn htt_interface_logging_init(htt_logger_handle: *mut *mut htt_logger, ctrl_psoc: *mut cdp_ctrl_objmgr_psoc);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_htt_wbm_event_record"]
    pub fn htt_wbm_event_record(h: *mut htt_logger, tx_status: u8, msg_data: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ipa_opt_dpath_disable_clk_req"]
    pub fn ipa_opt_dpath_disable_clk_req(soc: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    pub fn lmac_get_htc_hdl(psoc: *mut wlan_objmgr_psoc) -> *mut opaque_htc_handle;
    pub fn lmac_get_pdev_wmi_handle(pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified;
    pub fn mlme_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn mlme_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn nl_srv_bcast(skb: *mut sk_buff, mcgroup_id: i32, app_id: i32) -> i32;
    pub fn nl_srv_is_initialized() -> i32;
    pub fn nl_srv_ucast_oem(skb: *mut sk_buff, dst_pid: i32, flag: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_nest_end"]
    pub fn nla_nest_end(skb: *mut sk_buff, start: *mut nlattr) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_nest_start"]
    pub fn nla_nest_start(skb: *mut sk_buff, attrtype: i32) -> *mut nlattr;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_put_flag"]
    pub fn nla_put_flag(skb: *mut sk_buff, attrtype: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_put_u16"]
    pub fn nla_put_u16(skb: *mut sk_buff, attrtype: i32, value: u16) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nlmsg_data"]
    pub fn nlmsg_data(nlh: *const nlmsghdr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nlmsg_new"]
    pub fn nlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_nlmsg_put"]
    pub fn nlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, r#type: i32, payload: i32, flags: i32) -> *mut nlmsghdr;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_num_possible_cpus"]
    pub fn num_possible_cpus() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ol_txrx_get_pdev_from_pdev_id"]
    pub fn ol_txrx_get_pdev_from_pdev_id(soc: *mut ol_txrx_soc_t, pdev_id: u8) -> *mut ol_txrx_pdev_t;
    pub fn osif_request_alloc(params: *const osif_request_params) -> *mut osif_request;
    pub fn osif_request_cookie(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_priv(request: *mut osif_request) -> *mut core::ffi::c_void;
    pub fn osif_request_put(request: *mut osif_request);
    pub fn osif_request_wait_for_response(request: *mut osif_request) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_pld_get_enable_intx"]
    pub fn pld_get_enable_intx(dev: *mut device) -> bool;
    pub fn pld_get_msi_address(dev: *mut device, msi_addr_low: *mut u32, msi_addr_high: *mut u32);
    pub fn pld_get_msi_irq(dev: *mut device, vector: u32) -> i32;
    pub fn pld_get_user_msi_assignment(dev: *mut device, user_name: *mut u8, num_vectors: *mut i32, user_base_data: *mut u32, base_vector: *mut u32) -> i32;
    pub fn pld_is_audio_shared_iommu_group(dev: *mut device) -> bool;
    pub fn policy_mgr_get_pcl(psoc: *mut wlan_objmgr_psoc, mode: u32, pcl_channels: *mut u32, len: *mut u32, pcl_weight: *mut u8, weight_len: u32, vdev_id: u8) -> u32;
    pub fn qdf_aligned_malloc_fl(size: *mut u32, vaddr_unaligned: *mut *mut core::ffi::c_void, paddr_unaligned: *mut u64, paddr_aligned: *mut u64, align: u32, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    pub fn qdf_aligned_mem_alloc_consistent_fl(osdev: *mut __qdf_device, size: *mut u32, vaddr_unaligned: *mut *mut core::ffi::c_void, paddr_unaligned: *mut u64, paddr_aligned: *mut u64, align: u32, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_alloc_unbound_workqueue"]
    pub fn qdf_alloc_unbound_workqueue(name: *mut u8) -> *mut workqueue_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_add"]
    pub fn qdf_atomic_add(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_clear_bit"]
    pub fn qdf_atomic_clear_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_dec"]
    pub fn qdf_atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_dec_and_test"]
    pub fn qdf_atomic_dec_and_test(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_dec_return"]
    pub fn qdf_atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_inc"]
    pub fn qdf_atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_inc_return"]
    pub fn qdf_atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_init"]
    pub fn qdf_atomic_init(v: *mut atomic_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_read"]
    pub fn qdf_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_set"]
    pub fn qdf_atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_set_bit"]
    pub fn qdf_atomic_set_bit(nr: i32, addr: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_sub"]
    pub fn qdf_atomic_sub(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_test_and_clear_bit"]
    pub fn qdf_atomic_test_and_clear_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_test_and_set_bit"]
    pub fn qdf_atomic_test_and_set_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_test_bit"]
    pub fn qdf_atomic_test_bit(nr: i32, addr: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_copy_macaddr"]
    pub fn qdf_copy_macaddr(dst_addr: *mut qdf_mac_addr, src_addr: *const qdf_mac_addr);
    pub fn qdf_create_thread(thread_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, thread_name: *mut u8) -> *mut task_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_create_work"]
    pub fn qdf_create_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void) -> u32;
    pub fn qdf_debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn qdf_debugfs_create_entry(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn qdf_debugfs_remove_dir_recursive(d: *mut dentry);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_destroy_workqueue"]
    pub fn qdf_destroy_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_disable_work"]
    pub fn qdf_disable_work(work: *mut __qdf_work_t) -> u32;
    pub fn qdf_dma_mem_stats_read() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_dmaaddr_to_32s"]
    pub fn qdf_dmaaddr_to_32s(dmaaddr: u64, lo: *mut u32, hi: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_do_div"]
    pub fn qdf_do_div(dividend: u64, divisor: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_dp_trace_log_pkt"]
    pub fn qdf_dp_trace_log_pkt(vdev_id: u8, skb: *mut sk_buff, dir: u32, pdev_id: u8, op_mode: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_dp_trace_set_track"]
    pub fn qdf_dp_trace_set_track(nbuf: *mut sk_buff, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_dsb"]
    pub fn qdf_dsb();
    pub fn qdf_event_create(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_destroy(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_reset(event: *mut qdf_evt) -> u32;
    pub fn qdf_event_set(event: *mut qdf_evt) -> u32;
    pub fn qdf_flex_mem_alloc(pool: *mut qdf_flex_mem_pool) -> *mut core::ffi::c_void;
    pub fn qdf_flex_mem_deinit(pool: *mut qdf_flex_mem_pool);
    pub fn qdf_flex_mem_free(pool: *mut qdf_flex_mem_pool, ptr: *mut core::ffi::c_void);
    pub fn qdf_flex_mem_init(pool: *mut qdf_flex_mem_pool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_flush_work"]
    pub fn qdf_flush_work(work: *mut __qdf_work_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_flush_workqueue"]
    pub fn qdf_flush_workqueue(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_frag_cache_drain"]
    pub fn qdf_frag_cache_drain(pf_cache: *mut page_frag_cache);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_frag_free"]
    pub fn qdf_frag_free(vaddr: *mut core::ffi::c_void);
    pub fn qdf_get_current_pid() -> i32;
    pub fn qdf_get_current_task() -> *mut task_struct;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_hweight32"]
    pub fn qdf_get_hweight32(w: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_log_timestamp"]
    pub fn qdf_get_log_timestamp() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_log_timestamp_usecs"]
    pub fn qdf_get_log_timestamp_usecs() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_lower_32_bits"]
    pub fn qdf_get_lower_32_bits(addr: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_pwr2"]
    pub fn qdf_get_pwr2(value: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_system_timestamp"]
    pub fn qdf_get_system_timestamp() -> u64;
    pub fn qdf_get_time_of_the_day_ms() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_upper_32_bits"]
    pub fn qdf_get_upper_32_bits(addr: u64) -> u32;
    pub fn qdf_hang_event_register_notifier(nb: *mut qdf_notif_block) -> u32;
    pub fn qdf_hang_event_unregister_notifier(nb: *mut qdf_notif_block) -> u32;
    pub fn qdf_heap_mem_stats_read() -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_is_macaddr_broadcast"]
    pub fn qdf_is_macaddr_broadcast(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_is_macaddr_equal"]
    pub fn qdf_is_macaddr_equal(mac_addr1: *const qdf_mac_addr, mac_addr2: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_is_macaddr_zero"]
    pub fn qdf_is_macaddr_zero(mac_addr: *const qdf_mac_addr) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_is_pp_nbuf"]
    pub fn qdf_is_pp_nbuf(nbuf: *mut sk_buff) -> bool;
    pub fn qdf_is_recovering() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_get"]
    pub fn qdf_ktime_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_real_get"]
    pub fn qdf_ktime_real_get() -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_to_ms"]
    pub fn qdf_ktime_to_ms(ktime: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_ktime_to_us"]
    pub fn qdf_ktime_to_us(ktime: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_list_create"]
    pub fn qdf_list_create(list: *mut qdf_list_s, max_size: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_list_destroy"]
    pub fn qdf_list_destroy(list: *mut qdf_list_s);
    pub fn qdf_list_empty(list: *mut qdf_list_s) -> bool;
    pub fn qdf_list_insert_back(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    pub fn qdf_list_insert_back_size(list: *mut qdf_list_s, node: *mut list_head, p_size: *mut u32) -> u32;
    pub fn qdf_list_insert_front(list: *mut qdf_list_s, node: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_list_max_size"]
    pub fn qdf_list_max_size(list: *mut qdf_list_s) -> u32;
    pub fn qdf_list_peek_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_peek_next(list: *mut qdf_list_s, node: *mut list_head, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_front(list: *mut qdf_list_s, node2: *mut *mut list_head) -> u32;
    pub fn qdf_list_remove_node(list: *mut qdf_list_s, node_to_remove: *mut list_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_list_size"]
    pub fn qdf_list_size(list: *mut qdf_list_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_log_timestamp_to_secs"]
    pub fn qdf_log_timestamp_to_secs(time: u64, secs: *mut u64, usecs: *mut u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_log_timestamp_to_usecs"]
    pub fn qdf_log_timestamp_to_usecs(time: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_lro_deinit"]
    pub fn qdf_lro_deinit(lro_ctx: *mut qdf_lro_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_lro_flush"]
    pub fn qdf_lro_flush(lro_ctx: *mut qdf_lro_s);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_lro_init"]
    pub fn qdf_lro_init() -> *mut qdf_lro_s;
    pub fn qdf_mc_timer_get_system_time() -> u64;
    pub fn qdf_mem_cmp(left: *const core::ffi::c_void, right: *const core::ffi::c_void, size: u64) -> i32;
    pub fn qdf_mem_copy(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_malloc_atomic_fl(size: u64, func: *const u8, line: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_map_nbytes_single"]
    pub fn qdf_mem_map_nbytes_single(osdev: *mut __qdf_device, buf: *mut core::ffi::c_void, dir: u32, nbytes: i32, phy_addr: *mut u64) -> u32;
    pub fn qdf_mem_move(dst_addr: *mut core::ffi::c_void, src_addr: *const core::ffi::c_void, num_bytes: u32);
    pub fn qdf_mem_multi_page_link(osdev: *mut __qdf_device, pages: *mut qdf_mem_multi_page_t, elem_size: u32, elem_count: u32, cacheable: u8) -> i32;
    pub fn qdf_mem_multi_pages_alloc(osdev: *mut __qdf_device, pages: *mut qdf_mem_multi_page_t, element_size: u64, element_num: u32, memctxt: u64, cacheable: bool);
    pub fn qdf_mem_multi_pages_free(osdev: *mut __qdf_device, pages: *mut qdf_mem_multi_page_t, memctxt: u64, cacheable: bool);
    pub fn qdf_mem_set(ptr: *mut core::ffi::c_void, num_bytes: u32, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_unmap_nbytes_single"]
    pub fn qdf_mem_unmap_nbytes_single(osdev: *mut __qdf_device, phy_addr: u64, dir: u32, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_unmap_page"]
    pub fn qdf_mem_unmap_page(osdev: *mut __qdf_device, paddr: u64, nbytes: u64, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_zero"]
    pub fn qdf_mem_zero(ptr: *mut core::ffi::c_void, num_bytes: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_minidump_log"]
    pub fn qdf_minidump_log(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_minidump_remove"]
    pub fn qdf_minidump_remove(start_addr: *mut core::ffi::c_void, size: u64, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_mtrace"]
    pub fn qdf_mtrace(src_module: u32, dst_module: u32, message_id: u16, vdev_id: u8, data: u32);
    pub fn qdf_mutex_acquire(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_create(lock: *mut qdf_lock_s, func: *const u8, line: i32) -> u32;
    pub fn qdf_mutex_destroy(lock: *mut qdf_lock_s) -> u32;
    pub fn qdf_mutex_release(lock: *mut qdf_lock_s) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_alloc_fl"]
    pub fn qdf_nbuf_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, prio: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_alloc_no_recycler_fl"]
    pub fn qdf_nbuf_alloc_no_recycler_fl(size: u64, reserve: i32, align: i32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_append_ext_list"]
    pub fn qdf_nbuf_append_ext_list(head_buf: *mut sk_buff, ext_list: *mut sk_buff, ext_len: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_clone"]
    pub fn qdf_nbuf_clone(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_copy"]
    pub fn qdf_nbuf_copy(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_copy_bits"]
    pub fn qdf_nbuf_copy_bits(nbuf: *mut sk_buff, offset: u32, len: u32, to: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_data"]
    pub fn qdf_nbuf_data(buf: *mut sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_dma_clean_range_no_dsb"]
    pub fn qdf_nbuf_dma_clean_range_no_dsb(buf_start: *const core::ffi::c_void, buf_end: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_frag_map"]
    pub fn qdf_nbuf_frag_map(osdev: *mut __qdf_device, buf: *mut sk_buff, offset: i32, dir: u32, cur_frag: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_free"]
    pub fn qdf_nbuf_free(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_eapol_subtype"]
    pub fn qdf_nbuf_get_eapol_subtype(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_ext_list"]
    pub fn qdf_nbuf_get_ext_list(head_buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_frag_addr"]
    pub fn qdf_nbuf_get_frag_addr(nbuf: *mut sk_buff, idx: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_frag_paddr"]
    pub fn qdf_nbuf_get_frag_paddr(buf: *mut sk_buff, frag_num: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_frag_size"]
    pub fn qdf_nbuf_get_frag_size(buf: *mut sk_buff, frag_num: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_lmac_id"]
    pub fn qdf_nbuf_get_lmac_id(buf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_nr_frags"]
    pub fn qdf_nbuf_get_nr_frags(nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_priority"]
    pub fn qdf_nbuf_get_priority(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_rx_audio_smmu_map"]
    pub fn qdf_nbuf_get_rx_audio_smmu_map(nbuf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tid_val"]
    pub fn qdf_nbuf_get_tid_val(buf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_timedelta_ms"]
    pub fn qdf_nbuf_get_timedelta_ms(skb: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_timestamp"]
    pub fn qdf_nbuf_get_timestamp(skb: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tso_info"]
    pub fn qdf_nbuf_get_tso_info(osdev: *mut __qdf_device, nbuf: *mut sk_buff, tso_info: *mut qdf_tso_info_t) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tso_num_seg"]
    pub fn qdf_nbuf_get_tso_num_seg(nbuf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tx_cksum"]
    pub fn qdf_nbuf_get_tx_cksum(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tx_frag_paddr"]
    pub fn qdf_nbuf_get_tx_frag_paddr(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_tx_ftype"]
    pub fn qdf_nbuf_get_tx_ftype(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_vdev_xmit_type"]
    pub fn qdf_nbuf_get_vdev_xmit_type(buf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_headlen"]
    pub fn qdf_nbuf_headlen(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_headroom"]
    pub fn qdf_nbuf_headroom(buf: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_inc_users"]
    pub fn qdf_nbuf_inc_users(nbuf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_cloned"]
    pub fn qdf_nbuf_is_cloned(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_da_mcbc"]
    pub fn qdf_nbuf_is_da_mcbc(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_da_valid"]
    pub fn qdf_nbuf_is_da_valid(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_frag"]
    pub fn qdf_nbuf_is_frag(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_arp_pkt"]
    pub fn qdf_nbuf_is_ipv4_arp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_dhcp_pkt"]
    pub fn qdf_nbuf_is_ipv4_dhcp_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_eapol_pkt"]
    pub fn qdf_nbuf_is_ipv4_eapol_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_pkt"]
    pub fn qdf_nbuf_is_ipv4_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv4_wapi_pkt"]
    pub fn qdf_nbuf_is_ipv4_wapi_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_ipv6_pkt"]
    pub fn qdf_nbuf_is_ipv6_pkt(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_nonlinear"]
    pub fn qdf_nbuf_is_nonlinear(buf: *mut sk_buff) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_queue_empty"]
    pub fn qdf_nbuf_is_queue_empty(nbq: *mut __qdf_nbuf_qhead) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_raw_frame"]
    pub fn qdf_nbuf_is_raw_frame(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_chfrag_cont"]
    pub fn qdf_nbuf_is_rx_chfrag_cont(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_chfrag_end"]
    pub fn qdf_nbuf_is_rx_chfrag_end(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_chfrag_start"]
    pub fn qdf_nbuf_is_rx_chfrag_start(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_rx_retry_flag"]
    pub fn qdf_nbuf_is_rx_retry_flag(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_is_tso"]
    pub fn qdf_nbuf_is_tso(nbuf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_len"]
    pub fn qdf_nbuf_len(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_linearize"]
    pub fn qdf_nbuf_linearize(buf: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_map_nbytes_single"]
    pub fn qdf_nbuf_map_nbytes_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32, nbytes: i32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_map_single"]
    pub fn qdf_nbuf_map_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_mapped_paddr_get"]
    pub fn qdf_nbuf_mapped_paddr_get(buf: *mut sk_buff) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_mapped_paddr_set"]
    pub fn qdf_nbuf_mapped_paddr_set(buf: *mut sk_buff, paddr: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_mark_wakeup_frame"]
    pub fn qdf_nbuf_mark_wakeup_frame(buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_next"]
    pub fn qdf_nbuf_next(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_page_pool_alloc_fl"]
    pub fn qdf_nbuf_page_pool_alloc_fl(osdev: *mut __qdf_device, size: u64, reserve: i32, align: i32, pp: *mut page_pool, offset: *mut u32, func: *const u8, line: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_pull_head"]
    pub fn qdf_nbuf_pull_head(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_push_head"]
    pub fn qdf_nbuf_push_head(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_put_tail"]
    pub fn qdf_nbuf_put_tail(buf: *mut sk_buff, size: u64) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_add"]
    pub fn qdf_nbuf_queue_add(head: *mut __qdf_nbuf_qhead, buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_free"]
    pub fn qdf_nbuf_queue_free(head: *mut __qdf_nbuf_qhead);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_dequeue"]
    pub fn qdf_nbuf_queue_head_dequeue(nbuf_queue_head: *mut sk_buff_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_enqueue_tail"]
    pub fn qdf_nbuf_queue_head_enqueue_tail(nbuf_queue_head: *mut sk_buff_head, nbuf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_init"]
    pub fn qdf_nbuf_queue_head_init(nbuf_queue_head: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_qlen"]
    pub fn qdf_nbuf_queue_head_qlen(nbuf_queue_head: *mut sk_buff_head) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_init"]
    pub fn qdf_nbuf_queue_init(head: *mut __qdf_nbuf_qhead);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_len"]
    pub fn qdf_nbuf_queue_len(head: *mut __qdf_nbuf_qhead) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_next"]
    pub fn qdf_nbuf_queue_next(buf: *mut sk_buff) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_remove"]
    pub fn qdf_nbuf_queue_remove(head: *mut __qdf_nbuf_qhead) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_realloc_headroom"]
    pub fn qdf_nbuf_realloc_headroom(buf: *mut sk_buff, headroom: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_reset"]
    pub fn qdf_nbuf_reset(buf: *mut sk_buff, reserve: i32, align: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_rx_set_band"]
    pub fn qdf_nbuf_rx_set_band(nbuf: *mut sk_buff, band: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_da_mcbc"]
    pub fn qdf_nbuf_set_da_mcbc(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_da_valid"]
    pub fn qdf_nbuf_set_da_valid(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_exc_frame"]
    pub fn qdf_nbuf_set_exc_frame(buf: *mut sk_buff, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_is_frag"]
    pub fn qdf_nbuf_set_is_frag(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_next"]
    pub fn qdf_nbuf_set_next(this_buf: *mut sk_buff, next_buf: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_pktlen"]
    pub fn qdf_nbuf_set_pktlen(buf: *mut sk_buff, len: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_priority"]
    pub fn qdf_nbuf_set_priority(buf: *mut sk_buff, p: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_raw_frame"]
    pub fn qdf_nbuf_set_raw_frame(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_audio_smmu_map"]
    pub fn qdf_nbuf_set_rx_audio_smmu_map(nbuf: *mut sk_buff, value: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_chfrag_cont"]
    pub fn qdf_nbuf_set_rx_chfrag_cont(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_chfrag_end"]
    pub fn qdf_nbuf_set_rx_chfrag_end(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_rx_chfrag_start"]
    pub fn qdf_nbuf_set_rx_chfrag_start(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_sa_valid"]
    pub fn qdf_nbuf_set_sa_valid(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_tid_val"]
    pub fn qdf_nbuf_set_tid_val(buf: *mut sk_buff, val: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_timestamp"]
    pub fn qdf_nbuf_set_timestamp(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_ssr_register_region"]
    pub fn qdf_nbuf_ssr_register_region();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_ssr_unregister_region"]
    pub fn qdf_nbuf_ssr_unregister_region();
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_sync_for_cpu"]
    pub fn qdf_nbuf_sync_for_cpu(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_track_map_single"]
    pub fn qdf_nbuf_track_map_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_trim_tail"]
    pub fn qdf_nbuf_trim_tail(buf: *mut sk_buff, size: u64);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_tx_notify_comp_get"]
    pub fn qdf_nbuf_tx_notify_comp_get(buf: *mut sk_buff) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_tx_set_band"]
    pub fn qdf_nbuf_tx_set_band(nbuf: *mut sk_buff, band: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap"]
    pub fn qdf_nbuf_unmap(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_nbytes_single"]
    pub fn qdf_nbuf_unmap_nbytes_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_nbytes_single_paddr"]
    pub fn qdf_nbuf_unmap_nbytes_single_paddr(osdev: *mut __qdf_device, buf: *mut sk_buff, phy_addr: u64, dir: u32, nbytes: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_single"]
    pub fn qdf_nbuf_unmap_single(osdev: *mut __qdf_device, buf: *mut sk_buff, dir: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_tso_segment"]
    pub fn qdf_nbuf_unmap_tso_segment(osdev: *mut __qdf_device, tso_seg: *mut qdf_tso_seg_elem_t, is_last_seg: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unshare"]
    pub fn qdf_nbuf_unshare(buf: *mut sk_buff) -> *mut sk_buff;
    pub fn qdf_nbuf_update_radiotap(rx_status: *mut mon_rx_status, nbuf: *mut sk_buff, headroom_sz: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_alloc_frag"]
    pub fn qdf_page_pool_alloc_frag(pp: *mut page_pool, offset: *mut u32, size: u64) -> *mut page;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_create"]
    pub fn qdf_page_pool_create(osdev: *mut __qdf_device, pool_size: u64, pp_page_size: u64, dir: u32) -> *mut page_pool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_destroy"]
    pub fn qdf_page_pool_destroy(pp: *mut page_pool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_empty"]
    pub fn qdf_page_pool_empty(pp: *mut page_pool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_full_bh"]
    pub fn qdf_page_pool_full_bh(pp: *mut page_pool) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_get_dma_addr"]
    pub fn qdf_page_pool_get_dma_addr(page: *mut page) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_put_page"]
    pub fn qdf_page_pool_put_page(pp: *mut page_pool, page: *mut page, direct_recycle: bool);
    pub fn qdf_print_thread_trace(thread: *mut task_struct);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_queue_work"]
    pub fn qdf_queue_work(hdl: *mut core::ffi::c_void, wqueue: *mut workqueue_struct, work: *mut __qdf_work_t) -> bool;
    pub fn qdf_register_mc_timer_callback(callback: Option<unsafe extern "C" fn(*mut qdf_mc_timer_s)>);
    pub fn qdf_runtime_lock_deinit(lock: *mut qdf_runtime_lock);
    pub fn qdf_runtime_pm_allow_suspend(lock: *mut qdf_runtime_lock) -> u32;
    pub fn qdf_runtime_pm_prevent_suspend(lock: *mut qdf_runtime_lock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_sched_work"]
    pub fn qdf_sched_work(hdl: *mut core::ffi::c_void, work: *mut __qdf_work_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_set_macaddr_broadcast"]
    pub fn qdf_set_macaddr_broadcast(mac_addr: *mut qdf_mac_addr);
    pub fn qdf_set_user_nice(thread: *mut task_struct, nice: i64);
    pub fn qdf_skb_total_mem_stats_read() -> i32;
    pub fn qdf_sleep(ms_interval: u32);
    pub fn qdf_snprintf(str_buffer: *mut u8, size: u32, str_format: *mut u8, ...) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_lock"]
    pub fn qdf_spin_lock(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_lock_bh"]
    pub fn qdf_spin_lock_bh(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_lock_irqsave"]
    pub fn qdf_spin_lock_irqsave(lock: *mut qdf_spinlock, func: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_unlock"]
    pub fn qdf_spin_unlock(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_unlock_bh"]
    pub fn qdf_spin_unlock_bh(lock: *mut qdf_spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_unlock_irqrestore"]
    pub fn qdf_spin_unlock_irqrestore(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_acquire(lock: *mut qdf_spinlock) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spinlock_create"]
    pub fn qdf_spinlock_create(lock: *mut qdf_spinlock, func: *const u8, line: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_spinlock_destroy"]
    pub fn qdf_spinlock_destroy(lock: *mut qdf_spinlock);
    pub fn qdf_spinlock_release(lock: *mut qdf_spinlock) -> u32;
    pub fn qdf_sprint_symbol(buffer: *mut u8, addr: *mut core::ffi::c_void) -> i32;
    pub fn qdf_ssr_driver_dump_register_region(region_name: *mut u8, region_buffer: *mut core::ffi::c_void, region_size: u64) -> u32;
    pub fn qdf_ssr_driver_dump_unregister_region(region_name: *mut u8) -> u32;
    pub fn qdf_status_from_os_return(rc: i32) -> u32;
    pub fn qdf_status_to_os_return(status: u32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_str_lcopy"]
    pub fn qdf_str_lcopy(dest: *mut u8, src: *const u8, dest_size: u32) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_system_ticks"]
    pub fn qdf_system_ticks() -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_system_ticks_to_msecs"]
    pub fn qdf_system_ticks_to_msecs(clock_ticks: u64) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_free"]
    pub fn qdf_timer_free(timer: *mut __qdf_timer_t);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_init"]
    pub fn qdf_timer_init(hdl: *mut core::ffi::c_void, timer: *mut __qdf_timer_t, func: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, r#type: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_mod"]
    pub fn qdf_timer_mod(timer: *mut __qdf_timer_t, msec: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_start"]
    pub fn qdf_timer_start(timer: *mut __qdf_timer_t, msec: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_stop"]
    pub fn qdf_timer_stop(timer: *mut __qdf_timer_t) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_sync_cancel"]
    pub fn qdf_timer_sync_cancel(timer: *mut __qdf_timer_t) -> bool;
    pub fn qdf_trace_dp_packet(nbuf: *mut sk_buff, dir: u32, tso_desc: *mut qdf_tso_seg_elem_t, enq_time: u64, status: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_trace_dp_tx_enqueue"]
    pub fn qdf_trace_dp_tx_enqueue(nbuf: *mut sk_buff, hp: u32, ring_id: u8, coalesce: i32);
    pub fn qdf_trace_hex_dump(module: u32, level: u32, data: *mut core::ffi::c_void, buf_len: i32);
    pub fn qdf_trace_msg(module: u32, level: u32, str_format: *const u8, ...);
    pub fn qdf_try_allowing_sleep(r#type: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_udelay"]
    pub fn qdf_udelay(usecs: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_qdf_virt_to_head_page"]
    pub fn qdf_virt_to_head_page(addr: *mut core::ffi::c_void) -> *mut page;
    pub fn qdf_vtrace_msg(module: u32, level: u32, str_format: *const u8, val: __va_list);
    pub fn qdf_wait_single_event(event: *mut qdf_evt, timeout: u32) -> u32;
    pub fn qdf_wake_lock_release(lock: *mut qdf_wake_lock, reason: u32) -> u32;
    pub fn qdf_wake_lock_timeout_acquire(lock: *mut qdf_wake_lock, msec: u32) -> u32;
    pub fn qdf_wake_up_process(thread: *mut task_struct) -> i32;
    pub fn qdf_wmi_send_recv_qmi(buf: *mut core::ffi::c_void, len: u32, cb_ctx: *mut core::ffi::c_void, wmi_recv_qmi_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_11d_host_scan"]
    pub fn reg_11d_host_scan(soc_reg: *mut wlan_regulatory_psoc_priv_obj) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_11d_host_scan_deinit"]
    pub fn reg_11d_host_scan_deinit(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_11d_host_scan_init"]
    pub fn reg_11d_host_scan_init(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_free_afc_pwr_info"]
    pub fn reg_free_afc_pwr_info(pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_get_input_punc_bitmap"]
    pub fn reg_get_input_punc_bitmap(ch_params: *mut ch_params) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_get_reg_punc_bitmap"]
    pub fn reg_get_reg_punc_bitmap(ch_params: *mut ch_params) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_is_chan_enum_invalid"]
    pub fn reg_is_chan_enum_invalid(chan_enum: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_is_dsrc_freq"]
    pub fn reg_is_dsrc_freq(freq: u32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_is_sup_chan_entry_afc_done"]
    pub fn reg_is_sup_chan_entry_afc_done(pdev: *mut wlan_objmgr_pdev, chan_idx: u32, in_6g_pwr_mode: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_is_supp_pwr_mode_invalid"]
    pub fn reg_is_supp_pwr_mode_invalid(supp_pwr_mode: i32) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_modify_chan_list_for_max_chwidth_for_pwrmode"]
    pub fn reg_modify_chan_list_for_max_chwidth_for_pwrmode(pdev: *mut wlan_objmgr_pdev, cur_chan_list: *mut regulatory_channel, in_6g_pwr_mode: i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_set_afc_power_event_received"]
    pub fn reg_set_afc_power_event_received(pdev: *mut wlan_objmgr_pdev, val: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_set_input_punc_bitmap"]
    pub fn reg_set_input_punc_bitmap(ch_params: *mut ch_params, punct_bitmap: u16);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_set_non_eht_ch_params"]
    pub fn reg_set_non_eht_ch_params(ch_params: *mut ch_params, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_reg_update_max_phymode_chwidth_for_pdev"]
    pub fn reg_update_max_phymode_chwidth_for_pdev(pdev: *mut wlan_objmgr_pdev);
    pub fn register_cld_cmd_cb(cmd_id: u8, cb: Option<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>, cb_ctx: *mut core::ffi::c_void) -> i32;
    pub fn schedule();
    pub fn schedule_timeout_interruptible(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_scheduler_post_msg"]
    pub fn scheduler_post_msg(qid: u32, msg: *mut scheduler_msg) -> u32;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn target_if_cm_send_rso_stop_failure_rsp(psoc: *mut wlan_objmgr_psoc, vdev_id: u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_csa_switch_count_status"]
    pub fn target_if_csa_switch_count_status(psoc: *mut wlan_objmgr_psoc, tgt_hdl: *mut target_psoc_info, csa_status: pdev_csa_switch_count_status) -> i32;
    pub fn target_if_get_psoc_from_scn_hdl(scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_get_vht_cap_info"]
    pub fn target_if_get_vht_cap_info(target_psoc_info: *mut target_psoc_info) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_assert_mgmt"]
    pub fn target_if_vdev_mgr_assert_mgmt(psoc: *mut wlan_objmgr_psoc, vdev_id: u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_get_rx_ops"]
    pub fn target_if_vdev_mgr_get_rx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlme_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_get_tx_ops"]
    pub fn target_if_vdev_mgr_get_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlme_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_is_panic_allowed"]
    pub fn target_if_vdev_mgr_is_panic_allowed() -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_convert_pdev_id_host_to_target"]
    pub fn target_if_wifi_pos_convert_pdev_id_host_to_target(psoc: *mut wlan_objmgr_psoc, host_pdev_id: u32, target_pdev_id: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_convert_pdev_id_target_to_host"]
    pub fn target_if_wifi_pos_convert_pdev_id_target_to_host(psoc: *mut wlan_objmgr_psoc, target_pdev_id: u32, host_pdev_id: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_deinit_dma_rings"]
    pub fn target_if_wifi_pos_deinit_dma_rings(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_get_indirect_data"]
    pub fn target_if_wifi_pos_get_indirect_data(priv_obj: *mut wifi_pos_psoc_priv_obj, indirect: *mut wmi_host_oem_indirect_data, rsp: *mut oem_data_rsp, cookie: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_replenish_ring"]
    pub fn target_if_wifi_pos_replenish_ring(r#priv: *mut wifi_pos_psoc_priv_obj, ring_idx: u8, vaddr: *mut core::ffi::c_void, cookie: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_get_preferred_hw_mode"]
    pub fn target_psoc_get_preferred_hw_mode(psoc_info: *mut target_psoc_info) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_get_total_mac_phy_cnt"]
    pub fn target_psoc_get_total_mac_phy_cnt(psoc_info: *mut target_psoc_info) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_get_wmi_hdl"]
    pub fn target_psoc_get_wmi_hdl(psoc_info: *mut target_psoc_info) -> *mut wmi_unified;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_preferred_hw_mode"]
    pub fn target_psoc_set_preferred_hw_mode(psoc_info: *mut target_psoc_info, preferred_hw_mode: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_sap_coex_fixed_chan_cap"]
    pub fn target_psoc_set_sap_coex_fixed_chan_cap(psoc_info: *mut target_psoc_info, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_sbs_lower_band_end"]
    pub fn target_psoc_set_sbs_lower_band_end(psoc_info: *mut target_psoc_info, val: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_twt_ack_cap"]
    pub fn target_psoc_set_twt_ack_cap(psoc_info: *mut target_psoc_info, val: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_twt_wake_dur_and_intvl"]
    pub fn target_psoc_set_twt_wake_dur_and_intvl(psoc_info: *mut target_psoc_info, min_wake_dur: u16, max_wake_dur: u16, min_wake_intvl: u16, max_wake_intvl: u16);
    pub fn tgt_vdev_mgr_peer_delete_all_send(vdev: *mut wlan_objmgr_vdev, param: *mut peer_delete_all_params) -> u32;
    pub fn twt_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn twt_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ucfg_afc_deinit"]
    pub fn ucfg_afc_deinit() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ucfg_afc_init"]
    pub fn ucfg_afc_init() -> u32;
    pub fn ucfg_dp_flow_stats_policy(r#type: u32, action: u32) -> u32;
    pub fn ucfg_mlme_get_dfs_discard_mode(psoc: *mut wlan_objmgr_psoc, val: *mut u8) -> u32;
    pub fn ucfg_mlme_get_dfs_master_capability(psoc: *mut wlan_objmgr_psoc, val: *mut bool) -> u32;
    pub fn ucfg_mlme_get_etsi_srd_chan_in_master_mode(psoc: *mut wlan_objmgr_psoc, value: *mut u8) -> u32;
    pub fn ucfg_mlme_get_indoor_channel_support(psoc: *mut wlan_objmgr_psoc, value: *mut bool) -> u32;
    pub fn ucfg_p2p_get_indoor_ch_support(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn ucfg_scan_deinit() -> u32;
    pub fn ucfg_scan_get_max_active_scans(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_scan_init() -> u32;
    pub fn ucfg_scan_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_scan_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_scan_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_scan_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn ucfg_telemetry_start_opm_stats(vdev: *mut wlan_objmgr_vdev, periodicity: u32) -> u32;
    pub fn ucfg_telemetry_stop_opm_stats(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn ucfg_twt_requestor_disable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_disable_param, context: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_twt_requestor_enable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_enable_param, context: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_twt_responder_disable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_disable_param, context: *mut core::ffi::c_void) -> u32;
    pub fn ucfg_twt_responder_enable(psoc: *mut wlan_objmgr_psoc, req: *mut twt_enable_param, context: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ucfg_wifi_pos_deregister_osif_callbacks"]
    pub fn ucfg_wifi_pos_deregister_osif_callbacks(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ucfg_wifi_pos_get_rsta_11az_ranging_cap"]
    pub fn ucfg_wifi_pos_get_rsta_11az_ranging_cap() -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ucfg_wifi_pos_measurement_request_notification"]
    pub fn ucfg_wifi_pos_measurement_request_notification(pdev: *mut wlan_objmgr_pdev, req: *mut wifi_pos_req_msg) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_ucfg_wifi_pos_register_osif_callbacks"]
    pub fn ucfg_wifi_pos_register_osif_callbacks(psoc: *mut wlan_objmgr_psoc, osif_ops: *mut wifi_pos_osif_ops) -> u32;
    pub fn ucfg_wlan_vdev_mgr_get_param_bssid(vdev: *mut wlan_objmgr_vdev, bssid: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    pub fn vscnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn vsnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn wbuff_buff_get(hdl: *mut wbuff_mod_handle, pool_id: u8, len: u32, func_name: *const u8, line_num: u32) -> *mut sk_buff;
    pub fn wbuff_buff_put(buf: *mut sk_buff) -> *mut sk_buff;
    pub fn wbuff_module_deregister(hdl: *mut wbuff_mod_handle) -> u32;
    pub fn wbuff_module_register(req: *mut wbuff_alloc_request, num_pools: u8, reserve: i32, align: i32, module_id: u32) -> *mut wbuff_mod_handle;
    pub fn wifi_dfs_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wifi_dfs_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg80211_nla_parse"]
    pub fn wlan_cfg80211_nla_parse(tb: *mut *mut nlattr, maxtype: i32, head: *const nlattr, len: i32, policy: *const nla_policy) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_local_pkt_capture"]
    pub fn wlan_cfg_get_local_pkt_capture(cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_rbm_id_for_index"]
    pub fn wlan_cfg_get_rbm_id_for_index(wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt, index: i32) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_tcl_wbm_ring_num_for_index"]
    pub fn wlan_cfg_get_tcl_wbm_ring_num_for_index(wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt, index: i32, tcl: *mut i32, wbm: *mut i32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_wbm_ring_num_for_index"]
    pub fn wlan_cfg_get_wbm_ring_num_for_index(wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt, index: i32) -> i32;
    pub fn wlan_cfr_deinit() -> u32;
    pub fn wlan_cfr_init() -> u32;
    pub fn wlan_cfr_pdev_close(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_cfr_pdev_open(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_chan_to_freq(chan: u8) -> u32;
    pub fn wlan_cm_get_relaxed_lpi_conn_policy(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_cmn_mlme_deinit() -> u32;
    pub fn wlan_cmn_mlme_init() -> u32;
    pub fn wlan_coap_deinit() -> u32;
    pub fn wlan_coap_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_coap_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_coap_init() -> u32;
    pub fn wlan_coex_deinit() -> u32;
    pub fn wlan_coex_init() -> u32;
    pub fn wlan_coex_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_coex_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_cp_stats_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_cp_stats_deinit() -> u32;
    pub fn wlan_cp_stats_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_cp_stats_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_cp_stats_init() -> u32;
    pub fn wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc: *mut wlan_objmgr_psoc) -> bool;
    pub fn wlan_cp_stats_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_crypto_deinit() -> u32;
    pub fn wlan_crypto_get_default_key_idx(vdev: *mut wlan_objmgr_vdev, igtk: bool) -> i8;
    pub fn wlan_crypto_get_key(vdev: *mut wlan_objmgr_vdev, peer_mac: *const u8, key_index: u8) -> *mut wlan_crypto_key;
    pub fn wlan_crypto_init() -> u32;
    pub fn wlan_crypto_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_crypto_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_dbam_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_dbam_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_dcs_deinit() -> u32;
    pub fn wlan_dcs_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_dcs_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_dcs_init() -> u32;
    pub fn wlan_dcs_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_dp_fpm_is_tid_override(nbuf: *mut sk_buff, tid: *mut u8) -> bool;
    pub fn wlan_dp_lapb_clear_stats(soc: *mut dp_soc);
    pub fn wlan_dp_lapb_display_stats(soc: *mut dp_soc) -> u32;
    pub fn wlan_dp_lapb_flow_attach(soc: *mut dp_soc) -> u32;
    pub fn wlan_dp_lapb_flow_detach(soc: *mut dp_soc) -> u32;
    pub fn wlan_dp_pdev_cfg_sync_profile(cdp_soc: *mut cdp_soc_t, pdev_id: u8);
    pub fn wlan_dp_soc_cfg_sync_profile(cdp_soc: *mut cdp_soc_t);
    pub fn wlan_get_connected_vdev_from_psoc_by_bssid(psoc: *mut wlan_objmgr_psoc, bssid: *mut u8, vdev_id: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_get_vdev_crypto_obj"]
    pub fn wlan_get_vdev_crypto_obj(vdev: *mut wlan_objmgr_vdev) -> *mut core::ffi::c_void;
    pub fn wlan_gpio_deinit() -> u32;
    pub fn wlan_gpio_init() -> u32;
    pub fn wlan_green_ap_deinit() -> u32;
    pub fn wlan_green_ap_init() -> u32;
    pub fn wlan_green_ap_pdev_open(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_if_mgr_deinit() -> u32;
    pub fn wlan_if_mgr_init() -> u32;
    pub fn wlan_is_emulation_platform(phy_version: u32) -> bool;
    pub fn wlan_is_nan_allowed_on_freq(pdev: *mut wlan_objmgr_pdev, freq: u32) -> bool;
    pub fn wlan_lmac_if_sptrl_register_rx_ops(rx_ops: *mut wlan_lmac_if_rx_ops);
    pub fn wlan_lmac_if_umac_rx_ops_register(rx_ops: *mut wlan_lmac_if_rx_ops) -> u32;
    pub fn wlan_mgmt_txrx_deinit() -> u32;
    pub fn wlan_mgmt_txrx_init() -> u32;
    pub fn wlan_mgmt_txrx_pdev_close(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_mgmt_txrx_pdev_open(pdev: *mut wlan_objmgr_pdev) -> u32;
    pub fn wlan_mgmt_txrx_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mgmt_txrx_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mgmt_txrx_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mgmt_txrx_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_minidump_log(start_addr: *mut core::ffi::c_void, size: u64, psoc_obj: *mut core::ffi::c_void, r#type: u32, name: *const u8);
    pub fn wlan_minidump_remove(start_addr: *mut core::ffi::c_void, size: u64, psoc_obj: *mut core::ffi::c_void, r#type: u32, name: *const u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_mlme_get_lmac_tx_ops"]
    pub fn wlan_mlme_get_lmac_tx_ops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_mlme_tx_ops;
    pub fn wlan_mlme_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlme_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlo_mgr_deinit() -> u32;
    pub fn wlan_mlo_mgr_init() -> u32;
    pub fn wlan_mlo_mgr_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_mlo_mgr_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_objmgr_get_pdev_by_id(psoc: *mut wlan_objmgr_psoc, id: u8, dbg_id: u32) -> *mut wlan_objmgr_pdev;
    pub fn wlan_objmgr_get_peer_by_mac(psoc: *mut wlan_objmgr_psoc, macaddr: *mut u8, dbg_id: u32) -> *mut wlan_objmgr_peer;
    pub fn wlan_objmgr_get_vdev_by_id_from_pdev(pdev: *mut wlan_objmgr_pdev, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_id_from_psoc(psoc: *mut wlan_objmgr_psoc, vdev_id: u8, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc: *mut wlan_objmgr_psoc, opmode: u32, dbg_id: u32) -> *mut wlan_objmgr_vdev;
    pub fn wlan_objmgr_global_obj_deinit() -> u32;
    pub fn wlan_objmgr_global_obj_init() -> u32;
    pub fn wlan_objmgr_iterate_obj_list(psoc: *mut wlan_objmgr_psoc, obj_type: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, *mut core::ffi::c_void)>, arg: *mut core::ffi::c_void, lock_free_op: u8, dbg_id: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_attach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_pdev_component_obj_detach(pdev: *mut wlan_objmgr_pdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_pdev_get_comp_private_obj(pdev: *mut wlan_objmgr_pdev, id: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_objmgr_pdev_get_pdev_id"]
    pub fn wlan_objmgr_pdev_get_pdev_id(pdev: *mut wlan_objmgr_pdev) -> u8;
    pub fn wlan_objmgr_pdev_get_ref(pdev: *mut wlan_objmgr_pdev, id: u32);
    pub fn wlan_objmgr_pdev_release_ref(pdev: *mut wlan_objmgr_pdev, id: u32);
    pub fn wlan_objmgr_pdev_try_get_ref(pdev: *mut wlan_objmgr_pdev, id: u32) -> u32;
    pub fn wlan_objmgr_peer_component_obj_attach(peer: *mut wlan_objmgr_peer, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_peer_component_obj_detach(peer: *mut wlan_objmgr_peer, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_peer_get_comp_private_obj(peer: *mut wlan_objmgr_peer, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_peer_obj_delete(peer: *mut wlan_objmgr_peer) -> u32;
    pub fn wlan_objmgr_peer_release_ref(peer: *mut wlan_objmgr_peer, id: u32);
    pub fn wlan_objmgr_psoc_component_obj_attach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_psoc_component_obj_detach(psoc: *mut wlan_objmgr_psoc, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_objmgr_psoc_get_band_capability"]
    pub fn wlan_objmgr_psoc_get_band_capability(psoc: *mut wlan_objmgr_psoc) -> u8;
    pub fn wlan_objmgr_psoc_get_comp_private_obj(psoc: *mut wlan_objmgr_psoc, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_psoc_get_ref(psoc: *mut wlan_objmgr_psoc, id: u32);
    pub fn wlan_objmgr_psoc_release_ref(psoc: *mut wlan_objmgr_psoc, id: u32);
    pub fn wlan_objmgr_psoc_try_get_ref(psoc: *mut wlan_objmgr_psoc, id: u32) -> u32;
    pub fn wlan_objmgr_register_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_peer_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_peer_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_register_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_pdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_peer_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_peer_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_psoc_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_create_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_unregister_vdev_destroy_handler(id: u32, handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, arg: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_attach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void, status: u32) -> u32;
    pub fn wlan_objmgr_vdev_component_obj_detach(vdev: *mut wlan_objmgr_vdev, id: u32, comp_priv_obj: *mut core::ffi::c_void) -> u32;
    pub fn wlan_objmgr_vdev_get_comp_private_obj(vdev: *mut wlan_objmgr_vdev, id: u32) -> *mut core::ffi::c_void;
    pub fn wlan_objmgr_vdev_release_ref(vdev: *mut wlan_objmgr_vdev, id: u32);
    pub fn wlan_objmgr_vdev_try_get_ref(vdev: *mut wlan_objmgr_vdev, id: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_pdev_get_psoc"]
    pub fn wlan_pdev_get_psoc(pdev: *mut wlan_objmgr_pdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_peer_get_macaddr"]
    pub fn wlan_peer_get_macaddr(peer: *mut wlan_objmgr_peer) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_peer_get_peer_type"]
    pub fn wlan_peer_get_peer_type(peer: *mut wlan_objmgr_peer) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_peer_get_vdev"]
    pub fn wlan_peer_get_vdev(peer: *mut wlan_objmgr_peer) -> *mut wlan_objmgr_vdev;
    pub fn wlan_peer_set_key_install_flag(psoc: *mut wlan_objmgr_psoc, peer_mac_addr: *mut u8, is_key_installed: bool);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_dp_handle"]
    pub fn wlan_psoc_get_dp_handle(psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_id"]
    pub fn wlan_psoc_get_id(psoc: *mut wlan_objmgr_psoc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_lmac_if_rxops"]
    pub fn wlan_psoc_get_lmac_if_rxops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_rx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_lmac_if_txops"]
    pub fn wlan_psoc_get_lmac_if_txops(psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_tx_ops;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_max_vdev_count"]
    pub fn wlan_psoc_get_max_vdev_count(psoc: *mut wlan_objmgr_psoc) -> u16;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_nif_phy_version"]
    pub fn wlan_psoc_get_nif_phy_version(psoc: *mut wlan_objmgr_psoc) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_pdev_count"]
    pub fn wlan_psoc_get_pdev_count(psoc: *mut wlan_objmgr_psoc) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_qdf_dev"]
    pub fn wlan_psoc_get_qdf_dev(psoc: *mut wlan_objmgr_psoc) -> *mut __qdf_device;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_tgt_if_handle"]
    pub fn wlan_psoc_get_tgt_if_handle(psoc: *mut wlan_objmgr_psoc) -> *mut target_psoc_info;
    pub fn wlan_psoc_mlme_get_cmpt_obj(psoc: *mut wlan_objmgr_psoc) -> *mut psoc_mlme_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_nif_feat_cap_get"]
    pub fn wlan_psoc_nif_feat_cap_get(psoc: *mut wlan_objmgr_psoc, feat_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_nif_fw_ext2_cap_get"]
    pub fn wlan_psoc_nif_fw_ext2_cap_get(psoc: *mut wlan_objmgr_psoc, ext2_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_nif_fw_ext_cap_get"]
    pub fn wlan_psoc_nif_fw_ext_cap_get(psoc: *mut wlan_objmgr_psoc, ext_cap: u32) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_set_lmac_if_rxops"]
    pub fn wlan_psoc_set_lmac_if_rxops(psoc: *mut wlan_objmgr_psoc, rx_ops: *mut wlan_lmac_if_rx_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_set_lmac_if_txops"]
    pub fn wlan_psoc_set_lmac_if_txops(psoc: *mut wlan_objmgr_psoc, tx_ops: *mut wlan_lmac_if_tx_ops);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_reg_is_afc_power_event_received"]
    pub fn wlan_reg_is_afc_power_event_received(pdev: *mut wlan_objmgr_pdev) -> bool;
    pub fn wlan_spectral_deinit() -> u32;
    pub fn wlan_spectral_init() -> u32;
    pub fn wlan_spectral_psoc_close(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_spectral_psoc_disable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_spectral_psoc_enable(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_spectral_psoc_open(psoc: *mut wlan_objmgr_psoc) -> u32;
    pub fn wlan_twt_deinit() -> u32;
    pub fn wlan_twt_init() -> u32;
    pub fn wlan_util_vdev_get_param(vdev: *mut wlan_objmgr_vdev, param_id: u32, value: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_id"]
    pub fn wlan_vdev_get_id(vdev: *mut wlan_objmgr_vdev) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_ospriv"]
    pub fn wlan_vdev_get_ospriv(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_osif_priv;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_pdev"]
    pub fn wlan_vdev_get_pdev(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_pdev;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_psoc"]
    pub fn wlan_vdev_get_psoc(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_psoc;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_is_mlo_ap_with_multi_vdev"]
    pub fn wlan_vdev_is_mlo_ap_with_multi_vdev(vdev: *mut wlan_objmgr_vdev) -> bool;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_get_bss_chan"]
    pub fn wlan_vdev_mlme_get_bss_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    pub fn wlan_vdev_mlme_get_cmpt_obj(vdev: *mut wlan_objmgr_vdev) -> *mut vdev_mlme_obj;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_get_des_chan"]
    pub fn wlan_vdev_mlme_get_des_chan(vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_get_macaddr"]
    pub fn wlan_vdev_mlme_get_macaddr(vdev: *mut wlan_objmgr_vdev) -> *mut u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_get_opmode"]
    pub fn wlan_vdev_mlme_get_opmode(vdev: *mut wlan_objmgr_vdev) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_is_mlo_link_switch_in_progress"]
    pub fn wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev: *mut wlan_objmgr_vdev) -> bool;
    pub fn wma_cli_set2_command(vdev_id: i32, param_id: i32, sval1: u32, sval2: u32, vpdev: i32) -> i32;
    pub fn wma_config_debug_module_cmd(wmi_handle: *mut wmi_unified, param: u32, val: u32, module_id_bitmap: *mut u32, bitmap_len: u32) -> u32;
    pub fn wma_pasn_peer_create(psoc: *mut wlan_objmgr_psoc, peer_addr: *mut qdf_mac_addr, vdev_id: u8, pasn_peer_msg_type: u8) -> u32;
    pub fn wma_pasn_peer_delete_all_complete(vdev: *mut wlan_objmgr_vdev) -> u32;
    pub fn wma_pasn_peer_remove(psoc: *mut wlan_objmgr_psoc, peer_addr: *mut qdf_mac_addr, vdev_id: u8, no_fw_peer_delete: bool) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_align"]
    pub fn wmi_align(param: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_ap_attach_tlv"]
    pub fn wmi_ap_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_atf_attach_tlv"]
    pub fn wmi_atf_attach_tlv(wmi_handle: *mut wmi_unified);
    pub fn wmi_coap_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_d0wow_attach_tlv"]
    pub fn wmi_d0wow_attach_tlv(wmi_handle: *mut wmi_unified);
    pub fn wmi_dbr_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_enable_bcn_ratecode"]
    pub fn wmi_enable_bcn_ratecode(cmd_flag: *mut u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_extscan_attach_tlv"]
    pub fn wmi_extscan_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_extwow_attach_tlv"]
    pub fn wmi_extwow_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_id_to_name"]
    pub fn wmi_id_to_name(wmi_command: u32) -> *mut u8;
    pub fn wmi_mc_cp_stats_attach_tlv(wmi_handle: *mut wmi_unified);
    pub fn wmi_mlme_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_ocb_attach_tlv"]
    pub fn wmi_ocb_attach_tlv(wmi_handle: *mut wmi_unified);
    pub fn wmi_roam_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_smart_ant_attach_tlv"]
    pub fn wmi_smart_ant_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_specific_cmd_record"]
    pub fn wmi_specific_cmd_record(wmi_handle: *mut wmi_unified, id: u32, buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_specific_evt_record"]
    pub fn wmi_specific_evt_record(wmi_handle: *mut wmi_unified, id: u32, buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_vdev_map_to_num_vdevs"]
    pub fn wmi_vdev_map_to_num_vdevs(vdev_map: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_vdev_map_to_vdev_id"]
    pub fn wmi_vdev_map_to_vdev_id(vdev_map: u32, idx: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_wds_attach_tlv"]
    pub fn wmi_wds_attach_tlv(wmi_handle: *mut wmi_unified);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_wmi_wifi_radar_attach_tlv"]
    pub fn wmi_wifi_radar_attach_tlv(wmi_handle: *mut wmi_unified);
    // --- subsystem: string (4 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (10 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_spin_is_locked"]
    pub fn spin_is_locked(lock: *mut spinlock) -> i32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_1();
    pub fn __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_2();
    pub fn __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_3();
    pub fn __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_4();
    pub fn __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_5();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
}
