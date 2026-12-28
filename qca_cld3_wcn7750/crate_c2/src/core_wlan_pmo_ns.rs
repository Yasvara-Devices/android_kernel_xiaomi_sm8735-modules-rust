// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_ns
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_ns.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
unsafe extern "C" fn pmo_core_fill_ns_addr(mut request: *mut pmo_ns_offload_params, mut ns_req: *mut pmo_ns_req) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ns_req)).count))) { break '__kf_loop_1; }
            (*((((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
            (*((((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u8);
            (*((((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((11 as i32)) as isize)) = (((1 as i32)) as u8);
            (*((((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) = (((255 as i32)) as u8);
            (*((((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((13 as i32)) as isize)) = (*((((((((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((13 as i32)) as isize));
            (*((((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((14 as i32)) as isize)) = (*((((((((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((14 as i32)) as isize));
            (*((((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (*((((((((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((15 as i32)) as isize));
            (*(request)).slot_idx = ((i) as u8);
            qdf_mem_copy((((((((((&raw mut (*(request)).target_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *mut core::ffi::c_void), (((((((((((((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
            (*((((&raw mut (*(request)).target_ipv6_addr_valid)) as *mut u8)).wrapping_offset((i) as isize)) = (((1 as i32)) as u8);
            (*((((&raw mut (*(request)).target_ipv6_addr_ac_type)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(ns_req)).ipv6_addr_type)) as *mut u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(request)).scope)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(ns_req)).scope)) as *mut u32)).wrapping_offset((i) as isize));
            __qdf_trace_noop((((77 as i32)) as u32), ((b"NSoffload solicitIp: %pI6 targetIp: %pI6 Index: %d\0".as_ptr()) as *const u8), (((((((&raw mut (*(request)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16]), (((((((&raw mut (*(request)).target_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16]), i);
        }
    }
}

// source line 73
unsafe extern "C" fn pmo_core_cache_ns_in_vdev_priv(mut ns_req: *mut pmo_ns_req, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut request: *mut pmo_ns_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_ns_offload_params);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut self_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_out: {
        status = (0 as u32);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        request = ((__qdf_mem_malloc((652u64), ((b"pmo_core_cache_ns_in_vdev_priv\0".as_ptr()) as *const u8), (((85 as i32)) as u32))) as *mut pmo_ns_offload_params);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for offload params\0".as_ptr()) as *const u8), ((b"pmo_core_cache_ns_in_vdev_priv\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        pmo_core_fill_ns_addr(request, ns_req);
        (*(request)).enable = (((1 as i32)) as u8);
        (*(request)).is_offload_applied = ((0 as i32)) != 0;
        (*(request)).num_ns_offload_count = (*(ns_req)).count;
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((10 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"pmo_core_cache_ns_in_vdev_priv\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            self_addr = wlan_vdev_mlme_get_mldaddr(vdev);
            peer_addr = wlan_peer_mlme_get_mldaddr(peer);
        } else {
            self_addr = wlan_vdev_mlme_get_macaddr(vdev);
            peer_addr = wlan_peer_get_macaddr(peer);
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev self mac addr: %pM bss peer mac addr: %pM\0".as_ptr()) as *const u8), self_addr, peer_addr);
        qdf_mem_copy((((((&raw mut ((*(request)).self_macaddr).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((self_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(request)).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((peer_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((10 as i32)) as u32));
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_cache_ns_in_vdev_priv\0".as_ptr()) as *const u8));
        qdf_mem_copy((((((&raw mut (*(vdev_ctx)).vdev_ns_req)) as *mut pmo_ns_offload_params)) as *mut core::ffi::c_void), ((request) as *const core::ffi::c_void), (((652u64)) as u32));
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    } // label: out
    __qdf_mem_free(((request) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 134
unsafe extern "C" fn pmo_core_flush_ns_from_vdev_priv(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_flush_ns_from_vdev_priv\0".as_ptr()) as *const u8));
    qdf_mem_zero((((((&raw mut (*(vdev_ctx)).vdev_ns_req)) as *mut pmo_ns_offload_params)) as *mut core::ffi::c_void), (((652u64)) as u32));
    ((*(vdev_ctx)).vdev_ns_req).enable = (0 as u8);
    ((*(vdev_ctx)).vdev_ns_req).is_offload_applied = ((0 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 155
unsafe extern "C" fn pmo_core_do_enable_ns_offload(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        status = (0 as u32);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
        if (!(!(psoc_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ctx is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_do_enable_ns_offload\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        match ((trigger) as i128) {
            5 | 7 => '__kf_sw_1: {
                if (!(((*(psoc_ctx)).psoc_cfg).active_mode_offload)) {
                    __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is disabled, skip in mode:%d\0".as_ptr()) as *const u8), trigger);
                    break '__lbl_out;
                }
                status = pmo_tgt_enable_ns_offload_req(vdev, vdev_id);
                break '__kf_sw_1;
            },
            0 | 10 => '__kf_sw_1: {
                status = pmo_tgt_enable_ns_offload_req(vdev, vdev_id);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                status = (((4 as i32)) as u32);
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pmo trigger\0".as_ptr()) as *const u8), ((b"pmo_core_do_enable_ns_offload\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
        }
    } // label: out
    return status;
    0 as u32
}

// source line 197
unsafe extern "C" fn pmo_core_do_disable_ns_offload(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc_ctx = pmo_vdev_get_psoc_priv(vdev);
        match ((trigger) as i128) {
            5 | 7 => '__kf_sw_1: {
                if (!(((*(psoc_ctx)).psoc_cfg).active_mode_offload)) {
                    __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is disabled, skip in mode:%d\0".as_ptr()) as *const u8), trigger);
                    break '__lbl_out;
                }
                status = pmo_tgt_disable_ns_offload_req(vdev, vdev_id);
                break '__kf_sw_1;
            },
            1 | 10 => '__kf_sw_1: {
                status = pmo_tgt_disable_ns_offload_req(vdev, vdev_id);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                status = (((4 as i32)) as u32);
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pmo trigger\0".as_ptr()) as *const u8), ((b"pmo_core_do_disable_ns_offload\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 234
unsafe extern "C" fn pmo_core_ns_offload_sanity(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = pmo_vdev_get_priv(vdev);
    if (!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).ns_offload_enable_static)) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"ns offload statically disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(pmo_core_is_vdev_supports_offload(vdev))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev in invalid opmode for ns offload %d\0".as_ptr()) as *const u8), pmo_get_vdev_opmode(vdev));
        return (((4 as i32)) as u32);
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_ns_check_offload(mut psoc: *mut wlan_objmgr_psoc, mut trigger: u32, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut active_offload_cond: bool = false;
    let mut is_applied_cond: bool = false;
    let mut opmode: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_ns_check_offload\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        opmode = pmo_get_vdev_opmode(vdev);
        if ((opmode) == ((((11 as i32)) as u32))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"NS offload not supported in NaN mode\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"NS offload not supported for MLO partner link with vdev_id[%d]\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
        if ((((trigger) == ((0 as u32)))) || (((trigger) == ((((1 as i32)) as u32))))) {
            active_offload_cond = ((*(psoc_ctx)).psoc_cfg).active_mode_offload;
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_ns_check_offload\0".as_ptr()) as *const u8));
            is_applied_cond = (((((((*(vdev_ctx)).vdev_ns_req).enable) as i32)) != 0) && ((((((*(vdev_ctx)).vdev_ns_req).is_offload_applied) as i32)) != 0));
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            if (((((active_offload_cond) as i32)) != 0) && ((((is_applied_cond) as i32)) != 0)) {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is enabled and offload already sent\0".as_ptr()) as *const u8));
                wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
                return (((4 as i32)) as u32);
            }
        }
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_cache_ns_offload_req(mut ns_req: *mut pmo_ns_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        '__lbl_dec_ref: {
            if (!(!(ns_req).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ns is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_ns_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            if (!(!((*(ns_req)).psoc).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_ns_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(ns_req)).psoc, (*(ns_req)).vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_ns_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = pmo_core_ns_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            if (((*(ns_req)).count) == ((0 as u32))) {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"skip ns offload caching as ns count is 0\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_dec_ref;
            }
            status = pmo_core_cache_ns_in_vdev_priv(ns_req, vdev);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_flush_ns_offload_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_dec_ref: {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_flush_ns_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            status = pmo_core_ns_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            vdev_id = pmo_vdev_get_id(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Flush ns offload on vdev id: %d vdev: %pK\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev);
            status = pmo_core_flush_ns_from_vdev_priv(vdev);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enable_ns_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_dec_ref: {
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_enable_ns_offload_in_fwr\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_enable_ns_offload_in_fwr\0".as_ptr()) as *const u8));
            if ((((*(vdev_ctx)).vdev_ns_req).num_ns_offload_count) == ((0 as u32))) {
                qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
                __qdf_trace_noop((((77 as i32)) as u32), ((b"skip ns offload enable as ns count is 0\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_dec_ref;
            }
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            vdev_id = pmo_vdev_get_id(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Enable ns offload in fwr vdev id: %d vdev: %pK trigger: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev, trigger);
            status = pmo_core_do_enable_ns_offload(vdev, vdev_id, trigger);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_disable_ns_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_disable_ns_offload_in_fwr\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            break '__lbl_out;
        }
        vdev_ctx = pmo_vdev_get_priv(vdev);
        vdev_id = pmo_vdev_get_id(vdev);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"disable ns offload in fwr vdev id: %d vdev: %pK trigger: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev, trigger);
        status = pmo_core_do_disable_ns_offload(vdev, vdev_id, trigger);
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_ns_offload_params(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut pmo_ns_offload_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        '__lbl_dec_ref: {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(params).is_null())) {
                return (((4 as i32)) as u32);
            }
            qdf_mem_zero(((params) as *mut core::ffi::c_void), (((652u64)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_get_ns_offload_params\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            status = pmo_core_ns_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_get_ns_offload_params\0".as_ptr()) as *const u8));
            (*(params)) = (*(vdev_ctx)).vdev_ns_req;
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_ns_offload_enable_dynamic(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut ret: bool = false;
    '__lbl_out: {
        '__lbl_dec_ref: {
            ret = ((0 as i32)) != 0;
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_get_ns_offload_enable_dynamic\0".as_ptr()) as *const u8));
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            status = pmo_core_ns_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            pmo_psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
            ret = ((*(pmo_psoc_ctx)).psoc_cfg).ns_offload_enable_dynamic;
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return ret;
    false
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_set_ns_offload_enable_dynamic(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32, mut ns_offload_enable_dyn: bool) {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    '__lbl_out: {
        '__lbl_dec_ref: {
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_set_ns_offload_enable_dynamic\0".as_ptr()) as *const u8));
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            pmo_psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
            status = pmo_core_ns_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            if ((trigger) == ((((7 as i32)) as u32))) {
                ((*(pmo_psoc_ctx)).psoc_cfg).ns_offload_enable_dynamic = ns_offload_enable_dyn;
                break '__lbl_dec_ref;
            }
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return;
}

