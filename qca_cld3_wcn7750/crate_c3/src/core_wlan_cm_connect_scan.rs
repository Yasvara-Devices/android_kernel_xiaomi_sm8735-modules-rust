// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_connect_scan
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_connect_scan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn cm_fill_scan_req_for_no_candidates(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req, mut req: *mut scan_start_request) -> u32 {
    let mut ch_freq: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut status: u32 = (((4 as i32)) as u32);
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    ch_freq = ((*(cm_req)).req).chan_freq;
    if (!((ch_freq) != 0)) {
        ch_freq = ((*(cm_req)).req).chan_freq_hint;
    }
    if (ch_freq) != 0 {
        state = wlan_reg_get_channel_state_for_pwrmode(pdev, ch_freq, ((-1i128) as i32));
        if ((((state) == ((0 as u32)))) || (((state) == ((((4 as i32)) as u32))))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Invalid channel frequency\0".as_ptr()) as *const u8), ((b"cm_fill_scan_req_for_no_candidates\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
            status = (((4 as i32)) as u32);
            return status;
        }
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))).freq = ch_freq;
        (((*(req)).scan_req).chan_list).num_chan = (((1 as i32)) as u8);
    }
    ((*(req)).scan_req).num_bssid = (((1 as i32)) as u32);
    if qdf_is_macaddr_zero((((((&raw mut ((*(cm_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        qdf_set_macaddr_broadcast((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr));
    } else {
        qdf_copy_macaddr((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), (((((&raw mut ((*(cm_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    return (0 as u32);
}

// source line 76
unsafe extern "C" fn cm_fill_scan_req_for_nontx_partner_links(mut cm_req: *mut cm_connect_req, mut req: *mut scan_start_request) -> u32 {
    qdf_mem_copy((((((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list)) as *mut core::ffi::c_void), (((((&raw mut ((*(cm_req)).nontx_scan_req).chan_list)) as *mut chan_list)) as *const core::ffi::c_void), (((1228u64)) as u32));
    qdf_mem_copy((((((((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset(((0 as i32)) as isize))) as *mut hint_short_ssid)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(cm_req)).nontx_scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset(((0 as i32)) as isize))) as *mut hint_short_ssid)) as *const core::ffi::c_void), (((80u64)) as u32));
    ((*(req)).scan_req).num_hint_s_ssid = ((*(cm_req)).nontx_scan_req).num_hint_s_ssid;
    qdf_mem_copy((((((((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)).wrapping_offset(((0 as i32)) as isize))) as *mut hint_bssid)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(cm_req)).nontx_scan_req).hint_bssid)) as *mut hint_bssid)).wrapping_offset(((0 as i32)) as isize))) as *mut hint_bssid)) as *const core::ffi::c_void), (((120u64)) as u32));
    ((*(req)).scan_req).num_hint_bssid = ((*(cm_req)).nontx_scan_req).num_hint_bssid;
    qdf_mem_copy((((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(cm_req)).nontx_scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((24u64)) as u32));
    ((*(req)).scan_req).num_bssid = ((*(cm_req)).nontx_scan_req).num_bssid;
    return (0 as u32);
}

// source line 103
#[inline(always)]
unsafe extern "C" fn cm_fill_scan_bssid_ssid_freq(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req, mut req: *mut scan_start_request) -> u32 {
    if cm_is_nontx_scan_params_valid(cm_req) {
        return cm_fill_scan_req_for_nontx_partner_links(cm_req, req);
    }
    return cm_fill_scan_req_for_no_candidates(pdev, cm_ctx, cm_req, req);
}

// source line 124
unsafe extern "C" fn cm_fill_scan_req(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req, mut req: *mut scan_start_request) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    let mut status: u32 = (((4 as i32)) as u32);
    pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_fill_scan_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
        return status;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_fill_scan_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
        return status;
    }
    (*(cm_req)).scan_id = wlan_scan_get_scan_id(psoc);
    status = wlan_scan_init_default_params((*(cm_ctx)).vdev, req);
    if (((0 as u32)) != (status)) {
        return status;
    }
    ((*(req)).scan_req).scan_type = (((4 as i32)) as u32);
    ((*(req)).scan_req).scan_id = (*(cm_req)).scan_id;
    ((*(req)).scan_req).scan_req_id = (((*(cm_ctx)).scan_requester_id) as u32);
    scan_req_params::__bf_set_scan_f_passive((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
    scan_req_params::__bf_set_scan_f_bcast_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
    if ((((*(cm_req)).req).scan_ie).len) != 0 {
        (((*(req)).scan_req).extraie).ptr = ((__qdf_mem_malloc((((((*(cm_req)).req).scan_ie).len) as u64), ((b"cm_fill_scan_req\0".as_ptr()) as *const u8), (((160 as i32)) as u32))) as *mut u8);
        if (!(!((((*(req)).scan_req).extraie).ptr).is_null())) {
            status = (((2 as i32)) as u32);
            return status;
        }
        qdf_mem_copy((((((*(req)).scan_req).extraie).ptr) as *mut core::ffi::c_void), (((((*(cm_req)).req).scan_ie).ptr) as *const core::ffi::c_void), (((*(cm_req)).req).scan_ie).len);
        (((*(req)).scan_req).extraie).len = (((*(cm_req)).req).scan_ie).len;
    }
    if ((wlan_vdev_mlme_get_opmode((*(cm_ctx)).vdev)) == ((((2 as i32)) as u32))) {
        ((*(req)).scan_req).scan_priority = (((3 as i32)) as u32);
    }
    status = cm_fill_scan_bssid_ssid_freq(pdev, cm_ctx, cm_req, req);
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (((((((*(cm_req)).req).ssid).length) as i32)) > ((32 as i32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Wrong ssid length %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, (((((*(cm_req)).req).ssid).length) as i32));
        status = (((4 as i32)) as u32);
        return status;
    }
    ((*(req)).scan_req).num_ssids = (((1 as i32)) as u32);
    qdf_mem_copy((((((&raw mut ((*((((&raw mut ((*(req)).scan_req).ssid)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))).ssid)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut (((*(cm_req)).req).ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), (((((*(cm_req)).req).ssid).length) as u32));
    ((*((((&raw mut ((*(req)).scan_req).ssid)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))).length = (((*(cm_req)).req).ssid).length;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Connect scan for %.*s\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ((((*((((&raw mut ((*(req)).scan_req).ssid)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))).length) as i32), (((&raw mut ((*((((&raw mut ((*(req)).scan_req).ssid)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))).ssid)) as *mut u8));
    ((*(req)).scan_req).max_scan_time = (((10000 as i32)) as u32);
    return status;
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_scan_start(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut scan_req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    '__lbl_scan_err: {
        status = (((4 as i32)) as u32);
        scan_req = ((__qdf_mem_malloc((2288u64), ((b"cm_connect_scan_start\0".as_ptr()) as *const u8), (((211 as i32)) as u32))) as *mut scan_start_request);
        if (!(!(scan_req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_scan_err;
        }
        status = cm_fill_scan_req(cm_ctx, cm_req, scan_req);
        if (((0 as u32)) != (status)) {
            if !((((*(scan_req)).scan_req).extraie).ptr).is_null() {
                __qdf_mem_free((((((*(scan_req)).scan_req).extraie).ptr) as *mut core::ffi::c_void));
                (((*(scan_req)).scan_req).extraie).len = (0 as u32);
                (((*(scan_req)).scan_req).extraie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            __qdf_mem_free(((scan_req) as *mut core::ffi::c_void));
            break '__lbl_scan_err;
        }
        status = wlan_scan_start(scan_req);
    } // label: scan_err
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to initiate scan with status: %d\0".as_ptr()) as *const u8), ((b"cm_connect_scan_start\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id, status);
        status = cm_sm_deliver_event_sync(cm_ctx, (((3 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(cm_req)).scan_id)) as *mut u32)) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            cm_connect_handle_event_post_fail(cm_ctx, (*(cm_req)).cm_id);
        }
    }
    return status;
    0 as u32
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_scan_resp(mut cm_ctx: *mut cnx_mgr, mut scan_id: *mut u32, mut status: u32) -> u32 {
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut reason: u32 = 0 as u32;
    '__lbl_scan_failure: {
        cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
        reason = (((14 as i32)) as u32);
        if (!(((*(scan_id))) != 0)) {
            return (((16 as i32)) as u32);
        }
        cm_req = cm_get_req_by_scan_id(cm_ctx, (*(scan_id)));
        if (!(!(cm_req).is_null())) {
            return (((16 as i32)) as u32);
        }
        if (((0 as u32)) != (status)) {
            reason = (((1 as i32)) as u32);
            break '__lbl_scan_failure;
        }
        cm_connect_start(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
        return (0 as u32);
    } // label: scan_failure
    return cm_send_connect_start_fail(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req), reason);
    0 as u32
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_scan_cb(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut arg: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((arg) as *mut cnx_mgr);
    let mut cm_id: u32 = (4294967295 as u32);
    let mut success: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    if (!(util_is_scan_completed(event, (((&raw mut (success))) as *mut bool)))) {
        return;
    }
    status = cm_sm_deliver_event(vdev, (((2 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(event)).scan_id)) as *mut u32)) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        cm_id = cm_get_cm_id_by_scan_id(cm_ctx, (*(event)).scan_id);
        if ((cm_id) != ((4294967295 as u32))) {
            cm_connect_handle_event_post_fail(cm_ctx, cm_id);
        }
    }
}

