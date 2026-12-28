// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_cmd_present_in_pending_queue(mut psoc: *mut wlan_objmgr_psoc, mut cmd: *mut wlan_serialization_command) -> bool {
    let mut status: bool = false;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_error: {
        status = ((0 as i32)) != 0;
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_pending_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_pending_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser pdev obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_pending_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (*(cmd)).cmd_type);
        if (!(!(pdev_queue).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_queue is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_pending_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        status = wlan_serialization_is_cmd_present_queue(cmd, (0 as u8));
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    } // label: error
    return status;
    false
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_is_non_scan_cmd_type_in_vdev_queue(mut vdev: *mut wlan_objmgr_vdev, mut cmd_type: u32) -> bool {
    let mut found: bool = false;
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_error: {
        found = ((0 as i32)) != 0;
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_ser_is_non_scan_cmd_type_in_vdev_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if ((cmd_type) < ((((1 as i32)) as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd type %d\0".as_ptr()) as *const u8), ((b"wlan_ser_is_non_scan_cmd_type_in_vdev_queue\0".as_ptr()) as *const u8), cmd_type);
            break '__lbl_error;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_ser_is_non_scan_cmd_type_in_vdev_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser pdev obj\0".as_ptr()) as *const u8), ((b"wlan_ser_is_non_scan_cmd_type_in_vdev_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, cmd_type);
        if (!(!(pdev_queue).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_queue is invalid\0".as_ptr()) as *const u8), ((b"wlan_ser_is_non_scan_cmd_type_in_vdev_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
        if (!(!(ser_vdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser vdev obj\0".as_ptr()) as *const u8), ((b"wlan_ser_is_non_scan_cmd_type_in_vdev_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        queue = wlan_serialization_get_list_from_vdev_queue(ser_vdev_obj, cmd_type, (0 as u8));
        if !(wlan_serialization_find_cmd(queue, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), cmd_type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), vdev, (((1 as i32)) as u32))).is_null() {
            found = ((1 as i32)) != 0;
        }
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    } // label: error
    return found;
    false
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_cmd_present_in_active_queue(mut psoc: *mut wlan_objmgr_psoc, mut cmd: *mut wlan_serialization_command) -> bool {
    let mut status: bool = false;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_error: {
        status = ((0 as i32)) != 0;
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_active_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_active_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser pdev obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_active_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (*(cmd)).cmd_type);
        if (!(!(pdev_queue).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_queue is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_in_active_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        status = wlan_serialization_is_cmd_present_queue(cmd, (((1 as i32)) as u8));
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    } // label: error
    return status;
    false
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_register_apply_rules_cb(mut psoc: *mut wlan_objmgr_psoc, mut cmd_type: u32, mut cb: Option<unsafe extern "C" fn(*mut wlan_serialization_rules_info, u8) -> bool>) -> u32 {
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = wlan_serialization_validate_cmdtype(cmd_type);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd_type %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_register_apply_rules_cb\0".as_ptr()) as *const u8), cmd_type);
            break '__lbl_error;
        }
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_soc_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_register_apply_rules_cb\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        (*((((&raw mut (*(ser_soc_obj)).apply_rules_cb)) as *mut Option<unsafe extern "C" fn(*mut wlan_serialization_rules_info, u8) -> bool>)).wrapping_offset((cmd_type) as isize)) = cb;
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_deregister_apply_rules_cb(mut psoc: *mut wlan_objmgr_psoc, mut cmd_type: u32) -> u32 {
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = wlan_serialization_validate_cmdtype(cmd_type);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd_type %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_deregister_apply_rules_cb\0".as_ptr()) as *const u8), cmd_type);
            break '__lbl_error;
        }
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_soc_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_deregister_apply_rules_cb\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        (*((((&raw mut (*(ser_soc_obj)).apply_rules_cb)) as *mut Option<unsafe extern "C" fn(*mut wlan_serialization_rules_info, u8) -> bool>)).wrapping_offset((cmd_type) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_serialization_rules_info, u8) -> bool>::None);
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_register_comp_info_cb(mut psoc: *mut wlan_objmgr_psoc, mut comp_id: u32, mut cmd_type: u32, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>) -> u32 {
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = wlan_serialization_validate_cmd(comp_id, cmd_type);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid comp_id %d or cmd_type %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_register_comp_info_cb\0".as_ptr()) as *const u8), comp_id, cmd_type);
            break '__lbl_error;
        }
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_soc_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_register_comp_info_cb\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        (*((((((((&raw mut (*(ser_soc_obj)).comp_info_cb)) as *mut [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>; 54])).wrapping_offset((cmd_type) as isize))) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>)).wrapping_offset((comp_id) as isize)) = cb;
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_deregister_comp_info_cb(mut psoc: *mut wlan_objmgr_psoc, mut comp_id: u32, mut cmd_type: u32) -> u32 {
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = wlan_serialization_validate_cmd(comp_id, cmd_type);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid comp_id %d or cmd_type %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_deregister_comp_info_cb\0".as_ptr()) as *const u8), comp_id, cmd_type);
            break '__lbl_error;
        }
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_soc_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_deregister_comp_info_cb\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        (*((((((((&raw mut (*(ser_soc_obj)).comp_info_cb)) as *mut [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>; 54])).wrapping_offset((cmd_type) as isize))) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>)).wrapping_offset((comp_id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>::None);
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_cancel_request(mut req: *mut wlan_serialization_queued_cmd_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd_status: u32 = 0 as u32;
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_error: {
        if (!(!(req).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: given request is empty\0".as_ptr()) as *const u8), ((b"wlan_serialization_cancel_request\0".as_ptr()) as *const u8));
            cmd_status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        status = wlan_serialization_validate_cmd((*(req)).requestor, (*(req)).cmd_type);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req is not valid\0".as_ptr()) as *const u8), ((b"wlan_serialization_cancel_request\0".as_ptr()) as *const u8));
            cmd_status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        (cmd).cmd_type = (*(req)).cmd_type;
        (cmd).cmd_id = (*(req)).cmd_id;
        (cmd).source = (*(req)).requestor;
        (cmd).vdev = (*(req)).vdev;
        __qdf_trace_noop((((76 as i32)) as u32), ((b"Type %d id %d vdev %d source %d req type %d queue type %d\0".as_ptr()) as *const u8), (cmd).cmd_type, (cmd).cmd_id, (if !((cmd).vdev).is_null() { ((wlan_vdev_get_id((cmd).vdev)) as i32) } else { (255 as i32) }), (cmd).source, (*(req)).req_type, (((*(req)).queue_type) as i32));
        pdev = wlan_serialization_get_pdev_from_cmd((((&raw mut (cmd))) as *mut wlan_serialization_command));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_cancel_request\0".as_ptr()) as *const u8));
            cmd_status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
        pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (cmd).cmd_type);
        if (!(!(pdev_queue).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_queue is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_cancel_request\0".as_ptr()) as *const u8));
            cmd_status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        cmd_status = wlan_serialization_find_and_cancel_cmd((((&raw mut (cmd))) as *mut wlan_serialization_command), (*(req)).req_type, (*(req)).queue_type);
    } // label: error
    return cmd_status;
    0 as u32
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_remove_cmd(mut cmd_info: *mut wlan_serialization_queued_cmd_info) {
    let mut status: u32 = 0 as u32;
    let mut ser_status: u32 = 0 as u32;
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    if (!(!(cmd_info).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: given request is empty\0".as_ptr()) as *const u8), ((b"wlan_serialization_remove_cmd\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    status = wlan_serialization_validate_cmd((*(cmd_info)).requestor, (*(cmd_info)).cmd_type);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd type %d is not valid\0".as_ptr()) as *const u8), ((b"wlan_serialization_remove_cmd\0".as_ptr()) as *const u8), (*(cmd_info)).cmd_type);
        {
            {
            }
        }
        return;
    }
    (cmd).cmd_type = (*(cmd_info)).cmd_type;
    (cmd).cmd_id = (*(cmd_info)).cmd_id;
    (cmd).source = (*(cmd_info)).requestor;
    (cmd).vdev = (*(cmd_info)).vdev;
    ser_status = wlan_serialization_dequeue_cmd((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u32), (((1 as i32)) as u8));
    if ((ser_status) != ((((1 as i32)) as u32))) {
        if ((ser_status) != ((((3 as i32)) as u32))) {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Can't dequeue requested id %d type %d requestor %d\0".as_ptr()) as *const u8), (cmd).cmd_id, (cmd).cmd_type, (*(cmd_info)).requestor);
        }
    }
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_request(mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut serialization_status: u32 = 0 as u32;
    let mut comp_id: u8 = 0 as u8;
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut info: wlan_serialization_rules_info = core::mem::zeroed::<wlan_serialization_rules_info>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_error: {
        serialization_status = (((6 as i32)) as u32);
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: serialization cmd is null\0".as_ptr()) as *const u8), ((b"wlan_serialization_request\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wlan_serialization_validate_cmd((*(cmd)).source, (*(cmd)).cmd_type);
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        psoc = wlan_serialization_get_psoc_from_cmd(cmd);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc _obj is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_request\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        }
        ser_soc_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(ser_soc_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ser_soc_obj is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_request\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        }
        {
            comp_id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = comp_id; let __nv = (__old).wrapping_add(1); comp_id = __nv; __old }; }
                if !(((((comp_id) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((((((&raw mut (*(ser_soc_obj)).comp_info_cb)) as *mut [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>; 54])).wrapping_offset(((*(cmd)).cmd_type) as isize))) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>)).wrapping_offset((comp_id) as isize))).is_some())) {
                    continue '__kf_loop_1;
                }
                (((*((((((((&raw mut (*(ser_soc_obj)).comp_info_cb)) as *mut [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>; 54])).wrapping_offset(((*(cmd)).cmd_type) as isize))) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_serialization_rules_info, *mut wlan_serialization_command)>)).wrapping_offset((comp_id) as isize))).unwrap_unchecked())((*(cmd)).vdev, (((&raw mut (info))) as *mut wlan_serialization_rules_info), cmd);
                if (!(((*((((&raw mut (*(ser_soc_obj)).apply_rules_cb)) as *mut Option<unsafe extern "C" fn(*mut wlan_serialization_rules_info, u8) -> bool>)).wrapping_offset(((*(cmd)).cmd_type) as isize))).is_some())) {
                    continue '__kf_loop_1;
                }
                if (!((((*((((&raw mut (*(ser_soc_obj)).apply_rules_cb)) as *mut Option<unsafe extern "C" fn(*mut wlan_serialization_rules_info, u8) -> bool>)).wrapping_offset(((*(cmd)).cmd_type) as isize))).unwrap_unchecked())((((&raw mut (info))) as *mut wlan_serialization_rules_info), comp_id))) {
                    return (((2 as i32)) as u32);
                }
            }
        }
        serialization_status = wlan_serialization_enqueue_cmd(cmd, (0 as u32));
    } // label: error
    return serialization_status;
    0 as u32
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_update_timer(mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_error: {
        status = (((16 as i32)) as u32);
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL command\0".as_ptr()) as *const u8), ((b"wlan_serialization_update_timer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_update_timer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_update_timer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wlan_serialization_find_and_update_timer(psoc, cmd);
    } // label: error
    return status;
    0 as u32
}

// source line 469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_vdev_scan_status(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut cmd_in_active: bool = false;
    let mut cmd_in_pending: bool = false;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        cmd_in_active = ((0 as i32)) != 0;
        cmd_in_pending = ((0 as i32)) != 0;
        pdev = wlan_vdev_get_pdev(vdev);
        ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
        status = (((4 as i32)) as u32);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_vdev_scan_status\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_q = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
        cmd_in_active = wlan_serialization_is_cmd_in_vdev_list(vdev, (((&raw mut (*(pdev_q)).active_list)) as *mut qdf_list_s), (0 as u32));
        cmd_in_pending = wlan_serialization_is_cmd_in_vdev_list(vdev, (((&raw mut (*(pdev_q)).pending_list)) as *mut qdf_list_s), (0 as u32));
        status = wlan_serialization_is_cmd_in_active_pending(cmd_in_active, cmd_in_pending);
        wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    } // label: error
    return status;
    0 as u32
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_pdev_scan_status(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut cmd_in_active: bool = false;
    let mut cmd_in_pending: bool = false;
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut status: u32 = 0 as u32;
    pdev_q = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    cmd_in_active = (!(qdf_list_empty((((&raw mut (*(pdev_q)).active_list)) as *mut qdf_list_s))));
    cmd_in_pending = (!(qdf_list_empty((((&raw mut (*(pdev_q)).pending_list)) as *mut qdf_list_s))));
    status = wlan_serialization_is_cmd_in_active_pending(cmd_in_active, cmd_in_pending);
    wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_scan_cmd_using_scan_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut scan_id: u16, mut is_scan_cmd_from_active_queue: u8) -> *mut wlan_serialization_command {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut pcmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_error: {
        '__lbl_release_vdev_ref: {
            cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
            pcmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
            node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_scan_cmd_using_scan_id\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((9 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_scan_cmd_using_scan_id\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_scan_cmd_using_scan_id\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
            if (!(!(ser_pdev_obj).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_scan_cmd_using_scan_id\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            pdev_q = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
            wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
            if (is_scan_cmd_from_active_queue) != 0 {
                queue = (((&raw mut (*(pdev_q)).active_list)) as *mut qdf_list_s);
            } else {
                queue = (((&raw mut (*(pdev_q)).pending_list)) as *mut qdf_list_s);
            }
            (cmd).cmd_type = (0 as u32);
            (cmd).cmd_id = ((scan_id) as u32);
            (cmd).vdev = vdev;
            node = wlan_serialization_find_cmd(queue, (((3 as i32)) as u32), (((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), vdev, (0 as u32));
            if !(node).is_null() {
                cmd_list = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
                pcmd = (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command);
            }
            wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
        } // label: release_vdev_ref
        wlan_objmgr_vdev_release_ref(vdev, (((9 as i32)) as u32));
    } // label: error
    return pcmd;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command)
}

// source line 601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_active_cmd(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut cmd_type: u32) -> *mut core::ffi::c_void {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut umac_cmd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_error: {
        '__lbl_release_vdev_ref: {
            cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
            umac_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_active_cmd\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((9 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_active_cmd\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_active_cmd\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
            if (!(!(ser_pdev_obj).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_active_cmd\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            pdev_q = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, cmd_type);
            wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
            queue = (((&raw mut (*(pdev_q)).active_list)) as *mut qdf_list_s);
            node = wlan_serialization_find_cmd(queue, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), cmd_type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), vdev, (0 as u32));
            if !(node).is_null() {
                cmd_list = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
                umac_cmd = ((*(cmd_list)).cmd).umac_cmd;
            }
            wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
        } // label: release_vdev_ref
        wlan_objmgr_vdev_release_ref(vdev, (((9 as i32)) as u32));
    } // label: error
    return umac_cmd;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_vdev_active_cmd_type(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut cmd_type: u32 = 0 as u32;
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_error: {
        cmd_type = (((32 as i32)) as u32);
        cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
        ser_pdev_obj = wlan_serialization_get_pdev_obj(wlan_vdev_get_pdev(vdev));
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_vdev_active_cmd_type\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, cmd_type);
        ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
        if (!(!(ser_vdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_vdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_vdev_active_cmd_type\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        vdev_queue = wlan_serialization_get_vdev_queue_obj(ser_vdev_obj, (((1 as i32)) as u32));
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        if ((wlan_serialization_peek_front((((&raw mut (*(vdev_queue)).active_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32))) {
            cmd_list = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
            cmd_type = ((*(cmd_list)).cmd).cmd_type;
        }
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    } // label: error
    return cmd_type;
    0 as u32
}

// source line 713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_is_vdev_queue_enabled(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
    if (!(!(ser_vdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_vdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_is_vdev_queue_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev_queue = wlan_serialization_get_vdev_queue_obj(ser_vdev_obj, (((1 as i32)) as u32));
    if (*(vdev_queue)).queue_disable {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_get_cmd_activation_status(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = (((16 as i32)) as u32);
    ser_pdev_obj = wlan_serialization_get_pdev_obj(wlan_vdev_get_pdev(vdev));
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_get_cmd_activation_status\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (((1 as i32)) as u32));
    ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
    if (!(!(ser_vdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_vdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_get_cmd_activation_status\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_queue = wlan_serialization_get_vdev_queue_obj(ser_vdev_obj, (((1 as i32)) as u32));
    wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    if ((wlan_serialization_peek_front((((&raw mut (*(vdev_queue)).active_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32))) {
        cmd_list = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        if (qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64))) != 0 {
            status = (0 as u32);
        }
    }
    wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_validate_umac_cmd(mut vdev: *mut wlan_objmgr_vdev, mut cmd_type: u32, mut umac_cmd_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32>) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut umac_cmd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut status: u32 = (((4 as i32)) as u32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_ser_validate_umac_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_ser_validate_umac_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_validate_umac_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_q = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, cmd_type);
    wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    queue = (((&raw mut (*(pdev_q)).active_list)) as *mut qdf_list_s);
    node = wlan_serialization_find_cmd(queue, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), cmd_type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), vdev, (0 as u32));
    if !(node).is_null() {
        cmd_list = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        umac_cmd = ((*(cmd_list)).cmd).umac_cmd;
        status = ((umac_cmd_cb).unwrap_unchecked())(umac_cmd);
    }
    wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_purge_all_pdev_cmd(mut pdev: *mut wlan_objmgr_pdev) {
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_pdev_cmd\0".as_ptr()) as *const u8));
        return;
    }
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_pdev_cmd\0".as_ptr()) as *const u8));
        return;
    }
    wlan_ser_cancel_scan_cmd(ser_pdev_obj, pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (0 as u8));
    wlan_ser_cancel_scan_cmd(ser_pdev_obj, pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (((1 as i32)) as u8));
    wlan_ser_cancel_non_scan_cmd(ser_pdev_obj, pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (((1 as i32)) as u32), (0 as u8), (0 as u32));
    wlan_ser_cancel_non_scan_cmd(ser_pdev_obj, pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (((1 as i32)) as u32), (((1 as i32)) as u8), (0 as u32));
}

// source line 863
#[inline(always)]
unsafe extern "C" fn wlan_ser_purge_pdev_cmd_cb(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((object) as *mut wlan_objmgr_pdev);
    wlan_serialization_purge_all_pdev_cmd(pdev);
}

// source line 872
#[inline(always)]
unsafe extern "C" fn wlan_get_scan_status_from_serialization_status(mut status: u32) -> u32 {
    let mut scan_status: u32 = 0 as u32;
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            scan_status = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            scan_status = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            scan_status = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            scan_status = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid serialization status %d\0".as_ptr()) as *const u8), ((b"wlan_get_scan_status_from_serialization_status\0".as_ptr()) as *const u8), status);
            {
                {
                }
            }
            scan_status = (0 as u32);
            break '__kf_sw_1;
        },
    }
    return scan_status;
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_purge_all_cmd(mut psoc: *mut wlan_objmgr_psoc) {
    wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(wlan_ser_purge_pdev_cmd_cb), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (((9 as i32)) as u32));
}

// source line 908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_purge_all_pending_cmd_by_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_pending_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_pending_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((9 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_pending_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    wlan_ser_cancel_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (0 as u8));
    wlan_ser_cancel_non_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (((1 as i32)) as u32), (0 as u8), (0 as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((9 as i32)) as u32));
}

// source line 942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_purge_all_cmd_by_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((9 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    wlan_ser_cancel_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (0 as u8));
    wlan_ser_cancel_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (((1 as i32)) as u8));
    wlan_ser_cancel_non_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (((1 as i32)) as u32), (0 as u8), (0 as u32));
    wlan_ser_cancel_non_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (((1 as i32)) as u32), (((1 as i32)) as u8), (0 as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((9 as i32)) as u32));
}

// source line 980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_purge_all_scan_cmd_by_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_scan_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_scan_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((9 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_purge_all_scan_cmd_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    wlan_ser_cancel_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (0 as u8));
    wlan_ser_cancel_scan_cmd(ser_pdev_obj, pdev, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (((1 as i32)) as u8));
    wlan_objmgr_vdev_release_ref(vdev, (((9 as i32)) as u32));
}

// source line 1013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_vdev_queue_disable(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid PDEV object\0".as_ptr()) as *const u8), ((b"wlan_ser_vdev_queue_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_vdev_queue_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
    if (!(!(ser_vdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_vdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_vdev_queue_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_q = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    vdev_queue = wlan_serialization_get_vdev_queue_obj(ser_vdev_obj, (((1 as i32)) as u32));
    if (!(!(vdev_queue).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev_queue object\0".as_ptr()) as *const u8), ((b"wlan_ser_vdev_queue_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    (*(vdev_queue)).queue_disable = ((1 as i32)) != 0;
    wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((76 as i32)) as u32), ((b"Disabling the serialization for vdev:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    return (0 as u32);
}

// source line 1058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_vdev_status(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"wlan_get_vdev_status\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"wlan_get_vdev_status\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = wlan_serialization_vdev_scan_status(vdev);
    return wlan_get_scan_status_from_serialization_status(status);
}

// source line 1078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_pdev_status(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"wlan_get_pdev_status\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = wlan_serialization_pdev_scan_status(pdev);
    return wlan_get_scan_status_from_serialization_status(status);
}

