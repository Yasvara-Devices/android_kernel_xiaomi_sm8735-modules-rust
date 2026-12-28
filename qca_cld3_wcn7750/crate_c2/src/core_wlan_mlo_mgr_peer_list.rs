// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_peer_list
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_peer_list.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_get_mlpeer_by_linkmac: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_get_mlpeer_by_linkmac ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_get_mlpeer_by_mld_mac: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_get_mlpeer_by_mld_mac ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_get_mlpeer_by_peer_mladdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_get_mlpeer_by_peer_mladdr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_mlo_get_mlpeer_by_ml_peerid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_mlo_get_mlpeer_by_ml_peerid ; .previous");

// source line 41
#[inline(always)]
unsafe extern "C" fn wlan_mlo_peer_list_peek_head(mut peer_list: *mut qdf_list_s) -> *mut wlan_mlo_peer_context {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if ((qdf_list_peek_front(peer_list, (((&raw mut (peer_node))) as *mut *mut list_head))) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    }
    ml_peer = { {
}
(((((((peer_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_mlo_peer_context) };
    return ml_peer;
}

// source line 56
#[inline(always)]
unsafe extern "C" fn wlan_mlo_peer_get_next_mlpeer(mut peer_list: *mut qdf_list_s, mut ml_peer: *mut wlan_mlo_peer_context) -> *mut wlan_mlo_peer_context {
    let mut next_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut node: *mut list_head = (((&raw mut (*(ml_peer)).peer_node)) as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(node).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    }
    if ((qdf_list_peek_next(peer_list, node, (((&raw mut (next_node))) as *mut *mut list_head))) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    }
    next_peer = { {
}
(((((((next_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_mlo_peer_context) };
    return next_peer;
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_mlpeer(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_addr: *const qdf_mac_addr) -> *mut wlan_mlo_peer_context {
    let mut hash_index: u8 = 0 as u8;
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_list);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut next_ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer_hash_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    mlo_peer_list = (((&raw mut (*(ml_dev)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    hash_index = (({ let __a: i32 = (((*((((&raw const (*(ml_addr)).bytes)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    peer_hash_list = (((((((&raw mut (*(mlo_peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s);
    ml_peer = wlan_mlo_peer_list_peek_head(peer_hash_list);
    '__kf_loop_1: while !(ml_peer).is_null() {
        if qdf_is_macaddr_equal((((((&raw mut (*(ml_peer)).peer_mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ml_addr) {
            return ml_peer;
        }
        next_ml_peer = wlan_mlo_peer_get_next_mlpeer(peer_hash_list, ml_peer);
        ml_peer = next_ml_peer;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_iterate_ml_peerlist(mut ml_dev: *mut wlan_mlo_dev_context, mut handler: Option<unsafe extern "C" fn(*mut wlan_mlo_dev_context, *mut core::ffi::c_void, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut hash_index: u8 = 0 as u8;
    let mut peerlist: *mut wlan_mlo_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_list);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut next: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer_hash_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    peerlist = (((&raw mut (*(ml_dev)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    ml_peerlist_lock_acquire(peerlist);
    {
        hash_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_index; let __nv = (__old).wrapping_add(1); hash_index = __nv; __old }; }
            if !(((((hash_index) as i32)) < ((64 as i32)))) { break '__kf_loop_1; }
            peer_hash_list = (((((((&raw mut (*(peerlist)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s);
            ml_peer = wlan_mlo_peer_list_peek_head(peer_hash_list);
            '__kf_loop_2: while !(ml_peer).is_null() {
                status = ((handler).unwrap_unchecked())(ml_dev, ((ml_peer) as *mut core::ffi::c_void), arg);
                if ((status) == ((0 as u32))) {
                    ml_peerlist_lock_release(peerlist);
                    return (0 as u32);
                }
                next = wlan_mlo_peer_get_next_mlpeer(peer_hash_list, ml_peer);
                ml_peer = next;
            }
        }
    }
    ml_peerlist_lock_release(peerlist);
    return (((17 as i32)) as u32);
}

// source line 151
unsafe extern "C" fn wlan_find_mlpeer_link_mac_addr(mut ml_dev: *mut wlan_mlo_dev_context, mut iter_ml_peer: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut link_mac_arg: *mut mac_addr_search = ((arg) as *mut mac_addr_search);
    let mut link_peer: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut i: u8 = 0 as u8;
    ml_peer = ((iter_ml_peer) as *mut wlan_mlo_peer_context);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer mac %pM\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            link_peer = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d, index %d ML Peer exists with mac %pM\0".as_ptr()) as *const u8), ((i) as i32), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(link_peer)).link_addr).bytes)) as *mut u8));
            if qdf_is_macaddr_equal((((((&raw mut (*(link_mac_arg)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(link_peer)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                (*(link_mac_arg)).ml_peer = ml_peer;
                return (0 as u32);
            }
        }
    }
    return (((17 as i32)) as u32);
}

// source line 181
unsafe extern "C" fn wlan_find_mlpeer_mld_mac_addr(mut ml_dev: *mut wlan_mlo_dev_context, mut iter_ml_peer: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut mld_mac_arg: *mut mac_addr_search = ((arg) as *mut mac_addr_search);
    let mut ml_peer: *mut wlan_mlo_peer_context = ((iter_ml_peer) as *mut wlan_mlo_peer_context);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer mac %pM\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
    if qdf_is_macaddr_equal((((((&raw mut (*(mld_mac_arg)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(ml_peer)).peer_mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        (*(mld_mac_arg)).ml_peer = ml_peer;
        return (0 as u32);
    }
    return (((17 as i32)) as u32);
}

// source line 202
unsafe extern "C" fn wlan_find_mlpeer_aid(mut ml_dev: *mut wlan_mlo_dev_context, mut iter_ml_peer: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut aid_arg: *mut aid_search = ((arg) as *mut aid_search);
    let mut ml_peer: *mut wlan_mlo_peer_context = ((iter_ml_peer) as *mut wlan_mlo_peer_context);
    if (((((*(aid_arg)).aid) as i32)) == ((((*(ml_peer)).assoc_id) as i32))) {
        (*(aid_arg)).ml_peer = ml_peer;
        return (0 as u32);
    }
    return (((17 as i32)) as u32);
}

// source line 220
unsafe extern "C" fn wlan_find_mlpeer_ml_peerid(mut ml_dev: *mut wlan_mlo_dev_context, mut iter_ml_peer: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut mlpeer_id_arg: *mut mlpeerid_search = ((arg) as *mut mlpeerid_search);
    let mut ml_peer: *mut wlan_mlo_peer_context = ((iter_ml_peer) as *mut wlan_mlo_peer_context);
    if (((((*(mlpeer_id_arg)).ml_peerid) as u32)) == ((*(ml_peer)).mlo_peer_id)) {
        (*(mlpeer_id_arg)).ml_peer = ml_peer;
        return (0 as u32);
    }
    return (((17 as i32)) as u32);
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_mlpeer_by_linkmac(mut ml_dev: *mut wlan_mlo_dev_context, mut link_mac: *mut qdf_mac_addr) -> *mut wlan_mlo_peer_context {
    let mut link_mac_arg: mac_addr_search = core::mem::zeroed::<mac_addr_search>();
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer search with link mac %pM\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(link_mac)).bytes)) as *mut u8));
    qdf_copy_macaddr((((&raw mut (link_mac_arg).mac_addr)) as *mut qdf_mac_addr), ((link_mac) as *const qdf_mac_addr));
    status = wlan_mlo_iterate_ml_peerlist(ml_dev, Some(wlan_find_mlpeer_link_mac_addr), (((((&raw mut (link_mac_arg))) as *mut mac_addr_search)) as *mut core::ffi::c_void));
    if ((status) == ((0 as u32))) {
        return (link_mac_arg).ml_peer;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_mlpeer_by_aid(mut ml_dev: *mut wlan_mlo_dev_context, mut assoc_id: u16) -> *mut wlan_mlo_peer_context {
    let mut aid_arg: aid_search = core::mem::zeroed::<aid_search>();
    let mut status: u32 = 0 as u32;
    (aid_arg).aid = assoc_id;
    status = wlan_mlo_iterate_ml_peerlist(ml_dev, Some(wlan_find_mlpeer_aid), (((((&raw mut (aid_arg))) as *mut aid_search)) as *mut core::ffi::c_void));
    if ((status) == ((0 as u32))) {
        return (aid_arg).ml_peer;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_mlpeer_by_mld_mac(mut ml_dev: *mut wlan_mlo_dev_context, mut mld_mac: *mut qdf_mac_addr) -> *mut wlan_mlo_peer_context {
    let mut mld_mac_arg: mac_addr_search = core::mem::zeroed::<mac_addr_search>();
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer search with mld mac %pM\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(mld_mac)).bytes)) as *mut u8));
    qdf_copy_macaddr((((&raw mut (mld_mac_arg).mac_addr)) as *mut qdf_mac_addr), ((mld_mac) as *const qdf_mac_addr));
    status = wlan_mlo_iterate_ml_peerlist(ml_dev, Some(wlan_find_mlpeer_mld_mac_addr), (((((&raw mut (mld_mac_arg))) as *mut mac_addr_search)) as *mut core::ffi::c_void));
    if (((0 as u32)) == (status)) {
        return (mld_mac_arg).ml_peer;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_mlpeer_by_peer_mladdr(mut mldaddr: *mut qdf_mac_addr, mut mldev: *mut *mut wlan_mlo_dev_context) -> *mut wlan_mlo_peer_context {
    let mut mld_cur: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mld_next: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut ml_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    }
    ml_link_lock_acquire(mlo_mgr_ctx);
    ml_list = (((&raw mut (*(mlo_mgr_ctx)).ml_dev_list)) as *mut qdf_list_s);
    mld_cur = wlan_mlo_list_peek_head(ml_list);
    '__kf_loop_1: while !(mld_cur).is_null() {
        ml_peer = mlo_get_mlpeer(mld_cur, ((mldaddr) as *const qdf_mac_addr));
        if ((ml_peer) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context))) {
            (*(mldev)) = mld_cur;
            ml_link_lock_release(mlo_mgr_ctx);
            return ml_peer;
        }
        mld_next = wlan_mlo_get_next_mld_ctx(ml_list, mld_cur);
        mld_cur = mld_next;
    }
    ml_link_lock_release(mlo_mgr_ctx);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_mlpeer_by_ml_peerid(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peerid: u16) -> *mut wlan_mlo_peer_context {
    let mut peerid_arg: mlpeerid_search = core::mem::zeroed::<mlpeerid_search>();
    let mut status: u32 = 0 as u32;
    (peerid_arg).ml_peerid = ml_peerid;
    status = wlan_mlo_iterate_ml_peerlist(ml_dev, Some(wlan_find_mlpeer_ml_peerid), (((((&raw mut (peerid_arg))) as *mut mlpeerid_search)) as *mut core::ffi::c_void));
    if ((status) == ((0 as u32))) {
        return (peerid_arg).ml_peer;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_mlpeer(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_addr: *mut qdf_mac_addr) -> *mut wlan_mlo_peer_context {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_list);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer search mac %pM\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut (*(ml_addr)).bytes)) as *mut u8));
    mlo_peer_list = (((&raw mut (*(ml_dev)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    ml_peerlist_lock_acquire(mlo_peer_list);
    ml_peer = mlo_get_mlpeer(ml_dev, ((ml_addr) as *const qdf_mac_addr));
    if (!(!(ml_peer).is_null())) {
        ml_peerlist_lock_release(mlo_peer_list);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    }
    ml_peerlist_lock_release(mlo_peer_list);
    return ml_peer;
}

// source line 379
unsafe extern "C" fn wlan_mlo_peerlist_add_tail(mut obj_list: *mut qdf_list_s, mut obj: *mut wlan_mlo_peer_context) {
    qdf_list_insert_back(obj_list, (((&raw mut (*(obj)).peer_node)) as *mut list_head));
}

// source line 385
unsafe extern "C" fn wlan_mlo_peerlist_remove_mlpeer(mut obj_list: *mut qdf_list_s, mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut peer_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    peer_node = (((&raw mut (*(ml_peer)).peer_node)) as *mut list_head);
    if ((qdf_list_remove_node(obj_list, peer_node)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_dev_mlpeer_attach(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut hash_index: u8 = 0 as u8;
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (((&raw mut (*(ml_dev)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    ml_peerlist_lock_acquire(mlo_peer_list);
    if !(mlo_get_mlpeer(ml_dev, (((((&raw mut (*(ml_peer)).peer_mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))).is_null() {
        ml_peerlist_lock_release(mlo_peer_list);
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer exists with mac %pM\0".as_ptr()) as *const u8), ((b"mlo_dev_mlpeer_attach\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
        return (((14 as i32)) as u32);
    }
    hash_index = (({ let __a: i32 = (((*((((((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    wlan_mlo_peerlist_add_tail((((((((&raw mut (*(mlo_peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), ml_peer);
    ml_peerlist_lock_release(mlo_peer_list);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer %pM is attached\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
    return (0 as u32);
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_dev_mlpeer_detach(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut hash_index: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (((&raw mut (*(ml_dev)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    ml_peerlist_lock_acquire(mlo_peer_list);
    hash_index = (({ let __a: i32 = (((*((((((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    status = wlan_mlo_peerlist_remove_mlpeer((((((((&raw mut (*(mlo_peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((hash_index) as isize))) as *mut qdf_list_s), ml_peer);
    ml_peerlist_lock_release(mlo_peer_list);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer %pM is detached\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
    return status;
}

// source line 452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_dev_mlpeer_list_init(mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_list);
    let mut i: u16 = 0 as u16;
    mlo_peer_list = (((&raw mut (*(ml_dev)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    ml_peerlist_lock_create(mlo_peer_list);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_1; }
            qdf_list_create((((((((&raw mut (*(mlo_peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (((1670 as i32)) as u32));
        }
    }
    if !((*(ml_dev)).ap_ctx).is_null() {
        qdf_spinlock_create((((&raw mut ((*((*(ml_dev)).ap_ctx)).assoc_list).list_lock)) as *mut qdf_spinlock), ((b"mlo_dev_mlpeer_list_init\0".as_ptr()) as *const u8), (465 as i32));
        qdf_list_create((((&raw mut ((*((*(ml_dev)).ap_ctx)).assoc_list).peer_list)) as *mut qdf_list_s), (((1542 as i32)) as u32));
        ((*((*(ml_dev)).ap_ctx)).assoc_list).is_timer_started = ((0 as i32)) != 0;
        qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*((*(ml_dev)).ap_ctx)).assoc_list).rem_peer_mld_mac)) as *mut __qdf_timer_t), Some(wlan_mlo_ap_delete_assoc_list_entries), (((((&raw mut (*((*(ml_dev)).ap_ctx)).assoc_list)) as *mut wlan_mlo_sta_assoc_pending_list)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_dev_mlpeer_list_deinit(mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_list);
    if !((*(ml_dev)).ap_ctx).is_null() {
        if ((*((*(ml_dev)).ap_ctx)).assoc_list).is_timer_started {
            ((*((*(ml_dev)).ap_ctx)).assoc_list).force_remove = ((1 as i32)) != 0;
            wlan_mlo_ap_delete_assoc_list_entries((((((&raw mut (*((*(ml_dev)).ap_ctx)).assoc_list)) as *mut wlan_mlo_sta_assoc_pending_list)) as *mut core::ffi::c_void));
        }
        qdf_timer_free((((&raw mut ((*((*(ml_dev)).ap_ctx)).assoc_list).rem_peer_mld_mac)) as *mut __qdf_timer_t));
        qdf_list_destroy((((&raw mut ((*((*(ml_dev)).ap_ctx)).assoc_list).peer_list)) as *mut qdf_list_s));
        qdf_spinlock_destroy((((&raw mut ((*((*(ml_dev)).ap_ctx)).assoc_list).list_lock)) as *mut qdf_spinlock));
    }
    mlo_peer_list = (((&raw mut (*(ml_dev)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_1; }
            qdf_list_destroy((((((((&raw mut (*(mlo_peer_list)).peer_hash)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s));
        }
    }
    ml_peerlist_lock_destroy(mlo_peer_list);
    return (0 as u32);
}

