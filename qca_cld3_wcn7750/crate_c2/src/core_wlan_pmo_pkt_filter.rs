// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_pkt_filter
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_pkt_filter.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_num_packet_filters(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut pkt_filter: bool = ((0 as i32)) != 0;
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            pkt_filter = pmo_intersect_packet_filter(psoc_ctx);
        }
    }
    return (if (((pkt_filter) as i32)) != 0 { (((12 as i32)) as u32) } else { (4294967295 as u32) });
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_set_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut pmo_set_pkt_fltr_req: *mut pmo_rcv_pkt_fltr_cfg, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_dec_ref: {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_set_pkt_filter\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_set_pkt_filter\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = pmo_tgt_set_pkt_filter(vdev, pmo_set_pkt_fltr_req, vdev_id);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_clear_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut pmo_clr_pkt_fltr_param: *mut pmo_rcv_pkt_fltr_clear_param, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_dec_ref: {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_clear_pkt_filter\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_clear_pkt_filter\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = pmo_tgt_clear_pkt_filter(vdev, pmo_clr_pkt_fltr_param, vdev_id);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

