// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/src/wlan_p2p_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_check_oui_and_force_1x1(mut assoc_ie: *mut u8, mut assoc_ie_len: u32) -> bool {
    if (((!(!(assoc_ie).is_null()))) || ((!((assoc_ie_len) != 0)))) {
        return ((0 as i32)) != 0;
    }
    return p2p_check_oui_and_force_1x1(assoc_ie, assoc_ie_len);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_cleanup_roc_by_vdev(mut vdev: *mut wlan_objmgr_vdev, mut sync: bool) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev:%pK\0".as_ptr()) as *const u8), vdev);
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"null vdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_p2p_cleanup_roc_by_vdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"wlan_p2p_cleanup_roc_by_vdev\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return p2p_cleanup_roc(p2p_soc_obj, vdev, sync);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_status_connect(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_p2p_status_connect\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return p2p_status_connect(vdev);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_is_action_frame_of_p2p_type(mut data_buf: *mut u8, mut length: u32) -> bool {
    return p2p_is_action_frame_of_p2p_type(data_buf, length);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_check_and_force_scc_go_plus_go(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_p2p_check_and_force_scc_go_plus_go\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return p2p_check_and_force_scc_go_plus_go(psoc, vdev);
}

// source line 101
unsafe extern "C" fn wlan_p2p_abort_vdev_scan(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut req: *mut scan_cancel_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cancel_request);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((7 as i32)) as u32))) {
        return;
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(wlan_vdev_get_psoc(vdev), (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc object is NULL\0".as_ptr()) as *const u8), ((b"wlan_p2p_abort_vdev_scan\0".as_ptr()) as *const u8));
        return;
    }
    req = ((__qdf_mem_malloc((32u64), ((b"wlan_p2p_abort_vdev_scan\0".as_ptr()) as *const u8), (((120 as i32)) as u32))) as *mut scan_cancel_request);
    if (!(!(req).is_null())) {
        return;
    }
    (*(req)).vdev = vdev;
    ((*(req)).cancel_req).requester = (((*(p2p_soc_obj)).scan_req_id) as u32);
    ((*(req)).cancel_req).scan_id = (4294967295 as u32);
    ((*(req)).cancel_req).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    ((*(req)).cancel_req).req_type = (((2 as i32)) as u32);
    qdf_mtrace((((78 as i32)) as u32), (((21 as i32)) as u32), ((((*(req)).cancel_req).req_type) as u16), ((((*(req)).cancel_req).vdev_id) as u8), ((*(req)).cancel_req).scan_id);
    status = wlan_scan_cancel(req);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"abort scan, scan req id:%d, scan id:%d, status:%d\0".as_ptr()) as *const u8), ((*(req)).cancel_req).requester, ((*(req)).cancel_req).scan_id, status);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_abort_scan(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_p2p_abort_vdev_scan), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u8), (((15 as i32)) as u32));
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_parse_assoc_ie_for_device_info(mut assoc_ie: *const u8, mut assoc_ie_len: u32) -> *const u8 {
    if (((!(!(assoc_ie).is_null()))) || ((!((assoc_ie_len) != 0)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    return p2p_parse_assoc_ie_for_device_info(assoc_ie, assoc_ie_len);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_is_vdev_wfd_r2_mode(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return p2p_is_vdev_wfd_r2_mode(vdev);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_extract_ap_assist_dfs_params(mut vdev: *mut wlan_objmgr_vdev, mut ie: *const u8, mut ie_len: u16, mut is_connected: bool, mut freq: u32, mut is_self: bool) -> u32 {
    if (((!(!(ie).is_null()))) || ((!((ie_len) != 0)))) {
        return (0 as u32);
    }
    return p2p_extract_ap_assist_dfs_params(vdev, ie, ie_len, is_connected, freq, is_self);
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_fw_support_ap_assist_dfs_group(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return p2p_fw_support_ap_assist_dfs_group(psoc);
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_get_ap_assist_dfs_params(mut vdev: *mut wlan_objmgr_vdev, mut is_dfs_owner: *mut bool, mut is_valid_ap_assist: *mut bool, mut is_usr_restrict_csa: *mut bool, mut ap_bssid: *mut qdf_mac_addr, mut opclass: *mut u8, mut chan: *mut u8) -> u32 {
    return p2p_get_ap_assist_dfs_params(vdev, is_dfs_owner, is_valid_ap_assist, is_usr_restrict_csa, ap_bssid, opclass, chan);
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_check_ap_assist_dfs_group_go(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return p2p_check_ap_assist_dfs_group_go(vdev);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_validate_ap_assist_dfs_group(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return p2p_validate_ap_assist_dfs_group(vdev);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_psoc_priv_set_sta_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    p2p_psoc_priv_set_sta_vdev_id(psoc, vdev_id);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_psoc_priv_get_sta_vdev_id(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    return p2p_psoc_priv_get_sta_vdev_id(psoc);
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_del_random_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut rnd_cookie: u64) -> u32 {
    return p2p_del_random_mac(soc, vdev_id, rnd_cookie);
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_p2p_set_rand_mac_for_p2p_dev(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut freq: u32, mut rnd_cookie: u64, mut duration: u32) -> u32 {
    return p2p_set_rand_mac_for_p2p_dev(soc, vdev_id, freq, rnd_cookie, duration);
}

