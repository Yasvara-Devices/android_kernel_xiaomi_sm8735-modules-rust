// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_peer
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_peer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_is_disconnect_progress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_is_disconnect_progress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_is_assoc_done: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_is_assoc_done ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_assoc_peer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_assoc_peer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_first_active_peer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_first_active_peer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_bridge_peer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_bridge_peer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_primary_peer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_primary_peer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_link_peer_assoc_set: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_link_peer_assoc_set ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_del_hw_bitmap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_del_hw_bitmap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_deauth_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_deauth_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_partner_peer_disconnect_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_partner_peer_disconnect_notify ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_link_peer_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_link_peer_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_links_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_links_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_primary_peer_link_id: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_primary_peer_link_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_peer_get_partner_links_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_peer_get_partner_links_info ; .previous");

// source line 32
unsafe extern "C" fn mlo_partner_peer_create_post(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev_link: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut frm_buf: *mut sk_buff, mut ml_info: *mut mlo_partner_info) {
    let mut peer_create: peer_create_notif_s = core::mem::zeroed::<peer_create_notif_s>();
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    if ((wlan_objmgr_vdev_try_get_ref(vdev_link, (((90 as i32)) as u32))) == ((0 as u32))) {
        (peer_create).vdev_link = vdev_link;
    } else {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is not in created state\0".as_ptr()) as *const u8), ((b"mlo_partner_peer_create_post\0".as_ptr()) as *const u8));
        return;
    }
    wlan_mlo_peer_get_ref(ml_peer);
    (peer_create).ml_peer = ml_peer;
    link_id = wlan_vdev_get_link_id(vdev_link);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ml_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            if ((((link_id) as i32)) != (((((*((((&raw mut (*(ml_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32))) {
                continue '__kf_loop_1;
            }
            qdf_copy_macaddr((((&raw mut (peer_create).addr)) as *mut qdf_mac_addr), (((((&raw mut ((*((((&raw mut (*(ml_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            break '__kf_loop_1;
        }
    }
    status = mlo_peer_create_get_frm_buf(ml_peer, (((&raw mut (peer_create))) as *mut peer_create_notif_s), frm_buf);
    if (((0 as u32)) != (status)) {
        wlan_mlo_peer_release_ref(ml_peer);
        wlan_objmgr_vdev_release_ref(vdev_link, (((90 as i32)) as u32));
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf clone is failed\0".as_ptr()) as *const u8), ((b"mlo_partner_peer_create_post\0".as_ptr()) as *const u8));
        return;
    }
    status = mlo_msgq_post((0 as u32), ml_dev, (((((&raw mut (peer_create))) as *mut peer_create_notif_s)) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_nbuf_free(frm_buf);
        wlan_mlo_peer_release_ref(ml_peer);
        wlan_objmgr_vdev_release_ref(vdev_link, (((90 as i32)) as u32));
    }
}

// source line 80
unsafe extern "C" fn mlo_partner_peer_reassoc_post(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev_link: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut frm_buf: *mut sk_buff, mut ml_info: *mut mlo_partner_info) {
    let mut peer_create: peer_create_notif_s = core::mem::zeroed::<peer_create_notif_s>();
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    if ((wlan_objmgr_vdev_try_get_ref(vdev_link, (((90 as i32)) as u32))) == ((0 as u32))) {
        (peer_create).vdev_link = vdev_link;
    } else {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is not in created state\0".as_ptr()) as *const u8), ((b"mlo_partner_peer_reassoc_post\0".as_ptr()) as *const u8));
        return;
    }
    wlan_mlo_peer_get_ref(ml_peer);
    (peer_create).ml_peer = ml_peer;
    link_id = wlan_vdev_get_link_id(vdev_link);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ml_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            if ((((link_id) as i32)) != (((((*((((&raw mut (*(ml_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32))) {
                continue '__kf_loop_1;
            }
            qdf_copy_macaddr((((&raw mut (peer_create).addr)) as *mut qdf_mac_addr), (((((&raw mut ((*((((&raw mut (*(ml_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            break '__kf_loop_1;
        }
    }
    status = mlo_peer_create_get_frm_buf(ml_peer, (((&raw mut (peer_create))) as *mut peer_create_notif_s), frm_buf);
    if (((0 as u32)) != (status)) {
        wlan_mlo_peer_release_ref(ml_peer);
        wlan_objmgr_vdev_release_ref(vdev_link, (((90 as i32)) as u32));
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf clone is failed\0".as_ptr()) as *const u8), ((b"mlo_partner_peer_reassoc_post\0".as_ptr()) as *const u8));
        return;
    }
    status = mlo_msgq_post((((7 as i32)) as u32), ml_dev, (((((&raw mut (peer_create))) as *mut peer_create_notif_s)) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_nbuf_free(frm_buf);
        wlan_mlo_peer_release_ref(ml_peer);
        wlan_objmgr_vdev_release_ref(vdev_link, (((90 as i32)) as u32));
    }
}

// source line 128
unsafe extern "C" fn mlo_link_peer_assoc_notify(mut ml_dev: *mut wlan_mlo_dev_context, mut peer: *mut wlan_objmgr_peer) {
    let mut peer_assoc: peer_assoc_notify_s = core::mem::zeroed::<peer_assoc_notify_s>();
    let mut status: u32 = 0 as u32;
    (peer_assoc).peer = peer;
    status = mlo_msgq_post((((1 as i32)) as u32), ml_dev, (((((&raw mut (peer_assoc))) as *mut peer_assoc_notify_s)) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    }
}

// source line 140
unsafe extern "C" fn mlo_link_peer_send_assoc_fail(mut ml_dev: *mut wlan_mlo_dev_context, mut peer: *mut wlan_objmgr_peer) {
    let mut peer_assoc_fail: peer_assoc_fail_notify_s = core::mem::zeroed::<peer_assoc_fail_notify_s>();
    let mut status: u32 = 0 as u32;
    (peer_assoc_fail).peer = peer;
    status = mlo_msgq_post((((2 as i32)) as u32), ml_dev, (((((&raw mut (peer_assoc_fail))) as *mut peer_assoc_fail_notify_s)) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    }
}

// source line 152
unsafe extern "C" fn mlo_link_peer_disconnect_notify(mut ml_dev: *mut wlan_mlo_dev_context, mut peer: *mut wlan_objmgr_peer) {
    let mut peer_disconn: peer_discon_notify_s = core::mem::zeroed::<peer_discon_notify_s>();
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    vdev = wlan_peer_get_vdev(peer);
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) == ((((1 as i32)) as u32))) {
        (peer_disconn).peer = peer;
        status = mlo_msgq_post((((3 as i32)) as u32), ml_dev, (((((&raw mut (peer_disconn))) as *mut peer_discon_notify_s)) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
        }
    } else {
        wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    }
}

// source line 174
unsafe extern "C" fn mlo_link_peer_deauth_init(mut ml_dev: *mut wlan_mlo_dev_context, mut peer: *mut wlan_objmgr_peer, mut is_disassoc: u8) {
    let mut peer_deauth: peer_deauth_notify_s = core::mem::zeroed::<peer_deauth_notify_s>();
    let mut status: u32 = 0 as u32;
    (peer_deauth).peer = peer;
    (peer_deauth).is_disassoc = is_disassoc;
    status = mlo_msgq_post((((4 as i32)) as u32), ml_dev, (((((&raw mut (peer_deauth))) as *mut peer_deauth_notify_s)) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    }
}

// source line 216
unsafe extern "C" fn mlo_peer_process_pending_auth(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context) {
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_is_disconnect_progress(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) == ((((2 as i32)) as u32))) {
        status = (0 as u32);
    } else {
        status = (((16 as i32)) as u32);
    }
    mlo_peer_lock_release(ml_peer);
    return status;
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_is_assoc_done(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) == ((((1 as i32)) as u32))) {
        status = (0 as u32);
    } else {
        status = (((16 as i32)) as u32);
    }
    mlo_peer_lock_release(ml_peer);
    return status;
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_assoc_peer(mut ml_peer: *mut wlan_mlo_peer_context) -> *mut wlan_objmgr_peer {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut assoc_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (!(!(ml_peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    mlo_peer_lock_acquire(ml_peer);
    peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_mlo_link_peer_entry);
    if !((*(peer_entry)).link_peer).is_null() {
        assoc_peer = (*(peer_entry)).link_peer;
    }
    mlo_peer_lock_release(ml_peer);
    return assoc_peer;
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_first_active_peer(mut ml_peer: *mut wlan_mlo_peer_context) -> *mut wlan_objmgr_peer {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut active_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: i32 = (0 as i32);
    if (!(!(ml_peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!(peer_entry).is_null())) {
                continue '__kf_loop_1;
            }
            link_peer = (*(peer_entry)).link_peer;
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if ((wlan_peer_get_peer_type(link_peer)) != ((((13 as i32)) as u32))) {
                active_peer = link_peer;
                break '__kf_loop_1;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    return active_peer;
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_bridge_peer(mut ml_peer: *mut wlan_mlo_peer_context) -> *mut wlan_objmgr_peer {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut bridge_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: i32 = (0 as i32);
    if (!(!(ml_peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!(peer_entry).is_null())) {
                continue '__kf_loop_1;
            }
            link_peer = (*(peer_entry)).link_peer;
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if ((wlan_peer_get_peer_type(link_peer)) == ((((13 as i32)) as u32))) {
                if (*(peer_entry)).is_primary {
                    bridge_peer = link_peer;
                } else {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bridge peer is not primary\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_bridge_peer\0".as_ptr()) as *const u8));
                }
                break '__kf_loop_1;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    return bridge_peer;
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_primary_peer(mut ml_peer: *mut wlan_mlo_peer_context) -> *mut wlan_objmgr_peer {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut primary_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: i32 = (0 as i32);
    if (!(!(ml_peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!(peer_entry).is_null())) {
                continue '__kf_loop_1;
            }
            if (!((*(peer_entry)).is_primary)) {
                continue '__kf_loop_1;
            }
            primary_peer = (*(peer_entry)).link_peer;
            break '__kf_loop_1;
        }
    }
    mlo_peer_lock_release(ml_peer);
    return primary_peer;
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_primary_link_vdev(mut ml_peer: *mut wlan_mlo_peer_context) -> *mut wlan_objmgr_vdev {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_link_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((((*(ml_peer)).mlpeer_state) != ((0 as u32)))) && ((((*(ml_peer)).mlpeer_state) != ((((1 as i32)) as u32))))) {
        mlo_peer_lock_release(ml_peer);
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is not created and association is not done\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_link_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            link_peer = (*(peer_entry)).link_peer;
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (*(peer_entry)).is_primary {
                link_vdev = wlan_peer_get_vdev(link_peer);
                if (!(!(link_vdev).is_null())) {
                    mlo_peer_lock_release(ml_peer);
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link vdev not found\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_link_vdev\0".as_ptr()) as *const u8));
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
                }
                if ((wlan_objmgr_vdev_try_get_ref(link_vdev, (((90 as i32)) as u32))) != ((0 as u32))) {
                    mlo_peer_lock_release(ml_peer);
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: taking ref failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_link_vdev\0".as_ptr()) as *const u8));
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
                }
                mlo_peer_lock_release(ml_peer);
                return link_vdev;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: None of the peer is designated as primary\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_link_vdev\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_is_assoc_peer(mut ml_peer: *mut wlan_mlo_peer_context, mut peer: *mut wlan_objmgr_peer) -> bool {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut is_assoc_peer: bool = ((0 as i32)) != 0;
    if (((!(!(ml_peer).is_null()))) || ((!(!(peer).is_null())))) {
        return is_assoc_peer;
    }
    peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_mlo_link_peer_entry);
    if (((*(peer_entry)).link_peer) == (peer)) {
        is_assoc_peer = ((1 as i32)) != 0;
    }
    return is_assoc_peer;
}

// source line 459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_is_assoc_peer(mut ml_peer: *mut wlan_mlo_peer_context, mut peer: *mut wlan_objmgr_peer) -> bool {
    let mut is_assoc_peer: bool = ((0 as i32)) != 0;
    if (((!(!(ml_peer).is_null()))) || ((!(!(peer).is_null())))) {
        return is_assoc_peer;
    }
    mlo_peer_lock_acquire(ml_peer);
    is_assoc_peer = mlo_peer_is_assoc_peer(ml_peer, peer);
    mlo_peer_lock_release(ml_peer);
    return is_assoc_peer;
}

// source line 476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_is_link_peer(mut ml_peer: *mut wlan_mlo_peer_context, mut peer: *mut wlan_objmgr_peer) -> bool {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut is_link_peer: bool = ((0 as i32)) != 0;
    let mut i: u16 = 0 as u16;
    if (((!(!(ml_peer).is_null()))) || ((!(!(peer).is_null())))) {
        return is_link_peer;
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if ((peer) == ((*(peer_entry)).link_peer)) {
                is_link_peer = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    return is_link_peer;
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_partner_peer_assoc_post(mut assoc_peer: *mut wlan_objmgr_peer) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_peers: [*mut wlan_objmgr_peer; 2] = core::mem::zeroed::<[*mut wlan_objmgr_peer; 2]>();
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: u16 = 0 as u16;
    ml_peer = (*(assoc_peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) != ((0 as u32))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    (*(ml_peer)).mlpeer_state = (((1 as i32)) as u32);
    ml_dev = (*(ml_peer)).ml_dev;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*(peer_entry)).link_peer) == (assoc_peer)) {
                continue '__kf_loop_1;
            }
            link_peer = (*(peer_entry)).link_peer;
            if (wlan_peer_is_assoc_rejected(link_peer)) != 0 {
                continue '__kf_loop_1;
            }
            if ((wlan_objmgr_peer_try_get_ref(link_peer, (((90 as i32)) as u32))) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = link_peer;
        }
    }
    wlan_mlo_peer_wsi_link_add(ml_peer);
    mlo_peer_lock_release(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            mlo_link_peer_assoc_notify(ml_dev, (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_link_peer_assoc_set(mut peer: *mut wlan_objmgr_peer, mut is_sent: bool) {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: u16 = 0 as u16;
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*(peer_entry)).link_peer) == (peer)) {
                (*(peer_entry)).peer_assoc_sent = is_sent;
                break '__kf_loop_1;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
}

// source line 588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_del_hw_bitmap(mut peer: *mut wlan_objmgr_peer, mut hw_link_id_bitmap: *mut u32) {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: u16 = 0 as u16;
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if qdf_is_macaddr_zero((((((&raw mut (*(peer_entry)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                continue '__kf_loop_1;
            }
            if (((*(peer_entry)).link_peer) == (peer)) {
                if (!((*(peer_entry)).peer_assoc_sent)) {
                    break '__kf_loop_1;
                }
                continue '__kf_loop_1;
            }
            if (!((*(peer_entry)).peer_assoc_sent)) {
                { let __lp = (hw_link_id_bitmap) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(peer_entry)).hw_link_id) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_deauth_init(mut ml_peer: *mut wlan_mlo_peer_context, mut src_peer: *mut wlan_objmgr_peer, mut is_disassoc: u8) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_peers: [*mut wlan_objmgr_peer; 2] = core::mem::zeroed::<[*mut wlan_objmgr_peer; 2]>();
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: u16 = 0 as u16;
    let mut deauth_sent: u8 = (0 as u8);
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) == ((((2 as i32)) as u32))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    ml_dev = (*(ml_peer)).ml_dev;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            link_peer = (*(peer_entry)).link_peer;
            if ((wlan_objmgr_peer_try_get_ref(link_peer, (((90 as i32)) as u32))) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = link_peer;
        }
    }
    (*(ml_peer)).mlpeer_state = (((2 as i32)) as u32);
    mlo_peer_lock_release(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            if (((((deauth_sent) as i32)) != 0) || (((!(src_peer).is_null()) && (((src_peer) == ((*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)))))))) {
                mlo_link_peer_disconnect_notify(ml_dev, (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)));
            } else {
                mlo_link_peer_deauth_init(ml_dev, (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)), is_disassoc);
                deauth_sent = (((1 as i32)) as u8);
            }
        }
    }
}

// source line 684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_delete(mut ml_peer: *mut wlan_mlo_peer_context) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_peers: [*mut wlan_objmgr_peer; 2] = core::mem::zeroed::<[*mut wlan_objmgr_peer; 2]>();
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: u16 = 0 as u16;
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) == ((((2 as i32)) as u32))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    ml_dev = (*(ml_peer)).ml_dev;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            link_peer = (*(peer_entry)).link_peer;
            if ((wlan_objmgr_peer_try_get_ref(link_peer, (((90 as i32)) as u32))) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = link_peer;
        }
    }
    (*(ml_peer)).mlpeer_state = (((2 as i32)) as u32);
    mlo_peer_lock_release(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            mlo_link_peer_disconnect_notify(ml_dev, (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_partner_peer_create_failed_notify(mut ml_peer: *mut wlan_mlo_peer_context) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_peers: [*mut wlan_objmgr_peer; 2] = core::mem::zeroed::<[*mut wlan_objmgr_peer; 2]>();
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: u16 = 0 as u16;
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) == ((((2 as i32)) as u32))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    (*(ml_peer)).mlpeer_state = (((2 as i32)) as u32);
    ml_dev = (*(ml_peer)).ml_dev;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            link_peer = (*(peer_entry)).link_peer;
            if ((wlan_objmgr_peer_try_get_ref(link_peer, (((90 as i32)) as u32))) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = link_peer;
        }
    }
    mlo_peer_lock_release(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            if ((((i) as i32)) == ((0 as i32))) {
                mlo_link_peer_send_assoc_fail(ml_dev, (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)));
            } else {
                mlo_link_peer_disconnect_notify(ml_dev, (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_partner_peer_disconnect_notify(mut src_peer: *mut wlan_objmgr_peer) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_peers: [*mut wlan_objmgr_peer; 2] = core::mem::zeroed::<[*mut wlan_objmgr_peer; 2]>();
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u16 = 0 as u16;
    ml_peer = (*(src_peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return;
    }
    vdev = wlan_peer_get_vdev(src_peer);
    if (!(!(vdev).is_null())) {
        return;
    }
    if wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) == ((((2 as i32)) as u32))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    wlan_mlo_peer_wsi_link_delete(ml_peer);
    (*(ml_peer)).mlpeer_state = (((2 as i32)) as u32);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    ml_dev = (*(ml_peer)).ml_dev;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"link peer is null\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            if (((*(peer_entry)).link_peer) == (src_peer)) {
                continue '__kf_loop_1;
            }
            link_peer = (*(peer_entry)).link_peer;
            if ((wlan_objmgr_peer_try_get_ref(link_peer, (((90 as i32)) as u32))) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)) = link_peer;
        }
    }
    mlo_peer_lock_release(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            mlo_link_peer_disconnect_notify(ml_dev, (*((((&raw mut (link_peers))) as *mut *mut wlan_objmgr_peer)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 855
unsafe extern "C" fn mlo_peer_populate_link_peer(mut ml_peer: *mut wlan_mlo_peer_context, mut link_peer: *mut wlan_objmgr_peer) {
    mlo_peer_lock_acquire(ml_peer);
    wlan_mlo_peer_get_ref(ml_peer);
    (*(link_peer)).mlo_peer_ctx = ml_peer;
    mlo_peer_lock_release(ml_peer);
}

// source line 865
unsafe extern "C" fn mlo_reset_link_peer(mut ml_peer: *mut wlan_mlo_peer_context, mut link_peer: *mut wlan_objmgr_peer) {
    mlo_peer_lock_acquire(ml_peer);
    (*(link_peer)).mlo_peer_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    wlan_peer_clear_mlo(link_peer);
    mlo_peer_lock_release(ml_peer);
}

// source line 875
unsafe extern "C" fn mlo_peer_free(mut ml_peer: *mut wlan_mlo_peer_context) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (*(ml_peer)).ml_dev;
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML DEV is NULL\0".as_ptr()) as *const u8), ((b"mlo_peer_free\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"ML Peer %pM is freed\0".as_ptr()) as *const u8), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
    wlan_t2lm_timer_stop((((&raw mut ((*(ml_dev)).t2lm_ctx).t2lm_timer)) as *mut wlan_t2lm_timer));
    mlo_t2lm_reset_established_and_upcoming_mapping(ml_dev);
    ttlm_sm_destroy(ml_peer);
    mlo_peer_lock_destroy(ml_peer);
    epcs_dev_peer_lock_destroy((((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info));
    mlo_ap_ml_ptqm_peerid_free(ml_dev, (((*(ml_peer)).mlo_peer_id) as u16));
    mlo_ap_ml_peerid_free((((*(ml_peer)).mlo_peer_id) as u16));
    mlo_peer_free_aid(ml_dev, ml_peer);
    mlo_peer_free_primary_umac(ml_dev, ml_peer);
    wlan_ptqm_peer_migrate_ctx_free(ml_peer);
    __qdf_mem_free(((ml_peer) as *mut core::ffi::c_void));
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_cleanup(mut ml_peer: *mut wlan_mlo_peer_context) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML PEER is NULL\0".as_ptr()) as *const u8), ((b"mlo_peer_cleanup\0".as_ptr()) as *const u8));
        return;
    }
    ml_dev = (*(ml_peer)).ml_dev;
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML DEV is NULL\0".as_ptr()) as *const u8), ((b"mlo_peer_cleanup\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_mlpeer_detach(ml_dev, ml_peer);
    mlo_peer_process_pending_auth(ml_dev, ml_peer);
    mlo_peer_free(ml_peer);
}

// source line 921
unsafe extern "C" fn mlo_peer_attach_link_peer(mut ml_peer: *mut wlan_mlo_peer_context, mut link_peer: *mut wlan_objmgr_peer, mut frm_buf: *mut sk_buff) -> u32 {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut status: u32 = (((1 as i32)) as u32);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u16 = 0 as u16;
    let mut nawds_peer: bool = ((0 as i32)) != 0;
    let mut mesh_peer: bool = ((0 as i32)) != 0;
    if (!(!(link_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev = wlan_peer_get_vdev(link_peer);
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    nawds_peer = wlan_mlo_peer_is_nawds(ml_peer);
    mesh_peer = wlan_mlo_peer_is_mesh(ml_peer);
    mlo_peer_lock_acquire(ml_peer);
    if (((*(ml_peer)).mlpeer_state) != ((0 as u32))) {
        mlo_peer_lock_release(ml_peer);
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML Peer %pM is not in created state (state %d)\0".as_ptr()) as *const u8), ((b"mlo_peer_attach_link_peer\0".as_ptr()) as *const u8), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), (*(ml_peer)).mlpeer_state);
        return status;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if !((*(peer_entry)).link_peer).is_null() {
                continue '__kf_loop_1;
            }
            if ((wlan_objmgr_peer_try_get_ref(link_peer, (((90 as i32)) as u32))) != ((0 as u32))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML Peer %pM, link peer %pM is not in valid state\0".as_ptr()) as *const u8), ((b"mlo_peer_attach_link_peer\0".as_ptr()) as *const u8), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), wlan_peer_get_macaddr(link_peer));
                break '__kf_loop_1;
            }
            (*(peer_entry)).link_peer = link_peer;
            qdf_atomic_inc((((&raw mut ((*(vdev)).vdev_objmgr).wlan_ml_peer_count)) as *mut atomic_t));
            qdf_copy_macaddr((((&raw mut (*(peer_entry)).link_addr)) as *mut qdf_mac_addr), (((((((((((&raw mut (*(link_peer)).macaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            (*(peer_entry)).link_ix = wlan_vdev_get_link_id(vdev);
            pdev = wlan_vdev_get_pdev(wlan_peer_get_vdev(link_peer));
            (*(peer_entry)).hw_link_id = ((wlan_mlo_get_pdev_hw_link_id(pdev)) as u8);
            if ((((((((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) && ((!(mlo_peer_is_assoc_peer(ml_peer, link_peer)))))) || ((((nawds_peer) as i32)) != 0))) || ((((mesh_peer) as i32)) != 0))) || (((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) && ((!(((*((*((*(vdev)).mlo_dev_ctx)).ap_ctx)).mlo_link_reject) != 0)))))) {
                mlo_peer_assign_primary_umac(ml_peer, peer_entry);
            }
            if !(frm_buf).is_null() {
                (*(peer_entry)).assoc_rsp_buf = frm_buf;
            } else {
                (*(peer_entry)).assoc_rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            }
            status = (0 as u32);
            break '__kf_loop_1;
        }
    }
    if (((0 as u32)) == (status)) {
        { let __lp = ((&raw mut (*(ml_peer)).link_peer_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    mlo_peer_lock_release(ml_peer);
    return status;
}

// source line 999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_get_link_peer_assoc_resp_buf(mut ml_peer: *mut wlan_mlo_peer_context, mut link_ix: u8) -> *mut sk_buff {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut frm_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut i: u8 = 0 as u8;
    if (!(!(ml_peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    if ((((link_ix) as i32)) > ((2 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((((*(ml_peer)).mlpeer_state) != ((0 as u32)))) && ((((*(ml_peer)).mlpeer_state) != ((((1 as i32)) as u32))))) {
        mlo_peer_lock_release(ml_peer);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((*(peer_entry)).link_ix) as i32)) == (((link_ix) as i32))) {
                if (!(!((*(peer_entry)).assoc_rsp_buf).is_null())) {
                    break '__kf_loop_1;
                }
                frm_buf = qdf_nbuf_clone((*(peer_entry)).assoc_rsp_buf);
                break '__kf_loop_1;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    return frm_buf;
}

// source line 1039
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_free_all_link_assoc_resp_buf(mut link_peer: *mut wlan_objmgr_peer) {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut i: u8 = 0 as u8;
    ml_peer = (*(link_peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if !((*(peer_entry)).assoc_rsp_buf).is_null() {
                qdf_nbuf_free((*(peer_entry)).assoc_rsp_buf);
                (*(peer_entry)).assoc_rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
}

// source line 1063
unsafe extern "C" fn mlo_peer_detach_link_peer(mut ml_peer: *mut wlan_mlo_peer_context, mut link_peer: *mut wlan_objmgr_peer) -> u32 {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut status: u32 = (((1 as i32)) as u32);
    let mut i: u16 = 0 as u16;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*(peer_entry)).link_peer) != (link_peer)) {
                continue '__kf_loop_1;
            }
            if !((*(peer_entry)).assoc_rsp_buf).is_null() {
                qdf_nbuf_free((*(peer_entry)).assoc_rsp_buf);
                (*(peer_entry)).assoc_rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            }
            vdev = wlan_peer_get_vdev(link_peer);
            if !(vdev).is_null() {
                qdf_atomic_dec((((&raw mut ((*(vdev)).vdev_objmgr).wlan_ml_peer_count)) as *mut atomic_t));
            } else {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null for ml_peer: %pMmld mac addr: %pM\0".as_ptr()) as *const u8), ((b"mlo_peer_detach_link_peer\0".as_ptr()) as *const u8), (((&raw mut (*(link_peer)).macaddr)) as *mut u8), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8));
                {
                    if core::hint::unlikely((!(!(vdev).is_null()))) {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"vdev\0".as_ptr()) as *mut u8), ((b"mlo_peer_detach_link_peer\0".as_ptr()) as *const u8), ((b"cmn/umac/mlo_mgr/src/wlan_mlo_mgr_peer.c\0".as_ptr()) as *mut u8), (1094 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
            }
            wlan_objmgr_peer_release_ref(link_peer, (((90 as i32)) as u32));
            (*(peer_entry)).link_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            { let __lp = ((&raw mut (*(ml_peer)).link_peer_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            status = (0 as u32);
            break '__kf_loop_1;
        }
    }
    mlo_peer_lock_release(ml_peer);
    return status;
}

// source line 1117
unsafe extern "C" fn mlo_dev_get_link_vdevs(mut vdev: *mut wlan_objmgr_vdev, mut ml_dev: *mut wlan_mlo_dev_context, mut ml_info: *mut mlo_partner_info, mut link_vdevs: *mut *mut wlan_objmgr_vdev) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut vdev_link: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_id: u8 = 0 as u8;
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_dev is null\0".as_ptr()) as *const u8), ((b"mlo_dev_get_link_vdevs\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(ml_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_info is null\0".as_ptr()) as *const u8), ((b"mlo_dev_get_link_vdevs\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"num_partner_links %d\0".as_ptr()) as *const u8), (((*(ml_info)).num_partner_links) as i32));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ml_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            link_id = ((*((((&raw mut (*(ml_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id;
            vdev_link = mlo_get_vdev_by_link_id(vdev, link_id, (((90 as i32)) as u32));
            if !(vdev_link).is_null() {
                (*(link_vdevs).wrapping_offset((i) as isize)) = vdev_link;
            } else {
                {
                    j = (0 as u16);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < (((i) as i32)))) { break '__kf_loop_2; }
                        vdev_link = (*(link_vdevs).wrapping_offset((j) as isize));
                        if (!(!(vdev_link).is_null())) {
                            continue '__kf_loop_2;
                        }
                        wlan_objmgr_vdev_release_ref(vdev_link, (((90 as i32)) as u32));
                    }
                }
                return (((4 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 1162
unsafe extern "C" fn mlo_dev_release_link_vdevs(mut link_vdevs: *mut *mut wlan_objmgr_vdev) {
    let mut i: u16 = 0 as u16;
    let mut vdev_link: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev_link = (*(link_vdevs).wrapping_offset((i) as isize));
            if (!(!(vdev_link).is_null())) {
                continue '__kf_loop_1;
            }
            wlan_objmgr_vdev_release_ref(vdev_link, (((90 as i32)) as u32));
        }
    }
}

// source line 1179
unsafe extern "C" fn wlan_mlo_peer_set_t2lm_enable_val(mut ml_peer: *mut wlan_mlo_peer_context, mut ml_info: *mut mlo_partner_info) {
    ((*(ml_peer)).t2lm_policy).t2lm_enable_val = (*(ml_info)).t2lm_enable_val;
}

// source line 1186
unsafe extern "C" fn wlan_mlo_peer_initialize_epcs_info(mut ml_peer: *mut wlan_mlo_peer_context) {
    ((*(ml_peer)).epcs_info).state = (0 as u32);
    ((*(ml_peer)).epcs_info).self_gen_dialog_token = (0 as u8);
}

// source line 1410
unsafe extern "C" fn mlo_bridge_peer_create_post(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context, mut psoc_id: u8) -> u32 {
    return (0 as u32);
}

// source line 1418
unsafe extern "C" fn wlan_mlo_get_bridge_peer_psoc_id(mut vdev: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut link_vdevs: *mut *mut wlan_objmgr_vdev, mut num_partner_links: u8, mut bridge_psoc_id: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 1428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_asreq(mut vdev: *mut wlan_objmgr_vdev, mut link_peer: *mut wlan_objmgr_peer, mut ml_info: *mut mlo_partner_info, mut frm_buf: *mut sk_buff) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut link_vdevs: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut vdev_link: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut link_count: u16 = 0 as u16;
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut iter_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML dev ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ml_peer = (*(link_peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM ML peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    if (!(wlan_mlo_peer_is_assoc_peer(ml_peer, link_peer))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pMAssoc req received on non-assoc peer%pM\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8), (((&raw mut (*(link_peer)).macaddr)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    status = mlo_dev_get_link_vdevs(vdev, ml_dev, ml_info, (((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM get link vdevs failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    if (((*(ml_peer)).mlpeer_state) != ((((1 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM invalid state %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8), (*(ml_peer)).mlpeer_state);
        mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
        return (((16 as i32)) as u32);
    }
    link_count = (0 as u16);
    {
        j = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(ml_peer)).max_links) as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((j) as isize))) as *mut wlan_mlo_link_peer_entry);
            iter_peer = (*(peer_entry)).link_peer;
            if (!(!(iter_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if ((wlan_peer_get_peer_type(iter_peer)) == ((((13 as i32)) as u32))) {
                { let __old = link_count; let __nv = (__old).wrapping_add(1); link_count = __nv; __old };
                continue '__kf_loop_1;
            }
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    vdev_link = (*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                    if (!(!(vdev_link).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if ((vdev_link) != (wlan_peer_get_vdev(iter_peer))) {
                        continue '__kf_loop_2;
                    }
                    { let __old = link_count; let __nv = (__old).wrapping_add(1); link_count = __nv; __old };
                    break '__kf_loop_2;
                }
            }
        }
    }
    if ((((link_count) as i32)) != ((((*(ml_peer)).link_peer_cnt) as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM incorrect link peers\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8));
        mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u16);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
            vdev_link = (*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(vdev_link).is_null())) {
                continue '__kf_loop_3;
            }
            if ((vdev_link) == (vdev)) {
                continue '__kf_loop_3;
            }
            mlo_partner_peer_reassoc_post(ml_dev, vdev_link, ml_peer, frm_buf, ml_info);
        }
    }
    mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
    if (((0 as u32)) != (wlan_mlo_validate_reassocreq(ml_peer))) {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM reassoc proc is failed %pK\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), ml_peer);
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM reassoc handled %pK\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_asreq\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), ml_peer);
    return (0 as u32);
}

// source line 1566
unsafe extern "C" fn set_assoc_peer_for_2link_sap(mut assoc_peer: *mut wlan_objmgr_peer, mut ml_peer: *mut wlan_mlo_peer_context) {
}

// source line 1571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_create(mut vdev: *mut wlan_objmgr_vdev, mut link_peer: *mut wlan_objmgr_peer, mut ml_info: *mut mlo_partner_info, mut frm_buf: *mut sk_buff, mut aid: u16) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut link_vdevs: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut tmp_link_vdevs: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut vdev_link: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut assoc_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut bridge_peer_psoc_id: u8 = (((5 as i32)) as u8);
    let mut is_ml_peer_attached: bool = ((0 as i32)) != 0;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML dev ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        if wlan_mlo_is_mld_ctx_exist((((((((((&raw mut (*(link_peer)).mldaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM is matching with one of the MLD address in the system\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8));
            return (((16 as i32)) as u32);
        }
        if (((((*(ml_info)).num_partner_links) as i32)) > ((1 as i32))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM exceeds MAX assoc limit of %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8), (1 as i32));
            if (!(((*((*(ml_dev)).ap_ctx)).mlo_link_reject) != 0)) {
                return (((1 as i32)) as u32);
            }
        }
        status = mlo_dev_get_link_vdevs(vdev, ml_dev, ml_info, (((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM get link vdevs failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8));
            return (((16 as i32)) as u32);
        }
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                vdev_link = (*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if (!(!(vdev_link).is_null())) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev_link is null\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                }
                if ((wlan_vdev_is_mlo_peer_create_allowed(vdev_link)) != ((0 as u32))) {
                    mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM create not allowed on link vdev %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8), ((wlan_vdev_get_id(vdev_link)) as i32));
                    return (((4 as i32)) as u32);
                }
            }
        }
        {
            i = (0 as u16);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                vdev_link = (*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if ((((!(vdev_link).is_null()) && (((vdev_link) != (vdev))))) && (((((wlan_vdev_get_peer_count(vdev_link)) as i32)) > (((wlan_vdev_get_max_peer_count(vdev_link)) as i32))))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM Max peer count reached on link vdev %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8), ((wlan_vdev_get_id(vdev_link)) as i32));
                    if (!(((*((*(ml_dev)).ap_ctx)).mlo_link_reject) != 0)) {
                        mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
                        return (((1 as i32)) as u32);
                    }
                }
            }
        }
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        ml_peer = wlan_mlo_get_mlpeer(ml_dev, (((((((((&raw mut (*(link_peer)).mldaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr));
        if !(ml_peer).is_null() {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"ML Peer %pM existed, state %d\0".as_ptr()) as *const u8), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), (*(ml_peer)).mlpeer_state);
            (*(ml_peer)).mlpeer_state = (0 as u32);
            (*(ml_peer)).max_links = (*(ml_info)).num_partner_links;
            wlan_mlo_peer_set_t2lm_enable_val(ml_peer, ml_info);
            is_ml_peer_attached = ((1 as i32)) != 0;
        }
    }
    if (!(!(ml_peer).is_null())) {
        ml_peer = ((__qdf_mem_malloc((800u64), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((1684 as i32)) as u32))) as *mut wlan_mlo_peer_context);
        if (!(!(ml_peer).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM mem alloc failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_peer)).mldaddr)) as *mut u8));
            mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            return (((2 as i32)) as u32);
        }
        qdf_atomic_init((((&raw mut (*(ml_peer)).ref_cnt)) as *mut atomic_t));
        mlo_peer_lock_create(ml_peer);
        (*(ml_peer)).ml_dev = ml_dev;
        (*(ml_peer)).mlpeer_state = (0 as u32);
        (*(ml_peer)).max_links = (*(ml_info)).num_partner_links;
        (*(ml_peer)).primary_umac_psoc_id = (((255 as i32)) as u8);
        (*(ml_peer)).migrate_primary_umac_psoc_id = (((255 as i32)) as u8);
        (*(ml_peer)).primary_umac_migration_in_progress = ((0 as i32)) != 0;
        (*(ml_peer)).mlo_peer_id = ((mlo_ap_ml_peerid_alloc()) as u32);
        if (((*(ml_peer)).mlo_peer_id) == ((((65535 as i32)) as u32))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM invalid ml peer id\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
            mlo_peer_free(ml_peer);
            mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            return (((1 as i32)) as u32);
        }
        qdf_copy_macaddr((((&raw mut (*(ml_peer)).peer_mld_addr)) as *mut qdf_mac_addr), (((((((((((&raw mut (*(link_peer)).mldaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        wlan_mlo_peer_set_t2lm_enable_val(ml_peer, ml_info);
        status = ttlm_sm_create(ml_peer);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TTLM state machine create failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8));
            mlo_peer_free(ml_peer);
            mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            return (((4 as i32)) as u32);
        }
        epcs_dev_peer_lock_create((((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info));
        wlan_mlo_peer_initialize_epcs_info(ml_peer);
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
            if ((((aid) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
                status = mlo_peer_allocate_aid(ml_dev, ml_peer);
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM aid alloc failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
                    mlo_peer_free(ml_peer);
                    mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
                    return status;
                }
            } else {
                (*(ml_peer)).assoc_id = aid;
            }
        }
    }
    mlo_peer_populate_nawds_params(ml_peer, ml_info);
    mlo_peer_populate_mesh_params(ml_peer, ml_info);
    status = mlo_peer_attach_link_peer(ml_peer, link_peer, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM link peer attach failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
        if (((((is_ml_peer_attached) as i32)) != 0) && (((((*(ml_peer)).link_peer_cnt) as i32)) != 0)) {
            return status;
        }
        if is_ml_peer_attached {
            mlo_dev_mlpeer_detach(ml_dev, ml_peer);
        }
        mlo_peer_free(ml_peer);
        mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
        return status;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        {
            i = (0 as u16);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
                if (!(!((*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev_link is null\0".as_ptr()) as *const u8));
                    continue '__kf_loop_3;
                }
                if ((wlan_objmgr_vdev_try_get_ref((*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((90 as i32)) as u32))) != ((0 as u32))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is not in created state\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8));
                    {
                        j = (0 as u16);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as i32)) < (((i) as i32)))) { break '__kf_loop_4; }
                            if (!(!((*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((j) as isize))).is_null())) {
                                continue '__kf_loop_4;
                            }
                            wlan_objmgr_vdev_release_ref((*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((j) as isize)), (((90 as i32)) as u32));
                        }
                    }
                    mlo_reset_link_peer(ml_peer, link_peer);
                    mlo_peer_detach_link_peer(ml_peer, link_peer);
                    mlo_peer_free(ml_peer);
                    mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
                    return (((16 as i32)) as u32);
                }
                (*((((&raw mut (tmp_link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)) = (*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            }
        }
        status = wlan_mlo_get_bridge_peer_psoc_id(vdev, ml_peer, (((&raw mut (tmp_link_vdevs))) as *mut *mut wlan_objmgr_vdev), (*(ml_info)).num_partner_links, (((&raw mut (bridge_peer_psoc_id))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d: Failed to derive bridge peer psoc id\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32));
            mlo_reset_link_peer(ml_peer, link_peer);
            mlo_peer_detach_link_peer(ml_peer, link_peer);
            mlo_peer_free(ml_peer);
            mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            mlo_dev_release_link_vdevs((((&raw mut (tmp_link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            return (((16 as i32)) as u32);
        }
    }
    if ((((((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) && ((!(((*((*(ml_dev)).ap_ctx)).mlo_link_reject) != 0))))) || ((((wlan_mlo_peer_is_nawds(ml_peer)) as i32)) != 0))) || ((((wlan_mlo_peer_is_mesh(ml_peer)) as i32)) != 0)) {
        mlo_peer_allocate_primary_umac(ml_dev, ml_peer, (((&raw mut (tmp_link_vdevs))) as *mut *mut wlan_objmgr_vdev));
    }
    wlan_ptqm_peer_migrate_ctx_alloc(ml_peer);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        mlo_dev_release_link_vdevs((((&raw mut (tmp_link_vdevs))) as *mut *mut wlan_objmgr_vdev));
    }
    mlo_peer_populate_link_peer(ml_peer, link_peer);
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) || (((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) && ((!(is_ml_peer_attached)))))) {
        if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) && ((((mlo_mgr_ml_peer_exist_on_diff_ml_ctx((((((((&raw mut (*(link_peer)).mldaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as i32)) != 0)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM is exists, creation failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
            mlo_reset_link_peer(ml_peer, link_peer);
            mlo_peer_detach_link_peer(ml_peer, link_peer);
            mlo_peer_free(ml_peer);
            mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            return (((14 as i32)) as u32);
        }
        status = mlo_dev_mlpeer_attach(ml_dev, ml_peer);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM attach failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
            mlo_reset_link_peer(ml_peer, link_peer);
            mlo_peer_detach_link_peer(ml_peer, link_peer);
            mlo_peer_free(ml_peer);
            mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            return status;
        }
    }
    wlan_mlo_peer_get_ref(ml_peer);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        {
            i = (0 as u16);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_5; }
                vdev_link = (*((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if (!(!(vdev_link).is_null())) {
                    continue '__kf_loop_5;
                }
                if ((vdev_link) == (vdev)) {
                    continue '__kf_loop_5;
                }
                mlo_partner_peer_create_post(ml_dev, vdev_link, ml_peer, frm_buf, ml_info);
            }
        }
        status = mlo_bridge_peer_create_post(ml_dev, ml_peer, bridge_peer_psoc_id);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d: Bridge peer creation failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32));
            wlan_mlo_partner_peer_create_failed_notify(ml_peer);
            mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
            wlan_mlo_peer_release_ref(ml_peer);
            return (((16 as i32)) as u32);
        }
    }
    mlo_dev_release_link_vdevs((((&raw mut (link_vdevs))) as *mut *mut wlan_objmgr_vdev));
    if (((*(ml_peer)).mlpeer_state) == ((((2 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM allocation failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
        wlan_mlo_peer_release_ref(ml_peer);
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM allocated %pK\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_create\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), ml_peer);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        if (((((((*(ml_peer)).max_links) as i32)) == ((1 as i32)))) && ((((((*(ml_peer)).link_peer_cnt) as i32)) == ((1 as i32))))) {
            assoc_peer = ((*((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset(((0 as i32)) as isize))).link_peer;
            if !(assoc_peer).is_null() {
                mlo_mlme_peer_assoc_resp(assoc_peer);
            }
        } else {
            set_assoc_peer_for_2link_sap(assoc_peer, ml_peer);
        }
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        wlan_clear_peer_level_tid_to_link_mapping(vdev);
    }
    psoc = wlan_peer_get_psoc(link_peer);
    wlan_minidump_log(((ml_peer) as *mut core::ffi::c_void), (800u64), ((psoc) as *mut core::ffi::c_void), (((9 as i32)) as u32), ((b"wlan_mlo_peer_context\0".as_ptr()) as *const u8));
    wlan_mlo_peer_release_ref(ml_peer);
    return (0 as u32);
}

// source line 1938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_link_peer_attach(mut ml_peer: *mut wlan_mlo_peer_context, mut peer: *mut wlan_objmgr_peer, mut frm_buf: *mut sk_buff) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut assoc_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = mlo_peer_attach_link_peer(ml_peer, peer, frm_buf);
    if (((0 as u32)) != (status)) {
        return status;
    }
    mlo_peer_populate_link_peer(ml_peer, peer);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        if (((((*(ml_peer)).max_links) as i32)) == ((((*(ml_peer)).link_peer_cnt) as i32))) {
            assoc_peer = ((*((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset(((0 as i32)) as isize))).link_peer;
            if !(assoc_peer).is_null() {
                mlo_mlme_peer_assoc_resp(assoc_peer);
            }
        }
    }
    return status;
}

// source line 1974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_link_asresp_attach(mut ml_peer: *mut wlan_mlo_peer_context, mut peer: *mut wlan_objmgr_peer, mut frm_buf: *mut sk_buff) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ml peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_link_asresp_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(peer).is_null())) {
        { let __lp = ((&raw mut (*(ml_peer)).link_asresp_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ml peer or link peer pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_link_asresp_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if ((peer) == ((*(peer_entry)).link_peer)) {
                { let __lp = ((&raw mut (*(ml_peer)).link_asresp_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if !((*(peer_entry)).assoc_rsp_buf).is_null() {
                    qdf_nbuf_free((*(peer_entry)).assoc_rsp_buf);
                    (*(peer_entry)).assoc_rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                }
                if !(frm_buf).is_null() {
                    (*(peer_entry)).assoc_rsp_buf = frm_buf;
                } else {
                    (*(peer_entry)).assoc_rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                }
                break '__kf_loop_1;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    return (0 as u32);
}

// source line 2020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_link_peer_delete(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((17 as i32)) as u32);
    }
    if (((*(ml_peer)).mlpeer_state) != ((((2 as i32)) as u32))) {
        wlan_mlo_peer_wsi_link_delete(ml_peer);
    }
    psoc = wlan_peer_get_psoc(peer);
    wlan_minidump_remove(((ml_peer) as *mut core::ffi::c_void), (800u64), ((psoc) as *mut core::ffi::c_void), (((9 as i32)) as u32), ((b"wlan_mlo_peer_context\0".as_ptr()) as *const u8));
    mlo_reset_link_peer(ml_peer, peer);
    mlo_peer_detach_link_peer(ml_peer, peer);
    if (((*(ml_peer)).mlpeer_state) != ((((2 as i32)) as u32))) {
        wlan_mlo_peer_wsi_link_add(ml_peer);
    }
    wlan_mlo_peer_release_ref(ml_peer);
    return (0 as u32);
}

// source line 2049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_get_link_peer_assoc_req_buf(mut ml_peer: *mut wlan_mlo_peer_context, mut link_ix: u8) -> *mut sk_buff {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut assocbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (!(!(ml_peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    peer = wlan_mlo_peer_get_assoc_peer(ml_peer);
    if (!(!(peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    assocbuf = mlo_mlme_get_link_assoc_req(peer, link_ix);
    return assocbuf;
}

// source line 2068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_links_info(mut peer: *mut wlan_objmgr_peer, mut ml_links: *mut mlo_tgt_partner_info) {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut ix: u8 = 0 as u8;
    let mut idx: u8 = (0 as u8);
    let mut ml_emlcap: *mut wlan_mlo_eml_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_eml_cap);
    ml_peer = (*(peer)).mlo_peer_ctx;
    (*(ml_links)).num_partner_links = (0 as u8);
    if (!(!(ml_peer).is_null())) {
        return;
    }
    ml_emlcap = (((&raw mut (*(ml_peer)).mlpeer_emlcap)) as *mut wlan_mlo_eml_cap);
    mlo_peer_lock_acquire(ml_peer);
    if (((((*(ml_peer)).mlpeer_state) != ((0 as u32)))) && ((((*(ml_peer)).mlpeer_state) != ((((1 as i32)) as u32))))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            link_peer = (*(peer_entry)).link_peer;
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            if ((link_peer) == (peer)) {
                continue '__kf_loop_1;
            }
            if (wlan_peer_is_assoc_rejected(link_peer)) != 0 {
                continue '__kf_loop_1;
            }
            link_vdev = wlan_peer_get_vdev(link_peer);
            if (!(!(link_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((*(ml_links)).num_partner_links) as i32)) >= ((2 as i32))) {
                break '__kf_loop_1;
            }
            ix = (*(ml_links)).num_partner_links;
            ((*((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))).vdev_id = wlan_vdev_get_id(link_vdev);
            ((*((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))).hw_mld_link_id = (*(peer_entry)).hw_link_id;
            mlo_tgt_link_info::__bf_set_mlo_enabled((((((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))) as *mut mlo_tgt_link_info), (((1 as i32)) as u32));
            mlo_tgt_link_info::__bf_set_mlo_assoc_link((((((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))) as *mut mlo_tgt_link_info), ((wlan_peer_mlme_is_assoc_peer(link_peer)) as u32));
            mlo_tgt_link_info::__bf_set_mlo_primary_umac((((((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))) as *mut mlo_tgt_link_info), (((*(peer_entry)).is_primary) as u32));
            mlo_tgt_link_info::__bf_set_mlo_logical_link_index_valid((((((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))) as *mut mlo_tgt_link_info), (((1 as i32)) as u32));
            mlo_tgt_link_info::__bf_set_emlsr_support((((((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))) as *mut mlo_tgt_link_info), ((wlan_mlo_eml_cap::__bf_get_emlsr_supp(((ml_emlcap) as *const wlan_mlo_eml_cap))) as u32));
            ((*((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))).logical_link_index = ((((((idx) as i32)).wrapping_sub((1 as i32)))) as u32);
            mlo_tgt_link_info::__bf_set_mlo_bridge_peer((((((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))) as *mut mlo_tgt_link_info), (((*(link_peer)).mlo_bridge_peer) as u32));
            mlo_tgt_link_info::__bf_set_ieee_link_id((((((((&raw mut (*(ml_links)).link_info)) as *mut mlo_tgt_link_info)).wrapping_offset((ix) as isize))) as *mut mlo_tgt_link_info), ((wlan_vdev_get_link_id(link_vdev)) as u32));
            { let __lp = ((&raw mut (*(ml_links)).num_partner_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    mlo_peer_lock_release(ml_peer);
}

// source line 2135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_primary_peer_link_id(mut peer: *mut wlan_objmgr_peer) -> u8 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_peer_link_id\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    return wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer(ml_peer);
}

// source line 2151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer(mut ml_peer: *mut wlan_mlo_peer_context) -> u8 {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut vdev_link_id: u8 = 0 as u8;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((((*(ml_peer)).mlpeer_state) != ((0 as u32)))) && ((((*(ml_peer)).mlpeer_state) != ((((1 as i32)) as u32))))) {
        mlo_peer_lock_release(ml_peer);
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is not created and association is not done\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            link_peer = (*(peer_entry)).link_peer;
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (*(peer_entry)).is_primary {
                link_vdev = wlan_peer_get_vdev(link_peer);
                if (!(!(link_vdev).is_null())) {
                    mlo_peer_lock_release(ml_peer);
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link vdev not found\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer\0".as_ptr()) as *const u8));
                    return (((255 as i32)) as u8);
                }
                vdev_link_id = wlan_vdev_get_link_id(link_vdev);
                mlo_peer_lock_release(ml_peer);
                return vdev_link_id;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: None of the peer is designated as primary\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_get_primary_peer_link_id_by_ml_peer\0".as_ptr()) as *const u8));
    return (((255 as i32)) as u8);
}

// source line 2261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_get_partner_links_info(mut peer: *mut wlan_objmgr_peer, mut ml_links: *mut mlo_partner_info) {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut ix: u8 = 0 as u8;
    ml_peer = (*(peer)).mlo_peer_ctx;
    (*(ml_links)).num_partner_links = (0 as u8);
    if (!(!(ml_peer).is_null())) {
        return;
    }
    mlo_peer_lock_acquire(ml_peer);
    if (((((*(ml_peer)).mlpeer_state) != ((0 as u32)))) && ((((*(ml_peer)).mlpeer_state) != ((((1 as i32)) as u32))))) {
        mlo_peer_lock_release(ml_peer);
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            link_peer = (*(peer_entry)).link_peer;
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if ((link_peer) == (peer)) {
                continue '__kf_loop_1;
            }
            link_vdev = wlan_peer_get_vdev(link_peer);
            if (!(!(link_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((*(ml_links)).num_partner_links) as i32)) >= ((2 as i32))) {
                break '__kf_loop_1;
            }
            ix = (*(ml_links)).num_partner_links;
            if ((((ix) as i32)) < ((3 as i32))) {
                ((*((((&raw mut (*(ml_links)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((ix) as isize))).link_id = (*(peer_entry)).link_ix;
                ((*((((&raw mut (*(ml_links)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((ix) as isize))).is_bridge = ((wlan_peer_get_peer_type(link_peer)) == ((((13 as i32)) as u32)));
                qdf_copy_macaddr((((&raw mut ((*((((&raw mut (*(ml_links)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((ix) as isize))).link_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(peer_entry)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                { let __lp = ((&raw mut (*(ml_links)).num_partner_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
}

// source line 2453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_validate_reassocreq(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut status: u32 = (0 as u32);
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ml peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_validate_reassocreq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlo_peer_lock_acquire(ml_peer);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!((*(peer_entry)).link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((((i) as i32)) != 0) && ((!(!((*(peer_entry)).assoc_rsp_buf).is_null()))))) && (((wlan_peer_get_peer_type((*(peer_entry)).link_peer)) != ((((13 as i32)) as u32))))) {
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    mlo_peer_lock_release(ml_peer);
    return status;
}

// source line 2837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_wsi_stats_block_cmd() {
}

// source line 2841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_wsi_stats_allow_cmd() {
}

// source line 2845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_wsi_link_info_send_cmd() -> u32 {
    return (0 as u32);
}

// source line 2850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_wsi_link_add(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    return (0 as u32);
}

// source line 2855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_wsi_link_delete(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    return (0 as u32);
}

// source line 2862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_ap_vdev_add_assoc_entry(mut vdev: *mut wlan_objmgr_vdev, mut mld_addr: *mut qdf_mac_addr) {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut assoc_list: *mut wlan_mlo_sta_assoc_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_assoc_pending_list);
    let mut sta_entry: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    if (((!(!(mld_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_ap(vdev))))) {
        return;
    }
    assoc_list = (((&raw mut (*((*(mld_ctx)).ap_ctx)).assoc_list)) as *mut wlan_mlo_sta_assoc_pending_list);
    sta_entry = wlan_mlo_ap_vdev_find_assoc_entry(vdev, mld_addr);
    if !(sta_entry).is_null() {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Duplicate entry %pM\0".as_ptr()) as *const u8), ((b"wlan_mlo_ap_vdev_add_assoc_entry\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
        return;
    }
    sta_entry = ((__qdf_mem_malloc((32u64), ((b"wlan_mlo_ap_vdev_add_assoc_entry\0".as_ptr()) as *const u8), (((2881 as i32)) as u32))) as *mut wlan_mlo_sta_entry);
    if (!(!(sta_entry).is_null())) {
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(sta_entry)).peer_mld_addr)) as *mut qdf_mac_addr), ((((((mld_addr).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (*(sta_entry)).time = ((jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))) as u64);
    qdf_spin_lock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock), ((b"wlan_mlo_ap_vdev_add_assoc_entry\0".as_ptr()) as *const u8));
    qdf_list_insert_back((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s), (((&raw mut (*(sta_entry)).mac_node)) as *mut list_head));
    if (!((*(assoc_list)).is_timer_started)) {
        qdf_timer_start((((&raw mut (*(assoc_list)).rem_peer_mld_mac)) as *mut __qdf_timer_t), (3000 as i32));
        (*(assoc_list)).is_timer_started = ((1 as i32)) != 0;
    }
    qdf_spin_unlock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock));
}

// source line 2900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_ap_vdev_del_assoc_entry(mut vdev: *mut wlan_objmgr_vdev, mut mld_addr: *mut qdf_mac_addr) {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut assoc_list: *mut wlan_mlo_sta_assoc_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_assoc_pending_list);
    let mut sta_entry: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    if (((!(!(mld_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_ap(vdev))))) {
        return;
    }
    assoc_list = (((&raw mut (*((*(mld_ctx)).ap_ctx)).assoc_list)) as *mut wlan_mlo_sta_assoc_pending_list);
    sta_entry = wlan_mlo_ap_vdev_find_assoc_entry(vdev, mld_addr);
    if (!(!(sta_entry).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock), ((b"wlan_mlo_ap_vdev_del_assoc_entry\0".as_ptr()) as *const u8));
    qdf_list_remove_node((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s), (((&raw mut (*(sta_entry)).mac_node)) as *mut list_head));
    __qdf_mem_free(((sta_entry) as *mut core::ffi::c_void));
    if (((((qdf_list_empty((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s))) as i32)) != 0) && (((((*(assoc_list)).is_timer_started) as i32)) != 0)) {
        (*(assoc_list)).is_timer_started = ((0 as i32)) != 0;
        qdf_timer_stop((((&raw mut (*(assoc_list)).rem_peer_mld_mac)) as *mut __qdf_timer_t));
    }
    qdf_spin_unlock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock));
}

// source line 2926
#[inline(always)]
unsafe extern "C" fn wlan_mlo_assoc_list_peek_head(mut assoc_list: *mut qdf_list_s) -> *mut wlan_mlo_sta_entry {
    let mut sta_entry: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    let mut list_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if ((qdf_list_peek_front(assoc_list, (((&raw mut (list_node))) as *mut *mut list_head))) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    }
    sta_entry = { {
}
(((((((list_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_mlo_sta_entry) };
    return sta_entry;
}

// source line 2941
#[inline(always)]
unsafe extern "C" fn wlan_mlo_sta_get_next_sta_entry(mut assoc_list: *mut qdf_list_s, mut sta_entry: *mut wlan_mlo_sta_entry) -> *mut wlan_mlo_sta_entry {
    let mut next_sta_entry: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    let mut node: *mut list_head = (((&raw mut (*(sta_entry)).mac_node)) as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(node).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    }
    if ((qdf_list_peek_next(assoc_list, node, (((&raw mut (next_node))) as *mut *mut list_head))) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    }
    next_sta_entry = { {
}
(((((((next_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_mlo_sta_entry) };
    return next_sta_entry;
}

// source line 2962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_ap_vdev_find_assoc_entry(mut vdev: *mut wlan_objmgr_vdev, mut mld_addr: *mut qdf_mac_addr) -> *mut wlan_mlo_sta_entry {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut assoc_list: *mut wlan_mlo_sta_assoc_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_assoc_pending_list);
    let mut sta_entry: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    let mut next_sta_entry: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    if (((!(!(mld_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_ap(vdev))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    }
    assoc_list = (((&raw mut (*((*(mld_ctx)).ap_ctx)).assoc_list)) as *mut wlan_mlo_sta_assoc_pending_list);
    if qdf_list_empty((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"list is empty\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    }
    qdf_spin_lock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock), ((b"wlan_mlo_ap_vdev_find_assoc_entry\0".as_ptr()) as *const u8));
    sta_entry = wlan_mlo_assoc_list_peek_head((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s));
    '__kf_loop_1: while !(sta_entry).is_null() {
        if qdf_is_macaddr_equal((((((&raw mut (*(sta_entry)).peer_mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((mld_addr) as *const qdf_mac_addr)) {
            qdf_spin_unlock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock));
            return sta_entry;
        }
        next_sta_entry = wlan_mlo_sta_get_next_sta_entry((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s), sta_entry);
        sta_entry = next_sta_entry;
    }
    qdf_spin_unlock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
}

// source line 2997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_ap_delete_assoc_list_entries(mut ctx: *mut core::ffi::c_void) {
    let mut assoc_list: *mut wlan_mlo_sta_assoc_pending_list = ((ctx) as *mut wlan_mlo_sta_assoc_pending_list);
    let mut sta_entry: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    let mut sta_entry_next: *mut wlan_mlo_sta_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_entry);
    let mut current_time: u64 = 0 as u64;
    if (!(!(assoc_list).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"assoc pending list is empty\0".as_ptr()) as *const u8));
        return;
    }
    if qdf_list_empty((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"list is empty\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock), ((b"wlan_mlo_ap_delete_assoc_list_entries\0".as_ptr()) as *const u8));
    sta_entry = wlan_mlo_assoc_list_peek_head((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s));
    current_time = ((jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))) as u64);
    '__kf_loop_1: while !(sta_entry).is_null() {
        sta_entry_next = wlan_mlo_sta_get_next_sta_entry((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s), sta_entry);
        if ((((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && ((((((((((*(sta_entry)).time).wrapping_add((((3000 as i32)) as u64)))).wrapping_sub(current_time))) as i64)) < ((0 as i64)))))) || (((((*(assoc_list)).force_remove) as i32)) != 0)) {
            qdf_list_remove_node((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s), (((&raw mut (*(sta_entry)).mac_node)) as *mut list_head));
            __qdf_mem_free(((sta_entry) as *mut core::ffi::c_void));
        } else {
            qdf_timer_start((((&raw mut (*(assoc_list)).rem_peer_mld_mac)) as *mut __qdf_timer_t), (3000 as i32));
            (*(assoc_list)).is_timer_started = ((1 as i32)) != 0;
            qdf_spin_unlock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock));
            return;
        }
        sta_entry = sta_entry_next;
    }
    if (((((qdf_list_empty((((&raw mut (*(assoc_list)).peer_list)) as *mut qdf_list_s))) as i32)) != 0) && (((((*(assoc_list)).is_timer_started) as i32)) != 0)) {
        (*(assoc_list)).is_timer_started = ((0 as i32)) != 0;
        qdf_timer_stop((((&raw mut (*(assoc_list)).rem_peer_mld_mac)) as *mut __qdf_timer_t));
    }
    qdf_spin_unlock_bh((((&raw mut (*(assoc_list)).list_lock)) as *mut qdf_spinlock));
}

