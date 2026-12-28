// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_gtk
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_gtk.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_gtk_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut gtk_req: *mut pmo_gtk_req) -> u32 {
    let mut op_gtk_req: *mut pmo_gtk_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_gtk_req);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        op_gtk_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_gtk_req);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find psoc from from vdev:%pK\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_gtk_offload_req\0".as_ptr()) as *const u8), vdev);
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        vdev_ctx = pmo_vdev_get_priv(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_gtk_offload_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_gtk_offload_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_gtk_offload_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        op_gtk_req = ((__qdf_mem_malloc((128u64), ((b"pmo_tgt_send_gtk_offload_req\0".as_ptr()) as *const u8), (((57 as i32)) as u32))) as *mut pmo_gtk_req);
        if (!(!(op_gtk_req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        if (((*(gtk_req)).flags) == ((0 as u32))) {
            qdf_atomic_set((((&raw mut (*(vdev_ctx)).gtk_err_enable)) as *mut atomic_t), (1 as i32));
            qdf_mem_copy((((((&raw mut (*(op_gtk_req)).kck)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(gtk_req)).kck)) as *mut u8)) as *const core::ffi::c_void), (((*(gtk_req)).kck_len) as u32));
            (*(op_gtk_req)).kck_len = (*(gtk_req)).kck_len;
            qdf_mem_copy((((((&raw mut (*(op_gtk_req)).kek)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(gtk_req)).kek)) as *mut u8)) as *const core::ffi::c_void), (((64 as i32)) as u32));
            (*(op_gtk_req)).kek_len = (*(gtk_req)).kek_len;
            qdf_mem_copy((((((&raw mut (*(op_gtk_req)).replay_counter)) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut (*(gtk_req)).replay_counter)) as *mut u64)) as *const core::ffi::c_void), (((8 as i32)) as u32));
        } else {
            qdf_atomic_set((((&raw mut (*(vdev_ctx)).gtk_err_enable)) as *mut atomic_t), (0 as i32));
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"replay counter %llu\0".as_ptr()) as *const u8), (*(op_gtk_req)).replay_counter);
        (*(op_gtk_req)).flags = (*(gtk_req)).flags;
        status = (((pmo_tx_ops).send_gtk_offload_req).unwrap_unchecked())(vdev, op_gtk_req);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send gtk offload req event\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_gtk_offload_req\0".as_ptr()) as *const u8));
        }
    } // label: out
    if !(op_gtk_req).is_null() {
        __qdf_mem_free(((op_gtk_req) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_get_gtk_rsp(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find psoc from from vdev:%pK\0".as_ptr()) as *const u8), ((b"pmo_tgt_get_gtk_rsp\0".as_ptr()) as *const u8), vdev);
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_get_gtk_rsp_cmd).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_get_gtk_rsp_cmd is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_get_gtk_rsp\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_get_gtk_rsp_cmd).unwrap_unchecked())(vdev);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send_get_gtk_rsp_cmd  event\0".as_ptr()) as *const u8), ((b"pmo_tgt_get_gtk_rsp\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_gtk_rsp_evt(mut psoc: *mut wlan_objmgr_psoc, mut rsp_param: *mut pmo_gtk_rsp_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        '__lbl_dec_ref: {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(rsp_param).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gtk rsp param is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_gtk_rsp_evt\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp_param)).vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null vdev_id:%d psoc:%pK\0".as_ptr()) as *const u8), ((b"pmo_tgt_gtk_rsp_evt\0".as_ptr()) as *const u8), (((*(rsp_param)).vdev_id) as i32), psoc);
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            status = pmo_get_vdev_bss_peer_mac_addr(vdev, (((&raw mut (*(rsp_param)).bssid)) as *mut qdf_mac_addr));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot find peer mac address\0".as_ptr()) as *const u8), ((b"pmo_tgt_gtk_rsp_evt\0".as_ptr()) as *const u8));
                break '__lbl_dec_ref;
            }
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_tgt_gtk_rsp_evt\0".as_ptr()) as *const u8));
            ((*(vdev_ctx)).vdev_gtk_req).replay_counter = (*(rsp_param)).replay_counter;
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            if (((*(vdev_ctx)).vdev_gtk_rsp_req).callback).is_some() {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"callback:%pK context:%pK psoc:%pK vdev_id:%d\0".as_ptr()) as *const u8), ((*(vdev_ctx)).vdev_gtk_rsp_req).callback, ((*(vdev_ctx)).vdev_gtk_rsp_req).callback_context, psoc, (((*(rsp_param)).vdev_id) as i32));
                ((((*(vdev_ctx)).vdev_gtk_rsp_req).callback).unwrap_unchecked())(((*(vdev_ctx)).vdev_gtk_rsp_req).callback_context, rsp_param);
            } else {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gtk rsp callback is null for vdev_id:%d psoc %pK\0".as_ptr()) as *const u8), ((b"pmo_tgt_gtk_rsp_evt\0".as_ptr()) as *const u8), (((*(rsp_param)).vdev_id) as i32), psoc);
            }
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

