// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_queue
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_queue.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_pdev_queue_obj(mut pdev_obj: *mut wlan_ser_pdev_obj, mut cmd_type: u32) -> *mut wlan_serialization_pdev_queue {
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    if ((cmd_type) < ((((1 as i32)) as u32))) {
        pdev_queue = (((((((&raw mut (*(pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    } else {
        pdev_queue = (((((((&raw mut (*(pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    }
    return pdev_queue;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_vdev_queue_obj(mut vdev_obj: *mut wlan_ser_vdev_obj, mut cmd_type: u32) -> *mut wlan_serialization_vdev_queue {
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    vdev_queue = (((((((&raw mut (*(vdev_obj)).vdev_q)) as *mut wlan_serialization_vdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_vdev_queue);
    return vdev_queue;
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_list_from_pdev_queue(mut pdev_obj: *mut wlan_ser_pdev_obj, mut cmd_type: u32, mut is_active_cmd: u8) -> *mut qdf_list_s {
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    pdev_queue = wlan_serialization_get_pdev_queue_obj(pdev_obj, cmd_type);
    if (is_active_cmd) != 0 {
        queue = (((&raw mut (*(pdev_queue)).active_list)) as *mut qdf_list_s);
    } else {
        queue = (((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s);
    }
    return queue;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_list_from_vdev_queue(mut vdev_obj: *mut wlan_ser_vdev_obj, mut cmd_type: u32, mut is_active_cmd: u8) -> *mut qdf_list_s {
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    vdev_queue = wlan_serialization_get_vdev_queue_obj(vdev_obj, cmd_type);
    if (is_active_cmd) != 0 {
        queue = (((&raw mut (*(vdev_queue)).active_list)) as *mut qdf_list_s);
    } else {
        queue = (((&raw mut (*(vdev_queue)).pending_list)) as *mut qdf_list_s);
    }
    return queue;
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_add_cmd_to_pdev_queue(mut pdev_obj: *mut wlan_ser_pdev_obj, mut cmd_list: *mut wlan_serialization_command_list, mut for_active_queue: u8) -> u32 {
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = (((6 as i32)) as u32);
        if (!(!(pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid serialization pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_add_cmd_to_pdev_queue\0".as_ptr()) as *const u8));
            status = (((6 as i32)) as u32);
            break '__lbl_error;
        }
        queue = wlan_serialization_get_list_from_pdev_queue(pdev_obj, ((*(cmd_list)).cmd).cmd_type, for_active_queue);
        status = wlan_serialization_add_cmd_to_queue(queue, cmd_list, pdev_obj, for_active_queue, (0 as u32));
    } // label: error
    return status;
    0 as u32
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_add_cmd_to_vdev_queue(mut pdev_obj: *mut wlan_ser_pdev_obj, mut cmd_list: *mut wlan_serialization_command_list, mut for_active_queue: u8) -> u32 {
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    let mut vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut vdev_queue_obj: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    cmd = (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command);
    vdev_obj = wlan_serialization_get_vdev_obj(wlan_serialization_get_vdev_from_cmd(cmd));
    vdev_queue_obj = wlan_serialization_get_vdev_queue_obj(vdev_obj, (*(cmd)).cmd_type);
    queue = wlan_serialization_get_list_from_vdev_queue(vdev_obj, (*(cmd)).cmd_type, for_active_queue);
    status = wlan_serialization_add_cmd_to_queue(queue, cmd_list, pdev_obj, for_active_queue, (((1 as i32)) as u32));
    if (wlan_serialization_command::__bf_get_queue_disable(((cmd) as *const wlan_serialization_command))) != 0 {
        (*(vdev_queue_obj)).queue_disable = ((1 as i32)) != 0;
    }
    return status;
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_remove_cmd_from_pdev_queue(mut pdev_obj: *mut wlan_ser_pdev_obj, mut pcmd_list: *mut *mut wlan_serialization_command_list, mut cmd: *mut wlan_serialization_command, mut is_active_queue: u8) -> u32 {
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_remove_cmd_from_pdev_queue\0".as_ptr()) as *const u8));
        return status;
    }
    queue = wlan_serialization_get_list_from_pdev_queue(pdev_obj, (*(cmd)).cmd_type, is_active_queue);
    status = wlan_serialization_remove_cmd_from_queue(queue, cmd, pcmd_list, pdev_obj, (0 as u32));
    return status;
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_remove_cmd_from_vdev_queue(mut pdev_obj: *mut wlan_ser_pdev_obj, mut pcmd_list: *mut *mut wlan_serialization_command_list, mut cmd: *mut wlan_serialization_command, mut is_active_queue: u8) -> u32 {
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut vdev_obj: *mut wlan_ser_vdev_obj = wlan_serialization_get_vdev_obj(wlan_serialization_get_vdev_from_cmd(cmd));
    queue = wlan_serialization_get_list_from_vdev_queue(vdev_obj, (*(cmd)).cmd_type, is_active_queue);
    status = wlan_serialization_remove_cmd_from_queue(queue, cmd, pcmd_list, pdev_obj, (((1 as i32)) as u32));
    return status;
}

