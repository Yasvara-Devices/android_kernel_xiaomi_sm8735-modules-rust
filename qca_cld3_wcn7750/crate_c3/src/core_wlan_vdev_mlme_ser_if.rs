// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mlme_ser_if
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/mlme_utils/wlan_vdev_mlme_ser_if.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_ser_start_bss(mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).vdev).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_ser_start_bss\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    if (!(wlan_ser_is_vdev_queue_enabled((*(cmd)).vdev))) {
        return (((4 as i32)) as u32);
    }
    wlan_vdev_mlme_ser_cancel_request((*(cmd)).vdev, (((20 as i32)) as u32), (((6 as i32)) as u32));
    if wlan_serialization_is_cmd_present_in_active_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), cmd) {
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj((*(cmd)).vdev);
        if (mlme_vdev_enqueue_exp_ser_cmd(vdev_mlme, (((21 as i32)) as u8))) != 0 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to add the exception cmd request\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_ser_start_bss\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        }
    }
    return wlan_serialization_request(cmd);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_ser_stop_bss(mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut stop_cmd_pending: u8 = 0 as u8;
    let mut ret: u8 = 0 as u8;
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).vdev).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_ser_stop_bss\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    if (!(wlan_ser_is_vdev_queue_enabled((*(cmd)).vdev))) {
        return (((4 as i32)) as u32);
    }
    stop_cmd_pending = ((wlan_serialization_is_cmd_present_in_pending_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), cmd)) as u8);
    wlan_vdev_mlme_ser_cancel_request((*(cmd)).vdev, (((1 as i32)) as u32), (((7 as i32)) as u32));
    if wlan_serialization_is_cmd_present_in_active_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), cmd) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Cmd already exist in the active queue\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    ret = ((wlan_serialization_request(cmd)) as u8);
    if (((((stop_cmd_pending) as i32)) != 0) && (((((ret) as i32)) == ((0 as i32))))) {
        return (((5 as i32)) as u32);
    } else {
        return ((ret) as u32);
    }
    0 as u32
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_ser_vdev_restart(mut cmd: *mut wlan_serialization_command) -> u32 {
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).vdev).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_ser_vdev_restart\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    if (!(wlan_ser_is_vdev_queue_enabled((*(cmd)).vdev))) {
        return (((4 as i32)) as u32);
    }
    (*(cmd)).cmd_type = (((20 as i32)) as u32);
    if wlan_serialization_is_cmd_present_in_pending_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), cmd) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Start cmd already in the pending queue\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(cmd)).cmd_type = (((25 as i32)) as u32);
    if wlan_serialization_is_cmd_present_in_pending_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), cmd) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Pdev restart already in the pending queue\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(cmd)).cmd_type = (((24 as i32)) as u32);
    if wlan_serialization_is_cmd_present_in_pending_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), cmd) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Vdev restart already in the pending queue\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    return wlan_serialization_request(cmd);
}

// source line 151
unsafe extern "C" fn wlan_mlme_restart_pdev_iter_cb(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut pdev_restart_pending: *mut u8 = ((arg) as *mut u8);
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    (cmd).vdev = vdev;
    (cmd).cmd_id = ((vdev_id) as u32);
    (cmd).cmd_type = (((25 as i32)) as u32);
    wlan_vdev_mlme_ser_cancel_request(vdev, (((24 as i32)) as u32), (((6 as i32)) as u32));
    if wlan_serialization_is_cmd_present_in_pending_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), (((&raw mut (cmd))) as *mut wlan_serialization_command)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Cmd already exist in the pending queue vdev:%u\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        (*(pdev_restart_pending)) = (((1 as i32)) as u8);
    }
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_ser_pdev_restart(mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_restart_in_pending: u8 = (0 as u8);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).vdev).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_ser_pdev_restart\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    if (!(wlan_ser_is_vdev_queue_enabled((*(cmd)).vdev))) {
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev((*(cmd)).vdev);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_mlme_restart_pdev_iter_cb), (((((&raw mut (pdev_restart_in_pending))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), (((46 as i32)) as u32));
    if (pdev_restart_in_pending) != 0 {
        return (((5 as i32)) as u32);
    }
    return wlan_serialization_request(cmd);
}

// source line 207
unsafe extern "C" fn wlan_mlme_cancel_pending_csa_restart(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut csa_restart_pending: *mut bool = ((arg) as *mut bool);
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    (cmd).vdev = vdev;
    (cmd).cmd_id = ((vdev_id) as u32);
    (cmd).cmd_type = (((26 as i32)) as u32);
    if wlan_serialization_is_cmd_present_in_pending_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), (((&raw mut (cmd))) as *mut wlan_serialization_command)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Cmd already exist in the pending queue vdev:%u\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        (*(csa_restart_pending)) = ((1 as i32)) != 0;
    }
    wlan_vdev_mlme_ser_cancel_request(vdev, (((26 as i32)) as u32), (((6 as i32)) as u32));
}

// source line 231
unsafe extern "C" fn wlan_mlme_check_pdev_restart(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut pdev_restart_pending: *mut bool = ((arg) as *mut bool);
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    (cmd).vdev = vdev;
    (cmd).cmd_id = ((vdev_id) as u32);
    (cmd).cmd_type = (((25 as i32)) as u32);
    if wlan_serialization_is_cmd_present_in_active_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), (((&raw mut (cmd))) as *mut wlan_serialization_command)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Pdev restart already in the active queue vdev:%u\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        (*(pdev_restart_pending)) = ((1 as i32)) != 0;
    }
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_ser_pdev_csa_restart(mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut csa_restart_pending: bool = ((0 as i32)) != 0;
    let mut pdev_restart_pending: bool = ((0 as i32)) != 0;
    let mut ret: u32 = 0 as u32;
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).vdev).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_ser_pdev_csa_restart\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    if (!(wlan_ser_is_vdev_queue_enabled((*(cmd)).vdev))) {
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev((*(cmd)).vdev);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_mlme_cancel_pending_csa_restart), (((((&raw mut (csa_restart_pending))) as *mut bool)) as *mut core::ffi::c_void), (0 as u8), (((46 as i32)) as u32));
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_mlme_check_pdev_restart), (((((&raw mut (pdev_restart_pending))) as *mut bool)) as *mut core::ffi::c_void), (0 as u8), (((46 as i32)) as u32));
    if pdev_restart_pending {
        return (((6 as i32)) as u32);
    }
    ret = wlan_serialization_request(cmd);
    if (((((csa_restart_pending) as i32)) != 0) && (((ret) == ((0 as u32))))) {
        return (((5 as i32)) as u32);
    }
    return ret;
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_ser_remove_request(mut vdev: *mut wlan_objmgr_vdev, mut cmd_id: u32, mut cmd_type: u32) {
    let mut cmd: wlan_serialization_queued_cmd_info = { let mut __init: wlan_serialization_queued_cmd_info = core::mem::zeroed();
__init.requestor = (0 as u32);
__init };
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Vdev:%d remove cmd:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), cmd_type);
    (cmd).vdev = vdev;
    (cmd).cmd_id = cmd_id;
    (cmd).cmd_type = cmd_type;
    (cmd).requestor = (0 as u32);
    (cmd).req_type = (((8 as i32)) as u32);
    (cmd).queue_type = (((1 as i32)) as u8);
    wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_ser_cancel_request(mut vdev: *mut wlan_objmgr_vdev, mut cmd_type: u32, mut req_type: u32) {
    let mut cmd: wlan_serialization_queued_cmd_info = { let mut __init: wlan_serialization_queued_cmd_info = core::mem::zeroed();
__init.requestor = (0 as u32);
__init };
    (cmd).vdev = vdev;
    (cmd).cmd_type = cmd_type;
    (cmd).req_type = req_type;
    (cmd).requestor = (0 as u32);
    (cmd).queue_type = (((2 as i32)) as u8);
    wlan_serialization_cancel_request((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_ser_inc_act_cmd_timeout(mut cmd: *mut wlan_serialization_command) {
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Increase timeout of cmd type:%d\0".as_ptr()) as *const u8), (*(cmd)).cmd_type);
    wlan_serialization_update_timer(cmd);
}

