// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_aid
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_aid.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
unsafe extern "C" fn mlo_peer_set_aid_bit(mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, mut assoc_id_ix: u16) {
    let mut ix: u16 = 0 as u16;
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    {
        ix = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ix; let __nv = (__old).wrapping_add(1); ix = __nv; __old }; }
            if !(((((ix) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((ix) as isize));
            if !(vdev_aid_mgr).is_null() {
                __qdf_set_bit(((assoc_id_ix) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
            }
        }
    }
}

// source line 39
unsafe extern "C" fn wlan_mlo_check_aid_free(mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, mut assoc_idx: u16, mut skip_link: bool, mut link_ix: u8) -> bool {
    let mut j: u16 = 0 as u16;
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    {
        j = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((skip_link) as i32)) != 0) && (((((j) as i32)) == (((link_ix) as i32))))) {
                continue '__kf_loop_1;
            }
            vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((j) as isize));
            if ((!(vdev_aid_mgr).is_null()) && ((((__qdf_test_bit(((assoc_idx) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64))) as i32)) != 0)) {
                break '__kf_loop_1;
            }
            if ((((j) as i32)) == ((1 as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 63
unsafe extern "C" fn wlan_mlo_aid_idx_check(mut start_idx: u16, mut end_idx: u16, mut curr_idx: u16) -> bool {
    if ((((start_idx) as i32)) < (((end_idx) as i32))) {
        return ((((curr_idx) as i32)) < (((end_idx) as i32)));
    }
    return ((((curr_idx) as i32)) >= (((end_idx) as i32)));
}

// source line 72
unsafe extern "C" fn wlan_mlo_aid_idx_update(mut start_idx: u16, mut end_idx: u16, mut curr_idx: u16) -> i32 {
    if ((((start_idx) as i32)) < (((end_idx) as i32))) {
        return ((((curr_idx) as i32)).wrapping_add((1 as i32)));
    }
    if ((((curr_idx) as i32)) >= (((end_idx) as i32))) {
        return ((((curr_idx) as i32)).wrapping_sub((1 as i32)));
    }
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID index is out of sync\0".as_ptr()) as *const u8), ((b"wlan_mlo_aid_idx_update\0".as_ptr()) as *const u8));
    {
        {
        }
    }
    return (0 as i32);
}

// source line 86
unsafe extern "C" fn wlan_mlo_alloc_aid(mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, mut start_idx: u16, mut end_idx: u16, mut link_ix: u8, mut is_mlo_peer: bool) -> u16 {
    let mut assoc_id: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut first_aid: u16 = (0 as u16);
    let mut assoc_idx: u16 = start_idx;
    let mut signed_assoc_idx: i32 = ((assoc_idx) as i32);
    '__kf_loop_1: while wlan_mlo_aid_idx_check(start_idx, end_idx, assoc_idx) {
        if __qdf_test_bit(((assoc_idx) as u32), (((&raw mut (*(ml_aid_mgr)).aid_bitmap)) as *mut u64)) {
            signed_assoc_idx = wlan_mlo_aid_idx_update(start_idx, end_idx, assoc_idx);
            if ((signed_assoc_idx) < ((0 as i32))) {
                break '__kf_loop_1;
            }
            assoc_idx = ((signed_assoc_idx) as u16);
            continue '__kf_loop_1;
        }
        if is_mlo_peer {
            if wlan_mlo_check_aid_free(ml_aid_mgr, assoc_idx, ((0 as i32)) != 0, link_ix) {
                mlo_peer_set_aid_bit(ml_aid_mgr, assoc_idx);
                __qdf_set_bit(((assoc_idx) as u32), (((&raw mut (*(ml_aid_mgr)).aid_bitmap)) as *mut u64));
                assoc_id = ((((((assoc_idx) as i32)).wrapping_add((1 as i32)))) as u16);
                break '__kf_loop_1;
            }
        } else {
            vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((link_ix) as isize));
            if (!(!(vdev_aid_mgr).is_null())) {
                break '__kf_loop_1;
            }
            if __qdf_test_bit(((assoc_idx) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64)) {
                signed_assoc_idx = wlan_mlo_aid_idx_update(start_idx, end_idx, assoc_idx);
                if ((signed_assoc_idx) < ((0 as i32))) {
                    break '__kf_loop_1;
                }
                assoc_idx = ((signed_assoc_idx) as u16);
                continue '__kf_loop_1;
            }
            if (!((first_aid) != 0)) {
                first_aid = ((((((assoc_idx) as i32)).wrapping_add((1 as i32)))) as u16);
            }
            if (!(wlan_mlo_check_aid_free(ml_aid_mgr, assoc_idx, ((1 as i32)) != 0, link_ix))) {
                assoc_id = ((((((assoc_idx) as i32)).wrapping_add((1 as i32)))) as u16);
                vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((link_ix) as isize));
                __qdf_set_bit(((assoc_idx) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
                first_aid = (0 as u16);
                break '__kf_loop_1;
            }
        }
        signed_assoc_idx = wlan_mlo_aid_idx_update(start_idx, end_idx, assoc_idx);
        if ((signed_assoc_idx) < ((0 as i32))) {
            break '__kf_loop_1;
        }
        assoc_idx = ((signed_assoc_idx) as u16);
    }
    if (((!(is_mlo_peer))) && ((((first_aid) as i32)) != 0)) {
        vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((link_ix) as isize));
        __qdf_set_bit(((((((first_aid) as i32)).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
        assoc_id = first_aid;
    }
    return assoc_id;
}

// source line 172
unsafe extern "C" fn _wlan_mlo_peer_alloc_aid(mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, mut is_mlo_peer: bool, mut t2lm_peer: bool, mut link_ix: u8) -> u16 {
    let mut assoc_id: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut start_aid: u16 = 0 as u16;
    let mut aid_end1: u16 = 0 as u16;
    let mut aid_end2: u16 = 0 as u16;
    let mut tot_aid: u16 = 0 as u16;
    let mut pool_1_max_aid: u16 = 0 as u16;
    start_aid = (*(ml_aid_mgr)).start_aid;
    if ((((start_aid) as i32)) > ((((*(ml_aid_mgr)).max_aid) as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAX AID %d is less than start aid %d \0".as_ptr()) as *const u8), ((b"_wlan_mlo_peer_alloc_aid\0".as_ptr()) as *const u8), (((*(ml_aid_mgr)).max_aid) as i32), ((start_aid) as i32));
        return assoc_id;
    }
    tot_aid = (((((((*(ml_aid_mgr)).max_aid) as i32)).wrapping_sub(((start_aid) as i32)))) as u16);
    pool_1_max_aid = (({ let __a: i32 = ((tot_aid) as i32); let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    aid_end1 = ((((((pool_1_max_aid) as i32)).wrapping_add(((start_aid) as i32)))) as u16);
    aid_end2 = ((((((((pool_1_max_aid) as i32)).wrapping_add(((pool_1_max_aid) as i32)))).wrapping_add(((start_aid) as i32)))) as u16);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"max_aid = %d start_aid = %d tot_aid = %d pool_1_max_aid = %d aid_end1 = %d aid_end2 = %d\0".as_ptr()) as *const u8), (((*(ml_aid_mgr)).max_aid) as i32), ((start_aid) as i32), ((tot_aid) as i32), ((pool_1_max_aid) as i32), ((aid_end1) as i32), ((aid_end2) as i32));
    if ((((((start_aid) as i32)) > (((aid_end1) as i32)))) || (((((aid_end1) as i32)) > (((aid_end2) as i32))))) {
        assoc_id = wlan_mlo_alloc_aid(ml_aid_mgr, start_aid, (*(ml_aid_mgr)).max_aid, link_ix, is_mlo_peer);
        return assoc_id;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"T2LM peer = %d\0".as_ptr()) as *const u8), ((t2lm_peer) as i32));
    if t2lm_peer {
        assoc_id = wlan_mlo_alloc_aid(ml_aid_mgr, aid_end1, aid_end2, link_ix, is_mlo_peer);
        if ((((assoc_id) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
            return assoc_id;
        }
        assoc_id = wlan_mlo_alloc_aid(ml_aid_mgr, aid_end2, (*(ml_aid_mgr)).max_aid, link_ix, is_mlo_peer);
        if ((((assoc_id) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
            return assoc_id;
        }
        assoc_id = wlan_mlo_alloc_aid(ml_aid_mgr, aid_end1, start_aid, link_ix, is_mlo_peer);
    } else {
        assoc_id = wlan_mlo_alloc_aid(ml_aid_mgr, start_aid, aid_end1, link_ix, is_mlo_peer);
        if ((((assoc_id) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
            return assoc_id;
        }
        assoc_id = wlan_mlo_alloc_aid(ml_aid_mgr, aid_end2, (*(ml_aid_mgr)).max_aid, link_ix, is_mlo_peer);
        if ((((assoc_id) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
            return assoc_id;
        }
        assoc_id = wlan_mlo_alloc_aid(ml_aid_mgr, aid_end2, aid_end1, link_ix, is_mlo_peer);
    }
    return assoc_id;
}

// source line 260
unsafe extern "C" fn wlan_mlo_peer_alloc_aid(mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, mut is_mlo_peer: bool, mut t2lm_peer: bool, mut link_ix: u8) -> u16 {
    let mut assoc_id: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  MLO mgr context is NULL, assoc id alloc failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_alloc_aid\0".as_ptr()) as *const u8));
        return assoc_id;
    }
    if (((!(is_mlo_peer))) && (((((link_ix) as i32)) == ((255 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  is MLO peer %d, link_ix %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_alloc_aid\0".as_ptr()) as *const u8), ((is_mlo_peer) as i32), ((link_ix) as i32));
        return assoc_id;
    }
    ml_aid_lock_acquire(mlo_mgr_ctx);
    assoc_id = _wlan_mlo_peer_alloc_aid(ml_aid_mgr, is_mlo_peer, t2lm_peer, link_ix);
    if ((((assoc_id) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO aid allocation failed (reached max)\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_alloc_aid\0".as_ptr()) as *const u8));
    }
    ml_aid_lock_release(mlo_mgr_ctx);
    return assoc_id;
}

// source line 290
unsafe extern "C" fn wlan_mlme_peer_alloc_aid(mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr, mut no_lock: bool) -> u16 {
    let mut assoc_id: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut i: u16 = 0 as u16;
    let mut start_aid: u16 = 0 as u16;
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        return assoc_id;
    }
    if (!(no_lock)) {
        ml_aid_lock_acquire(mlo_mgr_ctx);
    }
    start_aid = (*(vdev_aid_mgr)).start_aid;
    {
        i = start_aid;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(vdev_aid_mgr)).max_aid) as i32)))) { break '__kf_loop_1; }
            if __qdf_test_bit(((i) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64)) {
                continue '__kf_loop_1;
            }
            assoc_id = ((((((i) as i32)).wrapping_add((1 as i32)))) as u16);
            __qdf_set_bit(((i) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
            break '__kf_loop_1;
        }
    }
    if (!(no_lock)) {
        ml_aid_lock_release(mlo_mgr_ctx);
    }
    if ((((i) as i32)) == ((((*(vdev_aid_mgr)).max_aid) as i32))) {
        return ((((1 as i32)).wrapping_neg()) as u16);
    }
    return assoc_id;
}

// source line 324
unsafe extern "C" fn wlan_mlo_peer_set_aid(mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, mut is_mlo_peer: bool, mut link_ix: u8, mut assoc_id: u16) -> u32 {
    let mut j: u16 = 0 as u16;
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((!(is_mlo_peer))) && (((((link_ix) as i32)) == ((255 as i32))))) {
        return (((16 as i32)) as u32);
    }
    ml_aid_lock_acquire(mlo_mgr_ctx);
    if __qdf_test_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(ml_aid_mgr)).aid_bitmap)) as *mut u64)) {
        ml_aid_lock_release(mlo_mgr_ctx);
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc id %d is not available on ml aid mgr\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_set_aid\0".as_ptr()) as *const u8), ((assoc_id) as i32));
        return (((16 as i32)) as u32);
    }
    if is_mlo_peer {
        if ((((((assoc_id) as i32)) < ((((*(ml_aid_mgr)).start_aid) as i32)))) || (((((assoc_id) as i32)) >= ((((*(ml_aid_mgr)).max_aid) as i32))))) {
            ml_aid_lock_release(mlo_mgr_ctx);
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc id %d is not in bounds, start aid %d, max aid %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_set_aid\0".as_ptr()) as *const u8), ((assoc_id) as i32), (((*(ml_aid_mgr)).start_aid) as i32), (((*(ml_aid_mgr)).max_aid) as i32));
            return (((16 as i32)) as u32);
        }
        {
            j = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((j) as isize));
                if ((!(vdev_aid_mgr).is_null()) && ((((__qdf_test_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64))) as i32)) != 0)) {
                    ml_aid_lock_release(mlo_mgr_ctx);
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc id %d is not available on link vdev %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_set_aid\0".as_ptr()) as *const u8), ((assoc_id) as i32), ((j) as i32));
                    return (((16 as i32)) as u32);
                }
                if ((((j) as i32)) == ((1 as i32))) {
                    mlo_peer_set_aid_bit(ml_aid_mgr, ((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u16));
                }
            }
        }
        __qdf_set_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(ml_aid_mgr)).aid_bitmap)) as *mut u64));
    } else {
        vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((link_ix) as isize));
        if (!(!(vdev_aid_mgr).is_null())) {
            ml_aid_lock_release(mlo_mgr_ctx);
            return (((16 as i32)) as u32);
        }
        if ((((((assoc_id) as i32)) < ((((*(vdev_aid_mgr)).start_aid) as i32)))) || (((((assoc_id) as i32)) >= ((((*(vdev_aid_mgr)).max_aid) as i32))))) {
            ml_aid_lock_release(mlo_mgr_ctx);
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc id %d is not in bounds, start aid %d, max aid %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_set_aid\0".as_ptr()) as *const u8), ((assoc_id) as i32), (((*(vdev_aid_mgr)).start_aid) as i32), (((*(vdev_aid_mgr)).max_aid) as i32));
            return (((16 as i32)) as u32);
        }
        if __qdf_test_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64)) {
            ml_aid_lock_release(mlo_mgr_ctx);
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc id %d is not available on vdev aid mgr\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_set_aid\0".as_ptr()) as *const u8), ((assoc_id) as i32));
            return (((16 as i32)) as u32);
        }
        __qdf_set_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
    }
    ml_aid_lock_release(mlo_mgr_ctx);
    return (0 as u32);
}

// source line 404
unsafe extern "C" fn wlan_mlme_peer_set_aid(mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr, mut no_lock: bool, mut assoc_id: u16) -> u32 {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(mlo_mgr_ctx).is_null())) {
        return status;
    }
    if (!(no_lock)) {
        ml_aid_lock_acquire(mlo_mgr_ctx);
    }
    if ((((((assoc_id) as i32)) < ((((*(vdev_aid_mgr)).start_aid) as i32)))) || (((((assoc_id) as i32)) >= ((((*(vdev_aid_mgr)).max_aid) as i32))))) {
        if (!(no_lock)) {
            ml_aid_lock_release(mlo_mgr_ctx);
        }
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc id %d is not in bounds, start aid %d, max aid %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_peer_set_aid\0".as_ptr()) as *const u8), ((assoc_id) as i32), (((*(vdev_aid_mgr)).start_aid) as i32), (((*(vdev_aid_mgr)).max_aid) as i32));
        return (((16 as i32)) as u32);
    }
    if (!(__qdf_test_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64)))) {
        __qdf_set_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
        status = (0 as u32);
    }
    if (!(no_lock)) {
        ml_aid_lock_release(mlo_mgr_ctx);
    }
    return status;
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_free_aid(mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, mut link_ix: u8, mut assoc_id: u16) -> u32 {
    let mut j: u16 = 0 as u16;
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut assoc_id_ix: u16 = 0 as u16;
    if (!(!(mlo_mgr_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    ml_aid_lock_acquire(mlo_mgr_ctx);
    assoc_id_ix = ((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u16);
    if __qdf_test_bit(((assoc_id_ix) as u32), (((&raw mut (*(ml_aid_mgr)).aid_bitmap)) as *mut u64)) {
        __qdf_clear_bit(((assoc_id_ix) as u32), (((&raw mut (*(ml_aid_mgr)).aid_bitmap)) as *mut u64));
        {
            j = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((j) as isize));
                if ((!(vdev_aid_mgr).is_null()) && ((((__qdf_test_bit(((assoc_id_ix) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64))) as i32)) != 0)) {
                    __qdf_clear_bit(((assoc_id_ix) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
                }
            }
        }
    } else {
        if ((((((link_ix) as i32)) != ((255 as i32)))) && (((((link_ix) as i32)) < ((2 as i32))))) {
            vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((link_ix) as isize));
            if !(vdev_aid_mgr).is_null() {
                __qdf_clear_bit(((assoc_id_ix) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
            }
        } else {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID free failed, link ix(%d) is invalid for assoc_id %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_free_aid\0".as_ptr()) as *const u8), ((link_ix) as i32), ((assoc_id) as i32));
        }
    }
    ml_aid_lock_release(mlo_mgr_ctx);
    return (0 as u32);
}

// source line 483
unsafe extern "C" fn wlan_mlme_peer_aid_is_set(mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr, mut no_lock: bool, mut assoc_id: u16) -> i32 {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut isset: i32 = (0 as i32);
    if (!(!(mlo_mgr_ctx).is_null())) {
        return isset;
    }
    if (!(no_lock)) {
        ml_aid_lock_acquire(mlo_mgr_ctx);
    }
    isset = ((__qdf_test_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64))) as i32);
    if (!(no_lock)) {
        ml_aid_lock_release(mlo_mgr_ctx);
    }
    return isset;
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_peer_free_aid(mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr, mut no_lock: bool, mut assoc_id: u16) {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        return;
    }
    if (!(no_lock)) {
        ml_aid_lock_acquire(mlo_mgr_ctx);
    }
    __qdf_clear_bit(((((((((assoc_id) as i32)) & ((!((49152 as i32)))))).wrapping_sub((1 as i32)))) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64));
    if (!(no_lock)) {
        ml_aid_lock_release(mlo_mgr_ctx);
    }
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_aid_count(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut i: u16 = 0 as u16;
    let mut aid_count: u16 = (0 as u16);
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    if (!(!(vdev_aid_mgr).is_null())) {
        return ((((1 as i32)).wrapping_neg()) as u16);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(vdev_aid_mgr)).max_aid) as i32)))) { break '__kf_loop_1; }
            if __qdf_test_bit(((i) as u32), (((&raw mut (*(vdev_aid_mgr)).aid_bitmap)) as *mut u64)) {
                { let __old = aid_count; let __nv = (__old).wrapping_add(1); aid_count = __nv; __old };
            }
        }
    }
    return aid_count;
}

// source line 540
unsafe extern "C" fn mlo_peer_t2lm_enabled(mut ml_peer: *mut wlan_mlo_peer_context) -> bool {
    if ((((((*(ml_peer)).t2lm_policy).t2lm_enable_val) > ((0 as u32)))) && (((((*(ml_peer)).t2lm_policy).t2lm_enable_val) < ((((4 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_allocate_aid(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut assoc_id: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut ap_ctx: *mut wlan_mlo_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ap);
    let mut t2lm_peer: bool = ((0 as i32)) != 0;
    ap_ctx = (*(ml_dev)).ap_ctx;
    if (!(!(ap_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ap_ctx is NULL\0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_aid\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32));
        return (((4 as i32)) as u32);
    }
    ml_aid_mgr = (*(ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d aid mgr is NULL\0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_aid\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32));
        return (((4 as i32)) as u32);
    }
    t2lm_peer = mlo_peer_t2lm_enabled(ml_peer);
    assoc_id = wlan_mlo_peer_alloc_aid(ml_aid_mgr, ((1 as i32)) != 0, t2lm_peer, (((255 as i32)) as u8));
    if ((((assoc_id) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d AID alloc failed\0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_aid\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32));
        return (((17 as i32)) as u32);
    }
    (*(ml_peer)).assoc_id = assoc_id;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD ID %d ML Peer %pM ML assoc id %d\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), ((assoc_id) as i32));
    return (0 as u32);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_free_aid(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut status: u32 = (0 as u32);
    if (!(!((*(ml_dev)).ap_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_dev->ap_ctx is null\0".as_ptr()) as *const u8), ((b"mlo_peer_free_aid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is null\0".as_ptr()) as *const u8), ((b"mlo_peer_free_aid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  Free failed, ml_aid_mgr is NULL\0".as_ptr()) as *const u8), ((b"mlo_peer_free_aid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(((*(ml_peer)).assoc_id) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM ML assoc id is 0\0".as_ptr()) as *const u8), ((b"mlo_peer_free_aid\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
        return status;
    }
    wlan_mlo_peer_free_aid(ml_aid_mgr, (((255 as i32)) as u8), (*(ml_peer)).assoc_id);
    return status;
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_aid(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut assoc_id: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut ap_ctx: *mut wlan_mlo_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ap);
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        return assoc_id;
    }
    ap_ctx = (*(ml_dev)).ap_ctx;
    if (!(!(ap_ctx).is_null())) {
        return (((4 as i32)) as u16);
    }
    ml_aid_mgr = (*(ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        return assoc_id;
    }
    return wlan_mlo_peer_alloc_aid(ml_aid_mgr, ((1 as i32)) != 0, ((0 as i32)) != 0, (((255 as i32)) as u8));
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_free_aid(mut vdev: *mut wlan_objmgr_vdev, mut assoc_id: u16) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut ap_ctx: *mut wlan_mlo_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ap);
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        return (((4 as i32)) as u32);
    }
    ap_ctx = (*(ml_dev)).ap_ctx;
    if (!(!(ap_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    ml_aid_mgr = (*(ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        return (((4 as i32)) as u32);
    }
    return wlan_mlo_peer_free_aid(ml_aid_mgr, (((255 as i32)) as u8), assoc_id);
}

// source line 672
unsafe extern "C" fn mlo_peer_set_aid(mut ml_dev: *mut wlan_mlo_dev_context, mut assoc_id: u16) -> u32 {
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut status: u32 = 0 as u32;
    let mut ap_ctx: *mut wlan_mlo_ap = (*(ml_dev)).ap_ctx;
    if (!(!(ap_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    ml_aid_mgr = (*(ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = wlan_mlo_peer_set_aid(ml_aid_mgr, ((1 as i32)) != 0, (((255 as i32)) as u8), assoc_id);
    return status;
}

// source line 692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_set_aid(mut vdev: *mut wlan_objmgr_vdev, mut assoc_id: u16) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        return (((16 as i32)) as u32);
    }
    return mlo_peer_set_aid(ml_dev, assoc_id);
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_aid_set(mut vdev: *mut wlan_objmgr_vdev, mut assoc_id: u16) -> i32 {
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut no_lock: bool = ((1 as i32)) != 0;
    vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    if !(vdev_aid_mgr).is_null() {
        if ((qdf_atomic_read((((&raw mut (*(vdev_aid_mgr)).ref_cnt)) as *mut atomic_t))) > ((1 as i32))) {
            no_lock = ((0 as i32)) != 0;
        }
        return wlan_mlme_peer_aid_is_set(vdev_aid_mgr, no_lock, assoc_id);
    }
    return (0 as i32);
}

// source line 721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_aid(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut assoc_id: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut no_lock: bool = ((1 as i32)) != 0;
    let mut link_id: u8 = 0 as u8;
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
        if !(vdev_aid_mgr).is_null() {
            if ((qdf_atomic_read((((&raw mut (*(vdev_aid_mgr)).ref_cnt)) as *mut atomic_t))) > ((1 as i32))) {
                no_lock = ((0 as i32)) != 0;
            }
            return wlan_mlme_peer_alloc_aid(vdev_aid_mgr, no_lock);
        }
        return assoc_id;
    }
    ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        return assoc_id;
    }
    link_id = mlo_get_link_vdev_ix(ml_dev, vdev);
    assoc_id = wlan_mlo_peer_alloc_aid(ml_aid_mgr, ((0 as i32)) != 0, ((0 as i32)) != 0, link_id);
    return assoc_id;
}

// source line 753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_aid(mut vdev: *mut wlan_objmgr_vdev, mut assoc_id: u16) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut no_lock: bool = ((1 as i32)) != 0;
    let mut link_id: u8 = 0 as u8;
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
        if !(vdev_aid_mgr).is_null() {
            if ((qdf_atomic_read((((&raw mut (*(vdev_aid_mgr)).ref_cnt)) as *mut atomic_t))) > ((1 as i32))) {
                no_lock = ((0 as i32)) != 0;
            }
            return wlan_mlme_peer_set_aid(vdev_aid_mgr, no_lock, assoc_id);
        } else {
            return (((16 as i32)) as u32);
        }
    }
    ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        return (((16 as i32)) as u32);
    }
    link_id = mlo_get_link_vdev_ix(ml_dev, vdev);
    return wlan_mlo_peer_set_aid(ml_aid_mgr, ((0 as i32)) != 0, link_id, assoc_id);
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_free_aid(mut vdev: *mut wlan_objmgr_vdev, mut assoc_id: u16) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut no_lock: bool = ((1 as i32)) != 0;
    let mut link_id: u8 = 0 as u8;
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
        if !(vdev_aid_mgr).is_null() {
            if ((qdf_atomic_read((((&raw mut (*(vdev_aid_mgr)).ref_cnt)) as *mut atomic_t))) > ((1 as i32))) {
                no_lock = ((0 as i32)) != 0;
            }
            wlan_mlme_peer_free_aid(vdev_aid_mgr, no_lock, assoc_id);
        }
        return;
    }
    if (!(!((*(ml_dev)).ap_ctx).is_null())) {
        return;
    }
    ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        return;
    }
    link_id = mlo_get_link_vdev_ix(ml_dev, vdev);
    wlan_mlo_peer_free_aid(ml_aid_mgr, link_id, assoc_id);
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_aid_mgr_max_aid_set(mut vdev: *mut wlan_objmgr_vdev, mut max_aid: u16) {
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut j: u16 = 0 as u16;
    let mut max_sta_count: u16 = (0 as u16);
    let mut aidmgr_sta_count: u16 = (0 as u16);
    aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    if (((!(!(aid_mgr).is_null()))) || ((!((max_aid) != 0)))) {
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV mgr max aid %d\0".as_ptr()) as *const u8), ((max_aid) as i32));
    (*(aid_mgr)).max_aid = max_aid;
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if !(ml_dev).is_null() {
        ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
        if (!(!(ml_aid_mgr).is_null())) {
            return;
        }
        {
            j = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((j) as isize));
                if (!(!(vdev_aid_mgr).is_null())) {
                    continue '__kf_loop_1;
                }
                aidmgr_sta_count = (((((((*(vdev_aid_mgr)).max_aid) as i32)).wrapping_sub((((*(vdev_aid_mgr)).start_aid) as i32)))) as u16);
                if (!((max_sta_count) != 0)) {
                    max_sta_count = aidmgr_sta_count;
                    continue '__kf_loop_1;
                }
                if ((((max_sta_count) as i32)) > (((aidmgr_sta_count) as i32))) {
                    max_sta_count = aidmgr_sta_count;
                }
            }
        }
        (*(ml_aid_mgr)).max_aid = (((((((*(ml_aid_mgr)).start_aid) as i32)).wrapping_add(((max_sta_count) as i32)))) as u16);
        __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO mgr max aid %d\0".as_ptr()) as *const u8), (((*(ml_aid_mgr)).max_aid) as i32));
    }
}

// source line 865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_set_start_aid(mut vdev: *mut wlan_objmgr_vdev, mut start_aid: u16) -> u32 {
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut j: u16 = 0 as u16;
    let mut max_aid_start: u16 = (0 as u16);
    vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    if (!(!(vdev_aid_mgr).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(vdev_aid_mgr)).start_aid = start_aid;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV mgr start aid %d\0".as_ptr()) as *const u8), ((start_aid) as i32));
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if !(ml_dev).is_null() {
        ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
        if (!(!(ml_aid_mgr).is_null())) {
            return (((16 as i32)) as u32);
        }
        {
            j = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                vdev_aid_mgr = (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((j) as isize));
                if (!(!(vdev_aid_mgr).is_null())) {
                    continue '__kf_loop_1;
                }
                if ((((max_aid_start) as i32)) < ((((*(vdev_aid_mgr)).start_aid) as i32))) {
                    max_aid_start = (*(vdev_aid_mgr)).start_aid;
                }
            }
        }
        (*(ml_aid_mgr)).start_aid = max_aid_start;
        __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO mgr start aid %d\0".as_ptr()) as *const u8), ((max_aid_start) as i32));
    }
    return (0 as u32);
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_get_start_aid(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut vdev_aid_mgr: *mut wlan_vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    if (!(!(vdev_aid_mgr).is_null())) {
        return (0 as u16);
    }
    return (*(vdev_aid_mgr)).start_aid;
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_aid_mgr_init(mut max_aid: u16) -> *mut wlan_vdev_aid_mgr {
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = ((__qdf_mem_malloc((264u64), ((b"wlan_vdev_aid_mgr_init\0".as_ptr()) as *const u8), (((918 as i32)) as u32))) as *mut wlan_vdev_aid_mgr);
    if (!(!(aid_mgr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    }
    (*(aid_mgr)).start_aid = (0 as u16);
    (*(aid_mgr)).max_aid = max_aid;
    qdf_atomic_init((((&raw mut (*(aid_mgr)).ref_cnt)) as *mut atomic_t));
    qdf_atomic_inc((((&raw mut (*(aid_mgr)).ref_cnt)) as *mut atomic_t));
    return aid_mgr;
}

// source line 931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_aid_mgr_free(mut aid_mgr: *mut wlan_vdev_aid_mgr) {
    if (!(!(aid_mgr).is_null())) {
        return;
    }
    if (!((qdf_atomic_dec_and_test((((&raw mut (*(aid_mgr)).ref_cnt)) as *mut atomic_t))) != 0)) {
        return;
    }
    (*(aid_mgr)).max_aid = (0 as u16);
    __qdf_mem_free(((aid_mgr) as *mut core::ffi::c_void));
}

// source line 943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_vdev_init_mbss_aid_mgr(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev: *mut wlan_objmgr_vdev, mut tx_vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut txvdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut vdev_iter: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut start_aid: u16 = (0 as u16);
    let mut i: u8 = 0 as u8;
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML DEV pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_init_mbss_aid_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of ML VDEV(%d) is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_init_mbss_aid_mgr\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32));
        return (((16 as i32)) as u32);
    }
    txvdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(tx_vdev);
    if (!(!(txvdev_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of Tx VDEV%d is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_init_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tx_vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev_iter = (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(vdev_iter).is_null())) {
                continue '__kf_loop_1;
            }
            if ((vdev) != (vdev_iter)) {
                continue '__kf_loop_1;
            }
            start_aid = wlan_vdev_mlme_get_start_aid(tx_vdev);
            wlan_vdev_mlme_set_start_aid(vdev, start_aid);
            qdf_atomic_inc((((&raw mut (*(txvdev_aid_mgr)).ref_cnt)) as *mut atomic_t));
            wlan_vdev_mlme_set_aid_mgr(vdev, txvdev_aid_mgr);
            (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)) = txvdev_aid_mgr;
            if !(aid_mgr).is_null() {
                qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: AID mgr is freed for vdev %d with txvdev %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_init_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
                wlan_vdev_aid_mgr_free(aid_mgr);
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"AID mgr replaced for vdev %d with txvdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
        }
    }
    return (0 as u32);
}

// source line 1005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_vdev_deinit_mbss_aid_mgr(mut mldev: *mut wlan_mlo_dev_context, mut vdev: *mut wlan_objmgr_vdev, mut tx_vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut txvdev_aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut vdev_iter: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut i: u8 = 0 as u8;
    if (!(!(mldev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML DEV pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ml_aid_mgr = (*((*(mldev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of ML VDEV(%d) is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), (((*(mldev)).mld_id) as i32));
        return (((16 as i32)) as u32);
    }
    txvdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(tx_vdev);
    if (!(!(txvdev_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of Tx VDEV%d is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tx_vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    if (!(!(aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of VDEV%d is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    if ((aid_mgr) != (txvdev_aid_mgr)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of VDEV%d and tx vdev(%d) aid mgr doesn't match\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev_iter = (*((((&raw mut (*(mldev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(vdev_iter).is_null())) {
                continue '__kf_loop_1;
            }
            if ((vdev) != (vdev_iter)) {
                continue '__kf_loop_1;
            }
            aid_mgr = wlan_vdev_aid_mgr_init((*(ml_aid_mgr)).max_aid);
            if (!(!(aid_mgr).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID bitmap allocation failed for VDEV%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                {
                    {
                    }
                }
                return (((2 as i32)) as u32);
            }
            wlan_vdev_mlme_set_aid_mgr(vdev, aid_mgr);
            (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)) = aid_mgr;
            wlan_vdev_aid_mgr_free(txvdev_aid_mgr);
            __qdf_trace_noop((((143 as i32)) as u32), ((b"AID mgr restored for vdev %d (txvdev %d)\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
        }
    }
    return (0 as u32);
}

// source line 1074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_vdev_init_mbss_aid_mgr(mut vdev: *mut wlan_objmgr_vdev, mut tx_vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut txvdev_aid_mgr: *mut wlan_vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(tx_vdev);
    if (!(!(txvdev_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of Tx VDEV%d is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlme_vdev_init_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tx_vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    qdf_atomic_inc((((&raw mut (*(txvdev_aid_mgr)).ref_cnt)) as *mut atomic_t));
    wlan_vdev_mlme_set_aid_mgr(vdev, txvdev_aid_mgr);
    if !(aid_mgr).is_null() {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: AID mgr is freed for vdev %d with txvdev %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_vdev_init_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
        wlan_vdev_aid_mgr_free(aid_mgr);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"AID mgr replaced for vdev %d with txvdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
    return (0 as u32);
}

// source line 1105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_vdev_deinit_mbss_aid_mgr(mut vdev: *mut wlan_objmgr_vdev, mut tx_vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut txvdev_aid_mgr: *mut wlan_vdev_aid_mgr = wlan_vdev_mlme_get_aid_mgr(tx_vdev);
    if (!(!(txvdev_aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of Tx VDEV%d is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlme_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tx_vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
    if (!(!(aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of VDEV%d is invalid\0".as_ptr()) as *const u8), ((b"wlan_mlme_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    if ((aid_mgr) != (txvdev_aid_mgr)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID mgr of VDEV%d and tx vdev(%d) aid mgr doesn't match\0".as_ptr()) as *const u8), ((b"wlan_mlme_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    aid_mgr = wlan_vdev_aid_mgr_init((*(txvdev_aid_mgr)).max_aid);
    if (!(!(aid_mgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID bitmap allocation failed for VDEV%d\0".as_ptr()) as *const u8), ((b"wlan_mlme_vdev_deinit_mbss_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    wlan_vdev_mlme_set_aid_mgr(vdev, aid_mgr);
    wlan_vdev_aid_mgr_free(txvdev_aid_mgr);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"AID mgr restored for vdev %d (txvdev %d)\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(tx_vdev)) as i32));
    return (0 as u32);
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_vdev_alloc_aid_mgr(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut vdev_iter: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_aidmgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    let mut max_aid: u16 = (((1991 as i32)) as u16);
    if (!(!((*(ml_dev)).ap_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ML AP context is not initialized\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_alloc_aid_mgr\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    ml_aidmgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aidmgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ML AID mgr allocation failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_alloc_aid_mgr\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev_iter = (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(vdev_iter).is_null())) {
                continue '__kf_loop_1;
            }
            if ((vdev) != (vdev_iter)) {
                continue '__kf_loop_1;
            }
            aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
            if (!(!(aid_mgr).is_null())) {
                aid_mgr = wlan_vdev_aid_mgr_init(max_aid);
                if !(aid_mgr).is_null() {
                    wlan_vdev_mlme_set_aid_mgr(vdev, aid_mgr);
                } else {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID bitmap allocation failed for VDEV%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_alloc_aid_mgr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                    return (((2 as i32)) as u32);
                }
            }
            (*((((&raw mut (*(ml_aidmgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)) = aid_mgr;
            break '__kf_loop_1;
        }
    }
    return (0 as u32);
}

// source line 1197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_vdev_free_aid_mgr(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut vdev_iter: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_aidmgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    if (!(!((*(ml_dev)).ap_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ML AP context is not initialized\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_free_aid_mgr\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    ml_aidmgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aidmgr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ML AID mgr allocation failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_free_aid_mgr\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev_iter = (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(vdev_iter).is_null())) {
                continue '__kf_loop_1;
            }
            if ((vdev) != (vdev_iter)) {
                continue '__kf_loop_1;
            }
            wlan_vdev_aid_mgr_free((*((((&raw mut (*(ml_aidmgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)));
            (*((((&raw mut (*(ml_aidmgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
            wlan_vdev_mlme_set_aid_mgr(vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr));
            break '__kf_loop_1;
        }
    }
    return (0 as u32);
}

// source line 1232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_vdev_aid_mgr_init(mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_aidmgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut max_aid: u16 = 0 as u16;
    let mut aid_mgr: *mut wlan_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
    '__lbl_free_ml_aid_mgr: {
        max_aid = (((1991 as i32)) as u16);
        aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
        ml_aidmgr = ((__qdf_mem_malloc((280u64), ((b"wlan_mlo_vdev_aid_mgr_init\0".as_ptr()) as *const u8), (((1240 as i32)) as u32))) as *mut wlan_ml_vdev_aid_mgr);
        if (!(!(ml_aidmgr).is_null())) {
            (*((*(ml_dev)).ap_ctx)).ml_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ML AID mgr allocation failed\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_aid_mgr_init\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        (*(ml_aidmgr)).start_aid = (0 as u16);
        (*(ml_aidmgr)).max_aid = max_aid;
        (*((*(ml_dev)).ap_ctx)).ml_aid_mgr = ml_aidmgr;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                vdev = (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if (!(!(vdev).is_null())) {
                    continue '__kf_loop_1;
                }
                aid_mgr = wlan_vdev_mlme_get_aid_mgr(vdev);
                if (!(!(aid_mgr).is_null())) {
                    aid_mgr = wlan_vdev_aid_mgr_init(max_aid);
                }
                (*((((&raw mut (*(ml_aidmgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)) = aid_mgr;
                if (!(!((*((((&raw mut (*(ml_aidmgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AID bitmap allocation failed for VDEV%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_aid_mgr_init\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                    break '__lbl_free_ml_aid_mgr;
                }
                wlan_vdev_mlme_set_aid_mgr(vdev, (*((((&raw mut (*(ml_aidmgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)));
            }
        }
        return (0 as u32);
    } // label: free_ml_aid_mgr
    wlan_mlo_vdev_aid_mgr_deinit(ml_dev);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 1277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_vdev_aid_mgr_deinit(mut ml_dev: *mut wlan_mlo_dev_context) {
    let mut i: u8 = 0 as u8;
    let mut ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
    let mut n: i32 = 0 as i32;
    ml_aid_mgr = (*((*(ml_dev)).ap_ctx)).ml_aid_mgr;
    if (!(!(ml_aid_mgr).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize))).is_null() {
                n = qdf_atomic_read((((&raw mut (*((*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)))).ref_cnt)) as *mut atomic_t));
                qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: AID mgr ref cnt %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_aid_mgr_deinit\0".as_ptr()) as *const u8), n);
            } else {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ID %d, doesn't have associated AID mgr\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_aid_mgr_deinit\0".as_ptr()) as *const u8), ((i) as i32));
                continue '__kf_loop_1;
            }
            wlan_vdev_aid_mgr_free((*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)));
            (*((((&raw mut (*(ml_aid_mgr)).aid_mgr)) as *mut *mut wlan_vdev_aid_mgr)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_vdev_aid_mgr);
        }
    }
    __qdf_mem_free(((ml_aid_mgr) as *mut core::ffi::c_void));
    (*((*(ml_dev)).ap_ctx)).ml_aid_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ml_vdev_aid_mgr);
}

