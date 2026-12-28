// ===========================================================================
// LAYER 1: Module Core Logic — wifi_pos_pasn_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/src/wifi_pos_pasn_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_pasn_peer_count(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_get_pasn_peer_count\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (*(vdev_pos_obj)).num_pasn_peers;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_update_pasn_peer_count(mut vdev: *mut wlan_objmgr_vdev, mut is_increment: bool) {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_update_pasn_peer_count\0".as_ptr()) as *const u8));
        return;
    }
    if is_increment {
        { let __lp = ((&raw mut (*(vdev_pos_obj)).num_pasn_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if ((*(vdev_pos_obj)).num_pasn_peers) != 0 {
            { let __lp = ((&raw mut (*(vdev_pos_obj)).num_pasn_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Pasn peer count:%d\0".as_ptr()) as *const u8), (((*(vdev_pos_obj)).num_pasn_peers) as i32));
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_11az_failed_peers(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut pasn_context: *mut wifi_pos_11az_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_11az_context);
    let mut i: u8 = 0 as u8;
    '__lbl_add_failed_peer: {
        vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
        if (!(!(vdev_pos_obj).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_11az_failed_peers\0".as_ptr()) as *const u8));
            return;
        }
        pasn_context = (((&raw mut (*(vdev_pos_obj)).pasn_context)) as *mut wifi_pos_11az_context);
        if (!(((*(pasn_context)).num_failed_peers) != 0)) {
            break '__lbl_add_failed_peer;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
                if qdf_is_macaddr_equal(((mac_addr) as *const qdf_mac_addr), (((((((((&raw mut (*(pasn_context)).failed_peer_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    __qdf_trace_noop((((37 as i32)) as u32), ((b"Peer: %pM already exists in failed list\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
                    return;
                }
            }
        }
    } // label: add_failed_peer
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_2; }
            if qdf_is_macaddr_broadcast((((((((((&raw mut (*(pasn_context)).failed_peer_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                qdf_copy_macaddr((((((((&raw mut (*(pasn_context)).failed_peer_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr), ((mac_addr) as *const qdf_mac_addr));
                { let __lp = ((&raw mut (*(pasn_context)).num_failed_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __qdf_trace_noop((((37 as i32)) as u32), ((b"Added failed peer: %pM at idx[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8), ((i) as i32));
                return;
            }
        }
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Not able to set failed peer\0".as_ptr()) as *const u8));
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_add_peer_to_list(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_pasn_request, mut is_peer_create_required: bool) {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut pasn_context: *mut wifi_pos_11az_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_11az_context);
    let mut secure_list: *mut wlan_pasn_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_request);
    let mut unsecure_list: *mut wlan_pasn_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_request);
    let mut dst_entry: *mut wlan_pasn_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_request);
    let mut i: u8 = 0 as u8;
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_add_peer_to_list\0".as_ptr()) as *const u8));
        return;
    }
    pasn_context = (((&raw mut (*(vdev_pos_obj)).pasn_context)) as *mut wifi_pos_11az_context);
    secure_list = (((&raw mut (*(pasn_context)).secure_peer_list)) as *mut wlan_pasn_request);
    unsecure_list = (((&raw mut (*(pasn_context)).unsecure_peer_list)) as *mut wlan_pasn_request);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (((*(req)).peer_type) == ((((1 as i32)) as u32))) {
                dst_entry = ((((secure_list).wrapping_offset((i) as isize))) as *mut wlan_pasn_request);
            } else {
                dst_entry = ((((unsecure_list).wrapping_offset((i) as isize))) as *mut wlan_pasn_request);
            }
            if (!(qdf_is_macaddr_broadcast((((((&raw mut (*(dst_entry)).peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                continue '__kf_loop_1;
            }
            (*(dst_entry)) = (*(req));
            if is_peer_create_required {
                { let __lp = ((&raw mut (*(pasn_context)).num_pending_peer_creation)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if (((*(req)).peer_type) == ((((1 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(pasn_context)).num_secure_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                { let __lp = ((&raw mut (*(pasn_context)).num_unsecure_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            __qdf_trace_noop((((37 as i32)) as u32), ((b"Added %s peer: %pM at idx[%d]\0".as_ptr()) as *const u8), (if (((*(req)).peer_type) == ((((1 as i32)) as u32))) { ((b"secure\0".as_ptr()) as *mut u8) } else { ((b"insecure\0".as_ptr()) as *mut u8) }), (((&raw mut ((*(dst_entry)).peer_mac).bytes)) as *mut u8), ((i) as i32));
            break '__kf_loop_1;
        }
    }
}

// source line 175
unsafe extern "C" fn wifi_pos_move_peers_to_fail_list(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr, mut peer_type: u32) {
    let mut i: u8 = 0 as u8;
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut pasn_context: *mut wifi_pos_11az_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_11az_context);
    let mut secure_list: *mut wlan_pasn_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_request);
    let mut unsecure_list: *mut wlan_pasn_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_request);
    let mut list: *mut wlan_pasn_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_request);
    let mut entry_to_copy: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_move_peers_to_fail_list\0".as_ptr()) as *const u8));
        return;
    }
    pasn_context = (((&raw mut (*(vdev_pos_obj)).pasn_context)) as *mut wifi_pos_11az_context);
    if qdf_is_macaddr_broadcast(((peer_mac) as *const qdf_mac_addr)) {
        if ((peer_type) == ((((1 as i32)) as u32))) {
            list = (((&raw mut (*(pasn_context)).secure_peer_list)) as *mut wlan_pasn_request);
        } else {
            if ((peer_type) == ((0 as u32))) {
                list = (((&raw mut (*(pasn_context)).unsecure_peer_list)) as *mut wlan_pasn_request);
            }
        }
        if (!(!(list).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Valid list exists\0".as_ptr()) as *const u8), ((b"wifi_pos_move_peers_to_fail_list\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
                if (!(qdf_is_macaddr_broadcast((((((&raw mut ((*(list).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                    wifi_pos_set_11az_failed_peers(vdev, (((&raw mut ((*(list).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
                    qdf_set_macaddr_broadcast((((&raw mut ((*(list).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
                }
            }
        }
        return;
    }
    secure_list = (((&raw mut (*(pasn_context)).secure_peer_list)) as *mut wlan_pasn_request);
    unsecure_list = (((&raw mut (*(pasn_context)).unsecure_peer_list)) as *mut wlan_pasn_request);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_2; }
            if qdf_is_macaddr_equal(((peer_mac) as *const qdf_mac_addr), (((((&raw mut ((*(secure_list).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                entry_to_copy = ((*(secure_list).wrapping_offset((i) as isize))).peer_mac;
                qdf_set_macaddr_broadcast((((&raw mut ((*(secure_list).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
                { let __lp = ((&raw mut (*(pasn_context)).num_secure_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            } else {
                if qdf_is_macaddr_equal(((peer_mac) as *const qdf_mac_addr), (((((&raw mut ((*(unsecure_list).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    entry_to_copy = ((*(unsecure_list).wrapping_offset((i) as isize))).peer_mac;
                    qdf_set_macaddr_broadcast((((&raw mut ((*(unsecure_list).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
                    { let __lp = ((&raw mut (*(pasn_context)).num_unsecure_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                } else {
                    continue '__kf_loop_2;
                }
            }
            wifi_pos_set_11az_failed_peers(vdev, (((&raw mut (entry_to_copy))) as *mut qdf_mac_addr));
            break '__kf_loop_2;
        }
    }
}

// source line 259
unsafe extern "C" fn wifi_pos_request_external_pasn_auth(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut peer_list: *mut wlan_pasn_request, mut num_peers: u8) -> u32 {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut osif_cb: *mut wifi_pos_osif_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_osif_ops);
    let mut status: u32 = 0 as u32;
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    osif_cb = wifi_pos_get_osif_callbacks();
    if (((!(!(osif_cb).is_null()))) || ((!(((*(osif_cb)).osif_initiate_pasn_cb).is_some())))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OSIF %s cb is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_request_external_pasn_auth\0".as_ptr()) as *const u8), (if (!(!(osif_cb).is_null())) { ((b"\0".as_ptr()) as *mut u8) } else { ((b"PASN\0".as_ptr()) as *mut u8) }));
        return (((16 as i32)) as u32);
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_request_external_pasn_auth\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = (((*(osif_cb)).osif_initiate_pasn_cb).unwrap_unchecked())(vdev, peer_list, num_peers, ((1 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Initiate PASN auth failed\0".as_ptr()) as *const u8), ((b"wifi_pos_request_external_pasn_auth\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 293
unsafe extern "C" fn wifi_pos_request_flush_pasn_keys(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut peer_list: *mut wlan_pasn_request, mut num_peers: u8) -> u32 {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut osif_cb: *mut wifi_pos_osif_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_osif_ops);
    let mut status: u32 = 0 as u32;
    osif_cb = wifi_pos_get_osif_callbacks();
    if (((!(!(osif_cb).is_null()))) || ((!(((*(osif_cb)).osif_initiate_pasn_cb).is_some())))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OSIF %s cb is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_request_flush_pasn_keys\0".as_ptr()) as *const u8), (if (!(!(osif_cb).is_null())) { ((b"\0".as_ptr()) as *mut u8) } else { ((b"PASN\0".as_ptr()) as *mut u8) }));
        return (((16 as i32)) as u32);
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_request_flush_pasn_keys\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = (((*(osif_cb)).osif_initiate_pasn_cb).unwrap_unchecked())(vdev, peer_list, num_peers, ((0 as i32)) != 0);
    return status;
}

// source line 322
unsafe extern "C" fn wifi_pos_check_and_initiate_pasn_authentication(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut pasn_ctx: *mut wifi_pos_11az_context) -> u32 {
    let mut bcast_mac: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    let mut status: u32 = 0 as u32;
    if ((((((*(pasn_ctx)).num_pending_peer_creation) as i32)) != 0) || ((!(((*(pasn_ctx)).num_secure_peers) != 0)))) {
        return (0 as u32);
    }
    status = wifi_pos_request_external_pasn_auth(psoc, vdev, (((&raw mut (*(pasn_ctx)).secure_peer_list)) as *mut wlan_pasn_request), (*(pasn_ctx)).num_secure_peers);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Initiate Pasn Authentication failed\0".as_ptr()) as *const u8), ((b"wifi_pos_check_and_initiate_pasn_authentication\0".as_ptr()) as *const u8));
        wifi_pos_move_peers_to_fail_list(vdev, (((&raw mut (bcast_mac))) as *mut qdf_mac_addr), (((1 as i32)) as u32));
    }
    return status;
}

// source line 346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_handle_ranging_peer_create(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wlan_pasn_request, mut vdev_id: u8, mut total_entries: u8) -> u32 {
    let mut legacy_cb: *mut wifi_pos_legacy_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_legacy_ops);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut pasn_context: *mut wifi_pos_11az_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_11az_context);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    '__lbl_end: {
        status = (0 as u32);
        legacy_cb = wifi_pos_get_legacy_ops();
        if (((!(!(legacy_cb).is_null()))) || ((!(((*(legacy_cb)).pasn_peer_create_cb).is_some())))) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: legacy callbacks is not registered\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_create\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((13 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev object is null\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_create\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((37 as i32)) as u32), ((b"vdev:%d PASN peer create request received. Num peers:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((total_entries) as i32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((total_entries) as i32)))) { break '__kf_loop_1; }
                peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (((*(req).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8), (((13 as i32)) as u32));
                if ((!(peer).is_null()) && (((wlan_peer_get_peer_type(peer)) == ((((12 as i32)) as u32))))) {
                    __qdf_trace_noop((((37 as i32)) as u32), ((b"PASN Peer: %pMalready exists\0".as_ptr()) as *const u8), (((&raw mut (((*(req).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8));
                    wifi_pos_add_peer_to_list(vdev, ((((req).wrapping_offset((i) as isize))) as *mut wlan_pasn_request), ((0 as i32)) != 0);
                    if ((*(req).wrapping_offset((i) as isize))).is_ltf_keyseed_required {
                        wifi_pos_set_peer_ltf_keyseed_required(peer, ((1 as i32)) != 0);
                    } else {
                        wifi_pos_set_peer_ltf_keyseed_required(peer, ((0 as i32)) != 0);
                    }
                    wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
                    continue '__kf_loop_1;
                } else {
                    if !(peer).is_null() {
                        __qdf_trace_noop((((37 as i32)) as u32), ((b"Peer: %pMof type:%d already exist\0".as_ptr()) as *const u8), (((&raw mut (((*(req).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8), wlan_peer_get_peer_type(peer));
                        wifi_pos_set_11az_failed_peers(vdev, (((&raw mut ((*(req).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
                        wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
                        continue '__kf_loop_1;
                    }
                }
                status = (((*(legacy_cb)).pasn_peer_create_cb).unwrap_unchecked())(psoc, (((&raw mut ((*(req).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr), vdev_id);
                if (((0 as u32)) != (status)) {
                    wifi_pos_set_11az_failed_peers(vdev, (((&raw mut ((*(req).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
                    continue '__kf_loop_1;
                }
                wifi_pos_update_pasn_peer_count(vdev, ((1 as i32)) != 0);
                if ((*(req).wrapping_offset((i) as isize))).is_ltf_keyseed_required {
                    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (((*(req).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8), (((13 as i32)) as u32));
                    if !(peer).is_null() {
                        wifi_pos_set_peer_ltf_keyseed_required(peer, ((1 as i32)) != 0);
                        wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
                    }
                }
                if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
                    wifi_pos_add_peer_to_list(vdev, ((((req).wrapping_offset((i) as isize))) as *mut wlan_pasn_request), ((1 as i32)) != 0);
                }
            }
        }
        if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
            break '__lbl_end;
        }
        vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
        if (!(!(vdev_pos_obj).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_create\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
            return (((16 as i32)) as u32);
        }
        pasn_context = (((&raw mut (*(vdev_pos_obj)).pasn_context)) as *mut wifi_pos_11az_context);
        status = wifi_pos_check_and_initiate_pasn_authentication(psoc, vdev, pasn_context);
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
    return status;
    0 as u32
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_handle_ranging_peer_create_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut peer_create_status: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut pasn_context: *mut wifi_pos_11az_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_11az_context);
    let mut status: u32 = (0 as u32);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((13 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev object is null\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_create_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_create_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pasn_context = (((&raw mut (*(vdev_pos_obj)).pasn_context)) as *mut wifi_pos_11az_context);
    if ((*(pasn_context)).num_pending_peer_creation) != 0 {
        { let __lp = ((&raw mut (*(pasn_context)).num_pending_peer_creation)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Received peer create response for %pM status:%d pending_count:%d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8), ((peer_create_status) as i32), (((*(pasn_context)).num_pending_peer_creation) as i32));
    if (peer_create_status) != 0 {
        wifi_pos_move_peers_to_fail_list(vdev, peer_mac, (((2 as i32)) as u32));
        wifi_pos_update_pasn_peer_count(vdev, ((0 as i32)) != 0);
    }
    status = wifi_pos_check_and_initiate_pasn_authentication(psoc, vdev, pasn_context);
    wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
    return (0 as u32);
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_handle_ranging_peer_delete(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wlan_pasn_request, mut vdev_id: u8, mut total_entries: u8) -> u32 {
    let mut legacy_cb: *mut wifi_pos_legacy_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_legacy_ops);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut del_peer_list: *mut wlan_pasn_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_request);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut no_fw_peer_delete: bool = false;
    let mut peer_count: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_no_peer: {
        peer_count = (0 as u8);
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((13 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev object is null\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_delete\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
        if (!(!(vdev_pos_obj).is_null())) {
            wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_delete\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (*(vdev_pos_obj)).is_delete_all_pasn_peer_in_progress {
            wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev delete all peer in progress. Ignore individual peer delete\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_delete\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
        legacy_cb = wifi_pos_get_legacy_ops();
        if (((!(!(legacy_cb).is_null()))) || ((!(((*(legacy_cb)).pasn_peer_delete_cb).is_some())))) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: legacy callback is not registered\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_delete\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        del_peer_list = ((__qdf_mem_malloc((((24u64)).wrapping_mul(((total_entries) as u64))), ((b"wifi_pos_handle_ranging_peer_delete\0".as_ptr()) as *const u8), (((550 as i32)) as u32))) as *mut wlan_pasn_request);
        if (!(!(del_peer_list).is_null())) {
            return (((2 as i32)) as u32);
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((total_entries) as i32)))) { break '__kf_loop_1; }
                peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (((*(req).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8), (((13 as i32)) as u32));
                if ((!(peer).is_null()) && (((wlan_peer_get_peer_type(peer)) == ((((12 as i32)) as u32))))) {
                    no_fw_peer_delete = (((((((*(req).wrapping_offset((i) as isize))).control_flags) as i32)) & ((1 as i32)))) != 0;
                    __qdf_trace_noop((((37 as i32)) as u32), ((b"Delete PASN Peer: %pM\0".as_ptr()) as *const u8), (((&raw mut (((*(req).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8));
                    (*(del_peer_list).wrapping_offset((peer_count) as isize)) = (*(req).wrapping_offset((i) as isize));
                    { let __old = peer_count; let __nv = (__old).wrapping_add(1); peer_count = __nv; __old };
                    status = (((*(legacy_cb)).pasn_peer_delete_cb).unwrap_unchecked())(psoc, (((&raw mut ((*(req).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr), vdev_id, no_fw_peer_delete);
                    wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
                    continue '__kf_loop_1;
                } else {
                    __qdf_trace_noop((((37 as i32)) as u32), ((b"PASN Peer: %pMdoesn't exist\0".as_ptr()) as *const u8), (((&raw mut (((*(req).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8));
                    if !(peer).is_null() {
                        wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
                    }
                    continue '__kf_loop_1;
                }
            }
        }
        if (!((peer_count) != 0)) {
            __qdf_trace_noop((((37 as i32)) as u32), ((b"No Peers to delete \0".as_ptr()) as *const u8));
            break '__lbl_no_peer;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((13 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev object is null\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_delete\0".as_ptr()) as *const u8));
            __qdf_mem_free(((del_peer_list) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        status = wifi_pos_request_flush_pasn_keys(psoc, vdev, del_peer_list, peer_count);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to indicate peer deauth to userspace\0".as_ptr()) as *const u8), ((b"wifi_pos_handle_ranging_peer_delete\0".as_ptr()) as *const u8));
        }
        wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
    } // label: no_peer
    __qdf_mem_free(((del_peer_list) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_send_pasn_auth_status(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut wlan_pasn_auth_status) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_tx_ops);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = (*(data)).vdev_id;
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut pasn_context: *mut wifi_pos_11az_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_11az_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut failed_peers_counter: u8 = (0 as u8);
    let mut total_peers_to_fill: u8 = (0 as u8);
    tx_ops = wifi_pos_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).send_rtt_pasn_auth_status).is_some())))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"wifi_pos_send_pasn_auth_status\0".as_ptr()) as *const u8), (if !(tx_ops).is_null() { ((b"Tx_ops\0".as_ptr()) as *mut u8) } else { ((b"send_auth_status cb\0".as_ptr()) as *mut u8) }));
        return (((16 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((13 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_send_pasn_auth_status\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_send_pasn_auth_status\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    pasn_context = (((&raw mut (*(vdev_pos_obj)).pasn_context)) as *mut wifi_pos_11az_context);
    total_peers_to_fill = (((((((*(data)).num_peers) as i32)).wrapping_add((((*(pasn_context)).num_failed_peers) as i32)))) as u8);
    if ((((total_peers_to_fill) as i32)) > ((16 as i32))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: auth and failed peers %d exceeds max %d\0".as_ptr()) as *const u8), ((b"wifi_pos_send_pasn_auth_status\0".as_ptr()) as *const u8), ((total_peers_to_fill) as i32), (16 as i32));
        total_peers_to_fill = (((16 as i32)) as u8);
    }
    {
        i = (*(data)).num_peers;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_peers_to_fill) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).peer_mac = (*((((&raw mut (*(pasn_context)).failed_peer_list)) as *mut qdf_mac_addr)).wrapping_offset((failed_peers_counter) as isize));
            ((*((((&raw mut (*(data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).status = (((2 as i32)) as u32);
            { let __old = failed_peers_counter; let __nv = (__old).wrapping_add(1); failed_peers_counter = __nv; __old };
            if ((((failed_peers_counter) as i32)) >= ((((*(pasn_context)).num_failed_peers) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    status = (((*(tx_ops)).send_rtt_pasn_auth_status).unwrap_unchecked())(psoc, data);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send PASN authentication status\0".as_ptr()) as *const u8), ((b"wifi_pos_send_pasn_auth_status\0".as_ptr()) as *const u8));
    }
    wifi_pos_init_11az_context(vdev_pos_obj);
    wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
    return status;
}

// source line 675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_send_pasn_peer_deauth(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_tx_ops);
    let mut status: u32 = 0 as u32;
    tx_ops = wifi_pos_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).send_rtt_pasn_deauth).is_some())))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"wifi_pos_send_pasn_peer_deauth\0".as_ptr()) as *const u8), (if !(tx_ops).is_null() { ((b"Tx_ops\0".as_ptr()) as *mut u8) } else { ((b"send_pasn deauth cb\0".as_ptr()) as *mut u8) }));
        return (((16 as i32)) as u32);
    }
    status = (((*(tx_ops)).send_rtt_pasn_deauth).unwrap_unchecked())(psoc, peer_mac);
    return status;
}

// source line 694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_peer_ltf_keyseed_required(mut peer: *mut wlan_objmgr_peer, mut value: bool) -> u32 {
    let mut peer_priv: *mut wlan_wifi_pos_peer_priv_obj = wifi_pos_get_peer_private_object(peer);
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer private object is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_peer_ltf_keyseed_required\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(peer_priv)).is_ltf_keyseed_required = value;
    __qdf_trace_noop((((37 as i32)) as u32), ((b"peer_mac:%pM value:%d\0".as_ptr()) as *const u8), wlan_peer_get_macaddr(peer), ((value) as i32));
    return (0 as u32);
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_is_ltf_keyseed_required_for_peer(mut peer: *mut wlan_objmgr_peer) -> bool {
    let mut peer_priv: *mut wlan_wifi_pos_peer_priv_obj = wifi_pos_get_peer_private_object(peer);
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer private object is null\0".as_ptr()) as *const u8), ((b"wifi_pos_is_ltf_keyseed_required_for_peer\0".as_ptr()) as *const u8));
        return ((16 as i32)) != 0;
    }
    return (*(peer_priv)).is_ltf_keyseed_required;
}

// source line 726
unsafe extern "C" fn wifi_pos_delete_objmgr_ranging_peer(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((object) as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = ((arg) as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut peer_vdev_id: u8 = 0 as u8;
    let mut peer_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_delete_objmgr_ranging_peer\0".as_ptr()) as *const u8));
        return;
    }
    peer_type = wlan_peer_get_peer_type(peer);
    if ((peer_type) != ((((12 as i32)) as u32))) {
        return;
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_delete_objmgr_ranging_peer\0".as_ptr()) as *const u8));
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    peer_vdev_id = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
    if ((((vdev_id) as i32)) != (((peer_vdev_id) as i32))) {
        return;
    }
    status = wlan_objmgr_peer_obj_delete(peer);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to delete peer\0".as_ptr()) as *const u8), ((b"wifi_pos_delete_objmgr_ranging_peer\0".as_ptr()) as *const u8));
    }
    wifi_pos_update_pasn_peer_count(vdev, ((0 as i32)) != 0);
}

// source line 762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_cleanup_pasn_peers(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Iterate and delete PASN peers\0".as_ptr()) as *const u8));
    status = wlan_objmgr_iterate_obj_list(psoc, (((3 as i32)) as u32), Some(wifi_pos_delete_objmgr_ranging_peer), ((vdev) as *mut core::ffi::c_void), (0 as u8), (((13 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Delete objmgr peers failed\0".as_ptr()) as *const u8), ((b"wifi_pos_cleanup_pasn_peers\0".as_ptr()) as *const u8));
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if !(vdev_pos_obj).is_null() {
        (*(vdev_pos_obj)).num_pasn_peers = (0 as u8);
    }
    return status;
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_vdev_delete_all_ranging_peers(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut param: peer_delete_all_params = core::mem::zeroed::<peer_delete_all_params>();
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_delete_all_ranging_peers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(vdev_pos_obj)).num_pasn_peers) != 0)) {
        return (0 as u32);
    }
    (*(vdev_pos_obj)).is_delete_all_pasn_peer_in_progress = ((1 as i32)) != 0;
    (param).vdev_id = wlan_vdev_get_id(vdev);
    (param).peer_type_bitmap = (((4096 as u64)) as u32);
    status = tgt_vdev_mgr_peer_delete_all_send(vdev, (((&raw mut (param))) as *mut peer_delete_all_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send vdev delete all peers failed\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_delete_all_ranging_peers\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_vdev_delete_all_ranging_peers_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut legacy_cb: *mut wifi_pos_legacy_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_legacy_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((13 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  VDEV is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_delete_all_ranging_peers_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_delete_all_ranging_peers_rsp\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    status = wifi_pos_cleanup_pasn_peers(psoc, vdev);
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
        return status;
    }
    (*(vdev_pos_obj)).is_delete_all_pasn_peer_in_progress = ((0 as i32)) != 0;
    (*(vdev_pos_obj)).num_pasn_peers = (0 as u8);
    legacy_cb = wifi_pos_get_legacy_ops();
    if (((!(!(legacy_cb).is_null()))) || ((!(((*(legacy_cb)).pasn_vdev_delete_resume_cb).is_some())))) {
        wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: legacy callbacks is not registered\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_delete_all_ranging_peers_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = (((*(legacy_cb)).pasn_vdev_delete_resume_cb).unwrap_unchecked())(vdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Delete all PASN peer failed\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_delete_all_ranging_peers_rsp\0".as_ptr()) as *const u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((13 as i32)) as u32));
    return status;
}

// source line 864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_is_delete_all_peer_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_is_delete_all_peer_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(vdev_pos_obj)).is_delete_all_pasn_peer_in_progress;
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_delete_all_peer_in_progress(mut vdev: *mut wlan_objmgr_vdev, mut flag: bool) {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_delete_all_peer_in_progress\0".as_ptr()) as *const u8));
        return;
    }
    (*(vdev_pos_obj)).is_delete_all_pasn_peer_in_progress = flag;
}

