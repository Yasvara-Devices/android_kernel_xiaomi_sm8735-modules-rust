// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlme_twt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/mlme/core/src/wlan_mlme_twt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_max_twt_sessions_reached(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    let mut num_twt_sessions: u8 = (0 as u8);
    let mut max_twt_sessions: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_is_max_twt_sessions_reached\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((1 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_is_max_twt_sessions_reached\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    max_twt_sessions = ((*(peer_priv)).twt_ctx).num_twt_sessions;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((max_twt_sessions) as i32)))) { break '__kf_loop_1; }
            let mut existing_session_dialog_id: u8 = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((existing_session_dialog_id) as i32)) != ((255 as i32)))) && (((((existing_session_dialog_id) as i32)) != (((dialog_id) as i32))))) {
                { let __old = num_twt_sessions; let __nv = (__old).wrapping_add(1); num_twt_sessions = __nv; __old };
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    __qdf_trace_noop((((31 as i32)) as u32), ((b"num_twt_sessions:%d max_twt_sessions:%d\0".as_ptr()) as *const u8), ((num_twt_sessions) as i32), ((max_twt_sessions) as i32));
    return ((((num_twt_sessions) as i32)) == (((max_twt_sessions) as i32)));
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_twt_setup_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut existing_session_dialog_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_is_twt_setup_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_is_twt_setup_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            let mut setup_done: bool = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).setup_done;
            existing_session_dialog_id = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((((existing_session_dialog_id) as i32)) == (((dialog_id) as i32)))) && (((((existing_session_dialog_id) as i32)) != ((255 as i32)))))) && ((!(setup_done)))) {
                wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
                return ((1 as i32)) != 0;
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return ((0 as i32)) != 0;
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_add_twt_session(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_add_twt_session\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_add_twt_session\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == ((255 as i32))) {
                ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id = dialog_id;
                break '__kf_loop_1;
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_twt_setup_done(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut is_set: bool) {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_set_twt_setup_done\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_twt_setup_done\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32))) {
                ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).setup_done = is_set;
                __qdf_trace_noop((((31 as i32)) as u32), ((b"setup done:%d dialog:%d\0".as_ptr()) as *const u8), ((is_set) as i32), ((dialog_id) as i32));
                break '__kf_loop_1;
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_init_twt_context(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Peer object not found %pM\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        __qdf_trace_noop((((31 as i32)) as u32), ((b"peer mlme component object is NULL\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(peer_priv)).twt_ctx).num_twt_sessions = (((1 as i32)) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).setup_done = ((0 as i32)) != 0;
                ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id = (((255 as i32)) as u8);
                mlme_set_twt_command_in_progress(psoc, peer_mac, ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id, (0 as u32));
            }
        }
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"init done\0".as_ptr()) as *const u8));
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_init_all_peers_twt_context(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dialog_id: u8) -> u32 {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL, dialog_id: %d\0".as_ptr()) as *const u8), ((b"mlme_init_all_peers_twt_context\0".as_ptr()) as *const u8), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d dialog_id: %d\0".as_ptr()) as *const u8), ((b"mlme_init_all_peers_twt_context\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if (!(!(peer_list).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"mlme_init_all_peers_twt_context\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((2 as i32)) as u32));
    '__kf_loop_1: while !(peer).is_null() {
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
        if !(peer_priv).is_null() {
            let mut i: u8 = (0 as u8);
            let mut num_twt_sessions: u8 = (((1 as i32)) as u8);
            ((*(peer_priv)).twt_ctx).num_twt_sessions = num_twt_sessions;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_twt_sessions) as i32)))) { break '__kf_loop_2; }
                    let mut existing_dialog_id: u8 = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id;
                    if ((((((existing_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                        ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).setup_done = ((0 as i32)) != 0;
                        ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id = (((255 as i32)) as u8);
                    }
                }
            }
        }
        peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((2 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        peer = peer_next;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    __qdf_trace_noop((((31 as i32)) as u32), ((b"init done\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_twt_setup_done(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut is_setup_done: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_is_twt_setup_done\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_is_twt_setup_done\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                is_setup_done = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).setup_done;
                if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((is_setup_done) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return is_setup_done;
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_set_wait_for_notify(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut is_set: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object not found\0".as_ptr()) as *const u8), ((b"mlme_twt_set_wait_for_notify\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_twt_set_wait_for_notify\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlme_priv)).twt_wait_for_notify = is_set;
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_twt_session_state(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut state: u32) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_set_twt_session_state\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_twt_session_state\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"set_state:%d for dialog_id:%d\0".as_ptr()) as *const u8), state, ((dialog_id) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).state = ((state) as u8);
                break '__kf_loop_1;
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
}

// source line 403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_twt_session_state(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut i: u8 = 0 as u8;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_get_twt_session_state\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (0 as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer mlme object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_twt_session_state\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) && (((((dialog_id) as i32)) != ((255 as i32))))) {
                wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
                return ((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).state) as u32);
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_twt_peer_capabilities(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr) -> u8 {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_get_twt_peer_capabilities\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (0 as u8);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer mlme object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_twt_peer_capabilities\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return ((*(peer_priv)).twt_ctx).peer_capability;
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_twt_peer_capabilities(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut caps: u8) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Peer object not found %pM\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        __qdf_trace_noop((((31 as i32)) as u32), ((b"peer mlme object is NULL\0".as_ptr()) as *const u8));
        return;
    }
    ((*(peer_priv)).twt_ctx).peer_capability = caps;
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_twt_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_is_twt_enabled\0".as_ptr()) as *const u8), (((495 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).twt_cfg).is_twt_enabled;
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_flexible_twt_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_is_flexible_twt_enabled\0".as_ptr()) as *const u8), (((507 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (sDot11fIEhe_cap::__bf_get_flex_twt_sched((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) != 0;
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_sap_set_twt_all_peers_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dialog_id: u8, mut cmd: u32) -> u32 {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL, dialog_id: %d\0".as_ptr()) as *const u8), ((b"mlme_sap_set_twt_all_peers_cmd_in_progress\0".as_ptr()) as *const u8), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d dialog_id: %d\0".as_ptr()) as *const u8), ((b"mlme_sap_set_twt_all_peers_cmd_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((dialog_id) as i32));
        return (((29 as i32)) as u32);
    }
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if (!(!(peer_list).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"mlme_sap_set_twt_all_peers_cmd_in_progress\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((2 as i32)) as u32));
    '__kf_loop_1: while !(peer).is_null() {
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
        if !(peer_priv).is_null() {
            let mut i: u8 = (0 as u8);
            let mut num_twt_sessions: u8 = ((*(peer_priv)).twt_ctx).num_twt_sessions;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_twt_sessions) as i32)))) { break '__kf_loop_2; }
                    let mut existing_dialog_id: u8 = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id;
                    if ((((((existing_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                        ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).active_cmd = cmd;
                        if ((((dialog_id) as i32)) != ((255 as i32))) {
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
        peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((2 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        peer = peer_next;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_any_peer_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dialog_id: u8, mut cmd: u32) -> bool {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut cmd_in_progress: bool = ((0 as i32)) != 0;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL, dialog_id: %d\0".as_ptr()) as *const u8), ((b"mlme_twt_any_peer_cmd_in_progress\0".as_ptr()) as *const u8), ((dialog_id) as i32));
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d dialog_id: %d\0".as_ptr()) as *const u8), ((b"mlme_twt_any_peer_cmd_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((dialog_id) as i32));
        return ((0 as i32)) != 0;
    }
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if (!(!(peer_list).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"mlme_twt_any_peer_cmd_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((2 as i32)) as u32));
    '__kf_loop_1: while !(peer).is_null() {
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
        if !(peer_priv).is_null() {
            let mut i: u8 = (0 as u8);
            let mut num_twt_sessions: u8 = ((*(peer_priv)).twt_ctx).num_twt_sessions;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_twt_sessions) as i32)))) { break '__kf_loop_2; }
                    let mut active_cmd: u32 = 0 as u32;
                    let mut existing_dialog_id: u8 = 0 as u8;
                    active_cmd = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).active_cmd;
                    existing_dialog_id = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id;
                    if ((((((existing_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                        cmd_in_progress = ((active_cmd) == (cmd));
                        if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((cmd_in_progress) as i32)) != 0)) {
                            wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
                            wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
                            return cmd_in_progress;
                        }
                    }
                }
            }
        }
        peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((2 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        peer = peer_next;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return cmd_in_progress;
}

// source line 670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_sap_twt_peer_is_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut i: u8 = (0 as u8);
    let mut cmd_in_progress: bool = ((0 as i32)) != 0;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_sap_twt_peer_is_cmd_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_sap_twt_peer_is_cmd_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            let mut active_cmd: u32 = 0 as u32;
            let mut existing_dialog_id: u8 = 0 as u8;
            active_cmd = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).active_cmd;
            existing_dialog_id = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id;
            if ((((((((existing_dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32)))))) || (((((existing_dialog_id) as i32)) == ((255 as i32))))) {
                cmd_in_progress = ((active_cmd) == (cmd));
                if ((((((dialog_id) as i32)) != ((255 as i32)))) || ((((cmd_in_progress) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return cmd_in_progress;
}

// source line 721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_twt_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut i: u8 = (0 as u8);
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_set_twt_command_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_twt_command_in_progress\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
                ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).active_cmd = cmd;
                if ((((dialog_id) as i32)) != ((255 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 760
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_twt_notify_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut is_twt_notify_in_progress: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object not found\0".as_ptr()) as *const u8), ((b"mlme_is_twt_notify_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_is_twt_notify_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    is_twt_notify_in_progress = (*(mlme_priv)).twt_wait_for_notify;
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return is_twt_notify_in_progress;
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_is_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32, mut pactive_cmd: *mut u32) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut active_cmd: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    let mut is_command_in_progress: bool = ((0 as i32)) != 0;
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"mlme_twt_is_command_in_progress\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_twt_is_command_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_priv)).twt_ctx).num_twt_sessions) as i32)))) { break '__kf_loop_1; }
            active_cmd = ((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).active_cmd;
            if !(pactive_cmd).is_null() {
                (*(pactive_cmd)) = active_cmd;
            }
            if ((((((((*((((&raw mut ((*(peer_priv)).twt_ctx).session_info)) as *mut twt_session_info)).wrapping_offset((i) as isize))).dialog_id) as i32)) == (((dialog_id) as i32)))) || (((((dialog_id) as i32)) == ((255 as i32))))) {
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
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return is_command_in_progress;
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_24ghz_twt_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_is_24ghz_twt_enabled\0".as_ptr()) as *const u8), (((850 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).twt_cfg).enable_twt_24ghz;
}

// source line 858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_twt_disable_info_frame(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_is_twt_disable_info_frame\0".as_ptr()) as *const u8), (((862 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).twt_cfg).disable_twt_info_frame;
}

