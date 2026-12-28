// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_utils
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_update_cmd_history(mut pdev_queue: *mut wlan_serialization_pdev_queue, mut cmd: *mut wlan_serialization_command, mut ser_reason: u32, mut add_remove: bool, mut active_queue: bool) {
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_pdev_from_cmd(mut cmd: *mut wlan_serialization_command) -> *mut wlan_objmgr_pdev {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pdev_from_cmd\0".as_ptr()) as *const u8));
        return pdev;
    }
    if (!(!((*(cmd)).vdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd->vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pdev_from_cmd\0".as_ptr()) as *const u8));
        return pdev;
    }
    pdev = wlan_vdev_get_pdev((*(cmd)).vdev);
    return pdev;
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_psoc_from_cmd(mut cmd: *mut wlan_serialization_command) -> *mut wlan_objmgr_psoc {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_psoc_from_cmd\0".as_ptr()) as *const u8));
        return psoc;
    }
    if (!(!((*(cmd)).vdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd->vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_psoc_from_cmd\0".as_ptr()) as *const u8));
        return psoc;
    }
    psoc = wlan_vdev_get_psoc((*(cmd)).vdev);
    return psoc;
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_vdev_from_cmd(mut cmd: *mut wlan_serialization_command) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_error: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_vdev_from_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        vdev = (*(cmd)).vdev;
    } // label: error
    return vdev;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev)
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_cmd_from_queue(mut queue: *mut qdf_list_s, mut nnode: *mut *mut list_head) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_error: {
        status = (((16 as i32)) as u32);
        if (!(!(queue).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input parameters are invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_cmd_from_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pnode = (*(nnode));
        if (!(!(pnode).is_null())) {
            status = wlan_serialization_peek_front(queue, nnode);
        } else {
            status = wlan_serialization_peek_next(queue, pnode, nnode);
        }
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get next node from queue\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_cmd_from_queue\0".as_ptr()) as *const u8));
        }
    } // label: error
    return status;
    0 as u32
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_timer_destroy(mut ser_timer: *mut wlan_serialization_timer) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_error: {
        qdf_status = (0 as u32);
        if (((!(!(ser_timer).is_null()))) || ((!(!((*(ser_timer)).cmd).is_null())))) {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Invalid ser_timer\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        qdf_timer_sync_cancel((((&raw mut (*(ser_timer)).timer)) as *mut __qdf_timer_t));
        (*(ser_timer)).cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    } // label: error
    return qdf_status;
    0 as u32
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_stop_timer(mut ser_timer: *mut wlan_serialization_timer) -> u32 {
    wlan_serialization_timer_destroy(ser_timer);
    return (0 as u32);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_cleanup_vdev_timers(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc_ser_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut ser_timer: *mut wlan_serialization_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_timer);
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_error: {
        status = (0 as u32);
        i = (0 as u32);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            {
                {
                }
            }
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"wlan_serialization_cleanup_vdev_timers\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            {
                {
                }
            }
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_serialization_cleanup_vdev_timers\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        psoc_ser_obj = wlan_serialization_get_psoc_obj(psoc);
        if (!(!(psoc_ser_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc_ser_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_cleanup_vdev_timers\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((((*(psoc_ser_obj)).max_active_cmds) as u32)) > (i))) { break '__kf_loop_1; }
                ser_timer = (((((*(psoc_ser_obj)).timers).wrapping_offset((i) as isize))) as *mut wlan_serialization_timer);
                if (!(!((*(ser_timer)).cmd).is_null())) {
                    continue '__kf_loop_1;
                }
                if (((*((*(ser_timer)).cmd)).vdev) != (vdev)) {
                    continue '__kf_loop_1;
                }
                __qdf_trace_noop((((76 as i32)) as u32), ((b"Stopping the timer for vdev id[%d]\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                status = wlan_serialization_stop_timer(ser_timer);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: some error in stopping timer\0".as_ptr()) as *const u8), ((b"wlan_serialization_cleanup_vdev_timers\0".as_ptr()) as *const u8));
                }
            }
        }
        wlan_serialization_release_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
    } // label: error
    return status;
    0 as u32
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_cleanup_all_timers(mut psoc_ser_obj: *mut wlan_ser_psoc_obj) -> u32 {
    let mut ser_timer: *mut wlan_serialization_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_timer);
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_error: {
        status = (0 as u32);
        i = (0 as u32);
        if (!(!(psoc_ser_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc_ser_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_cleanup_all_timers\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((((*(psoc_ser_obj)).max_active_cmds) as u32)) > (i))) { break '__kf_loop_1; }
                ser_timer = (((((*(psoc_ser_obj)).timers).wrapping_offset((i) as isize))) as *mut wlan_serialization_timer);
                if (!(!((*(ser_timer)).cmd).is_null())) {
                    continue '__kf_loop_1;
                }
                status = wlan_serialization_stop_timer(ser_timer);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: some error in stopping timer\0".as_ptr()) as *const u8), ((b"wlan_serialization_cleanup_all_timers\0".as_ptr()) as *const u8));
                }
            }
        }
        wlan_serialization_release_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
    } // label: error
    return status;
    0 as u32
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_validate_cmdtype(mut cmd_type: u32) -> u32 {
    if ((((cmd_type) < ((0 as u32)))) || (((cmd_type) >= ((((32 as i32)) as u32))))) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cmd %d passed\0".as_ptr()) as *const u8), ((b"wlan_serialization_validate_cmdtype\0".as_ptr()) as *const u8), cmd_type);
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_validate_cmd(mut comp_id: u32, mut cmd_type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = (((4 as i32)) as u32);
        if ((((((((cmd_type) < ((0 as u32)))) || (((comp_id) < ((0 as u32)))))) || (((cmd_type) >= ((((32 as i32)) as u32)))))) || (((comp_id) >= ((((54 as i32)) as u32))))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cmd or comp passed comp %d type %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_validate_cmd\0".as_ptr()) as *const u8), comp_id, cmd_type);
            break '__lbl_error;
        }
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_validate_cmd_list(mut cmd_list: *mut wlan_serialization_command_list) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        status = (((4 as i32)) as u32);
        if (!((((*(cmd_list)).cmd).cmd_cb).is_some())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no cmd_cb for cmd type:%d, id: %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_validate_cmd_list\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
            {
                {
                }
            }
            break '__lbl_error;
        }
        if (!(!(((*(cmd_list)).cmd).vdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd.vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_validate_cmd_list\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 291
unsafe extern "C" fn wlan_serialization_release_pdev_list_cmds(mut pdev_queue: *mut wlan_serialization_pdev_queue) {
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__kf_loop_1: while (!(wlan_serialization_list_empty((((&raw mut (*(pdev_queue)).active_list)) as *mut qdf_list_s)))) {
        wlan_serialization_remove_front((((&raw mut (*(pdev_queue)).active_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        wlan_serialization_insert_back((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), node);
    }
    '__kf_loop_2: while (!(wlan_serialization_list_empty((((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s)))) {
        wlan_serialization_remove_front((((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        wlan_serialization_insert_back((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), node);
    }
}

// source line 312
unsafe extern "C" fn wlan_serialization_release_vdev_list_cmds(mut list: *mut qdf_list_s) {
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__kf_loop_1: while (!(wlan_serialization_list_empty(list))) {
        wlan_serialization_remove_front(list, (((&raw mut (node))) as *mut *mut list_head));
    }
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_destroy_pdev_list(mut pdev_queue: *mut wlan_serialization_pdev_queue) {
    wlan_serialization_release_pdev_list_cmds(pdev_queue);
    qdf_list_destroy((((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s));
    qdf_list_destroy((((&raw mut (*(pdev_queue)).active_list)) as *mut qdf_list_s));
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_destroy_vdev_list(mut list: *mut qdf_list_s) {
    wlan_serialization_release_vdev_list_cmds(list);
    qdf_list_destroy(list);
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_psoc_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_ser_psoc_obj {
    let mut ser_soc_obj: *mut wlan_ser_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((2 as i32)) as u32))) as *mut wlan_ser_psoc_obj);
    return ser_soc_obj;
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_pdev_obj(mut pdev: *mut wlan_objmgr_pdev) -> *mut wlan_ser_pdev_obj {
    let mut obj: *mut wlan_ser_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((2 as i32)) as u32))) as *mut wlan_ser_pdev_obj);
    return obj;
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_vdev_obj(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_ser_vdev_obj {
    let mut obj: *mut wlan_ser_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((2 as i32)) as u32))) as *mut wlan_ser_vdev_obj);
    return obj;
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_cmd_in_vdev_list(mut vdev: *mut wlan_objmgr_vdev, mut queue: *mut qdf_list_s, mut node_type: u32) -> bool {
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cmd_found: bool = ((0 as i32)) != 0;
    node = wlan_serialization_find_cmd(queue, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), vdev, node_type);
    if !(node).is_null() {
        cmd_found = ((1 as i32)) != 0;
    }
    return cmd_found;
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_cmd_in_pdev_list(mut pdev: *mut wlan_objmgr_pdev, mut queue: *mut qdf_list_s) -> bool {
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cmd_found: bool = ((0 as i32)) != 0;
    node = wlan_serialization_find_cmd(queue, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (0 as u32), pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (0 as u32));
    if !(node).is_null() {
        cmd_found = ((1 as i32)) != 0;
    }
    return cmd_found;
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_cmd_in_active_pending(mut cmd_in_active: bool, mut cmd_in_pending: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    if (((((cmd_in_active) as i32)) != 0) && ((((cmd_in_pending) as i32)) != 0)) {
        status = (((2 as i32)) as u32);
    } else {
        if cmd_in_active {
            status = (((1 as i32)) as u32);
        } else {
            if cmd_in_pending {
                status = (0 as u32);
            } else {
                status = (((4 as i32)) as u32);
            }
        }
    }
    return status;
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_cmd_present_in_given_queue(mut queue: *mut qdf_list_s, mut cmd: *mut wlan_serialization_command, mut node_type: u32) -> bool {
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut found: bool = ((0 as i32)) != 0;
    node = wlan_serialization_find_cmd(queue, (((3 as i32)) as u32), cmd, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (*(cmd)).vdev, node_type);
    if !(node).is_null() {
        found = ((1 as i32)) != 0;
    }
    return found;
}

// source line 447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_remove_cmd_from_queue(mut queue: *mut qdf_list_s, mut cmd: *mut wlan_serialization_command, mut pcmd_list: *mut *mut wlan_serialization_command_list, mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut node_type: u32) -> u32 {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        status = (((16 as i32)) as u32);
        if (!(!(cmd).is_null())) {
            break '__lbl_error;
        }
        if (((!(!(queue).is_null()))) || ((((wlan_serialization_list_empty(queue)) as i32)) != 0)) {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Empty queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        node = wlan_serialization_find_cmd(queue, (((3 as i32)) as u32), cmd, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (*(cmd)).vdev, node_type);
        if (!(!(node).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: fail to find node %d for removal\0".as_ptr()) as *const u8), ((b"wlan_serialization_remove_cmd_from_queue\0".as_ptr()) as *const u8), node_type);
            break '__lbl_error;
        }
        if ((node_type) == ((0 as u32))) {
            cmd_list = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        } else {
            cmd_list = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        }
        if (qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64))) != 0 {
            qdf_atomic_set_bit((4 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
            status = (((24 as i32)) as u32);
            break '__lbl_error;
        }
        status = wlan_serialization_remove_node(queue, node);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to add to free pool type %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_remove_cmd_from_queue\0".as_ptr()) as *const u8), (*(cmd)).cmd_type);
        }
        (*(pcmd_list)) = cmd_list;
    } // label: error
    return status;
    0 as u32
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_add_cmd_to_queue(mut queue: *mut qdf_list_s, mut cmd_list: *mut wlan_serialization_command_list, mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut is_cmd_for_active_queue: u8, mut node_type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_error: {
        status = (((6 as i32)) as u32);
        if (((((!(!(cmd_list).is_null()))) || ((!(!(queue).is_null()))))) || ((!(!(ser_pdev_obj).is_null())))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Input arguments are not valid\0".as_ptr()) as *const u8), ((b"wlan_serialization_add_cmd_to_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if ((node_type) == ((0 as u32))) {
            node = (((&raw mut (*(cmd_list)).pdev_node)) as *mut list_head);
        } else {
            node = (((&raw mut (*(cmd_list)).vdev_node)) as *mut list_head);
        }
        if ((qdf_list_size(queue)) == (qdf_list_max_size(queue))) {
            status = (((3 as i32)) as u32);
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Queue size reached max %d, fail to add type %d id %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_add_cmd_to_queue\0".as_ptr()) as *const u8), qdf_list_max_size(queue), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
            break '__lbl_error;
        }
        if (wlan_serialization_command::__bf_get_is_high_priority((((&raw mut (*(cmd_list)).cmd)) as *const wlan_serialization_command))) != 0 {
            qdf_status = wlan_serialization_insert_front(queue, node);
        } else {
            qdf_status = wlan_serialization_insert_back(queue, node);
        }
        if (((0 as u32)) != (qdf_status)) {
            break '__lbl_error;
        }
        if (is_cmd_for_active_queue) != 0 {
            status = (((1 as i32)) as u32);
        } else {
            status = (0 as u32);
        }
    } // label: error
    return status;
    0 as u32
}

// source line 552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_list_empty(mut queue: *mut qdf_list_s) -> bool {
    let mut is_empty: bool = false;
    if qdf_list_empty(queue) {
        is_empty = ((1 as i32)) != 0;
    } else {
        is_empty = ((0 as i32)) != 0;
    }
    return is_empty;
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_list_size(mut queue: *mut qdf_list_s) -> u32 {
    let mut size: u32 = qdf_list_size(queue);
    return size;
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_remove_front(mut list: *mut qdf_list_s, mut node: *mut *mut list_head) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        if wlan_serialization_list_empty(list) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The list is empty\0".as_ptr()) as *const u8), ((b"wlan_serialization_remove_front\0".as_ptr()) as *const u8));
            status = (((13 as i32)) as u32);
            break '__lbl_error;
        }
        status = qdf_list_remove_front(list, node);
    } // label: error
    return status;
    0 as u32
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_remove_node(mut list: *mut qdf_list_s, mut node: *mut list_head) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        if wlan_serialization_list_empty(list) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The list is empty\0".as_ptr()) as *const u8), ((b"wlan_serialization_remove_node\0".as_ptr()) as *const u8));
            status = (((13 as i32)) as u32);
            break '__lbl_error;
        }
        status = qdf_list_remove_node(list, node);
    } // label: error
    return status;
    0 as u32
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_insert_front(mut list: *mut qdf_list_s, mut node: *mut list_head) -> u32 {
    let mut status: u32 = qdf_list_insert_front(list, node);
    return status;
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_insert_back(mut list: *mut qdf_list_s, mut node: *mut list_head) -> u32 {
    let mut status: u32 = qdf_list_insert_back(list, node);
    return status;
}

// source line 625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_peek_front(mut list: *mut qdf_list_s, mut node: *mut *mut list_head) -> u32 {
    let mut status: u32 = qdf_list_peek_front(list, node);
    return status;
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_peek_next(mut list: *mut qdf_list_s, mut node1: *mut list_head, mut node2: *mut *mut list_head) -> u32 {
    let mut status: u32 = qdf_list_peek_next(list, node1, node2);
    return status;
}

// source line 647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_match_cmd_type(mut nnode: *mut list_head, mut cmd_type: u32, mut node_type: u32) -> bool {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut match_found: bool = ((1 as i32)) != 0;
    if ((node_type) == ((0 as u32))) {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    } else {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    }
    if ((((*(cmd_list)).cmd).cmd_type) != (cmd_type)) {
        match_found = ((0 as i32)) != 0;
    }
    return match_found;
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_match_cmd_id_type(mut nnode: *mut list_head, mut cmd: *mut wlan_serialization_command, mut node_type: u32) -> bool {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut match_found: bool = false;
    '__lbl_error: {
        cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
        match_found = ((1 as i32)) != 0;
        if (!(!(cmd).is_null())) {
            match_found = ((0 as i32)) != 0;
            break '__lbl_error;
        }
        if ((node_type) == ((0 as u32))) {
            cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        } else {
            cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        }
        if ((((((*(cmd_list)).cmd).cmd_id) != ((*(cmd)).cmd_id))) || (((((*(cmd_list)).cmd).cmd_type) != ((*(cmd)).cmd_type)))) {
            match_found = ((0 as i32)) != 0;
        }
    } // label: error
    return match_found;
    false
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_match_cmd_vdev(mut nnode: *mut list_head, mut vdev: *mut wlan_objmgr_vdev, mut node_type: u32) -> bool {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut match_found: bool = ((0 as i32)) != 0;
    if ((node_type) == ((0 as u32))) {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    } else {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    }
    if ((((*(cmd_list)).cmd).vdev) == (vdev)) {
        match_found = ((1 as i32)) != 0;
    }
    if (!(match_found)) {
        __qdf_trace_noop((((76 as i32)) as u32), ((b"matching cmd not found for (vdev:%pK)\0".as_ptr()) as *const u8), vdev);
    }
    return match_found;
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_match_cmd_pdev(mut nnode: *mut list_head, mut pdev: *mut wlan_objmgr_pdev, mut node_type: u32) -> bool {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut match_found: bool = ((0 as i32)) != 0;
    let mut node_pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if ((node_type) == ((0 as u32))) {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    } else {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    }
    node_pdev = wlan_vdev_get_pdev(((*(cmd_list)).cmd).vdev);
    if ((node_pdev) == (pdev)) {
        match_found = ((1 as i32)) != 0;
    }
    return match_found;
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_match_cmd_blocking(mut nnode: *mut list_head, mut node_type: u32) -> bool {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut match_found: bool = ((0 as i32)) != 0;
    if ((node_type) == ((0 as u32))) {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    } else {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    }
    if (wlan_serialization_command::__bf_get_is_blocking((((&raw mut (*(cmd_list)).cmd)) as *const wlan_serialization_command))) != 0 {
        match_found = ((1 as i32)) != 0;
    }
    return match_found;
}

// source line 782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_find_cmd(mut queue: *mut qdf_list_s, mut match_type: u32, mut cmd: *mut wlan_serialization_command, mut cmd_type: u32, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut node_type: u32) -> *mut list_head {
    let mut cmd_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut queuelen: u32 = 0 as u32;
    let mut nnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut node_found: bool = false;
    '__lbl_error: {
        cmd_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        nnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        node_found = ((0 as i32)) != 0;
        queuelen = wlan_serialization_list_size(queue);
        if (!((queuelen) != 0)) {
            break '__lbl_error;
        }
        '__kf_loop_1: while ({ let __old = queuelen; let __nv = (__old).wrapping_sub(1); queuelen = __nv; __old }) != 0 {
            status = wlan_serialization_get_cmd_from_queue(queue, (((&raw mut (nnode))) as *mut *mut list_head));
            if ((status) != ((0 as u32))) {
                break '__kf_loop_1;
            }
            match ((match_type) as i128) {
                1 => '__kf_sw_2: {
                    if wlan_serialization_match_cmd_pdev(nnode, pdev, (0 as u32)) {
                        node_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                0 => '__kf_sw_2: {
                    if wlan_serialization_match_cmd_vdev(nnode, vdev, node_type) {
                        node_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    if (((((wlan_serialization_match_cmd_type(nnode, cmd_type, node_type)) as i32)) != 0) && ((((wlan_serialization_match_cmd_vdev(nnode, vdev, node_type)) as i32)) != 0)) {
                        node_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    if (((((wlan_serialization_match_cmd_id_type(nnode, cmd, node_type)) as i32)) != 0) && ((((wlan_serialization_match_cmd_vdev(nnode, vdev, node_type)) as i32)) != 0)) {
                        node_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            if node_found {
                cmd_node = nnode;
                break '__kf_loop_1;
            }
        }
    } // label: error
    return cmd_node;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head)
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_acquire_lock(mut lock: *mut qdf_spinlock) -> u32 {
    qdf_spin_lock_bh(lock, ((b"wlan_serialization_acquire_lock\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_release_lock(mut lock: *mut qdf_spinlock) -> u32 {
    qdf_spin_unlock_bh(lock);
    return (0 as u32);
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_create_lock(mut lock: *mut qdf_spinlock) -> u32 {
    qdf_spinlock_create(lock, ((b"wlan_serialization_create_lock\0".as_ptr()) as *const u8), (863 as i32));
    return (0 as u32);
}

// source line 869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_destroy_lock(mut lock: *mut qdf_spinlock) -> u32 {
    qdf_spinlock_destroy(lock);
    return (0 as u32);
}

// source line 876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_any_vdev_cmd_active(mut pdev_queue: *mut wlan_serialization_pdev_queue) -> bool {
    let mut vdev_bitmap_size: u32 = (((64 as u64)) as u32);
    return (!(__qdf_bitmap_empty((((&raw mut (*(pdev_queue)).vdev_active_cmd_bitmap)) as *mut u64), ((vdev_bitmap_size) as u64))));
}

