// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_wow
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_wow.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_enable_wow_wakeup_event(mut vdev: *mut wlan_objmgr_vdev, mut bitmap: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    let mut vdev_id: i32 = 0 as i32;
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        vdev_id = ((pmo_vdev_get_id(vdev)) as i32);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_enable_wow_wakeup_event_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_enable_wow_wakeup_event_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_enable_wow_wakeup_event\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Enable wakeup events 0x%08x%08x%08x%08x for vdev_id %d\0".as_ptr()) as *const u8), (*(bitmap).wrapping_offset(((3 as i32)) as isize)), (*(bitmap).wrapping_offset(((2 as i32)) as isize)), (*(bitmap).wrapping_offset(((1 as i32)) as isize)), (*(bitmap).wrapping_offset(((0 as i32)) as isize)), vdev_id);
        status = (((pmo_tx_ops).send_enable_wow_wakeup_event_req).unwrap_unchecked())(vdev, bitmap);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable wow wakeup event\0".as_ptr()) as *const u8), ((b"pmo_tgt_enable_wow_wakeup_event\0".as_ptr()) as *const u8));
        }
    } // label: out
    return status;
    0 as u32
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_disable_wow_wakeup_event(mut vdev: *mut wlan_objmgr_vdev, mut bitmap: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    let mut vdev_id: i32 = 0 as i32;
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        vdev_id = ((pmo_vdev_get_id(vdev)) as i32);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_disable_wow_wakeup_event_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_disable_wow_wakeup_event_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_disable_wow_wakeup_event\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Disable wakeup events 0x%x%x%x%x for vdev_id %d\0".as_ptr()) as *const u8), (*(bitmap).wrapping_offset(((3 as i32)) as isize)), (*(bitmap).wrapping_offset(((2 as i32)) as isize)), (*(bitmap).wrapping_offset(((1 as i32)) as isize)), (*(bitmap).wrapping_offset(((0 as i32)) as isize)), vdev_id);
        status = (((pmo_tx_ops).send_disable_wow_wakeup_event_req).unwrap_unchecked())(vdev, bitmap);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable wow wakeup event\0".as_ptr()) as *const u8), ((b"pmo_tgt_disable_wow_wakeup_event\0".as_ptr()) as *const u8));
        }
    } // label: out
    return status;
    0 as u32
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_wow_patterns_to_fw(mut vdev: *mut wlan_objmgr_vdev, mut ptrn_id: u8, mut ptrn: *const u8, mut ptrn_len: u8, mut ptrn_offset: u8, mut mask: *const u8, mut mask_len: u8, mut user: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_add_wow_pattern).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_add_wow_pattern is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_wow_patterns_to_fw\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_add_wow_pattern).unwrap_unchecked())(vdev, ptrn_id, ptrn, ptrn_len, ptrn_offset, mask, mask_len, user);
        if ((status) != ((0 as u32))) {
            if (!(user)) {
                pmo_decrement_wow_default_ptrn(vdev_ctx);
            }
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wow pattern event\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_wow_patterns_to_fw\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        if user {
            pmo_increment_wow_user_ptrn(vdev_ctx);
        }
    } // label: out
    return status;
    0 as u32
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_del_wow_pattern(mut vdev: *mut wlan_objmgr_vdev, mut ptrn_id: u8, mut user: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).del_wow_pattern).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: del_wow_pattern is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_del_wow_pattern\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).del_wow_pattern).unwrap_unchecked())(vdev, ptrn_id);
        if (status) != 0 {
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        if user {
            pmo_decrement_wow_user_ptrn(vdev_ctx);
        } else {
            pmo_decrement_wow_default_ptrn(vdev_ctx);
        }
    } // label: out
    return status;
    0 as u32
}

