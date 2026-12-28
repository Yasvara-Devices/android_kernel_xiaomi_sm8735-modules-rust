// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_mc_addr_filtering
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_mc_addr_filtering.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_set_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut multicast_addr: qdf_mac_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_set_mc_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_add_clear_mcbc_filter_request is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_set_mc_filter_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_set_mc_filter_req).unwrap_unchecked())(vdev, multicast_addr);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add/clear mc filter\0".as_ptr()) as *const u8), ((b"pmo_tgt_set_mc_filter_req\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_clear_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut multicast_addr: qdf_mac_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_clear_mc_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_add_clear_mcbc_filter_request is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_clear_mc_filter_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_clear_mc_filter_req).unwrap_unchecked())(vdev, multicast_addr);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add/clear mc filter\0".as_ptr()) as *const u8), ((b"pmo_tgt_clear_mc_filter_req\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_get_multiple_mc_filter_support(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    let mut psoc: *mut wlan_objmgr_psoc = pmo_vdev_get_psoc(vdev);
    pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).get_multiple_mc_filter_support).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_multiple_mc_filter_support is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_get_multiple_mc_filter_support\0".as_ptr()) as *const u8));
        return ((29 as i32)) != 0;
    }
    return (((pmo_tx_ops).get_multiple_mc_filter_support).unwrap_unchecked())(psoc);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_set_multiple_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut mc_list: *mut pmo_mc_addr_list) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_set_multiple_mc_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_set_multiple_mc_filter_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_set_multiple_mc_filter_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_set_multiple_mc_filter_req).unwrap_unchecked())(vdev, mc_list);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add/clear multiple mc filter\0".as_ptr()) as *const u8), ((b"pmo_tgt_set_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        }
    } // label: out
    return status;
    0 as u32
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_clear_multiple_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut mc_list: *mut pmo_mc_addr_list) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_clear_multiple_mc_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_clear_multiple_mc_filter_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_clear_multiple_mc_filter_req).unwrap_unchecked())(vdev, mc_list);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add/clear multiple mc filter\0".as_ptr()) as *const u8), ((b"pmo_tgt_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        }
    } // label: out
    return status;
    0 as u32
}

