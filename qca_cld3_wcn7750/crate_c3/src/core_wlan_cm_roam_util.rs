// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_roam_util
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_roam_req_mem(mut roam_req: *mut cm_roam_req) {
    if !((*(roam_req)).candidate_list).is_null() {
        wlan_scan_purge_results((*(roam_req)).candidate_list);
    }
}

// source line 35
unsafe extern "C" fn cm_fill_roam_vdev_crypto_params(mut cm_ctx: *mut cnx_mgr, mut req: *mut wlan_cm_connect_req) {
    cm_fill_vdev_crypto_params(cm_ctx, req);
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_check_and_prepare_roam_req(mut cm_ctx: *mut cnx_mgr, mut connect_req: *mut cm_connect_req, mut roam_req: *mut *mut cm_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut req: *mut wlan_cm_connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut bss_mld_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    let mut ssid: wlan_ssid = core::mem::zeroed::<wlan_ssid>();
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut req_ptr: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut freq: u32 = (0 as u32);
    if (!(cm_is_roam_enabled(wlan_vdev_get_psoc((*(cm_ctx)).vdev)))) {
        return (((11 as i32)) as u32);
    }
    cm_req = { {
}
(((((((connect_req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
    req = (((&raw mut (*(connect_req)).req)) as *mut wlan_cm_connect_req);
    if ((*(req)).chan_freq) != 0 {
        freq = (*(req)).chan_freq;
    } else {
        if ((*(req)).chan_freq_hint) != 0 {
            freq = (*(req)).chan_freq_hint;
        }
    }
    if (!(cm_is_connect_req_reassoc(req))) {
        return (((16 as i32)) as u32);
    }
    wlan_vdev_get_bss_peer_mac((*(cm_ctx)).vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    if (!(qdf_is_macaddr_equal((((((&raw mut (*(req)).prev_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"BSSID didn't matched: bssid: %pM prev bssid: %pM\0".as_ptr()) as *const u8), (((&raw mut (bssid).bytes)) as *mut u8), (((&raw mut ((*(req)).prev_bssid).bytes)) as *mut u8));
        status = wlan_vdev_get_bss_peer_mld_mac((*(cm_ctx)).vdev, (((&raw mut (bss_mld_addr))) as *mut qdf_mac_addr));
        if (!((((((0 as u32)) == (status))) && ((((qdf_is_macaddr_equal((((((&raw mut (*(req)).prev_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (bss_mld_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"BSSID didn't matched: bss mld: %pM prev bssid: %pM\0".as_ptr()) as *const u8), (((&raw mut (bss_mld_addr).bytes)) as *mut u8), (((&raw mut ((*(req)).prev_bssid).bytes)) as *mut u8));
            return (((16 as i32)) as u32);
        }
    }
    status = wlan_vdev_mlme_get_ssid((*(cm_ctx)).vdev, (((&raw mut (ssid).ssid)) as *mut u8), (((&raw mut (ssid).length)) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get ssid\0".as_ptr()) as *const u8), ((b"cm_check_and_prepare_roam_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((((ssid).length) as i32)) != (((((*(req)).ssid).length) as i32)))) || ((qdf_mem_cmp((((((&raw mut (ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(req)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), (((ssid).length) as u64))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"SSID didn't matched: self ssid: \"%.*s\", ssid in req: \"%.*s\"\0".as_ptr()) as *const u8), (((ssid).length) as i32), (((&raw mut (ssid).ssid)) as *mut u8), ((((*(req)).ssid).length) as i32), (((&raw mut ((*(req)).ssid).ssid)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    (*(roam_req)) = ((__qdf_mem_malloc((2536u64), ((b"cm_check_and_prepare_roam_req\0".as_ptr()) as *const u8), (((105 as i32)) as u32))) as *mut cm_req);
    if (!(!((*(roam_req))).is_null())) {
        return (((2 as i32)) as u32);
    }
    req_ptr = (*(roam_req));
    if (!(qdf_is_macaddr_zero((((((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        qdf_copy_macaddr((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req_ptr) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    } else {
        qdf_copy_macaddr((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req_ptr) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(req)).bssid_hint)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    qdf_copy_macaddr((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req_ptr) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).prev_bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(req)).prev_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    cm_fill_roam_vdev_crypto_params(cm_ctx, (((&raw mut (*(connect_req)).req)) as *mut wlan_cm_connect_req));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req_ptr) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).chan_freq)) as *mut u32, freq);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req_ptr) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *mut u32, (((1 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req_ptr) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).crypto)) as *mut wlan_cm_connect_crypto_info)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).crypto)) as *mut wlan_cm_connect_crypto_info)) as *const core::ffi::c_void), (((80u64)) as u32));
    cm_free_connect_req_mem(connect_req);
    __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_add_roam_req_to_list(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req) -> u32 {
    let mut status: u32 = 0 as u32;
    core::ptr::write_unaligned(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).cm_id)) as *mut u32, cm_get_cm_id(cm_ctx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *const u32)));
    (*(cm_req)).cm_id = core::ptr::read_unaligned(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).cm_id)) as *const u32);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).vdev_id)) as *mut u8, wlan_vdev_get_id((*(cm_ctx)).vdev));
    status = cm_add_req_to_list_and_indicate_osif(cm_ctx, cm_req, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *const u32));
    return status;
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fill_bss_info_in_roam_rsp_by_cm_id(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    let mut req: *mut wlan_cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_req);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    if ((prefix) != ((((251658240 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) != (cm_id)) {
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            continue '__kf_loop_1;
        }
        status = (0 as u32);
        req = (((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req);
        (*(resp)).freq = (*(req)).chan_freq;
        wlan_vdev_mlme_get_ssid((*(cm_ctx)).vdev, (((&raw mut ((*(resp)).ssid).ssid)) as *mut u8), (((&raw mut ((*(resp)).ssid).length)) as *mut u8));
        if qdf_is_macaddr_zero((((((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            break '__kf_loop_1;
        }
        candidate = core::ptr::read_unaligned(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).cur_candidate)) as *const *mut scan_cache_node);
        qdf_copy_macaddr((((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        if !(candidate).is_null() {
            entry = (*(candidate)).entry;
            cm_connect_resp_fill_mld_addr_from_candidate((*(cm_ctx)).vdev, entry, resp);
        }
        break '__kf_loop_1;
    }
    cm_req_lock_release(cm_ctx);
    return status;
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_roam_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if (((((cm_roam_offload_enabled(psoc)) as i32)) != 0) || ((((cm_is_host_roam_enabled()) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop_ret((((104 as i32)) as u32), ((b"All roam mode (offload %d, host %d) are disabled\0".as_ptr()) as *const u8), ((cm_roam_offload_enabled(psoc)) as i32), ((cm_is_host_roam_enabled()) as i32));
    return ((0 as i32)) != 0;
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_first_roam_command(mut vdev: *mut wlan_objmgr_vdev) -> *mut cm_roam_req {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut cm_id_prefix: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_first_roam_command\0".as_ptr()) as *const u8), (((260 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        cm_id_prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
        if ((cm_id_prefix) == ((((251658240 as i32)) as u32))) {
            cm_req_lock_release(cm_ctx);
            return ((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
}

