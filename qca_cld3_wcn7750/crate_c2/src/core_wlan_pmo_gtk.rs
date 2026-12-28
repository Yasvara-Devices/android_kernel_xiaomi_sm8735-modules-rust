// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_gtk
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_gtk.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
unsafe extern "C" fn pmo_core_cache_gtk_req_in_vdev_priv(mut vdev: *mut wlan_objmgr_vdev, mut gtk_req: *mut pmo_gtk_req) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut peer_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    vdev_ctx = pmo_vdev_get_priv(vdev);
    status = pmo_get_vdev_bss_peer_mac_addr(vdev, (((&raw mut (peer_bssid))) as *mut qdf_mac_addr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_cache_gtk_req_in_vdev_priv\0".as_ptr()) as *const u8));
    qdf_mem_copy((((((&raw mut (*(vdev_ctx)).vdev_gtk_req)) as *mut pmo_gtk_req)) as *mut core::ffi::c_void), ((gtk_req) as *const core::ffi::c_void), (((128u64)) as u32));
    qdf_mem_copy((((((&raw mut ((*(vdev_ctx)).vdev_gtk_req).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (peer_bssid))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    ((*(vdev_ctx)).vdev_gtk_req).flags = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 53
unsafe extern "C" fn pmo_core_flush_gtk_req_from_vdev_priv(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_flush_gtk_req_from_vdev_priv\0".as_ptr()) as *const u8));
    qdf_mem_zero((((((&raw mut (*(vdev_ctx)).vdev_gtk_req)) as *mut pmo_gtk_req)) as *mut core::ffi::c_void), (((128u64)) as u32));
    ((*(vdev_ctx)).vdev_gtk_req).flags = (((1 as i32)) as u32);
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 68
unsafe extern "C" fn pmo_core_do_enable_gtk_offload(mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj, mut op_gtk_req: *mut pmo_gtk_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut op_mode: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        op_mode = pmo_get_vdev_opmode(vdev);
        if (((((11 as i32)) as u32)) == (op_mode)) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"gtk offload is not supported in NaN mode\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(pmo_core_is_vdev_supports_offload(vdev))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev in invalid opmode for gtk offload %d\0".as_ptr()) as *const u8), pmo_get_vdev_opmode(vdev));
            return (((4 as i32)) as u32);
        }
        if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
            return (((4 as i32)) as u32);
        }
        vdev_id = pmo_vdev_get_id(vdev);
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_do_enable_gtk_offload\0".as_ptr()) as *const u8));
        qdf_mem_copy(((op_gtk_req) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).vdev_gtk_req)) as *mut pmo_gtk_req)) as *const core::ffi::c_void), (((128u64)) as u32));
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        if (((((*(op_gtk_req)).flags) == ((0 as u32)))) && (((qdf_atomic_read((((&raw mut (*(vdev_ctx)).gtk_err_enable)) as *mut atomic_t))) == ((1 as i32))))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"GTK Offload already enabled, Disabling vdev_id: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            (*(op_gtk_req)).flags = (((1 as i32)) as u32);
            status = pmo_tgt_send_gtk_offload_req(vdev, op_gtk_req);
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable GTK Offload\0".as_ptr()) as *const u8), ((b"pmo_core_do_enable_gtk_offload\0".as_ptr()) as *const u8));
                break '__lbl_out;
            }
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Enable GTK Offload again with updated inputs\0".as_ptr()) as *const u8));
            (*(op_gtk_req)).flags = (0 as u32);
        }
        status = pmo_tgt_send_gtk_offload_req(vdev, op_gtk_req);
    } // label: out
    return status;
    0 as u32
}

// source line 119
unsafe extern "C" fn pmo_core_is_gtk_enabled_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut peer_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (!(pmo_core_is_vdev_supports_offload(vdev))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev in invalid opmode for gtk offload enable %d\0".as_ptr()) as *const u8), pmo_get_vdev_opmode(vdev));
        return (((4 as i32)) as u32);
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    status = pmo_get_vdev_bss_peer_mac_addr(vdev, (((&raw mut (peer_bssid))) as *mut qdf_mac_addr));
    if ((status) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_is_gtk_enabled_in_fwr\0".as_ptr()) as *const u8));
    if (qdf_mem_cmp((((((&raw mut ((*(vdev_ctx)).vdev_gtk_req).bssid)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((((&raw mut (peer_bssid))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0 {
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cache request mac:%pM, peer mac:%pM are not same\0".as_ptr()) as *const u8), ((b"pmo_core_is_gtk_enabled_in_fwr\0".as_ptr()) as *const u8), (((&raw mut (((*(vdev_ctx)).vdev_gtk_req).bssid).bytes)) as *mut u8), (((&raw mut (peer_bssid).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    if ((((*(vdev_ctx)).vdev_gtk_req).flags) != ((0 as u32))) {
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gtk flag is disabled hence no gtk rsp required\0".as_ptr()) as *const u8), ((b"pmo_core_is_gtk_enabled_in_fwr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 160
unsafe extern "C" fn pmo_core_do_disable_gtk_offload(mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj, mut op_gtk_req: *mut pmo_gtk_req) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut op_mode: u32 = pmo_get_vdev_opmode(vdev);
    if (((((11 as i32)) as u32)) == (op_mode)) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"gtk offload is not supported in NaN mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = pmo_core_is_gtk_enabled_in_fwr(vdev, vdev_ctx);
    if ((status) != ((0 as u32))) {
        return status;
    }
    (*(op_gtk_req)).flags = (((1 as i32)) as u32);
    status = pmo_tgt_send_gtk_offload_req(vdev, op_gtk_req);
    return status;
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_cache_gtk_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut gtk_req: *mut pmo_gtk_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_dec_ref: {
            if (!(!(gtk_req).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gtk_req is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_gtk_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_gtk_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            opmode = pmo_get_vdev_opmode(vdev);
            vdev_id = pmo_vdev_get_id(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev opmode: %d vdev_id: %d\0".as_ptr()) as *const u8), opmode, ((vdev_id) as i32));
            if (!(pmo_core_is_vdev_supports_offload(vdev))) {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev in invalid opmode for caching gtk request %d\0".as_ptr()) as *const u8), opmode);
                status = (((4 as i32)) as u32);
                break '__lbl_dec_ref;
            }
            status = pmo_core_cache_gtk_req_in_vdev_priv(vdev, gtk_req);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_flush_gtk_offload_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut opmode: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_dec_ref: {
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_flush_gtk_offload_req\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            opmode = pmo_get_vdev_opmode(vdev);
            vdev_id = pmo_vdev_get_id(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev opmode: %d vdev_id: %d\0".as_ptr()) as *const u8), opmode, ((vdev_id) as i32));
            if (!(pmo_core_is_vdev_supports_offload(vdev))) {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev in invalid opmode for flushing gtk request %d\0".as_ptr()) as *const u8), opmode);
                status = (((4 as i32)) as u32);
                break '__lbl_dec_ref;
            }
            status = pmo_core_flush_gtk_req_from_vdev_priv(vdev);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enable_gtk_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut op_gtk_req: *mut pmo_gtk_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_gtk_req);
    '__lbl_out: {
        '__lbl_dec_ref: {
            op_gtk_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_gtk_req);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_enable_gtk_offload_in_fwr\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            op_gtk_req = ((__qdf_mem_malloc((128u64), ((b"pmo_core_enable_gtk_offload_in_fwr\0".as_ptr()) as *const u8), (((278 as i32)) as u32))) as *mut pmo_gtk_req);
            if (!(!(op_gtk_req).is_null())) {
                status = (((4 as i32)) as u32);
                break '__lbl_dec_ref;
            }
            status = pmo_core_do_enable_gtk_offload(vdev, vdev_ctx, op_gtk_req);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    if !(op_gtk_req).is_null() {
        __qdf_mem_free(((op_gtk_req) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_disable_gtk_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut op_gtk_req: *mut pmo_gtk_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_gtk_req);
    '__lbl_out: {
        '__lbl_dec_ref: {
            op_gtk_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_gtk_req);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_disable_gtk_offload_in_fwr\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            op_gtk_req = ((__qdf_mem_malloc((128u64), ((b"pmo_core_disable_gtk_offload_in_fwr\0".as_ptr()) as *const u8), (((313 as i32)) as u32))) as *mut pmo_gtk_req);
            if (!(!(op_gtk_req).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_dec_ref;
            }
            status = pmo_core_do_disable_gtk_offload(vdev, vdev_ctx, op_gtk_req);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    if !(op_gtk_req).is_null() {
        __qdf_mem_free(((op_gtk_req) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_gtk_rsp(mut vdev: *mut wlan_objmgr_vdev, mut gtk_rsp_req: *mut pmo_gtk_rsp_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        '__lbl_dec_ref: {
            status = (0 as u32);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (((!(!(gtk_rsp_req).is_null()))) || ((!(!(vdev).is_null())))) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"pmo_core_get_gtk_rsp\0".as_ptr()) as *const u8), (if (!(!(vdev).is_null())) { ((b"vdev\0".as_ptr()) as *mut u8) } else { ((b"gtk_rsp_req\0".as_ptr()) as *mut u8) }));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if ((status) != ((0 as u32))) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            status = pmo_core_is_gtk_enabled_in_fwr(vdev, vdev_ctx);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_get_gtk_rsp\0".as_ptr()) as *const u8));
            qdf_mem_copy((((((&raw mut (*(vdev_ctx)).vdev_gtk_rsp_req)) as *mut pmo_gtk_rsp_req)) as *mut core::ffi::c_void), ((gtk_rsp_req) as *const core::ffi::c_void), (((16u64)) as u32));
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            status = pmo_tgt_get_gtk_rsp(vdev);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

