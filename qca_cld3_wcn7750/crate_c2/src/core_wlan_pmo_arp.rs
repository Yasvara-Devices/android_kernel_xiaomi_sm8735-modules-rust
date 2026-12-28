// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_arp
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_arp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
unsafe extern "C" fn pmo_core_cache_arp_in_vdev_priv(mut arp_req: *mut pmo_arp_req, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut request: *mut pmo_arp_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_arp_offload_params);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut index: i32 = 0 as i32;
    let mut peer_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_exit_with_status: {
        '__lbl_free_req: {
            status = (0 as u32);
            request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_arp_offload_params);
            vdev_ctx = pmo_vdev_get_priv(vdev);
            request = ((__qdf_mem_malloc((12u64), ((b"pmo_core_cache_arp_in_vdev_priv\0".as_ptr()) as *const u8), (((41 as i32)) as u32))) as *mut pmo_arp_offload_params);
            if (!(!(request).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_exit_with_status;
            }
            status = pmo_get_vdev_bss_peer_mac_addr(vdev, (((&raw mut (peer_bssid))) as *mut qdf_mac_addr));
            if ((status) != ((0 as u32))) {
                break '__lbl_free_req;
            }
            qdf_mem_copy((((((&raw mut ((*(request)).bssid).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (peer_bssid).bytes)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u32));
            __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev self mac addr: %pM bss peer mac addr: %pM\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_macaddr(vdev), (((&raw mut (peer_bssid).bytes)) as *mut u8));
            (*(request)).enable = (((1 as i32)) as u8);
            (*(request)).is_offload_applied = ((0 as i32)) != 0;
            {
                index = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                    if !(((index) < ((4 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (*(request)).host_ipv4_addr)) as *mut u8)).wrapping_offset((index) as isize)) = (((((((*(arp_req)).ipv4_addr) >> ((((index).wrapping_mul((8 as i32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_cache_arp_in_vdev_priv\0".as_ptr()) as *const u8));
            qdf_mem_copy((((((&raw mut (*(vdev_ctx)).vdev_arp_req)) as *mut pmo_arp_offload_params)) as *mut core::ffi::c_void), ((request) as *const core::ffi::c_void), (((12u64)) as u32));
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            ucfg_dp_set_ipv4_addr(vdev, (((&raw mut (*(request)).host_ipv4_addr)) as *mut u8));
            __qdf_trace_noop((((77 as i32)) as u32), ((b"cached arp offload; addr:%d.%d.%d.%d, enable:%d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(request)).host_ipv4_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(request)).host_ipv4_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(request)).host_ipv4_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(request)).host_ipv4_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(request)).enable) as i32));
        } // label: free_req
        __qdf_mem_free(((request) as *mut core::ffi::c_void));
    } // label: exit_with_status
    return status;
    0 as u32
}

// source line 84
unsafe extern "C" fn pmo_core_flush_arp_from_vdev_priv(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_flush_arp_from_vdev_priv\0".as_ptr()) as *const u8));
    qdf_mem_zero((((((&raw mut (*(vdev_ctx)).vdev_arp_req)) as *mut pmo_arp_offload_params)) as *mut core::ffi::c_void), (((12u64)) as u32));
    ((*(vdev_ctx)).vdev_arp_req).enable = (0 as u8);
    ((*(vdev_ctx)).vdev_arp_req).is_offload_applied = ((0 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 106
unsafe extern "C" fn pmo_core_do_enable_arp_offload(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
        if (!(!(psoc_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ctx is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_do_enable_arp_offload\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        match ((trigger) as i128) {
            4 => '__kf_sw_1: {
                if (!(((*(psoc_ctx)).psoc_cfg).active_mode_offload)) {
                    __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is disabled, skip in mode %d\0".as_ptr()) as *const u8), trigger);
                    status = (0 as u32);
                    break '__lbl_out;
                }
                status = pmo_tgt_enable_arp_offload_req(vdev, vdev_id);
                break '__kf_sw_1;
            },
            0 | 10 => '__kf_sw_1: {
                status = pmo_tgt_enable_arp_offload_req(vdev, vdev_id);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                status = (((4 as i32)) as u32);
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pmo trigger\0".as_ptr()) as *const u8), ((b"pmo_core_do_enable_arp_offload\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
        }
    } // label: out
    return status;
    0 as u32
}

// source line 149
unsafe extern "C" fn pmo_core_do_disable_arp_offload(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
        if (!(!(psoc_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ctx is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_do_disable_arp_offload\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        match ((trigger) as i128) {
            1 | 10 => '__kf_sw_1: {
                status = pmo_tgt_disable_arp_offload_req(vdev, vdev_id);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                status = (((4 as i32)) as u32);
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pmo trigger\0".as_ptr()) as *const u8), ((b"pmo_core_do_disable_arp_offload\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 184
unsafe extern "C" fn pmo_core_arp_offload_sanity(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_arp_offload_sanity\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    if (!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).arp_offload_enable)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: user disabled arp offload using ini\0".as_ptr()) as *const u8), ((b"pmo_core_arp_offload_sanity\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(pmo_core_is_vdev_supports_offload(vdev))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev in invalid opmode for arp offload %d\0".as_ptr()) as *const u8), pmo_get_vdev_opmode(vdev));
        return (((4 as i32)) as u32);
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_arp_check_offload(mut psoc: *mut wlan_objmgr_psoc, mut trigger: u32, mut vdev_id: u8) -> u32 {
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
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_arp_check_offload\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        opmode = pmo_get_vdev_opmode(vdev);
        if ((opmode) == ((((11 as i32)) as u32))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"ARP offload is not supported in NaN mode\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"ARP offload not supported for MLO partner link with vdev_id[%d]\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
        if ((((trigger) == ((0 as u32)))) || (((trigger) == ((((1 as i32)) as u32))))) {
            active_offload_cond = ((*(psoc_ctx)).psoc_cfg).active_mode_offload;
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_arp_check_offload\0".as_ptr()) as *const u8));
            is_applied_cond = (((((((*(vdev_ctx)).vdev_arp_req).enable) as i32)) != 0) && ((((((*(vdev_ctx)).vdev_arp_req).is_offload_applied) as i32)) != 0));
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

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_cache_arp_offload_req(mut arp_req: *mut pmo_arp_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        '__lbl_dec_ref: {
            if (!(!(arp_req).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: arp_req is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_arp_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            if (!(!((*(arp_req)).psoc).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_arp_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(arp_req)).psoc, (*(arp_req)).vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_arp_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = pmo_core_arp_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Cache arp for vdev id: %d psoc: %pK vdev: %pK\0".as_ptr()) as *const u8), (((*(arp_req)).vdev_id) as i32), (*(arp_req)).psoc, vdev);
            status = pmo_core_cache_arp_in_vdev_priv(arp_req, vdev);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_flush_arp_offload_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_def_ref: {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_flush_arp_offload_req\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            status = pmo_core_arp_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_def_ref;
            }
            vdev_id = pmo_vdev_get_id(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Flush arp for vdev id: %d vdev: %pK\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev);
            status = pmo_core_flush_arp_from_vdev_priv(vdev);
        } // label: def_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enable_arp_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_put_ref: {
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_enable_arp_offload_in_fwr\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            status = pmo_core_arp_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_put_ref;
            }
            vdev_id = pmo_vdev_get_id(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Enable arp offload in fwr vdev id: %d vdev: %pK\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev);
            status = pmo_core_do_enable_arp_offload(vdev, vdev_id, trigger);
        } // label: put_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_disable_arp_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_def_ref: {
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_disable_arp_offload_in_fwr\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            status = pmo_core_arp_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_def_ref;
            }
            vdev_id = pmo_vdev_get_id(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Disable arp offload in fwr vdev id: %d vdev: %pK\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev);
            status = pmo_core_do_disable_arp_offload(vdev, vdev_id, trigger);
        } // label: def_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_arp_offload_params(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut pmo_arp_offload_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_put_ref: {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(params).is_null())) {
                return (((4 as i32)) as u32);
            }
            qdf_mem_zero(((params) as *mut core::ffi::c_void), (((12u64)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_get_arp_offload_params\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            status = pmo_core_arp_offload_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_put_ref;
            }
            vdev_id = pmo_vdev_get_id(vdev);
            vdev_ctx = pmo_vdev_get_priv(vdev);
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_get_arp_offload_params\0".as_ptr()) as *const u8));
            (*(params)) = (*(vdev_ctx)).vdev_arp_req;
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        } // label: put_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

