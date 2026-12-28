// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_suspend_resume
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_suspend_resume.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_vdev_update_param_req(mut vdev: *mut wlan_objmgr_vdev, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_vdev_param_update_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_vdev_param_update_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_vdev_update_param_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_vdev_param_update_req).unwrap_unchecked())(vdev, param_id, param_value);
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_igmp_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut pmo_igmp_req: *mut pmo_igmp_offload_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    psoc = pmo_vdev_get_psoc(vdev);
    pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).send_igmp_offload_req).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_vdev_param_set_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_igmp_offload_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = (((pmo_tx_ops).send_igmp_offload_req).unwrap_unchecked())(vdev, pmo_igmp_req);
    return status;
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_vdev_sta_ps_param(mut vdev: *mut wlan_objmgr_vdev, mut ps_param: u32, mut param_value: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        psoc = pmo_vdev_get_psoc(vdev);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_vdev_sta_ps_param_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_vdev_param_set_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_vdev_sta_ps_param\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_vdev_sta_ps_param_req).unwrap_unchecked())(vdev, ps_param, param_value);
    } // label: out
    return status;
    0 as u32
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_update_wow_bus_suspend_state(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_update_wow_bus_suspend).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_update_wow_bus_suspend is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_update_wow_bus_suspend_state\0".as_ptr()) as *const u8));
        return;
    }
    (((pmo_tx_ops).psoc_update_wow_bus_suspend).unwrap_unchecked())(psoc, val);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_get_host_credits(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_get_host_credits).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_get_host_credits is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_get_host_credits\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    return (((pmo_tx_ops).psoc_get_host_credits).unwrap_unchecked())(psoc);
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_get_pending_cmnds(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_get_pending_cmnds).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_get_pending_cmnds is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_get_pending_cmnds\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    return (((pmo_tx_ops).psoc_get_pending_cmnds).unwrap_unchecked())(psoc);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_update_target_suspend_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).update_target_suspend_flag).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: update_target_suspend_flag is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_update_target_suspend_flag\0".as_ptr()) as *const u8));
        return;
    }
    (((pmo_tx_ops).update_target_suspend_flag).unwrap_unchecked())(psoc, val);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_update_target_suspend_acked_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).update_target_suspend_acked_flag).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: update_target_suspend_acked_flag is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_update_target_suspend_acked_flag\0".as_ptr()) as *const u8));
        return;
    }
    (((pmo_tx_ops).update_target_suspend_acked_flag).unwrap_unchecked())(psoc, val);
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_is_target_suspended(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).is_target_suspended).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: is_target_suspended is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_is_target_suspended\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((pmo_tx_ops).is_target_suspended).unwrap_unchecked())(psoc);
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_send_wow_enable_req(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut pmo_wow_cmd_params) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    psoc_ctx = pmo_psoc_get_priv(psoc);
    pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if ((((*(psoc_ctx)).wow).wow_state) == ((((1 as i32)) as u32))) {
        if (!(((pmo_tx_ops).psoc_send_d0wow_enable_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_send_d0wow_enable_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_send_wow_enable_req\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Sending D0WOW enable command...\0".as_ptr()) as *const u8));
        return (((pmo_tx_ops).psoc_send_d0wow_enable_req).unwrap_unchecked())(psoc);
    }
    if (!(((pmo_tx_ops).psoc_send_wow_enable_req).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_send_wow_enable_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_send_wow_enable_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((pmo_tx_ops).psoc_send_wow_enable_req).unwrap_unchecked())(psoc, param);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_send_supend_req(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut pmo_suspend_params) -> u32 {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_send_supend_req).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_send_supend_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_send_supend_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((pmo_tx_ops).psoc_send_supend_req).unwrap_unchecked())(psoc, param);
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_set_runtime_pm_inprogress(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_set_runtime_pm_in_progress).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo ops is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_set_runtime_pm_inprogress\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (((pmo_tx_ops).psoc_set_runtime_pm_in_progress).unwrap_unchecked())(psoc, value);
    return (0 as u32);
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_get_runtime_pm_inprogress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_get_runtime_pm_in_progress).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_get_runtime_pm_in_progress is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_get_runtime_pm_inprogress\0".as_ptr()) as *const u8));
        return ((29 as i32)) != 0;
    }
    return (((pmo_tx_ops).psoc_get_runtime_pm_in_progress).unwrap_unchecked())(psoc);
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_send_host_wakeup_ind(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    psoc_ctx = pmo_psoc_get_priv(psoc);
    pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (((((((*(psoc_ctx)).psoc_cfg).d0_wow_supported) as i32)) != 0) && (((((*(psoc_ctx)).wow).wow_state) == ((((1 as i32)) as u32))))) {
        if (!(((pmo_tx_ops).psoc_send_d0wow_disable_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_send_d0wow_disable_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_send_host_wakeup_ind\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Sending D0WOW disable command...\0".as_ptr()) as *const u8));
        return (((pmo_tx_ops).psoc_send_d0wow_disable_req).unwrap_unchecked())(psoc);
    }
    if (!(((pmo_tx_ops).psoc_send_host_wakeup_ind).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_send_host_wakeup_ind is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_send_host_wakeup_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((pmo_tx_ops).psoc_send_host_wakeup_ind).unwrap_unchecked())(psoc);
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_send_target_resume_req(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_send_target_resume_req).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_target_resume_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_send_target_resume_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((pmo_tx_ops).psoc_send_target_resume_req).unwrap_unchecked())(psoc);
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_send_idle_roam_monitor(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) -> u32 {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_send_idle_roam_suspend_mode).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL fp\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_send_idle_roam_monitor\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((pmo_tx_ops).psoc_send_idle_roam_suspend_mode).unwrap_unchecked())(psoc, val);
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_psoc_set_wow_enable_ack_failed(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_tx_ops: wlan_pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).psoc_set_wow_enable_ack_failed).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo ops is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_psoc_set_wow_enable_ack_failed\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (((pmo_tx_ops).psoc_set_wow_enable_ack_failed).unwrap_unchecked())(psoc);
    return (0 as u32);
}

