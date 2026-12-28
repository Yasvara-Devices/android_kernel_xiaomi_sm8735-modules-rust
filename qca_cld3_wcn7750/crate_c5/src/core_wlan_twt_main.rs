// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/twt/core/src/wlan_twt_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn wlan_twt_add_session(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut context: *mut core::ffi::c_void) -> u32 {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_add_session\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_add_session\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == ((255 as i32))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id = dialog_id;
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).twt_ack_ctx = context;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_set_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut i: u8 = (0 as u8);
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_set_command_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_set_command_in_progress\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).active_cmd = cmd;
                if ((((dialog_id) as i32)) != ((255 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_init_context(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_init_context\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_init_context\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    (*(peer_priv)).num_twt_sessions = (((1 as i32)) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).setup_done = ((0 as i32)) != 0;
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id = (((255 as i32)) as u8);
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).active_cmd = (0 as u32);
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"init done\0".as_ptr()) as *const u8));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 181
unsafe extern "C" fn wlan_is_twt_notify_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut twt_vdev_priv: *mut twt_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_vdev_priv_obj);
    let mut is_twt_notify_in_progress: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((94 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object not found\0".as_ptr()) as *const u8), ((b"wlan_is_twt_notify_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    twt_vdev_priv = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((44 as i32)) as u32))) as *mut twt_vdev_priv_obj);
    if (!(!(twt_vdev_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt vdev private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_is_twt_notify_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    is_twt_notify_in_progress = (*(twt_vdev_priv)).twt_wait_for_notify;
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"is_twt_notify_in_progress: %d\0".as_ptr()) as *const u8), ((is_twt_notify_in_progress) as i32));
    return is_twt_notify_in_progress;
}

// source line 218
unsafe extern "C" fn wlan_twt_set_wait_for_notify(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut is_set: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut twt_vdev_priv: *mut twt_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_vdev_priv_obj);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((94 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object not found\0".as_ptr()) as *const u8), ((b"wlan_twt_set_wait_for_notify\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    twt_vdev_priv = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((44 as i32)) as u32))) as *mut twt_vdev_priv_obj);
    if (!(!(twt_vdev_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt vdev private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_set_wait_for_notify\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(twt_vdev_priv)).twt_wait_for_notify = is_set;
    __qdf_trace_noop((((150 as i32)) as u32), ((b"twt_wait_for_notify: %d\0".as_ptr()) as *const u8), ((is_set) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 246
unsafe extern "C" fn wlan_twt_update_peer_twt_required_bit(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_notify_event_param) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut peer_cap: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        peer_cap = (0 as u8);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(event)).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object not found\0".as_ptr()) as *const u8), ((b"wlan_twt_update_peer_twt_required_bit\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (peer_mac))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid\0".as_ptr()) as *const u8), ((b"wlan_twt_update_peer_twt_required_bit\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = wlan_twt_get_peer_capabilities(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), (((&raw mut (peer_cap))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt failed to get peer capabilities\0".as_ptr()) as *const u8), ((b"wlan_twt_update_peer_twt_required_bit\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (((((((peer_cap) as i32)) & ((16 as i32)))) != 0) && ((((*(event)).status) == ((((2 as i32)) as u32))))) {
            { let __old = peer_cap; let __nv = (__old & ((((!((16 as i32)))) as u8))); peer_cap = __nv; __nv };
        } else {
            if (((!((((((peer_cap) as i32)) & ((16 as i32)))) != 0))) && ((((*(event)).status) == ((((1 as i32)) as u32))))) {
                { let __old = peer_cap; let __nv = (__old | ((((16 as i32)) as u8))); peer_cap = __nv; __nv };
            }
        }
        status = wlan_twt_set_peer_capabilities(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), peer_cap);
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Update Peer TWT capabilities: %d\0".as_ptr()) as *const u8), ((peer_cap) as i32));
    } // label: exit
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return status;
    0 as u32
}

// source line 304
unsafe extern "C" fn wlan_twt_util_cmd_in_progress(mut peer_priv: *mut twt_peer_priv_obj, mut dialog_id: u8, mut cmd: u32) -> bool {
    let mut cmd_in_progress: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    let mut num_sessions: u8 = (*(peer_priv)).num_twt_sessions;
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_sessions) as i32)))) { break '__kf_loop_1; }
            let mut active_cmd: u32 = 0 as u32;
            let mut existing_dialog_id: u8 = 0 as u8;
            active_cmd = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).active_cmd;
            existing_dialog_id = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((existing_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                cmd_in_progress = ((active_cmd) == (cmd));
                if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((cmd_in_progress) as i32)) != 0)) {
                    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
                    return cmd_in_progress;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    return cmd_in_progress;
}

// source line 350
unsafe extern "C" fn wlan_twt_any_peer_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dialog_id: u8, mut cmd: u32) -> bool {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut cmd_in_progress: bool = ((0 as i32)) != 0;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL, dialog_id: %d\0".as_ptr()) as *const u8), ((b"wlan_twt_any_peer_cmd_in_progress\0".as_ptr()) as *const u8), ((dialog_id) as i32));
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((94 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d dialog_id: %d\0".as_ptr()) as *const u8), ((b"wlan_twt_any_peer_cmd_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((dialog_id) as i32));
        return ((0 as i32)) != 0;
    }
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if (!(!(peer_list).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_any_peer_cmd_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((94 as i32)) as u32));
    '__kf_loop_1: while !(peer).is_null() {
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
        if !(peer_priv).is_null() {
            cmd_in_progress = wlan_twt_util_cmd_in_progress(peer_priv, dialog_id, cmd);
            if cmd_in_progress {
                wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
                wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
                return cmd_in_progress;
            }
        }
        peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((94 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        peer = peer_next;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return cmd_in_progress;
}

// source line 423
unsafe extern "C" fn wlan_twt_sap_peer_is_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut i: u8 = 0 as u8;
    let mut cmd_in_progress: bool = ((0 as i32)) != 0;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_sap_peer_is_cmd_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt peer component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_sap_peer_is_cmd_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            let mut active_cmd: u32 = 0 as u32;
            let mut existing_dialog_id: u8 = 0 as u8;
            active_cmd = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).active_cmd;
            existing_dialog_id = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((((existing_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32)))))) || (((((existing_dialog_id) as i32)) == ((255 as i32))))) {
                cmd_in_progress = ((active_cmd) == (cmd));
                if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((cmd_in_progress) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return cmd_in_progress;
}

// source line 504
unsafe extern "C" fn wlan_twt_sap_is_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32) -> bool {
    if qdf_is_macaddr_broadcast(((peer_mac) as *const qdf_mac_addr)) {
        return wlan_twt_any_peer_cmd_in_progress(psoc, ((vdev_id) as u8), dialog_id, cmd);
    } else {
        return wlan_twt_sap_peer_is_cmd_in_progress(psoc, peer_mac, dialog_id, cmd);
    }
    false
}

// source line 539
unsafe extern "C" fn wlan_twt_sap_add_session(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) {
    if (!(qdf_is_macaddr_broadcast(((peer_mac) as *const qdf_mac_addr)))) {
        wlan_twt_add_session(psoc, peer_mac, dialog_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 562
unsafe extern "C" fn wlan_twt_sap_set_all_peers_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dialog_id: u8, mut cmd: u32) -> u32 {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL, dialog_id: %d\0".as_ptr()) as *const u8), ((b"wlan_twt_sap_set_all_peers_cmd_in_progress\0".as_ptr()) as *const u8), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((94 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d dialog_id: %d\0".as_ptr()) as *const u8), ((b"wlan_twt_sap_set_all_peers_cmd_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if (!(!(peer_list).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_sap_set_all_peers_cmd_in_progress\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((94 as i32)) as u32));
    '__kf_loop_1: while !(peer).is_null() {
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
        if !(peer_priv).is_null() {
            let mut i: u8 = 0 as u8;
            let mut num_sessions: u8 = (*(peer_priv)).num_twt_sessions;
            qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_sessions) as i32)))) { break '__kf_loop_2; }
                    let mut eid: u8 = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
                    if ((((((eid) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                        ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).active_cmd = cmd;
                        if ((((dialog_id) as i32)) != ((255 as i32))) {
                            break '__kf_loop_2;
                        }
                    }
                }
            }
            qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
        }
        peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((94 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        peer = peer_next;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 660
unsafe extern "C" fn wlan_twt_sap_set_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32) -> u32 {
    if qdf_is_macaddr_broadcast(((peer_mac) as *const qdf_mac_addr)) {
        return wlan_twt_sap_set_all_peers_cmd_in_progress(psoc, vdev_id, dialog_id, cmd);
    } else {
        return wlan_twt_set_command_in_progress(psoc, peer_mac, dialog_id, cmd);
    }
    0 as u32
}

// source line 690
unsafe extern "C" fn wlan_twt_init_all_peers_context(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dialog_id: u8) -> u32 {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL, dialog_id: %d\0".as_ptr()) as *const u8), ((b"wlan_twt_init_all_peers_context\0".as_ptr()) as *const u8), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((94 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d dialog_id: %d\0".as_ptr()) as *const u8), ((b"wlan_twt_init_all_peers_context\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if (!(!(peer_list).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_init_all_peers_context\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((94 as i32)) as u32));
    '__kf_loop_1: while !(peer).is_null() {
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
        if !(peer_priv).is_null() {
            let mut i: u8 = (0 as u8);
            let mut num_sessions: u8 = (((1 as i32)) as u8);
            (*(peer_priv)).num_twt_sessions = num_sessions;
            qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_sessions) as i32)))) { break '__kf_loop_2; }
                    let mut eid: u8 = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
                    if ((((((eid) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                        ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).setup_done = ((0 as i32)) != 0;
                        ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id = (((255 as i32)) as u8);
                    }
                }
            }
            qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
        }
        peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((94 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        peer = peer_next;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"init done\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 787
unsafe extern "C" fn wlan_twt_sap_init_context(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    if (!(qdf_is_macaddr_broadcast(((peer_mac) as *const qdf_mac_addr)))) {
        return wlan_twt_init_context(psoc, peer_mac, dialog_id);
    }
    return wlan_twt_init_all_peers_context(psoc, vdev_id, dialog_id);
}

// source line 810
unsafe extern "C" fn wlan_is_vdev_connected_to_peer(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut peer_macaddr: *mut qdf_mac_addr) -> bool {
    let mut pdev_id: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut connection_exists: bool = false;
    '__lbl_end: {
        connection_exists = ((0 as i32)) != 0;
        pdev_id = ((wlan_get_pdev_id_from_vdev_id(psoc, ((vdev_id) as u8), (((94 as i32)) as u32))) as u8);
        if ((((pdev_id) as u32)) == ((4294967295 as u32))) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"wlan_is_vdev_connected_to_peer\0".as_ptr()) as *const u8));
            return connection_exists;
        }
        pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, (((94 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_is_vdev_connected_to_peer\0".as_ptr()) as *const u8));
            return connection_exists;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, ((vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_is_vdev_connected_to_peer\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        peer = wlan_objmgr_vdev_find_peer_by_mac(vdev, (((&raw mut (*(peer_macaddr)).bytes)) as *mut u8), (((94 as i32)) as u32));
        if !(peer).is_null() {
            wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
            connection_exists = ((1 as i32)) != 0;
        }
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    } // label: end
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
    return connection_exists;
    false
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_is_setup_done(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut is_setup_done: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_is_setup_done\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_is_setup_done\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                is_setup_done = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).setup_done;
                if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((is_setup_done) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return is_setup_done;
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_is_max_sessions_reached(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    let mut num_twt_sessions: u8 = (0 as u8);
    let mut max_twt_sessions: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_is_max_sessions_reached\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((1 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_is_max_sessions_reached\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    max_twt_sessions = (*(peer_priv)).num_twt_sessions;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((max_twt_sessions) as i32)))) { break '__kf_loop_1; }
            let mut existing_session_dialog_id: u8 = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((existing_session_dialog_id) as i32)) != ((255 as i32)))) && (((((existing_session_dialog_id) as i32)) != (((dialog_id) as i32))))) {
                { let __old = num_twt_sessions; let __nv = (__old).wrapping_add(1); num_twt_sessions = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"num_twt_sessions:%d max_twt_sessions:%d\0".as_ptr()) as *const u8), ((num_twt_sessions) as i32), ((max_twt_sessions) as i32));
    return ((((num_twt_sessions) as i32)) == (((max_twt_sessions) as i32)));
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_is_setup_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_is_setup_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_is_setup_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            let mut setup_done: bool = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).setup_done;
            let mut existing_session_dialog_id: u8 = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((((existing_session_dialog_id) as i32)) == (((dialog_id) as i32)))) && (((((existing_session_dialog_id) as i32)) != ((255 as i32)))))) && ((!(setup_done)))) {
                qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
                wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
                return ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return ((0 as i32)) != 0;
}

// source line 1005
unsafe extern "C" fn wlan_twt_set_ack_context(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut context: *mut core::ffi::c_void) -> u32 {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_set_ack_context\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_set_ack_context\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            let mut existing_session_dialog_id: u8 = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((existing_session_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).twt_ack_ctx = context;
                if ((((dialog_id) as i32)) != ((255 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 1062
unsafe extern "C" fn wlan_twt_get_ack_context(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut context: *mut *mut core::ffi::c_void) -> u32 {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    let mut existing_session_dialog_id: u8 = 0 as u8;
    '__lbl_err: {
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_get_ack_context\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
            break '__lbl_err;
        }
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
        if (!(!(peer_priv).is_null())) {
            wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_get_ack_context\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
                existing_session_dialog_id = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id;
                if ((((((existing_session_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                    (*(context)) = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).twt_ack_ctx;
                    break '__kf_loop_1;
                }
            }
        }
        qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        return (0 as u32);
    } // label: err
    (*(context)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_is_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32, mut pactive_cmd: *mut u32) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut active_cmd: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    let mut is_command_in_progress: bool = ((0 as i32)) != 0;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_is_command_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_is_command_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            active_cmd = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).active_cmd;
            if !(pactive_cmd).is_null() {
                (*(pactive_cmd)) = active_cmd;
            }
            if ((((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                if ((cmd) == ((((255 as i32)) as u32))) {
                    is_command_in_progress = ((active_cmd) != ((0 as u32)));
                    if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((is_command_in_progress) as i32)) != 0)) {
                        break '__kf_loop_1;
                    }
                } else {
                    is_command_in_progress = ((active_cmd) == (cmd));
                    if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((is_command_in_progress) as i32)) != 0)) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return is_command_in_progress;
}

// source line 1170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_setup_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_add_dialog_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cmd_in_progress: bool = false;
    let mut notify_in_progress: bool = false;
    let mut active_cmd: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    '__lbl_add_session: {
        active_cmd = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(req)).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_req\0".as_ptr()) as *const u8), (*(req)).vdev_id);
            return (((16 as i32)) as u32);
        }
        mode = wlan_vdev_mlme_get_opmode(vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
        if ((((((mode) != ((((3 as i32)) as u32)))) && (((mode) != ((((1 as i32)) as u32)))))) && ((((wlan_twt_is_max_sessions_reached(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8))) as i32)) != 0)) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT add failed(dialog_id:%d), another TWT already exists (max reached)\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_req\0".as_ptr()) as *const u8), (*(req)).dialog_id);
            return (((3 as i32)) as u32);
        }
        if wlan_twt_is_setup_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8)) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT setup is in progress for dialog_id:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_req\0".as_ptr()) as *const u8), (*(req)).dialog_id);
            return (((6 as i32)) as u32);
        }
        if ((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((1 as i32)) as u32))))) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Goto Add session for p2pGo\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_req\0".as_ptr()) as *const u8));
            break '__lbl_add_session;
        }
        if (!(mlme_get_user_ps(psoc, (((*(req)).vdev_id) as u8)))) {
            qdf_trace_msg((((150 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Power save mode disable\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_req\0".as_ptr()) as *const u8));
            return (((3 as i32)) as u32);
        }
        notify_in_progress = wlan_is_twt_notify_in_progress(psoc, (*(req)).vdev_id);
        if notify_in_progress {
            qdf_trace_msg((((150 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Waiting for TWT Notify\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_req\0".as_ptr()) as *const u8));
            return (((8 as i32)) as u32);
        }
    } // label: add_session
    cmd_in_progress = wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((255 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32));
    if cmd_in_progress {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Already TWT command:%d is in progress\0".as_ptr()) as *const u8), active_cmd);
        return (((24 as i32)) as u32);
    }
    wlan_twt_add_session(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), context);
    wlan_twt_set_ack_context(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), context);
    wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((1 as i32)) as u32));
    status = tgt_twt_setup_req_send(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_twt_setup_req_send failed (status=%d)\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_req\0".as_ptr()) as *const u8), status);
        wlan_twt_init_context(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8));
    }
    return status;
    0 as u32
}

// source line 1261
unsafe extern "C" fn wlan_twt_sta_teardown_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_del_dialog_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut cmd_in_progress: bool = false;
    let mut active_cmd: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    if (!(wlan_twt_is_setup_done(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8)))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: TWT session %d setup incomplete\0".as_ptr()) as *const u8), ((b"wlan_twt_sta_teardown_req\0".as_ptr()) as *const u8), (*(req)).vdev_id, (*(req)).dialog_id);
        return (((3 as i32)) as u32);
    }
    cmd_in_progress = (((((wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((1 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32))) as i32)) != 0) || ((((wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((2 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32))) as i32)) != 0));
    if cmd_in_progress {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Already TWT command:%d is in progress\0".as_ptr()) as *const u8), active_cmd);
        return (((24 as i32)) as u32);
    }
    wlan_twt_set_ack_context(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), context);
    wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((2 as i32)) as u32));
    status = tgt_twt_teardown_req_send(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_twt_teardown_req_send failed (status=%d)\0".as_ptr()) as *const u8), ((b"wlan_twt_sta_teardown_req\0".as_ptr()) as *const u8), status);
        wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (0 as u32));
    }
    return status;
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_pause_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_pause_dialog_cmd_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd_in_progress: bool = false;
    let mut is_twt_setup_done: bool = false;
    let mut active_cmd: u32 = (0 as u32);
    status = wlan_twt_check_all_twt_support(psoc, (*(req)).dialog_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: All TWT sessions not supported by target\0".as_ptr()) as *const u8), ((b"wlan_twt_pause_req\0".as_ptr()) as *const u8));
        return status;
    }
    is_twt_setup_done = wlan_twt_is_setup_done(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8));
    if (!(is_twt_setup_done)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT setup is not complete for dialog_id:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_pause_req\0".as_ptr()) as *const u8), (*(req)).dialog_id);
        return (((3 as i32)) as u32);
    }
    cmd_in_progress = wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((255 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32));
    if cmd_in_progress {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Already TWT command:%d is in progress\0".as_ptr()) as *const u8), active_cmd);
        return (((24 as i32)) as u32);
    }
    wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((4 as i32)) as u32));
    wlan_twt_set_ack_context(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), context);
    status = tgt_twt_pause_req_send(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_twt_pause_req_send failed (status=%d)\0".as_ptr()) as *const u8), ((b"wlan_twt_pause_req\0".as_ptr()) as *const u8), status);
        wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (0 as u32));
    }
    return status;
}

// source line 1347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_resume_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_resume_dialog_cmd_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd_in_progress: bool = false;
    let mut is_twt_setup_done: bool = false;
    let mut active_cmd: u32 = (0 as u32);
    status = wlan_twt_check_all_twt_support(psoc, (*(req)).dialog_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: All TWT sessions not supported by target\0".as_ptr()) as *const u8), ((b"wlan_twt_resume_req\0".as_ptr()) as *const u8));
        return status;
    }
    is_twt_setup_done = wlan_twt_is_setup_done(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8));
    if (!(is_twt_setup_done)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT setup is not complete for dialog_id:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_resume_req\0".as_ptr()) as *const u8), (*(req)).dialog_id);
        return (((3 as i32)) as u32);
    }
    cmd_in_progress = wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((255 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32));
    if cmd_in_progress {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Already TWT command:%d is in progress\0".as_ptr()) as *const u8), active_cmd);
        return (((24 as i32)) as u32);
    }
    wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((8 as i32)) as u32));
    wlan_twt_set_ack_context(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), context);
    status = tgt_twt_resume_req_send(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_twt_resume_req_send failed (status=%d)\0".as_ptr()) as *const u8), ((b"wlan_twt_resume_req\0".as_ptr()) as *const u8), status);
        wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (0 as u32));
    }
    return status;
}

// source line 1394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_nudge_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_nudge_dialog_cmd_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd_in_progress: bool = false;
    let mut setup_done: bool = false;
    let mut active_cmd: u32 = (0 as u32);
    status = wlan_twt_check_all_twt_support(psoc, (*(req)).dialog_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: All TWT sessions not supported by target\0".as_ptr()) as *const u8), ((b"wlan_twt_nudge_req\0".as_ptr()) as *const u8));
        return status;
    }
    setup_done = wlan_twt_is_setup_done(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8));
    if (!(setup_done)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT setup is not complete for dialog_id:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_nudge_req\0".as_ptr()) as *const u8), (*(req)).dialog_id);
        return (((3 as i32)) as u32);
    }
    cmd_in_progress = wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((255 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32));
    if cmd_in_progress {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Already TWT command:%d is in progress\0".as_ptr()) as *const u8), active_cmd);
        return (((24 as i32)) as u32);
    }
    wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((16 as i32)) as u32));
    wlan_twt_set_ack_context(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), context);
    status = tgt_twt_nudge_req_send(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_twt_nudge_req_send failed (status=%d)\0".as_ptr()) as *const u8), ((b"wlan_twt_nudge_req\0".as_ptr()) as *const u8), status);
        wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (0 as u32));
    }
    return status;
}

// source line 1440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_ac_pdev_param_send(mut psoc: *mut wlan_objmgr_psoc, mut twt_ac: u32) -> u32 {
    let mut status: u32 = tgt_twt_ac_pdev_param_send(psoc, twt_ac);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed (status=%d)\0".as_ptr()) as *const u8), ((b"wlan_twt_ac_pdev_param_send\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 1453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_send_unavailability_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut unavailability_mode: bool) -> u32 {
    let mut status: u32 = tgt_twt_send_unavailability_mode(psoc, vdev, unavailability_mode);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d failed to send unavailability mode\0".as_ptr()) as *const u8), ((b"wlan_twt_send_unavailability_mode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    }
    return status;
}

// source line 1476
unsafe extern "C" fn wlan_twt_sap_teardown_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_del_dialog_param) -> u32 {
    let mut is_twt_cmd_in_progress: bool = false;
    let mut status: u32 = 0 as u32;
    let mut connection_exists: bool = false;
    if (!(qdf_is_macaddr_broadcast((((((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        connection_exists = wlan_is_vdev_connected_to_peer(psoc, (*(req)).vdev_id, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr));
        if (!(connection_exists)) {
            qdf_trace_msg((((150 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: SAP doesn't have connection with this peer(%pM)\0".as_ptr()) as *const u8), ((b"wlan_twt_sap_teardown_req\0".as_ptr()) as *const u8), (((&raw mut ((*(req)).peer_macaddr).bytes)) as *mut u8));
            return (0 as u32);
        }
    }
    is_twt_cmd_in_progress = wlan_twt_sap_is_command_in_progress(psoc, (*(req)).vdev_id, (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((2 as i32)) as u32));
    if is_twt_cmd_in_progress {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Already TWT teardown command is in progress\0".as_ptr()) as *const u8));
        return (((24 as i32)) as u32);
    }
    wlan_twt_sap_add_session(psoc, (((*(req)).vdev_id) as u8), (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8));
    wlan_twt_sap_set_command_in_progress(psoc, (((*(req)).vdev_id) as u8), (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (((2 as i32)) as u32));
    status = tgt_twt_teardown_req_send(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_twt_teardown_req_send failed (status=%d)\0".as_ptr()) as *const u8), ((b"wlan_twt_sap_teardown_req\0".as_ptr()) as *const u8), status);
        wlan_twt_sap_set_command_in_progress(psoc, (((*(req)).vdev_id) as u8), (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8), (0 as u32));
        wlan_twt_sap_init_context(psoc, (((*(req)).vdev_id) as u8), (((&raw mut (*(req)).peer_macaddr)) as *mut qdf_mac_addr), (((*(req)).dialog_id) as u8));
    }
    return status;
}

// source line 1532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_teardown_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_del_dialog_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut opmode: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, (((*(req)).vdev_id) as u8), (((94 as i32)) as u32));
    if ((pdev_id) == ((4294967295 as u32))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"wlan_twt_teardown_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((94 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_twt_teardown_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_twt_check_all_twt_support(psoc, (*(req)).dialog_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: All TWT sessions not supported by target\0".as_ptr()) as *const u8), ((b"wlan_twt_teardown_req\0".as_ptr()) as *const u8));
        return status;
    }
    opmode = wlan_get_opmode_from_vdev_id(pdev, (((*(req)).vdev_id) as u8));
    match ((opmode) as i128) {
        1 => '__kf_sw_1: {
            status = wlan_twt_sap_teardown_req(psoc, req);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            status = wlan_twt_sta_teardown_req(psoc, req, context);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT teardown not supported in mode: %d\0".as_ptr()) as *const u8), ((b"wlan_twt_teardown_req\0".as_ptr()) as *const u8), opmode);
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
    return status;
}

// source line 1580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_ack_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_ack_complete_event_param) -> u32 {
    let mut ack_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qdf_status: u32 = 0 as u32;
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT ack status: %d\0".as_ptr()) as *const u8), (*(event)).status);
    if ((*(event)).status) != 0 {
        qdf_status = wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (0 as u32));
        if (((0 as u32)) != (qdf_status)) {
            return qdf_status;
        }
    }
    qdf_status = wlan_twt_get_ack_context(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (((&raw mut (ack_context))) as *mut *mut core::ffi::c_void));
    if (((0 as u32)) != (qdf_status)) {
        return qdf_status;
    }
    qdf_status = mlme_twt_osif_ack_complete_ind(psoc, event, ack_context);
    return qdf_status;
}

// source line 1618
unsafe extern "C" fn wlan_twt_set_setup_done(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut is_set: bool) {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_set_setup_done\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_set_setup_done\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).setup_done = is_set;
                __qdf_trace_noop((((150 as i32)) as u32), ((b"setup done:%d dialog:%d\0".as_ptr()) as *const u8), ((is_set) as i32), ((dialog_id) as i32));
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
}

// source line 1667
unsafe extern "C" fn wlan_twt_set_session_state(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut state: u32) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_set_session_state\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_set_session_state\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((150 as i32)) as u32), ((b"set_state:%d for dialog_id:%d\0".as_ptr()) as *const u8), state, ((dialog_id) as i32));
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).state = ((state) as u8);
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
}

// source line 1707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_session_state(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_get_session_state\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (0 as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_get_session_state\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) && (((((dialog_id) as i32)) != ((255 as i32))))) {
                qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
                wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
                return ((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).state) as u32);
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 1756
unsafe extern "C" fn wlan_twt_process_renego_failure(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event) {
    wlan_twt_set_command_in_progress(psoc, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8), (0 as u32));
    mlme_twt_osif_setup_complete_ind(psoc, event, ((1 as i32)) != 0);
}

// source line 1777
unsafe extern "C" fn wlan_twt_process_add_initial_nego(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event) {
    mlme_twt_osif_setup_complete_ind(psoc, event, ((0 as i32)) != 0);
    wlan_twt_set_command_in_progress(psoc, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8), (0 as u32));
    if (((*(event)).params).status) != 0 {
        wlan_twt_init_context(psoc, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8));
        return;
    }
    wlan_twt_set_setup_done(psoc, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8), ((1 as i32)) != 0);
    wlan_twt_set_session_state(psoc, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8), (((1 as i32)) as u32));
}

// source line 1814
unsafe extern "C" fn wlan_twt_clear_wake_dur_and_interval(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_clear_wake_dur_and_interval\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_clear_wake_dur_and_interval\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id = (((255 as i32)) as u8);
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_dur = (0 as u32);
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_interval = (0 as u32);
                __qdf_trace_noop((((150 as i32)) as u32), ((b"vdev:%d peer:%pM dialog_id:%d wake_dur:%d wake_interval:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut (*(peer_mac)).bytes)) as *mut u8), ((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32), ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_dur, ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_interval);
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
}

// source line 1860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_wake_dur_and_interval(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: *mut u32, mut wake_dur: *mut u32, mut wake_interval: *mut u32) -> u32 {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_get_wake_dur_and_interval\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_get_wake_dur_and_interval\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as u32)) == ((*(dialog_id)))) {
                (*(wake_dur)) = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_dur;
                (*(wake_interval)) = ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_interval;
                break '__kf_loop_1;
            }
        }
    }
    __qdf_trace_noop((((150 as i32)) as u32), ((b"vdev:%d peer:%pM dialog_id:%u wake_dur:%u wake_interval:%u\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (*(dialog_id)), (*(wake_dur)), (*(wake_interval)));
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 1922
unsafe extern "C" fn wlan_twt_set_wake_dur_and_interval(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut wake_dur: u32, mut wake_interval: u32) {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_set_wake_dur_and_interval\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_set_wake_dur_and_interval\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer_priv)).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32))) {
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_dur = wake_dur;
                ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_interval = wake_interval;
                break '__kf_loop_1;
            } else {
                if ((((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32)) == ((255 as i32))) {
                    ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id = dialog_id;
                    ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_dur = wake_dur;
                    ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_interval = wake_interval;
                    break '__kf_loop_1;
                }
            }
            __qdf_trace_noop((((150 as i32)) as u32), ((b"vdev:%d peer:%pM dialog_id:%d wake_dur:%d wake_interval:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut (*(peer_mac)).bytes)) as *mut u8), ((((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).dialog_id) as i32), ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_dur, ((*((((&raw mut (*(peer_priv)).session_info)) as *mut twt_session)).wrapping_offset((i) as isize))).wake_interval);
        }
    }
    qdf_mutex_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
}

// source line 1978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_setup_complete_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event) -> u32 {
    let mut is_evt_allowed: bool = false;
    let mut setup_done: bool = false;
    let mut status: u32 = 0 as u32;
    let mut active_cmd: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    '__lbl_cleanup: {
        status = ((*(event)).params).status;
        active_cmd = (0 as u32);
        qdf_status = (((16 as i32)) as u32);
        vdev_id = ((*(event)).params).vdev_id;
        pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, ((vdev_id) as u8), (((94 as i32)) as u32));
        if ((pdev_id) == ((4294967295 as u32))) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_complete_event_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_twt_setup_complete_event_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        opmode = wlan_get_opmode_from_vdev_id(pdev, ((vdev_id) as u8));
        match ((opmode) as i128) {
            1 | 3 => '__kf_sw_1: {
                wlan_twt_set_wake_dur_and_interval(psoc, ((vdev_id) as u8), (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8), ((*(event)).additional_params).wake_dur_us, ((*(event)).additional_params).wake_intvl_us);
                qdf_status = mlme_twt_osif_setup_complete_ind(psoc, event, ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            0 | 2 => '__kf_sw_1: {
                is_evt_allowed = wlan_twt_is_command_in_progress(psoc, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8), (((1 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32));
                if (!(is_evt_allowed)) {
                    __qdf_trace_noop((((150 as i32)) as u32), ((b"Drop TWT add dialog event for dialog_id:%d status:%d active_cmd:%d\0".as_ptr()) as *const u8), ((*(event)).params).dialog_id, status, active_cmd);
                    qdf_status = (((4 as i32)) as u32);
                    break '__lbl_cleanup;
                }
                setup_done = wlan_twt_is_setup_done(psoc, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8));
                __qdf_trace_noop((((150 as i32)) as u32), ((b"setup_done:%d status:%d\0".as_ptr()) as *const u8), ((setup_done) as i32), status);
                if (((((setup_done) as i32)) != 0) && ((status) != 0)) {
                    wlan_twt_process_renego_failure(psoc, event);
                } else {
                    wlan_twt_process_add_initial_nego(psoc, event);
                }
                qdf_status = (0 as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT Setup is not supported on %s\0".as_ptr()) as *const u8), qdf_opmode_str(opmode));
                break '__kf_sw_1;
            },
        }
    } // label: cleanup
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
    return qdf_status;
    0 as u32
}

// source line 2059
unsafe extern "C" fn wlan_is_twt_teardown_failed(mut teardown_status: u32) -> bool {
    match ((teardown_status) as i128) {
        1 | 2 | 3 | 4 | 5 | 6 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 2077
unsafe extern "C" fn wlan_twt_handle_sta_del_dialog_event(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_del_dialog_complete_event_param) {
    let mut is_evt_allowed: bool = false;
    let mut usr_cfg_ps_enable: bool = false;
    let mut active_cmd: u32 = (0 as u32);
    is_evt_allowed = wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (((2 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32));
    if (((((((((((!(is_evt_allowed))) && ((((*(event)).dialog_id) != ((((255 as i32)) as u32)))))) && ((((*(event)).status) != ((((8 as i32)) as u32)))))) && ((((*(event)).status) != ((((7 as i32)) as u32)))))) && ((((*(event)).status) != ((((9 as i32)) as u32)))))) && ((((*(event)).status) != ((((13 as i32)) as u32))))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Drop TWT Del dialog event for dialog_id:%d status:%d active_cmd:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_handle_sta_del_dialog_event\0".as_ptr()) as *const u8), (*(event)).dialog_id, (*(event)).status, active_cmd);
        return;
    }
    usr_cfg_ps_enable = mlme_get_user_ps(psoc, (((*(event)).vdev_id) as u8));
    if (((!(usr_cfg_ps_enable))) && ((((*(event)).status) == ((0 as u32))))) {
        (*(event)).status = (((12 as i32)) as u32);
    }
    mlme_twt_osif_teardown_complete_ind(psoc, event);
    if (((((((*(event)).status) == ((((8 as i32)) as u32)))) || ((((*(event)).status) == ((((9 as i32)) as u32)))))) || ((((*(event)).status) == ((((13 as i32)) as u32))))) {
        wlan_twt_set_wait_for_notify(psoc, (*(event)).vdev_id, ((1 as i32)) != 0);
    }
    wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (0 as u32));
    if wlan_is_twt_teardown_failed((*(event)).status) {
        return;
    }
    wlan_twt_set_setup_done(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), ((0 as i32)) != 0);
    wlan_twt_set_session_state(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (0 as u32));
    wlan_twt_init_context(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8));
}

// source line 2125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_teardown_complete_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_del_dialog_complete_event_param) -> u32 {
    let mut opmode: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    vdev_id = (*(event)).vdev_id;
    pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, ((vdev_id) as u8), (((94 as i32)) as u32));
    if ((pdev_id) == ((4294967295 as u32))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"wlan_twt_teardown_complete_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((94 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_twt_teardown_complete_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_get_opmode_from_vdev_id(pdev, ((vdev_id) as u8));
    match ((opmode) as i128) {
        1 => '__kf_sw_1: {
            mlme_twt_osif_teardown_complete_ind(psoc, event);
            wlan_twt_clear_wake_dur_and_interval(psoc, ((vdev_id) as u8), (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8));
            if (((*(event)).status) != ((((7 as i32)) as u32))) {
                wlan_twt_sap_set_command_in_progress(psoc, (((*(event)).vdev_id) as u8), (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (0 as u32));
                wlan_twt_sap_init_context(psoc, (((*(event)).vdev_id) as u8), (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8));
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            wlan_twt_handle_sta_del_dialog_event(psoc, event);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT Teardown is not supported on %s\0".as_ptr()) as *const u8), qdf_opmode_str(opmode));
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 2182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_pause_complete_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_pause_dialog_complete_event_param) -> u32 {
    let mut opmode: u32 = 0 as u32;
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut pdev_id: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    vdev_id = (*(event)).vdev_id;
    pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, ((vdev_id) as u8), (((94 as i32)) as u32));
    if ((pdev_id) == ((4294967295 as u32))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"wlan_twt_pause_complete_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((94 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_twt_pause_complete_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_get_opmode_from_vdev_id(pdev, ((vdev_id) as u8));
    match ((opmode) as i128) {
        1 => '__kf_sw_1: {
            qdf_status = mlme_twt_osif_pause_complete_ind(psoc, event);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            qdf_status = mlme_twt_osif_pause_complete_ind(psoc, event);
            wlan_twt_set_session_state(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (((2 as i32)) as u32));
            qdf_status = wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (0 as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT Pause is not supported on %s\0".as_ptr()) as *const u8), qdf_opmode_str(opmode));
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
    return qdf_status;
}

// source line 2231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_resume_complete_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_resume_dialog_complete_event_param) -> u32 {
    let mut opmode: u32 = 0 as u32;
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut pdev_id: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    vdev_id = (*(event)).vdev_id;
    pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, ((vdev_id) as u8), (((94 as i32)) as u32));
    if ((pdev_id) == ((4294967295 as u32))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"wlan_twt_resume_complete_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((94 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_twt_resume_complete_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_get_opmode_from_vdev_id(pdev, ((vdev_id) as u8));
    match ((opmode) as i128) {
        1 => '__kf_sw_1: {
            qdf_status = mlme_twt_osif_resume_complete_ind(psoc, event);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            qdf_status = mlme_twt_osif_resume_complete_ind(psoc, event);
            wlan_twt_set_session_state(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (((1 as i32)) as u32));
            qdf_status = wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (0 as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT Resume is not supported on %s\0".as_ptr()) as *const u8), qdf_opmode_str(opmode));
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
    return qdf_status;
}

// source line 2281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_nudge_complete_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_nudge_dialog_complete_event_param) -> u32 {
    let mut is_evt_allowed: bool = false;
    let mut status: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut active_cmd: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    '__lbl_fail: {
        status = (*(event)).status;
        qdf_status = (((16 as i32)) as u32);
        active_cmd = (0 as u32);
        vdev_id = (*(event)).vdev_id;
        pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, ((vdev_id) as u8), (((94 as i32)) as u32));
        if ((pdev_id) == ((4294967295 as u32))) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"wlan_twt_nudge_complete_event_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_twt_nudge_complete_event_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        opmode = wlan_get_opmode_from_vdev_id(pdev, ((vdev_id) as u8));
        match ((opmode) as i128) {
            1 => '__kf_sw_1: {
                qdf_status = mlme_twt_osif_nudge_complete_ind(psoc, event);
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                is_evt_allowed = wlan_twt_is_command_in_progress(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (((16 as i32)) as u32), (((&raw mut (active_cmd))) as *mut u32));
                if (((!(is_evt_allowed))) && ((((*(event)).dialog_id) != ((((255 as i32)) as u32))))) {
                    __qdf_trace_noop((((150 as i32)) as u32), ((b"Drop TWT nudge dialog event for dialog_id:%d status:%d active_cmd:%d\0".as_ptr()) as *const u8), (*(event)).dialog_id, status, active_cmd);
                    qdf_status = (((4 as i32)) as u32);
                    break '__lbl_fail;
                }
                mlme_twt_osif_nudge_complete_ind(psoc, event);
                qdf_status = wlan_twt_set_command_in_progress(psoc, (((&raw mut (*(event)).peer_macaddr)) as *mut qdf_mac_addr), (((*(event)).dialog_id) as u8), (0 as u32));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT nudge is not supported on %s\0".as_ptr()) as *const u8), qdf_opmode_str(opmode));
                break '__kf_sw_1;
            },
        }
    } // label: fail
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
    return qdf_status;
    0 as u32
}

// source line 2344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_notify_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_notify_event_param) -> u32 {
    let mut status: u32 = 0 as u32;
    if (((*(event)).status) == ((0 as u32))) {
        status = wlan_twt_set_wait_for_notify(psoc, (*(event)).vdev_id, ((0 as i32)) != 0);
    } else {
        status = wlan_twt_update_peer_twt_required_bit(psoc, event);
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get status\0".as_ptr()) as *const u8), ((b"wlan_twt_notify_event_handler\0".as_ptr()) as *const u8));
        return status;
    }
    mlme_twt_osif_notify_complete_ind(psoc, event);
    return (0 as u32);
}

// source line 2365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_update_beacon_template() -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    (msg).r#type = (((5059 as i32)) as u16);
    status = scheduler_post_message_debug((((150 as i32)) as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2372 as i32), ((b"wlan_twt_update_beacon_template\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scheduler_post_message failed, status = %u\0".as_ptr()) as *const u8), ((b"wlan_twt_update_beacon_template\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 2379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_set_work_params(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut is_ps_disabled: bool, mut twt_next_action: u32) {
    let mut twt_vdev_priv: *mut twt_vdev_priv_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((44 as i32)) as u32))) as *mut twt_vdev_priv_obj);
    if (!(!(twt_vdev_priv).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt vdev private obj is null\0".as_ptr()) as *const u8), ((b"wlan_twt_set_work_params\0".as_ptr()) as *const u8));
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(twt_vdev_priv)).peer_macaddr)) as *mut qdf_mac_addr), ((peer_mac) as *const qdf_mac_addr));
    (*(twt_vdev_priv)).dialog_id = ((dialog_id) as u32);
    (*(twt_vdev_priv)).is_ps_disabled = is_ps_disabled;
    (*(twt_vdev_priv)).next_action = twt_next_action;
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT terminate: dialog_id:%d is_ps_disabled:%d next_action:%d peer mac_addr  %pM\0".as_ptr()) as *const u8), (*(twt_vdev_priv)).dialog_id, (((*(twt_vdev_priv)).is_ps_disabled) as i32), (*(twt_vdev_priv)).next_action, (((&raw mut ((*(twt_vdev_priv)).peer_macaddr).bytes)) as *mut u8));
}

// source line 2408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_work_params(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut twt_work_params, mut next_action: *mut u32) {
    let mut twt_vdev_priv: *mut twt_vdev_priv_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((44 as i32)) as u32))) as *mut twt_vdev_priv_obj);
    if (!(!(twt_vdev_priv).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt vdev private obj is null\0".as_ptr()) as *const u8), ((b"wlan_twt_get_work_params\0".as_ptr()) as *const u8));
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(params)).peer_macaddr)) as *mut qdf_mac_addr), (((((&raw mut (*(twt_vdev_priv)).peer_macaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (*(params)).dialog_id = (*(twt_vdev_priv)).dialog_id;
    (*(params)).is_ps_disabled = (*(twt_vdev_priv)).is_ps_disabled;
    (*(next_action)) = (*(twt_vdev_priv)).next_action;
}

// source line 2428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_twt_session_present_for_given_peer(mut psoc: *mut wlan_objmgr_psoc, mut peer_macaddr: *mut u8) -> bool {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: bool = false;
    '__lbl_end: {
        status = ((0 as i32)) != 0;
        peer = wlan_objmgr_get_peer_by_mac(psoc, peer_macaddr, (((94 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null for %pM\0".as_ptr()) as *const u8), ((b"wlan_is_twt_session_present_for_given_peer\0".as_ptr()) as *const u8), peer_macaddr);
            return status;
        }
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
        if (!(!(peer_priv).is_null())) {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_is_twt_session_present_for_given_peer\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ((*(peer_priv)).num_twt_sessions) != 0 {
            status = ((1 as i32)) != 0;
        }
    } // label: end
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return status;
    false
}

// source line 2459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_set_requestor_enable_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_set_requestor_enable_cmd_in_progress\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (qdf_atomic_read((((&raw mut (*(twt_psoc)).twt_requestor_enable_pending)) as *mut atomic_t))) != 0 {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Previous TWT requestor enable is in progress\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    qdf_atomic_set((((&raw mut (*(twt_psoc)).twt_requestor_enable_pending)) as *mut atomic_t), (1 as i32));
    return (0 as u32);
}

// source line 2481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_reset_requestor_enable_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc) {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_reset_requestor_enable_cmd_in_progress\0".as_ptr()) as *const u8));
        return;
    }
    qdf_atomic_set((((&raw mut (*(twt_psoc)).twt_requestor_enable_pending)) as *mut atomic_t), (0 as i32));
}

// source line 2496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_wake_dur_and_wake_intvl(mut psoc: *mut wlan_objmgr_psoc, mut min_wake_dur: *mut u32, mut max_wake_dur: *mut u32, mut min_wake_intvl: *mut u32, mut max_wake_intvl: *mut u32) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_wake_dur_and_wake_intvl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(min_wake_dur)) = ((((*(twt_psoc)).twt_caps).min_wake_dur) as u32);
    (*(max_wake_dur)) = ((((*(twt_psoc)).twt_caps).max_wake_dur) as u32);
    (*(min_wake_intvl)) = ((((*(twt_psoc)).twt_caps).min_wake_intvl) as u32);
    (*(max_wake_intvl)) = ((((*(twt_psoc)).twt_caps).max_wake_intvl) as u32);
    return (0 as u32);
}

