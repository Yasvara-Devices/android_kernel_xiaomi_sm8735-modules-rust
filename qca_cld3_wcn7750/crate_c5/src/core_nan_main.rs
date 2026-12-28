// ===========================================================================
// LAYER 1: Module Core Logic — nan_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/nan/core/src/nan_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_is_pairing_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut pair_cfg: u8 = 0 as u8;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"nan_is_pairing_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_is_pairing_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    pair_cfg = ((((((*(psoc_nan_obj)).cfg_param).nan_config) & ((((1 as i32)) as u32)))) as u8);
    return (((((nan_tgt_caps::__bf_get_nan_pairing_peer_create_cap((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) as i32)) != 0) && ((((pair_cfg) as i32)) != 0));
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_is_peer_exist_for_opmode(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr, mut opmode: u32) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_peer_exist: bool = false;
    '__lbl_peer_ref_rel: {
        is_peer_exist = ((0 as i32)) != 0;
        if (((!(!(peer_mac_addr).is_null()))) || ((((qdf_is_macaddr_zero(((peer_mac_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
            return ((0 as i32)) != 0;
        }
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac_addr)).bytes)) as *mut u8), (((20 as i32)) as u32));
        if (!(!(peer).is_null())) {
            return ((0 as i32)) != 0;
        }
        vdev = wlan_peer_get_vdev(peer);
        wlan_objmgr_vdev_get_ref(vdev, (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            break '__lbl_peer_ref_rel;
        }
        if ((wlan_vdev_mlme_get_opmode(vdev)) == (opmode)) {
            is_peer_exist = ((1 as i32)) != 0;
        }
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    } // label: peer_ref_rel
    wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    return is_peer_exist;
    false
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_update_pasn_peer_count(mut vdev: *mut wlan_objmgr_vdev, mut is_increment: bool) {
    let mut nan_vdev_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(nan_vdev_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev priv obj is null\0".as_ptr()) as *const u8), ((b"nan_update_pasn_peer_count\0".as_ptr()) as *const u8));
        return;
    }
    if is_increment {
        { let __lp = ((&raw mut (*(nan_vdev_obj)).num_pasn_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if (!(((*(nan_vdev_obj)).num_pasn_peers) != 0)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No PASN peers present\0".as_ptr()) as *const u8), ((b"nan_update_pasn_peer_count\0".as_ptr()) as *const u8));
            return;
        } else {
            if ((*(nan_vdev_obj)).num_pasn_peers) != 0 {
                { let __lp = ((&raw mut (*(nan_vdev_obj)).num_pasn_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"Pasn peer count:%d\0".as_ptr()) as *const u8), (((*(nan_vdev_obj)).num_pasn_peers) as i32));
}

// source line 131
unsafe extern "C" fn nan_add_peer_in_migrated_addr_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut nan_vdev_priv: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut idx: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_ref_rel: {
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_add_peer_in_migrated_addr_list\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        nan_vdev_priv = nan_get_vdev_priv_obj(vdev);
        if (!(!(nan_vdev_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev priv obj is null\0".as_ptr()) as *const u8), ((b"nan_add_peer_in_migrated_addr_list\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        idx = (*(nan_vdev_priv)).num_peer_migrated;
        if ((((idx) as i32)) >= ((5 as i32))) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num migrated peers %d more than max migrated peers\0".as_ptr()) as *const u8), ((b"nan_add_peer_in_migrated_addr_list\0".as_ptr()) as *const u8), (((*(nan_vdev_priv)).num_peer_migrated) as i32));
            status = (((16 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(nan_vdev_priv)).peer_migrated_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((idx) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_mac_addr)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((((83 as i32)) as u32), ((b"add peer to migrated list at index %d\0".as_ptr()) as *const u8), ((idx) as i32));
        { let __lp = ((&raw mut (*(nan_vdev_priv)).num_peer_migrated)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: ref_rel
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return status;
    0 as u32
}

// source line 182
unsafe extern "C" fn nan_remove_peer_in_migrated_addr_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut nan_vdev_priv: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut i: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_ref_rel: {
        i = (0 as u8);
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_remove_peer_in_migrated_addr_list\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        nan_vdev_priv = nan_get_vdev_priv_obj(vdev);
        if (!(!(nan_vdev_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev priv obj is null\0".as_ptr()) as *const u8), ((b"nan_remove_peer_in_migrated_addr_list\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        idx = (*(nan_vdev_priv)).num_peer_migrated;
        if ((((idx) as i32)) > ((5 as i32))) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: idx %d more than max migrated peers\0".as_ptr()) as *const u8), ((b"nan_remove_peer_in_migrated_addr_list\0".as_ptr()) as *const u8), ((idx) as i32));
            status = (((16 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        if (!((idx) != 0)) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"last migrated peer removed\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((idx) as i32)))) { break '__kf_loop_1; }
                if qdf_is_macaddr_equal(((peer_mac_addr) as *const qdf_mac_addr), (((((((((&raw mut (*(nan_vdev_priv)).peer_migrated_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(nan_vdev_priv)).peer_migrated_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(nan_vdev_priv)).peer_migrated_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((((((idx) as i32)).wrapping_sub((1 as i32)))) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    break '__kf_loop_1;
                }
            }
        }
        __qdf_trace_noop((((83 as i32)) as u32), ((b"peer remove from migrated list at index %d with max peer %d\0".as_ptr()) as *const u8), ((i) as i32), ((idx) as i32));
        { let __lp = ((&raw mut (*(nan_vdev_priv)).num_peer_migrated)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } // label: ref_rel
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return status;
    0 as u32
}

// source line 250
unsafe extern "C" fn nan_is_peer_migrated(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac_addr: *mut qdf_mac_addr) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut nan_vdev_priv: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut i: u8 = 0 as u8;
    let mut is_peer_migrated: bool = false;
    '__lbl_ref_rel: {
        is_peer_migrated = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_is_peer_migrated\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        nan_vdev_priv = nan_get_vdev_priv_obj(vdev);
        if (!(!(nan_vdev_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev priv obj is null\0".as_ptr()) as *const u8), ((b"nan_is_peer_migrated\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        if (((!(((*(nan_vdev_priv)).num_peer_migrated) != 0))) && ((((((*(nan_vdev_priv)).num_peer_migrated) as i32)) > ((5 as i32))))) {
            break '__lbl_ref_rel;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(nan_vdev_priv)).num_peer_migrated) as i32)))) { break '__kf_loop_1; }
                if qdf_is_macaddr_equal(((peer_mac_addr) as *const qdf_mac_addr), (((((((((&raw mut (*(nan_vdev_priv)).peer_migrated_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    __qdf_trace_noop((((83 as i32)) as u32), ((b"peer found\0".as_ptr()) as *const u8));
                    is_peer_migrated = ((1 as i32)) != 0;
                    break '__lbl_ref_rel;
                }
            }
        }
    } // label: ref_rel
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return is_peer_migrated;
    false
}

// source line 299
unsafe extern "C" fn nan_set_ndi_vdev_id_for_migrated_peer(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr, mut ndi_vdev_id: u8) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut nan_peer_priv: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_ref_rel: {
        status = (0 as u32);
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac_addr)).bytes)) as *mut u8), (((20 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"nan_set_ndi_vdev_id_for_migrated_peer\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        nan_peer_priv = nan_get_peer_priv_obj(peer);
        if (!(!(nan_peer_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN peer priv obj is null\0".as_ptr()) as *const u8), ((b"nan_set_ndi_vdev_id_for_migrated_peer\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        (*(nan_peer_priv)).ndi_vdev_id = ndi_vdev_id;
    } // label: ref_rel
    wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    return status;
    0 as u32
}

// source line 337
unsafe extern "C" fn nan_get_ndi_vdev_id_from_migrated_peer(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr) -> u8 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut nan_peer_priv: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_ref_rel: {
        vdev_id = (((255 as i32)) as u8);
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac_addr)).bytes)) as *mut u8), (((20 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"nan_get_ndi_vdev_id_from_migrated_peer\0".as_ptr()) as *const u8));
            return vdev_id;
        }
        nan_peer_priv = nan_get_peer_priv_obj(peer);
        if (!(!(nan_peer_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN peer priv obj is null\0".as_ptr()) as *const u8), ((b"nan_get_ndi_vdev_id_from_migrated_peer\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        vdev_id = (*(nan_peer_priv)).ndi_vdev_id;
    } // label: ref_rel
    wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    return vdev_id;
    0 as u8
}

// source line 374
unsafe extern "C" fn ndi_cleanup_pasn_peer_from_nan(mut psoc: *mut wlan_objmgr_psoc, mut ndi_vdev_id: u8, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut peer_ops: *mut nan_pasn_peer_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_pasn_peer_ops);
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut nan_vdev_id: u8 = 0 as u8;
    '__lbl_ref_rel: {
        if (!(nan_is_pairing_allowed(psoc))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN pairing is not allowed\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
        if (!(!(psoc_nan_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ndi_cleanup_pasn_peer_from_nan\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        peer_ops = (((&raw mut ((*(psoc_nan_obj)).cb_obj).pasn_peer_ops)) as *mut nan_pasn_peer_ops);
        if (!(((*(peer_ops)).nan_pasn_peer_delete_cb).is_some())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer delete ops is NULL\0".as_ptr()) as *const u8), ((b"ndi_cleanup_pasn_peer_from_nan\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        nan_vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((16 as i32)) as u32), (((20 as i32)) as u32));
        if (!(!(nan_vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get nan vdev\0".as_ptr()) as *const u8), ((b"ndi_cleanup_pasn_peer_from_nan\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        nan_vdev_id = wlan_vdev_get_id(nan_vdev);
        status = (((*(peer_ops)).nan_pasn_peer_delete_cb).unwrap_unchecked())(psoc, nan_vdev_id, peer_mac_addr, (((13 as i32)) as u8), ((0 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer delete request fails\0".as_ptr()) as *const u8), ((b"ndi_cleanup_pasn_peer_from_nan\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        status = nan_add_peer_in_migrated_addr_list(psoc, nan_vdev_id, peer_mac_addr);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to add peer addr in migrated list\0".as_ptr()) as *const u8), ((b"ndi_cleanup_pasn_peer_from_nan\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        status = nan_set_ndi_vdev_id_for_migrated_peer(psoc, peer_mac_addr, ndi_vdev_id);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to add ndi vdev id in NAN peer\0".as_ptr()) as *const u8), ((b"ndi_cleanup_pasn_peer_from_nan\0".as_ptr()) as *const u8));
        }
    } // label: ref_rel
    wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
    return status;
    0 as u32
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ndi_add_pasn_peer_to_nan(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut peer_ops: *mut nan_pasn_peer_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_pasn_peer_ops);
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut nan_vdev_id: u8 = 0 as u8;
    '__lbl_ref_rel: {
        if (!(nan_is_pairing_allowed(psoc))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN pairing is not allowed\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        nan_vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((16 as i32)) as u32), (((20 as i32)) as u32));
        if (!(!(nan_vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get nan vdev\0".as_ptr()) as *const u8), ((b"ndi_add_pasn_peer_to_nan\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        nan_vdev_id = wlan_vdev_get_id(nan_vdev);
        if (!(nan_is_peer_migrated(psoc, nan_vdev_id, peer_mac_addr))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN PASN peer is not migrated\0".as_ptr()) as *const u8));
            status = (0 as u32);
            break '__lbl_ref_rel;
        }
        psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
        if (!(!(psoc_nan_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ndi_add_pasn_peer_to_nan\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        peer_ops = (((&raw mut ((*(psoc_nan_obj)).cb_obj).pasn_peer_ops)) as *mut nan_pasn_peer_ops);
        if (!(((*(peer_ops)).nan_pasn_peer_create_cb).is_some())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer create ops is NULL\0".as_ptr()) as *const u8), ((b"ndi_add_pasn_peer_to_nan\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        status = (((*(peer_ops)).nan_pasn_peer_create_cb).unwrap_unchecked())(psoc, peer_mac_addr, nan_vdev_id, (((12 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer create request fails\0".as_ptr()) as *const u8), ((b"ndi_add_pasn_peer_to_nan\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        nan_update_pasn_peer_count(nan_vdev, ((1 as i32)) != 0);
        status = nan_remove_peer_in_migrated_addr_list(psoc, nan_vdev_id, peer_mac_addr);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to remove peer addr in migrated list\0".as_ptr()) as *const u8), ((b"ndi_add_pasn_peer_to_nan\0".as_ptr()) as *const u8));
        }
    } // label: ref_rel
    wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
    return status;
    0 as u32
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_set_discovery_state(mut psoc: *mut wlan_objmgr_psoc, mut new_state: u32) -> u32 {
    let mut cur_state: u32 = 0 as u32;
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    let mut nan_state_change_allowed: bool = ((0 as i32)) != 0;
    let mut status: u32 = (((4 as i32)) as u32);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"nan_set_discovery_state\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock), ((b"nan_set_discovery_state\0".as_ptr()) as *const u8));
    cur_state = (*(psoc_priv)).disc_state;
    if ((cur_state) == (new_state)) {
        qdf_spin_unlock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: curr_state: %u and new state: %u are same\0".as_ptr()) as *const u8), ((b"nan_set_discovery_state\0".as_ptr()) as *const u8), cur_state, new_state);
        return status;
    }
    match ((new_state) as i128) {
        0 => '__kf_sw_1: {
            nan_state_change_allowed = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((cur_state) == ((0 as u32))) {
                nan_state_change_allowed = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((cur_state) == ((((1 as i32)) as u32))) {
                nan_state_change_allowed = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((cur_state) == ((((1 as i32)) as u32)))) || (((cur_state) == ((((2 as i32)) as u32))))) {
                nan_state_change_allowed = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if nan_state_change_allowed {
        (*(psoc_priv)).disc_state = new_state;
        status = (0 as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN State transitioned from %d -> %d\0".as_ptr()) as *const u8), cur_state, (*(psoc_priv)).disc_state);
    return status;
}

// source line 562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_get_discovery_state(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"nan_get_discovery_state\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(psoc_priv)).disc_state;
}

// source line 574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_release_cmd(mut in_req: *mut core::ffi::c_void, mut cmdtype: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(in_req).is_null())) {
        return;
    }
    match ((cmdtype) as i128) {
        6 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_initiator_req = ((in_req) as *mut nan_datapath_initiator_req);
                vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_responder_req = ((in_req) as *mut nan_datapath_responder_req);
                vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_end_req = ((in_req) as *mut nan_datapath_end_req);
                vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        9 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_end_all_ndps = ((in_req) as *mut nan_datapath_end_all_ndps);
                vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid req type: %d\0".as_ptr()) as *const u8), ((b"nan_release_cmd\0".as_ptr()) as *const u8), cmdtype);
            break '__kf_sw_1;
        },
    }
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    } else {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_release_cmd\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(in_req);
}

// source line 619
unsafe extern "C" fn nan_req_incomplete(mut req: *mut core::ffi::c_void, mut cmdtype: u32) {
}

// source line 624
unsafe extern "C" fn nan_req_activated(mut in_req: *mut core::ffi::c_void, mut cmdtype: u32) {
    let mut req_type: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tx_ops: *mut wlan_nan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_tx_ops);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    match ((cmdtype) as i128) {
        6 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_initiator_req = ((in_req) as *mut nan_datapath_initiator_req);
                vdev = (*(req)).vdev;
                req_type = (((4 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_responder_req = ((in_req) as *mut nan_datapath_responder_req);
                vdev = (*(req)).vdev;
                req_type = (((6 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_end_req = ((in_req) as *mut nan_datapath_end_req);
                vdev = (*(req)).vdev;
                req_type = (((8 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        9 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_end_all_ndps = ((in_req) as *mut nan_datapath_end_all_ndps);
                vdev = (*(req)).vdev;
                req_type = (((16 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: in correct cmdtype: %d\0".as_ptr()) as *const u8), ((b"nan_req_activated\0".as_ptr()) as *const u8), cmdtype);
            return;
        },
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_req_activated\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"nan_req_activated\0".as_ptr()) as *const u8));
        return;
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_req_activated\0".as_ptr()) as *const u8));
        return;
    }
    tx_ops = (((&raw mut (*(psoc_nan_obj)).tx_ops)) as *mut wlan_nan_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: tx_ops is null\0".as_ptr()) as *const u8), ((b"nan_req_activated\0".as_ptr()) as *const u8));
        return;
    }
    (((*(tx_ops)).nan_datapath_req_tx).unwrap_unchecked())(in_req, req_type);
}

// source line 693
unsafe extern "C" fn nan_serialized_cb(mut ser_cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut req: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((!(!(ser_cmd).is_null()))) || ((!(!((*(ser_cmd)).umac_cmd).is_null())))) {
        qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: cmd or umac_cmd is null\0".as_ptr()) as *const u8), ((b"nan_serialized_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    req = (*(ser_cmd)).umac_cmd;
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            nan_req_activated(req, (*(ser_cmd)).cmd_type);
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            nan_req_incomplete(req, (*(ser_cmd)).cmd_type);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            nan_release_cmd(req, (*(ser_cmd)).cmd_type);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: invalid serialized cb reason: %d\0".as_ptr()) as *const u8), ((b"nan_serialized_cb\0".as_ptr()) as *const u8), reason);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_scheduled_msg_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: msg or bodyptr is null\0".as_ptr()) as *const u8), ((b"nan_scheduled_msg_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        4 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_initiator_req = (((*(msg)).bodyptr) as *mut nan_datapath_initiator_req);
                (cmd).cmd_type = (((6 as i32)) as u32);
                (cmd).vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_responder_req = (((*(msg)).bodyptr) as *mut nan_datapath_responder_req);
                (cmd).cmd_type = (((7 as i32)) as u32);
                (cmd).vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_end_req = (((*(msg)).bodyptr) as *mut nan_datapath_end_req);
                (cmd).cmd_type = (((8 as i32)) as u32);
                (cmd).vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        16 => '__kf_sw_1: {
            {
                let mut req: *mut nan_datapath_end_all_ndps = (((*(msg)).bodyptr) as *mut nan_datapath_end_all_ndps);
                (cmd).cmd_type = (((9 as i32)) as u32);
                (cmd).vdev = (*(req)).vdev;
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wrong request type: %d\0".as_ptr()) as *const u8), ((b"nan_scheduled_msg_handler\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            return (((4 as i32)) as u32);
        },
    }
    (cmd).cmd_id = (0 as u32);
    (cmd).cmd_cb = Some(nan_serialized_cb);
    (cmd).umac_cmd = (*(msg)).bodyptr;
    (cmd).source = (((15 as i32)) as u32);
    wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
    (cmd).cmd_timeout_duration = (((4000 as i32)) as u32);
    __qdf_trace_noop((((83 as i32)) as u32), ((b"cmd_type: %d\0".as_ptr()) as *const u8), (cmd).cmd_type);
    wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
    status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
    if ((((status) != ((((1 as i32)) as u32)))) && (((status) != ((0 as u32))))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to serialize command\0".as_ptr()) as *const u8), ((b"nan_scheduled_msg_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref((cmd).vdev, (((20 as i32)) as u32));
        __qdf_mem_free((*(msg)).bodyptr);
        (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 790
unsafe extern "C" fn nan_increment_ndp_sessions(mut psoc: *mut wlan_objmgr_psoc, mut peer_ndi_mac: *mut qdf_mac_addr, mut ndp_chan_info: *mut nan_datapath_channel_info) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_nan_obj: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_ndi_mac)).bytes)) as *mut u8), (((20 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer object is null\0".as_ptr()) as *const u8), ((b"nan_increment_ndp_sessions\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_nan_obj = nan_get_peer_priv_obj(peer);
    if (!(!(peer_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_increment_ndp_sessions\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(peer_nan_obj)).lock)) as *mut qdf_spinlock), ((b"nan_increment_ndp_sessions\0".as_ptr()) as *const u8));
    if (!(((*(peer_nan_obj)).active_ndp_sessions) != 0)) {
        qdf_mem_copy((((((&raw mut (*(peer_nan_obj)).home_chan_info)) as *mut nan_datapath_channel_info)) as *mut core::ffi::c_void), ((ndp_chan_info) as *const core::ffi::c_void), (((20u64)) as u32));
    }
    { let __lp = ((&raw mut (*(peer_nan_obj)).active_ndp_sessions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    __qdf_trace_noop((((83 as i32)) as u32), ((b"Number of active session = %d for peer:%pM\0".as_ptr()) as *const u8), (*(peer_nan_obj)).active_ndp_sessions, (((&raw mut (*(peer_ndi_mac)).bytes)) as *mut u8));
    qdf_spin_unlock_bh((((&raw mut (*(peer_nan_obj)).lock)) as *mut qdf_spinlock));
    wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    return (0 as u32);
}

// source line 832
unsafe extern "C" fn nan_decrement_ndp_sessions(mut psoc: *mut wlan_objmgr_psoc, mut peer_ndi_mac: *mut qdf_mac_addr) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_nan_obj: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_ndi_mac)).bytes)) as *mut u8), (((20 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer object is null\0".as_ptr()) as *const u8), ((b"nan_decrement_ndp_sessions\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_nan_obj = nan_get_peer_priv_obj(peer);
    if (!(!(peer_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_decrement_ndp_sessions\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(peer_nan_obj)).lock)) as *mut qdf_spinlock), ((b"nan_decrement_ndp_sessions\0".as_ptr()) as *const u8));
    if (!(((*(peer_nan_obj)).active_ndp_sessions) != 0)) {
        qdf_spin_unlock_bh((((&raw mut (*(peer_nan_obj)).lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Active NDP sessions already zero!\0".as_ptr()) as *const u8), ((b"nan_decrement_ndp_sessions\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(peer_nan_obj)).active_ndp_sessions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    __qdf_trace_noop((((83 as i32)) as u32), ((b"Number of active session = %d for peer:%pM\0".as_ptr()) as *const u8), (*(peer_nan_obj)).active_ndp_sessions, (((&raw mut (*(peer_ndi_mac)).bytes)) as *mut u8));
    qdf_spin_unlock_bh((((&raw mut (*(peer_nan_obj)).lock)) as *mut qdf_spinlock));
    wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    return (0 as u32);
}

// source line 872
unsafe extern "C" fn ndi_remove_and_update_primary_connection(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut peer_nan_obj: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut nan_conc_callback: Option<unsafe extern "C" fn()> = (Option::<unsafe extern "C" fn()>::None);
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc nan private obj\0".as_ptr()) as *const u8), ((b"ndi_remove_and_update_primary_connection\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_nan_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(vdev_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev nan private obj\0".as_ptr()) as *const u8), ((b"ndi_remove_and_update_primary_connection\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
    if (!(!(peer_list).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"ndi_remove_and_update_primary_connection\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((20 as i32)) as u32));
    '__kf_loop_1: while !(peer).is_null() {
        peer_nan_obj = nan_get_peer_priv_obj(peer);
        if (!(!(peer_nan_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN peer object for Peer %pM is NULL\0".as_ptr()) as *const u8), ((b"ndi_remove_and_update_primary_connection\0".as_ptr()) as *const u8), wlan_peer_get_macaddr(peer));
        } else {
            if ((*(peer_nan_obj)).active_ndp_sessions) != 0 {
                break '__kf_loop_1;
            }
        }
        peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((20 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
        peer = peer_next;
    }
    if (((!(!(peer).is_null()))) && ((((((ucfg_is_ndi_dbs_supported(psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported(psoc)) as i32)) != 0)))) {
        policy_mgr_decr_session_set_pcl(psoc, (((11 as i32)) as u32), wlan_vdev_get_id(vdev));
        (*(vdev_nan_obj)).ndp_init_done = ((0 as i32)) != 0;
        nan_conc_callback = ((*(psoc_nan_obj)).cb_obj).nan_concurrency_update;
        if (nan_conc_callback).is_some() {
            ((nan_conc_callback).unwrap_unchecked())();
        }
        return (0 as u32);
    }
    if ((!(peer_nan_obj).is_null()) && ((((((ucfg_is_ndi_dbs_supported(psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported(psoc)) as i32)) != 0)))) {
        ((((*(psoc_nan_obj)).cb_obj).update_ndi_conn).unwrap_unchecked())(wlan_vdev_get_id(vdev), (((&raw mut (*(peer_nan_obj)).home_chan_info)) as *mut nan_datapath_channel_info));
        policy_mgr_update_connection_info(psoc, ((wlan_vdev_get_id(vdev)) as u32));
        qdf_mem_copy((((((&raw mut ((*(vdev_nan_obj)).primary_peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        policy_mgr_check_n_start_opportunistic_timer(psoc);
    }
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 948
unsafe extern "C" fn ndi_update_ndp_session(mut vdev: *mut wlan_objmgr_vdev, mut peer_ndi_mac: *mut qdf_mac_addr, mut ndp_chan_info: *mut nan_datapath_channel_info) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut vdev_nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut peer_nan_obj: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    psoc = wlan_vdev_get_psoc(vdev);
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ndi_update_ndp_session\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_nan_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(vdev_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev private object is NULL\0".as_ptr()) as *const u8), ((b"ndi_update_ndp_session\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_ndi_mac)).bytes)) as *mut u8), (((20 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer object is null\0".as_ptr()) as *const u8), ((b"ndi_update_ndp_session\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_nan_obj = nan_get_peer_priv_obj(peer);
    if (!(!(peer_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_nan_obj is null\0".as_ptr()) as *const u8), ((b"ndi_update_ndp_session\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(peer_nan_obj)).lock)) as *mut qdf_spinlock), ((b"ndi_update_ndp_session\0".as_ptr()) as *const u8));
    qdf_mem_copy((((((&raw mut (*(peer_nan_obj)).home_chan_info)) as *mut nan_datapath_channel_info)) as *mut core::ffi::c_void), ((ndp_chan_info) as *const core::ffi::c_void), (((20u64)) as u32));
    ((((*(psoc_nan_obj)).cb_obj).update_ndi_conn).unwrap_unchecked())(wlan_vdev_get_id(vdev), (((&raw mut (*(peer_nan_obj)).home_chan_info)) as *mut nan_datapath_channel_info));
    qdf_spin_unlock_bh((((&raw mut (*(peer_nan_obj)).lock)) as *mut qdf_spinlock));
    wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    if qdf_is_macaddr_equal((((((&raw mut (*(vdev_nan_obj)).primary_peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((peer_ndi_mac) as *const qdf_mac_addr)) {
    }
    return (0 as u32);
}

// source line 1004
unsafe extern "C" fn ndi_update_policy_mgr_conn_table(mut confirm: *mut nan_datapath_confirm_event, mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    if policy_mgr_is_hw_dbs_capable(psoc) {
        status = policy_mgr_update_and_wait_for_connection_update(psoc, vdev_id, ((*((((&raw mut (*(confirm)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset(((0 as i32)) as isize))).freq, (((12 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set or wait for HW mode change\0".as_ptr()) as *const u8), ((b"ndi_update_policy_mgr_conn_table\0".as_ptr()) as *const u8));
            return status;
        }
    }
    policy_mgr_incr_active_session(psoc, (((11 as i32)) as u32), vdev_id, ((1 as i32)) != 0);
    return status;
}

// source line 1024
unsafe extern "C" fn nan_handle_confirm(mut confirm: *mut nan_datapath_confirm_event) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut vdev_nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut nan_conc_callback: Option<unsafe extern "C" fn()> = (Option::<unsafe extern "C" fn()>::None);
    vdev_id = wlan_vdev_get_id((*(confirm)).vdev);
    psoc = wlan_vdev_get_psoc((*(confirm)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"nan_handle_confirm\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(confirm)).peer_ndi_mac_addr).bytes)) as *mut u8), (((20 as i32)) as u32));
    if (((!(!(peer).is_null()))) && ((((*(confirm)).rsp_code) == ((0 as u32))))) {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"Drop NDP confirm as peer isn't available\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if !(peer).is_null() {
        if (((*(confirm)).rsp_code) == ((0 as u32))) {
            wlan_dp_notify_ndp_channel_info(peer, (((((((&raw mut (*(confirm)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset(((0 as i32)) as isize))) as *mut nan_datapath_channel_info), (*(confirm)).num_channels);
        }
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_handle_confirm\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_nan_obj = nan_get_vdev_priv_obj((*(confirm)).vdev);
    if (!(!(vdev_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_handle_confirm\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((((*(confirm)).rsp_code) != ((0 as u32)))) && ((((*(confirm)).num_active_ndps_on_peer) == ((0 as u32))))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP confirm with reject and no active ndp sessions. deleting peer: %pM on vdev_id: %d\0".as_ptr()) as *const u8), ((b"nan_handle_confirm\0".as_ptr()) as *const u8), (((&raw mut ((*(confirm)).peer_ndi_mac_addr).bytes)) as *mut u8), ((vdev_id) as i32));
        ((((*(psoc_nan_obj)).cb_obj).delete_peers_by_addr).unwrap_unchecked())(vdev_id, (*(confirm)).peer_ndi_mac_addr);
    }
    if (((*(confirm)).rsp_code) == ((0 as u32))) {
        nan_increment_ndp_sessions(psoc, (((&raw mut (*(confirm)).peer_ndi_mac_addr)) as *mut qdf_mac_addr), (((((((&raw mut (*(confirm)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset(((0 as i32)) as isize))) as *mut nan_datapath_channel_info));
    }
    ((((*(psoc_nan_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, (*(confirm)).vdev, (((11 as i32)) as u32), ((confirm) as *mut core::ffi::c_void));
    if (((((*(confirm)).rsp_code) == ((0 as u32)))) && ((!((*(vdev_nan_obj)).ndp_init_done)))) {
        qdf_mem_copy((((((&raw mut ((*(vdev_nan_obj)).primary_peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(confirm)).peer_ndi_mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        ((((*(psoc_nan_obj)).cb_obj).update_ndi_conn).unwrap_unchecked())(vdev_id, (((((((&raw mut (*(confirm)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset(((0 as i32)) as isize))) as *mut nan_datapath_channel_info));
        if (((((ucfg_is_nan_dbs_supported(psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported(psoc)) as i32)) != 0)) {
            ndi_update_policy_mgr_conn_table(confirm, psoc, vdev_id);
            (*(vdev_nan_obj)).ndp_init_done = ((1 as i32)) != 0;
            nan_conc_callback = ((*(psoc_nan_obj)).cb_obj).nan_concurrency_update;
            if (nan_conc_callback).is_some() {
                ((nan_conc_callback).unwrap_unchecked())();
            }
        }
    }
    return (0 as u32);
}

// source line 1114
unsafe extern "C" fn nan_handle_initiator_rsp(mut rsp: *mut nan_datapath_initiator_rsp, mut vdev: *mut *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    (*(vdev)) = (*(rsp)).vdev;
    psoc = wlan_vdev_get_psoc((*(rsp)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"nan_handle_initiator_rsp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_handle_initiator_rsp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ((((*(psoc_nan_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, (*(rsp)).vdev, (((5 as i32)) as u32), ((rsp) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1140
unsafe extern "C" fn nan_handle_ndp_ind(mut ndp_ind: *mut nan_datapath_indication_event) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut ndi_vdev_id: u8 = 0 as u8;
    let mut is_peer_migrated: bool = ((0 as i32)) != 0;
    ndi_vdev_id = wlan_vdev_get_id((*(ndp_ind)).vdev);
    psoc = wlan_vdev_get_psoc((*(ndp_ind)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"nan_handle_ndp_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_handle_ndp_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"role: %d, vdev: %d, csid: %d, peer_mac_addr %pM\0".as_ptr()) as *const u8), (*(ndp_ind)).role, ((ndi_vdev_id) as i32), (*(ndp_ind)).ncs_sk_type, (((&raw mut ((*(ndp_ind)).peer_mac_addr).bytes)) as *mut u8));
    if (((((*(ndp_ind)).role) == ((0 as u32)))) || ((((((((1 as i32)) as u32)) == ((*(ndp_ind)).role))) && ((((((1 as i32)) as u32)) == ((*(ndp_ind)).policy)))))) {
        if nan_is_peer_exist_for_opmode(psoc, (((&raw mut (*(ndp_ind)).peer_mac_addr)) as *mut qdf_mac_addr), (((16 as i32)) as u32)) {
            status = ndi_cleanup_pasn_peer_from_nan(psoc, ndi_vdev_id, (((&raw mut (*(ndp_ind)).peer_mac_addr)) as *mut qdf_mac_addr));
            if (((0 as u32)) == (status)) {
                is_peer_migrated = ((1 as i32)) != 0;
            }
        }
        if (!(is_peer_migrated)) {
            status = ((((*(psoc_nan_obj)).cb_obj).add_ndi_peer).unwrap_unchecked())(((ndi_vdev_id) as u32), (*(ndp_ind)).peer_mac_addr);
        }
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't add ndi peer, ndp_role: %d\0".as_ptr()) as *const u8), ((b"nan_handle_ndp_ind\0".as_ptr()) as *const u8), (*(ndp_ind)).role);
            return status;
        }
    }
    ((((*(psoc_nan_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, (*(ndp_ind)).vdev, (((10 as i32)) as u32), ((ndp_ind) as *mut core::ffi::c_void));
    return status;
}

// source line 1198
unsafe extern "C" fn nan_handle_responder_rsp(mut rsp: *mut nan_datapath_responder_rsp, mut vdev: *mut *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut ndi_vdev_id: u8 = 0 as u8;
    let mut is_peer_migrated: bool = ((0 as i32)) != 0;
    (*(vdev)) = (*(rsp)).vdev;
    ndi_vdev_id = wlan_vdev_get_id((*(rsp)).vdev);
    psoc = wlan_vdev_get_psoc((*(rsp)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"nan_handle_responder_rsp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_handle_responder_rsp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((((0 as u32)) == ((*(rsp)).status))) && (((((*(rsp)).create_peer) as i32)) != 0)) {
        if nan_is_peer_exist_for_opmode(psoc, (((&raw mut (*(rsp)).peer_mac_addr)) as *mut qdf_mac_addr), (((16 as i32)) as u32)) {
            status = ndi_cleanup_pasn_peer_from_nan(psoc, ndi_vdev_id, (((&raw mut (*(rsp)).peer_mac_addr)) as *mut qdf_mac_addr));
            if (((0 as u32)) == (status)) {
                is_peer_migrated = ((1 as i32)) != 0;
            }
        }
        if (!(is_peer_migrated)) {
            status = ((((*(psoc_nan_obj)).cb_obj).add_ndi_peer).unwrap_unchecked())(((ndi_vdev_id) as u32), (*(rsp)).peer_mac_addr);
        }
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't add ndi peer\0".as_ptr()) as *const u8), ((b"nan_handle_responder_rsp\0".as_ptr()) as *const u8));
            (*(rsp)).status = (((16 as i32)) as u32);
        }
    }
    ((((*(psoc_nan_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, (*(rsp)).vdev, (((7 as i32)) as u32), ((rsp) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1250
unsafe extern "C" fn nan_handle_ndp_end_rsp(mut rsp: *mut nan_datapath_end_rsp_event, mut vdev: *mut *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    (*(vdev)) = (*(rsp)).vdev;
    psoc = wlan_vdev_get_psoc((*(rsp)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_ndp_end_rsp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_ndp_end_rsp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((*(rsp)).status) != ((0 as u32))) {
        request = osif_request_get((*(psoc_nan_obj)).ndp_request_ctx);
        if !(request).is_null() {
            osif_request_complete(request);
            osif_request_put(request);
        }
    }
    ((((*(psoc_nan_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, (*(rsp)).vdev, (((9 as i32)) as u32), ((rsp) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1285
unsafe extern "C" fn nan_handle_end_ind(mut ind: *mut nan_datapath_end_indication_event) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut vdev_itr: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    psoc = wlan_vdev_get_psoc((*(ind)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_end_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_end_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ind)).num_ndp_ids))) { break '__kf_loop_1; }
            nan_decrement_ndp_sessions(psoc, (((&raw mut ((*((((&raw mut (*(ind)).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut qdf_mac_addr));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ind)).num_ndp_ids))) { break '__kf_loop_2; }
            vdev_itr = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((((*((((&raw mut (*(ind)).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).vdev_id) as u8), (((20 as i32)) as u32));
            if (!(!(vdev_itr).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev object is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_end_ind\0".as_ptr()) as *const u8));
                continue '__kf_loop_2;
            }
            vdev_nan_obj = nan_get_vdev_priv_obj(vdev_itr);
            if (!(!(vdev_nan_obj).is_null())) {
                wlan_objmgr_vdev_release_ref(vdev_itr, (((20 as i32)) as u32));
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev private object is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_end_ind\0".as_ptr()) as *const u8));
                continue '__kf_loop_2;
            }
            if qdf_is_macaddr_equal((((((&raw mut (*(vdev_nan_obj)).primary_peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*((((&raw mut (*(ind)).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                ndi_remove_and_update_primary_connection(psoc, vdev_itr);
            }
            wlan_objmgr_vdev_release_ref(vdev_itr, (((20 as i32)) as u32));
        }
    }
    ((((*(psoc_nan_obj)).cb_obj).ndp_delete_peers).unwrap_unchecked())((((&raw mut (*(ind)).ndp_map)) as *mut peer_nan_datapath_map), (((*(ind)).num_ndp_ids) as u8));
    ((((*(psoc_nan_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, (*(ind)).vdev, (((12 as i32)) as u32), ((ind) as *mut core::ffi::c_void));
    request = osif_request_get((*(psoc_nan_obj)).ndp_request_ctx);
    if !(request).is_null() {
        osif_request_complete(request);
        osif_request_put(request);
    }
    return (0 as u32);
}

// source line 1350
unsafe extern "C" fn nan_handle_enable_rsp(mut nan_event: *mut nan_event_params) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut call_back: Option<unsafe extern "C" fn(*mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    let mut vdev_id: u8 = 0 as u8;
    let mut nan_conc_callback: Option<unsafe extern "C" fn()> = (Option::<unsafe extern "C" fn()>::None);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_done: {
        '__lbl_fail: {
            pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            psoc = (*(nan_event)).psoc;
            psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
            if (!(!(psoc_nan_obj).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_enable_rsp\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((20 as i32)) as u32));
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"nan_handle_enable_rsp\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_fail;
            }
            vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((20 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No vdev is up yet, unable to proceed!\0".as_ptr()) as *const u8), ((b"nan_handle_enable_rsp\0".as_ptr()) as *const u8));
                wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
                status = (((4 as i32)) as u32);
                break '__lbl_fail;
            }
            if (*(nan_event)).is_nan_enable_success {
                status = nan_set_discovery_state(psoc, (((2 as i32)) as u32));
                if (((0 as u32)) == (status)) {
                    (*(psoc_nan_obj)).nan_disc_mac_id = (*(nan_event)).mac_id;
                    vdev_id = (*(nan_event)).vdev_id;
                    if (!(ucfg_nan_is_vdev_creation_allowed(psoc))) {
                        vdev_id = (((4 as i32)) as u8);
                    } else {
                        if ((((vdev_id) as i32)) >= ((6 as i32))) {
                            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NAN vdev_id: %u\0".as_ptr()) as *const u8), ((b"nan_handle_enable_rsp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                            wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
                            wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
                            break '__lbl_fail;
                        }
                    }
                    __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN vdev_id: %u\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                    policy_mgr_incr_active_session(psoc, (((16 as i32)) as u32), vdev_id, ((1 as i32)) != 0);
                    policy_mgr_process_force_scc_for_nan(psoc);
                    if_mgr_deliver_event(vdev, (((22 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data));
                } else {
                    (*(psoc_nan_obj)).nan_social_ch_2g_freq = (0 as u32);
                    (*(psoc_nan_obj)).nan_social_ch_5g_freq = (0 as u32);
                    policy_mgr_check_n_start_opportunistic_timer(psoc);
                }
                wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
                wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
                break '__lbl_done;
            } else {
                qdf_trace_msg((((83 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: NAN enable has failed\0".as_ptr()) as *const u8), ((b"nan_handle_enable_rsp\0".as_ptr()) as *const u8));
                wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
                wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
                break '__lbl_fail;
            }
        } // label: fail
        (*(psoc_nan_obj)).nan_social_ch_2g_freq = (0 as u32);
        (*(psoc_nan_obj)).nan_social_ch_5g_freq = (0 as u32);
        nan_set_discovery_state(psoc, (0 as u32));
        if ucfg_is_nan_dbs_supported(psoc) {
            policy_mgr_check_n_start_opportunistic_timer(psoc);
        }
        ucfg_tdls_notify_connect_failure(psoc);
    } // label: done
    nan_cstats_log_nan_enable_resp_evt(nan_event);
    nan_conc_callback = ((*(psoc_nan_obj)).cb_obj).nan_concurrency_update;
    if (nan_conc_callback).is_some() {
        ((nan_conc_callback).unwrap_unchecked())();
    }
    call_back = ((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb;
    if (call_back).is_some() {
        ((call_back).unwrap_unchecked())((*(psoc_nan_obj)).nan_disc_request_ctx);
    }
    return (0 as u32);
    0 as u32
}

// source line 1453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_disable_cleanup(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut nan_conc_callback: Option<unsafe extern "C" fn()> = (Option::<unsafe extern "C" fn()>::None);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_disable_cleanup\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_disable_cleanup\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((20 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"nan_disable_cleanup\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No vdev is up yet, unable to proceed!\0".as_ptr()) as *const u8), ((b"nan_disable_cleanup\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    status = nan_set_discovery_state(psoc, (0 as u32));
    if (((0 as u32)) == (status)) {
        let mut call_back: Option<unsafe extern "C" fn(*mut core::ffi::c_void)> = ((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb;
        vdev_id = ((policy_mgr_mode_specific_vdev_id(psoc, (((5 as i32)) as u32))) as u8);
        __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN vdev_id: %u\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        policy_mgr_decr_session_set_pcl(psoc, (((16 as i32)) as u32), vdev_id);
        if ((((((*(psoc_nan_obj)).is_explicit_disable) as i32)) != 0) && ((call_back).is_some())) {
            ((call_back).unwrap_unchecked())((*(psoc_nan_obj)).nan_disc_request_ctx);
        }
        nan_handle_emlsr_concurrency(psoc, ((0 as i32)) != 0);
        policy_mgr_nan_sap_post_disable_conc_check(psoc);
        nan_cstats_log_nan_disable_resp_evt(vdev_id, psoc);
        if_mgr_deliver_event(vdev, (((23 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data));
        wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    } else {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot set NAN state to disabled!\0".as_ptr()) as *const u8), ((b"nan_disable_cleanup\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    nan_conc_callback = ((*(psoc_nan_obj)).cb_obj).nan_concurrency_update;
    if (nan_conc_callback).is_some() {
        ((nan_conc_callback).unwrap_unchecked())();
    }
    return status;
}

// source line 1523
unsafe extern "C" fn nan_handle_disable_ind(mut nan_event: *mut nan_event_params, mut evt_type: u8, mut is_drop_evt: *mut bool) -> u32 {
    let mut disable_req_type: u8 = 0 as u8;
    let mut status: u32 = nan_get_disable_req_info((*(nan_event)).psoc, (((&raw mut (disable_req_type))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get nan disable req info\0".as_ptr()) as *const u8), ((b"nan_handle_disable_ind\0".as_ptr()) as *const u8));
        (*(is_drop_evt)) = ((1 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    if ((((((((disable_req_type) as i32)) == ((1 as i32)))) && (((((evt_type) as i32)) == ((2 as i32)))))) || (((((((disable_req_type) as i32)) == ((2 as i32)))) && (((((evt_type) as i32)) == ((5 as i32))))))) {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"drop evt_type %d disable_req_type %d\0".as_ptr()) as *const u8), ((evt_type) as i32), ((disable_req_type) as i32));
        (*(is_drop_evt)) = ((1 as i32)) != 0;
        nan_cache_disable_req_info((*(nan_event)).psoc, (0 as u8));
        return (0 as u32);
    }
    (*(is_drop_evt)) = ((0 as i32)) != 0;
    return nan_disable_cleanup((*(nan_event)).psoc);
}

// source line 1552
unsafe extern "C" fn nan_handle_schedule_update(mut ind: *mut nan_datapath_sch_update_event) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    psoc = wlan_vdev_get_psoc((*(ind)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_schedule_update\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_schedule_update\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(ind)).peer_addr).bytes)) as *mut u8), (((20 as i32)) as u32));
    if !(peer).is_null() {
        wlan_dp_notify_ndp_channel_info(peer, (((((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset(((0 as i32)) as isize))) as *mut nan_datapath_channel_info), (*(ind)).num_channels);
        wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
    }
    ndi_update_ndp_session((*(ind)).vdev, (((&raw mut (*(ind)).peer_addr)) as *mut qdf_mac_addr), (((((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset(((0 as i32)) as isize))) as *mut nan_datapath_channel_info));
    ((((*(psoc_nan_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, (*(ind)).vdev, (((15 as i32)) as u32), ((ind) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1593
unsafe extern "C" fn nan_handle_host_update(mut evt: *mut nan_datapath_host_event, mut vdev: *mut *mut wlan_objmgr_vdev) {
    (*(vdev)) = (*(evt)).vdev;
}

// source line 1607
unsafe extern "C" fn nan_handle_de_ind(mut nan_event: *mut nan_event_params) {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (*(nan_event)).psoc;
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_de_ind\0".as_ptr()) as *const u8));
        return;
    }
    (*(psoc_nan_obj)).fw_nan_addr = (*(nan_event)).nan_mac_addr;
    __qdf_trace_noop((((83 as i32)) as u32), ((b"nan addr %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(psoc_nan_obj)).fw_nan_addr).bytes)) as *mut u8));
}

// source line 1625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_discovery_event_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut nan_event: *mut nan_event_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_event_params);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut is_drop_event: bool = false;
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg body is null\0".as_ptr()) as *const u8), ((b"nan_discovery_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    nan_event = (((*(msg)).bodyptr) as *mut nan_event_params);
    if (!(!((*(nan_event)).psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_discovery_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj((*(nan_event)).psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_discovery_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            nan_handle_enable_rsp(nan_event);
            break '__kf_sw_1;
        },
        2 | 5 => '__kf_sw_1: {
            status = nan_handle_disable_ind(nan_event, (((*(msg)).r#type) as u8), (((&raw mut (is_drop_event))) as *mut bool));
            if is_drop_event {
                return status;
            }
            break '__kf_sw_1;
        },
        3 | 0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            nan_handle_de_ind(nan_event);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown event ID type - %d\0".as_ptr()) as *const u8), ((b"nan_discovery_event_handler\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            break '__kf_sw_1;
        },
    }
    ((((*(psoc_nan_obj)).cb_obj).os_if_nan_event_handler).unwrap_unchecked())(nan_event);
    return (0 as u32);
}

// source line 1681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_datapath_event_handler(mut pe_msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut cmd: wlan_serialization_queued_cmd_info = core::mem::zeroed::<wlan_serialization_queued_cmd_info>();
    (cmd).requestor = (((15 as i32)) as u32);
    (cmd).cmd_id = (0 as u32);
    (cmd).req_type = (((8 as i32)) as u32);
    (cmd).queue_type = (((1 as i32)) as u8);
    if (!(!((*(pe_msg)).bodyptr).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg body is null\0".as_ptr()) as *const u8), ((b"nan_datapath_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    match (((((*(pe_msg)).r#type) as i32)) as i128) {
        11 => '__kf_sw_1: {
            {
                nan_handle_confirm((((*(pe_msg)).bodyptr) as *mut nan_datapath_confirm_event));
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                nan_handle_initiator_rsp((((*(pe_msg)).bodyptr) as *mut nan_datapath_initiator_rsp), (((&raw mut (cmd).vdev)) as *mut *mut wlan_objmgr_vdev));
                (cmd).cmd_type = (((6 as i32)) as u32);
                wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
                break '__kf_sw_1;
            }
        },
        10 => '__kf_sw_1: {
            {
                nan_handle_ndp_ind((((*(pe_msg)).bodyptr) as *mut nan_datapath_indication_event));
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            nan_handle_responder_rsp((((*(pe_msg)).bodyptr) as *mut nan_datapath_responder_rsp), (((&raw mut (cmd).vdev)) as *mut *mut wlan_objmgr_vdev));
            (cmd).cmd_type = (((7 as i32)) as u32);
            wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            nan_handle_ndp_end_rsp((((*(pe_msg)).bodyptr) as *mut nan_datapath_end_rsp_event), (((&raw mut (cmd).vdev)) as *mut *mut wlan_objmgr_vdev));
            (cmd).cmd_type = (((8 as i32)) as u32);
            wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            nan_handle_end_ind((((*(pe_msg)).bodyptr) as *mut nan_datapath_end_indication_event));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            nan_handle_schedule_update((((*(pe_msg)).bodyptr) as *mut nan_datapath_sch_update_event));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            nan_handle_host_update((((*(pe_msg)).bodyptr) as *mut nan_datapath_host_event), (((&raw mut (cmd).vdev)) as *mut *mut wlan_objmgr_vdev));
            (cmd).cmd_type = (((9 as i32)) as u32);
            wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Unhandled NDP event: %d\0".as_ptr()) as *const u8), ((b"nan_datapath_event_handler\0".as_ptr()) as *const u8), (((*(pe_msg)).r#type) as i32));
            status = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_is_enable_allowed(mut psoc: *mut wlan_objmgr_psoc, mut nan_ch_freq: u32, mut vdev_id: u8) -> bool {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object object is NULL\0".as_ptr()) as *const u8), ((b"nan_is_enable_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((((0 as u32)) == (nan_get_discovery_state(psoc)))) && ((((policy_mgr_allow_concurrency(psoc, (((5 as i32)) as u32), nan_ch_freq, (((3 as i32)) as u32), (0 as u32), vdev_id)) as i32)) != 0));
}

// source line 1754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_is_disc_active(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object object is NULL\0".as_ptr()) as *const u8), ((b"nan_is_disc_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((((((2 as i32)) as u32)) == (nan_get_discovery_state(psoc)))) || ((((((1 as i32)) as u32)) == (nan_get_discovery_state(psoc)))));
}

// source line 1765
unsafe extern "C" fn nan_set_hw_mode(mut psoc: *mut wlan_objmgr_psoc, mut nan_ch_freq: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_pre_enable_failure: {
        status = (((4 as i32)) as u32);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        policy_mgr_stop_opportunistic_timer(psoc);
        if (policy_mgr_is_hw_mode_change_in_progress(psoc)) != 0 {
            status = policy_mgr_wait_for_connection_update(psoc);
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to wait for connection update\0".as_ptr()) as *const u8), ((b"nan_set_hw_mode\0".as_ptr()) as *const u8));
                break '__lbl_pre_enable_failure;
            }
        }
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((20 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"nan_set_hw_mode\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_pre_enable_failure;
        }
        vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No vdev is up yet, unable to proceed!\0".as_ptr()) as *const u8), ((b"nan_set_hw_mode\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_pre_enable_failure;
        }
        vdev_id = wlan_vdev_get_id(vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
        status = policy_mgr_update_and_wait_for_connection_update(psoc, vdev_id, nan_ch_freq, (((11 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set or wait for HW mode change\0".as_ptr()) as *const u8), ((b"nan_set_hw_mode\0".as_ptr()) as *const u8));
            break '__lbl_pre_enable_failure;
        }
        if wlan_util_is_vdev_in_cac_wait(pdev, (((20 as i32)) as u32)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cac is in progress\0".as_ptr()) as *const u8), ((b"nan_set_hw_mode\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            status = (((16 as i32)) as u32);
            break '__lbl_pre_enable_failure;
        }
    } // label: pre_enable_failure
    if !(pdev).is_null() {
        wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 1821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_handle_emlsr_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut nan_enable: bool) {
    if (((((policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as i32)) != 0) && ((((wlan_mlme_is_aux_emlsr_support(psoc)) as i32)) != 0)) {
        return;
    }
    if nan_enable {
        policy_mgr_wait_for_set_link_update(psoc);
        wlan_handle_emlsr_sta_concurrency(psoc, ((1 as i32)) != 0, ((0 as i32)) != 0);
        policy_mgr_wait_for_set_link_update(psoc);
    } else {
        wlan_handle_emlsr_sta_concurrency(psoc, ((0 as i32)) != 0, ((1 as i32)) != 0);
    }
}

// source line 1847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_is_sta_sta_concurrency_present(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut sta_cnt: u32 = policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (!((sta_cnt) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((((sta_cnt) > ((((2 as i32)) as u32)))) || (((((sta_cnt) == ((((2 as i32)) as u32)))) && ((((policy_mgr_is_non_ml_sta_present(psoc)) as i32)) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_discovery_pre_enable(mut pdev: *mut wlan_objmgr_pdev, mut nan_ch_freq: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_pre_enable_failure: {
        status = (((4 as i32)) as u32);
        psoc = wlan_pdev_get_psoc(pdev);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"nan_discovery_pre_enable\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = nan_set_discovery_state(psoc, (((1 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set NAN Disc State to ENABLE_IN_PROGRESS\0".as_ptr()) as *const u8), ((b"nan_discovery_pre_enable\0".as_ptr()) as *const u8));
            break '__lbl_pre_enable_failure;
        }
        if (((policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) && ((!(policy_mgr_nan_sap_pre_enable_conc_check(psoc, (((5 as i32)) as u32), nan_ch_freq))))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN not enabled due to concurrency constraints\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_pre_enable_failure;
        }
        if nan_is_sta_sta_concurrency_present(psoc) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA+STA+NAN concurrency is not allowed\0".as_ptr()) as *const u8), ((b"nan_discovery_pre_enable\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_pre_enable_failure;
        }
        wlan_p2p_abort_scan(pdev);
        if policy_mgr_is_hw_dbs_capable(psoc) {
            status = nan_set_hw_mode(psoc, nan_ch_freq);
            if (((0 as u32)) != (status)) {
                break '__lbl_pre_enable_failure;
            }
        }
        nan_handle_emlsr_concurrency(psoc, ((1 as i32)) != 0);
        status = ucfg_tdls_teardown_links(psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to teardown TDLS links\0".as_ptr()) as *const u8), ((b"nan_discovery_pre_enable\0".as_ptr()) as *const u8));
        } else {
            vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((20 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No vdev is up yet, unable to proceed!\0".as_ptr()) as *const u8), ((b"nan_discovery_pre_enable\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_pre_enable_failure;
            }
            if_mgr_deliver_event(vdev, (((21 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data));
            wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
        }
    } // label: pre_enable_failure
    if (((0 as u32)) != (status)) {
        nan_set_discovery_state(psoc, (0 as u32));
    }
    return status;
    0 as u32
}

// source line 1942
unsafe extern "C" fn nan_discovery_disable_req(mut req: *mut nan_disable_req) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut tx_ops: *mut wlan_nan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_tx_ops);
    if (((0 as u32)) == (nan_get_discovery_state((*(req)).psoc))) {
        return (0 as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj((*(req)).psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_discovery_disable_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(psoc_nan_obj)).tx_ops)) as *mut wlan_nan_tx_ops);
    if (!(((*(tx_ops)).nan_discovery_req_tx).is_some())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN Discovery tx op is NULL\0".as_ptr()) as *const u8), ((b"nan_discovery_disable_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(tx_ops)).nan_discovery_req_tx).unwrap_unchecked())(((req) as *mut core::ffi::c_void), (((2 as i32)) as u32));
}

// source line 1970
unsafe extern "C" fn nan_discovery_enable_req(mut req: *mut nan_enable_req) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut tx_ops: *mut wlan_nan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_tx_ops);
    if (((((3 as i32)) as u32)) == (nan_get_discovery_state((*(req)).psoc))) {
        policy_mgr_check_n_start_opportunistic_timer((*(req)).psoc);
        return nan_set_discovery_state((*(req)).psoc, (0 as u32));
    }
    psoc_nan_obj = nan_get_psoc_priv_obj((*(req)).psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_discovery_enable_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(psoc_nan_obj)).nan_social_ch_2g_freq = (*(req)).social_chan_2g_freq;
    (*(psoc_nan_obj)).nan_social_ch_5g_freq = (*(req)).social_chan_5g_freq;
    tx_ops = (((&raw mut (*(psoc_nan_obj)).tx_ops)) as *mut wlan_nan_tx_ops);
    if (!(((*(tx_ops)).nan_discovery_req_tx).is_some())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN Discovery tx op is NULL\0".as_ptr()) as *const u8), ((b"nan_discovery_enable_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(tx_ops)).nan_discovery_req_tx).unwrap_unchecked())(((req) as *mut core::ffi::c_void), (((1 as i32)) as u32));
}

// source line 2004
unsafe extern "C" fn nan_discovery_generic_req(mut req: *mut nan_generic_req) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut tx_ops: *mut wlan_nan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_tx_ops);
    psoc_nan_obj = nan_get_psoc_priv_obj((*(req)).psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_discovery_generic_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(psoc_nan_obj)).tx_ops)) as *mut wlan_nan_tx_ops);
    if (!(((*(tx_ops)).nan_discovery_req_tx).is_some())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN Discovery tx op is NULL\0".as_ptr()) as *const u8), ((b"nan_discovery_generic_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(tx_ops)).nan_discovery_req_tx).unwrap_unchecked())(((req) as *mut core::ffi::c_void), (0 as u32));
}

// source line 2024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_discovery_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null pointer for NAN Discovery message\0".as_ptr()) as *const u8), ((b"nan_discovery_flush_callback\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            psoc = (*((((*(msg)).bodyptr) as *mut nan_enable_req))).psoc;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            psoc = (*((((*(msg)).bodyptr) as *mut nan_disable_req))).psoc;
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            psoc = (*((((*(msg)).bodyptr) as *mut nan_generic_req))).psoc;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported request type: %d\0".as_ptr()) as *const u8), ((b"nan_discovery_flush_callback\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            __qdf_mem_free((*(msg)).bodyptr);
            return (((4 as i32)) as u32);
        },
    }
    wlan_objmgr_psoc_release_ref(psoc, (((20 as i32)) as u32));
    __qdf_mem_free((*(msg)).bodyptr);
    return (0 as u32);
}

// source line 2055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_discovery_scheduled_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: msg or bodyptr is null\0".as_ptr()) as *const u8), ((b"nan_discovery_scheduled_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            status = nan_discovery_enable_req((((*(msg)).bodyptr) as *mut nan_enable_req));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = nan_discovery_disable_req((((*(msg)).bodyptr) as *mut nan_disable_req));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            status = nan_discovery_generic_req((((*(msg)).bodyptr) as *mut nan_generic_req));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported request type: %d\0".as_ptr()) as *const u8), ((b"nan_discovery_scheduled_handler\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            __qdf_mem_free((*(msg)).bodyptr);
            return (((16 as i32)) as u32);
        },
    }
    nan_discovery_flush_callback(msg);
    return status;
}

// source line 2085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_connection_info(mut psoc: *mut wlan_objmgr_psoc, mut conn_info: *mut policy_mgr_vdev_entry_info) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_nan_get_connection_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((nan_get_discovery_state(psoc)) != ((((2 as i32)) as u32))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN State needs to be Enabled\0".as_ptr()) as *const u8), ((b"wlan_nan_get_connection_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"wlan_nan_get_connection_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(conn_info)).mhz = (*(psoc_nan_obj)).nan_social_ch_2g_freq;
    (*(conn_info)).mac_id = (((*(psoc_nan_obj)).nan_disc_mac_id) as u32);
    (*(conn_info)).chan_width = (0 as u32);
    return (0 as u32);
}

// source line 2114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_disc_24g_ch_freq(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"wlan_nan_get_disc_24g_ch_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((nan_get_discovery_state(psoc)) != ((((2 as i32)) as u32))) {
        return (0 as u32);
    }
    return (*(psoc_nan_obj)).nan_social_ch_2g_freq;
}

// source line 2130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_disc_5g_ch_freq(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"wlan_nan_get_disc_5g_ch_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((nan_get_discovery_state(psoc)) != ((((2 as i32)) as u32))) {
        return (0 as u32);
    }
    return (*(psoc_nan_obj)).nan_social_ch_5g_freq;
}

// source line 2146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_5ghz_social_ch_freq(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut freq: u32 = 0 as u32;
    '__lbl_done: {
        freq = (0 as u32);
        freq = wlan_nan_get_disc_5g_ch_freq(wlan_pdev_get_psoc(pdev));
        if (freq) != 0 {
            break '__lbl_done;
        }
        if wlan_reg_is_freq_enabled(pdev, (((5745 as i32)) as u32), (0 as i32)) {
            freq = (((5745 as i32)) as u32);
        } else {
            if wlan_reg_is_freq_enabled(pdev, (((5220 as i32)) as u32), (0 as i32)) {
                freq = (((5220 as i32)) as u32);
            }
        }
    } // label: done
    return freq;
    0 as u32
}

// source line 2166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_sap_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"wlan_nan_get_sap_conc_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((((nan_tgt_caps::__bf_get_nan_sap_supported((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) as i32)) != 0) && ((((ucfg_is_nan_conc_control_supported(psoc)) as i32)) != 0));
}

// source line 2180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_is_beamforming_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ucfg_nan_is_beamforming_supported(psoc);
}

// source line 2202
unsafe extern "C" fn wlan_nan_is_bssid_in_cluster(mut bssid: *mut u8) -> bool {
    if ((qdf_mem_cmp(((bssid) as *const core::ffi::c_void), ((b"Po\xef\xbf\xbd\x01\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2221
unsafe extern "C" fn wlan_nan_extract_vdev_id_from_vdev_list(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> u8 {
    let mut objmgr: *mut wlan_objmgr_pdev_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut prev_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_end: {
        objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
        vdev_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        prev_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        vdev_id = (((255 as i32)) as u8);
        wlan_pdev_obj_lock(pdev);
        vdev_list = (((&raw mut (*(objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
        if ((qdf_list_peek_front(vdev_list, (((&raw mut (node))) as *mut *mut list_head))) != ((0 as u32))) {
            break '__lbl_end;
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                vdev = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_vdev) };
                if ((wlan_objmgr_vdev_try_get_ref(vdev, dbg_id)) == ((0 as u32))) {
                    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((16 as i32)) as u32))) {
                        vdev_id = wlan_vdev_get_id(vdev);
                        wlan_objmgr_vdev_release_ref(vdev, dbg_id);
                        break '__lbl_end;
                    }
                    wlan_objmgr_vdev_release_ref(vdev, dbg_id);
                }
                prev_node = node;
            }
            if !(((qdf_list_peek_next(vdev_list, prev_node, (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32)))) { break '__kf_loop_1; }
        }
    } // label: end
    wlan_pdev_obj_unlock(pdev);
    return vdev_id;
    0 as u8
}

// source line 2261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_get_vdev_id_from_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut u8, mut dbg_id: u32) -> u8 {
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    if wlan_nan_is_bssid_in_cluster(bssid) {
        vdev_id = wlan_nan_extract_vdev_id_from_vdev_list(pdev, dbg_id);
    }
    return vdev_id;
}

// source line 2273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_pasn_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null pointer for NAN Discovery message\0".as_ptr()) as *const u8), ((b"nan_pasn_flush_callback\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        0 | 1 | 2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported request type: %d\0".as_ptr()) as *const u8), ((b"nan_pasn_flush_callback\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            __qdf_mem_free((*(msg)).bodyptr);
            return (((4 as i32)) as u32);
        },
    }
    __qdf_mem_free((*(msg)).bodyptr);
    return (0 as u32);
}

// source line 2296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_pasn_scheduled_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut peer_ops: *mut nan_pasn_peer_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_pasn_peer_ops);
    let mut peer_params: *mut nan_pasn_peer_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_pasn_peer_req);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg or bodyptr is null\0".as_ptr()) as *const u8), ((b"nan_pasn_scheduled_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_params = (((*(msg)).bodyptr) as *mut nan_pasn_peer_req);
    psoc_nan_obj = nan_get_psoc_priv_obj((*(peer_params)).psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_pasn_scheduled_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_ops = (((&raw mut ((*(psoc_nan_obj)).cb_obj).pasn_peer_ops)) as *mut nan_pasn_peer_ops);
    match (((((*(msg)).r#type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            if (!(((*(peer_ops)).nan_pasn_peer_create_cb).is_some())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer create ops is NULL\0".as_ptr()) as *const u8), ((b"nan_pasn_scheduled_handler\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            status = (((*(peer_ops)).nan_pasn_peer_create_cb).unwrap_unchecked())((*(peer_params)).psoc, (((&raw mut (*(peer_params)).peer_addr)) as *mut qdf_mac_addr), (*(peer_params)).vdev_id, (((12 as i32)) as u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(((*(peer_ops)).nan_pasn_peer_delete_cb).is_some())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer delete ops is NULL\0".as_ptr()) as *const u8), ((b"nan_pasn_scheduled_handler\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            status = (((*(peer_ops)).nan_pasn_peer_delete_cb).unwrap_unchecked())((*(peer_params)).psoc, (*(peer_params)).vdev_id, (((&raw mut (*(peer_params)).peer_addr)) as *mut qdf_mac_addr), (((13 as i32)) as u8), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            peer_ops = (((&raw mut ((*(psoc_nan_obj)).cb_obj).pasn_peer_ops)) as *mut nan_pasn_peer_ops);
            if (!(((*(peer_ops)).nan_pasn_peer_delete_all_cb).is_some())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer delete all ops is NULL\0".as_ptr()) as *const u8), ((b"nan_pasn_scheduled_handler\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(peer_params)).psoc, (*(peer_params)).vdev_id, (((20 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_pasn_scheduled_handler\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            status = (((*(peer_ops)).nan_pasn_peer_delete_all_cb).unwrap_unchecked())(vdev);
            wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported request type: %d\0".as_ptr()) as *const u8), ((b"nan_pasn_scheduled_handler\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            __qdf_mem_free((*(msg)).bodyptr);
            return (((16 as i32)) as u32);
        },
    }
    nan_pasn_flush_callback(msg);
    return status;
}

// source line 2371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_handle_pasn_peer_create_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut peer_create_status: u8) {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut cookie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_trace_noop((((83 as i32)) as u32), ((b"Received peer create response for %pM and vdev id %d with status:%d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8), ((vdev_id) as i32), ((peer_create_status) as i32));
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_pasn_peer_create_rsp\0".as_ptr()) as *const u8));
        return;
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_pasn_peer_create_rsp\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb).is_some() {
        cookie = (((*(psoc_nan_obj)).nan_pairing_create_ctx) as *mut u8);
        ((((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb).unwrap_unchecked())(((cookie) as *mut core::ffi::c_void));
    }
}

// source line 2400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_pasn_peer_handle_del_rsp(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut u8, mut vdev_id: u8) {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut peer_ops: *mut nan_pasn_peer_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_pasn_peer_ops);
    let mut cookie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ndi_vdev_id: u8 = 0 as u8;
    let mut peer_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut is_peer_migrated: bool = false;
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((83 as i32)) as u32), ((b"Received peer delete response for %pM and vdev id %d\0".as_ptr()) as *const u8), peer_mac, ((vdev_id) as i32));
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_pasn_peer_handle_del_rsp\0".as_ptr()) as *const u8));
        return;
    }
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_pasn_peer_handle_del_rsp\0".as_ptr()) as *const u8));
        return;
    }
    peer_ops = (((&raw mut ((*(psoc_nan_obj)).cb_obj).pasn_peer_ops)) as *mut nan_pasn_peer_ops);
    if (!(((*(peer_ops)).nan_pasn_peer_delete_cb).is_some())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer delete ops is NULL\0".as_ptr()) as *const u8), ((b"nan_pasn_peer_handle_del_rsp\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (peer_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    is_peer_migrated = nan_is_peer_migrated(psoc, vdev_id, (((&raw mut (peer_mac_addr))) as *mut qdf_mac_addr));
    if is_peer_migrated {
        ndi_vdev_id = nan_get_ndi_vdev_id_from_migrated_peer(psoc, (((&raw mut (peer_mac_addr))) as *mut qdf_mac_addr));
        if ((((ndi_vdev_id) as i32)) == ((255 as i32))) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id is invalid\0".as_ptr()) as *const u8), ((b"nan_pasn_peer_handle_del_rsp\0".as_ptr()) as *const u8));
            return;
        }
    }
    (((*(peer_ops)).nan_pasn_peer_delete_cb).unwrap_unchecked())(psoc, vdev_id, (((&raw mut (peer_mac_addr))) as *mut qdf_mac_addr), (((13 as i32)) as u8), ((1 as i32)) != 0);
    nan_vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((16 as i32)) as u32), (((20 as i32)) as u32));
    if (!(!(nan_vdev).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get nan vdev\0".as_ptr()) as *const u8), ((b"nan_pasn_peer_handle_del_rsp\0".as_ptr()) as *const u8));
        return;
    }
    nan_update_pasn_peer_count(nan_vdev, ((0 as i32)) != 0);
    wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
    if (((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb).is_some() {
        cookie = (((*(psoc_nan_obj)).nan_pairing_delete_ctx) as *mut u8);
        ((((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb).unwrap_unchecked())(((cookie) as *mut core::ffi::c_void));
    }
    if is_peer_migrated {
        ((((*(psoc_nan_obj)).cb_obj).add_ndi_peer).unwrap_unchecked())(((ndi_vdev_id) as u32), peer_mac_addr);
    }
}

// source line 2476
unsafe extern "C" fn nan_delete_objmgr_pasn_peer(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((object) as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = ((arg) as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut peer_vdev_id: u8 = 0 as u8;
    let mut peer_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"nan_delete_objmgr_pasn_peer\0".as_ptr()) as *const u8));
        return;
    }
    peer_type = wlan_peer_get_peer_type(peer);
    if ((peer_type) != ((((14 as i32)) as u32))) {
        return;
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"nan_delete_objmgr_pasn_peer\0".as_ptr()) as *const u8));
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    peer_vdev_id = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
    if ((((vdev_id) as i32)) != (((peer_vdev_id) as i32))) {
        return;
    }
    status = wlan_objmgr_peer_obj_delete(peer);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to delete peer\0".as_ptr()) as *const u8), ((b"nan_delete_objmgr_pasn_peer\0".as_ptr()) as *const u8));
    }
    nan_update_pasn_peer_count(vdev, ((0 as i32)) != 0);
}

// source line 2511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_cleanup_pasn_peers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut nan_vdev_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((16 as i32)) as u32), (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_cleanup_pasn_peers\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"Iterate and delete PASN peers\0".as_ptr()) as *const u8));
    status = wlan_objmgr_iterate_obj_list(psoc, (((3 as i32)) as u32), Some(nan_delete_objmgr_pasn_peer), ((vdev) as *mut core::ffi::c_void), (0 as u8), (((20 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Delete objmgr peers failed\0".as_ptr()) as *const u8), ((b"nan_cleanup_pasn_peers\0".as_ptr()) as *const u8));
    }
    nan_vdev_obj = nan_get_vdev_priv_obj(vdev);
    if !(nan_vdev_obj).is_null() {
        (*(nan_vdev_obj)).num_pasn_peers = (0 as u8);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return status;
}

// source line 2543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_handle_delete_all_pasn_peers(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut nan_vdev_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_ops: *mut nan_pasn_peer_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_pasn_peer_ops);
    let mut cookie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_ref_rel: {
        status = (0 as u32);
        __qdf_trace_noop((((83 as i32)) as u32), ((b"Received all peer delete response for vdev id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
        if (!(!(psoc_nan_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((20 as i32)) as u32));
        peer_ops = (((&raw mut ((*(psoc_nan_obj)).cb_obj).pasn_peer_ops)) as *mut nan_pasn_peer_ops);
        if (!(((*(peer_ops)).nan_pasn_peer_delete_all_complete_cb).is_some())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pasn_peer_delete_all_complete_cb is NULL\0".as_ptr()) as *const u8), ((b"nan_handle_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        status = (((*(peer_ops)).nan_pasn_peer_delete_all_complete_cb).unwrap_unchecked())(vdev);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: delete all complete err\0".as_ptr()) as *const u8), ((b"nan_handle_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        nan_vdev_obj = nan_get_vdev_priv_obj(vdev);
        if (!(!(nan_vdev_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev priv obj is null\0".as_ptr()) as *const u8), ((b"nan_handle_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_ref_rel;
        }
        status = nan_cleanup_pasn_peers(psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan clean up err\0".as_ptr()) as *const u8), ((b"nan_handle_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            break '__lbl_ref_rel;
        }
        (*(nan_vdev_obj)).is_delete_all_pasn_peer_in_progress = ((0 as i32)) != 0;
        (*(nan_vdev_obj)).num_pasn_peers = (0 as u8);
        if (((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb).is_some() {
            cookie = (((*(psoc_nan_obj)).nan_delete_all_peer_ctx) as *mut u8);
            ((((*(psoc_nan_obj)).cb_obj).ucfg_nan_request_process_cb).unwrap_unchecked())(((cookie) as *mut core::ffi::c_void));
        }
    } // label: ref_rel
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_get_fw_addr(mut psoc: *mut wlan_objmgr_psoc) -> *mut qdf_mac_addr {
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_get_fw_addr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    }
    return (((&raw mut (*(psoc_priv)).fw_nan_addr)) as *mut qdf_mac_addr);
}

// source line 2620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_cache_ndp_peer_mac_addr(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut nan_psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut idx: u8 = 0 as u8;
    nan_psoc_priv = nan_get_psoc_priv_obj(psoc);
    if (!(!(nan_psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PSOC priv obj is null\0".as_ptr()) as *const u8), ((b"nan_cache_ndp_peer_mac_addr\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    idx = (*(nan_psoc_priv)).num_ndp_peers;
    if ((((idx) as i32)) >= ((8 as i32))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num peers %d more than max NDP peers\0".as_ptr()) as *const u8), ((b"nan_cache_ndp_peer_mac_addr\0".as_ptr()) as *const u8), (((*(nan_psoc_priv)).num_ndp_peers) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(nan_psoc_priv)).ndp_peer_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((idx) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_mac_addr)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((83 as i32)) as u32), ((b"cached peer at index %d\0".as_ptr()) as *const u8), ((idx) as i32));
    { let __lp = ((&raw mut (*(nan_psoc_priv)).num_ndp_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 2657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_remove_ndp_peer_mac_addr(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut nan_psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut i: u8 = (0 as u8);
    let mut idx: u8 = 0 as u8;
    nan_psoc_priv = nan_get_psoc_priv_obj(psoc);
    if (!(!(nan_psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PSOC priv obj is null\0".as_ptr()) as *const u8), ((b"nan_remove_ndp_peer_mac_addr\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    idx = (*(nan_psoc_priv)).num_ndp_peers;
    if ((((idx) as i32)) > ((8 as i32))) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num peers %d more than max NDP peers\0".as_ptr()) as *const u8), ((b"nan_remove_ndp_peer_mac_addr\0".as_ptr()) as *const u8), (((*(nan_psoc_priv)).num_ndp_peers) as i32));
        return (((16 as i32)) as u32);
    }
    if (!((idx) != 0)) {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"last NDP peer removed\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((idx) as i32)))) { break '__kf_loop_1; }
            if qdf_is_macaddr_equal(((peer_mac_addr) as *const qdf_mac_addr), (((((((((&raw mut (*(nan_psoc_priv)).ndp_peer_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(nan_psoc_priv)).ndp_peer_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(nan_psoc_priv)).ndp_peer_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((((((idx) as i32)).wrapping_sub((1 as i32)))) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                break '__kf_loop_1;
            }
        }
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"peer remove from migrated list at index %d with max peer %d\0".as_ptr()) as *const u8), ((i) as i32), ((idx) as i32));
    { let __lp = ((&raw mut (*(nan_psoc_priv)).num_ndp_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 2704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_clean_up_all_ndp_peers(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut nan_psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut i: u8 = 0 as u8;
    nan_psoc_priv = nan_get_psoc_priv_obj(psoc);
    if (!(!(nan_psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PSOC priv obj is null\0".as_ptr()) as *const u8), ((b"nan_clean_up_all_ndp_peers\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(nan_psoc_priv)).num_ndp_peers) as i32)))) { break '__kf_loop_1; }
            ((((*(nan_psoc_priv)).cb_obj).delete_peers_by_addr).unwrap_unchecked())(vdev_id, (*((((&raw mut (*(nan_psoc_priv)).ndp_peer_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 2721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_is_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"nan_is_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_enable((((&raw mut (*(psoc_nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 2734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_cache_disable_req_info(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        if (!(ucfg_nan_is_vdev_creation_allowed(psoc))) {
            return (0 as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((16 as i32)) as u32), (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_cache_disable_req_info\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        vdev_nan_obj = nan_get_vdev_priv_obj(vdev);
        if (!(!(vdev_nan_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan vdev priv obj is null\0".as_ptr()) as *const u8), ((b"nan_cache_disable_req_info\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_end;
        }
        (*(vdev_nan_obj)).nan_disable_req_info = value;
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_get_disable_req_info(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        if (!(ucfg_nan_is_vdev_creation_allowed(psoc))) {
            (*(value)) = (0 as u8);
            return (0 as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((16 as i32)) as u32), (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"nan_get_disable_req_info\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        vdev_nan_obj = nan_get_vdev_priv_obj(vdev);
        if (!(!(vdev_nan_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan vdev priv obj is null\0".as_ptr()) as *const u8), ((b"nan_get_disable_req_info\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_end;
        }
        (*(value)) = (*(vdev_nan_obj)).nan_disable_req_info;
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return status;
    0 as u32
}

