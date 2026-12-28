// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_static_config
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_static_config.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_enhance_multicast_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut action: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_enhance_mc_offload_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_enhance_multicast_offload is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_enhance_multicast_offload_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_enhance_mc_offload_req).unwrap_unchecked())(vdev, (action) != 0);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to config enhance multicast offload\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_enhance_multicast_offload_req\0".as_ptr()) as *const u8));
        }
    } // label: out
    return status;
    0 as u32
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_ra_filter_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut default_pattern: u8 = 0 as u8;
    let mut ra_interval: u16 = 0 as u16;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = pmo_vdev_get_psoc(vdev);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        vdev_id = pmo_vdev_get_id(vdev);
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_tgt_send_ra_filter_req\0".as_ptr()) as *const u8));
        ra_interval = ((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).ra_ratelimit_interval;
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((77 as i32)) as u32), ((b"send RA rate limit [%d] to fw vdev = %d\0".as_ptr()) as *const u8), ((ra_interval) as i32), ((vdev_id) as i32));
        default_pattern = pmo_get_and_increment_wow_default_ptrn(vdev_ctx);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_ra_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_ra_filter_cmd is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_ra_filter_req\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_ra_filter_req).unwrap_unchecked())(vdev, default_pattern, ra_interval);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send RA rate limit to fw\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_ra_filter_req\0".as_ptr()) as *const u8));
            pmo_decrement_wow_default_ptrn(vdev_ctx);
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_action_frame_pattern_req(mut vdev: *mut wlan_objmgr_vdev, mut cmd: *mut pmo_action_wakeup_set_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_action_frame_pattern_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_add_action_frame_pattern_cmd is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_action_frame_pattern_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_action_frame_pattern_req).unwrap_unchecked())(vdev, cmd);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add  filter\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_action_frame_pattern_req\0".as_ptr()) as *const u8));
        }
    } // label: out
    return status;
    0 as u32
}

