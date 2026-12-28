// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_internal
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_internal.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_cmd_present_queue(mut cmd: *mut wlan_serialization_command, mut is_active_queue: u8) -> bool {
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: bool = false;
    let mut node_type: u32 = 0 as u32;
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut cmd_type: u32 = 0 as u32;
    '__lbl_error: {
        status = ((0 as i32)) != 0;
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        cmd_type = (*(cmd)).cmd_type;
        ser_pdev_obj = wlan_serialization_get_pdev_obj(wlan_serialization_get_pdev_from_cmd(cmd));
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser vdev obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_vdev_obj = wlan_serialization_get_vdev_obj(wlan_serialization_get_vdev_from_cmd(cmd));
        if (!(!(ser_vdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser pdev obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_cmd_present_queue\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if ((cmd_type) < ((((1 as i32)) as u32))) {
            queue = wlan_serialization_get_list_from_pdev_queue(ser_pdev_obj, cmd_type, is_active_queue);
            node_type = (0 as u32);
        } else {
            queue = wlan_serialization_get_list_from_vdev_queue(ser_vdev_obj, cmd_type, is_active_queue);
            node_type = (((1 as i32)) as u32);
        }
        status = wlan_serialization_is_cmd_present_in_given_queue(queue, cmd, node_type);
    } // label: error
    return status;
    false
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_enqueue_cmd(mut cmd: *mut wlan_serialization_command, mut ser_reason: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut nnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut active_queue: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_error: {
        status = (((6 as i32)) as u32);
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL command\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if (!(((*(cmd)).cmd_cb).is_some())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no cmd_cb for cmd type:%d, id: %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, (*(cmd)).cmd_id);
            break '__lbl_error;
        }
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        vdev_id = wlan_vdev_get_id((*(cmd)).vdev);
        ser_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((2 as i32)) as u32))) as *mut wlan_ser_pdev_obj);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (*(cmd)).cmd_type);
        if (!(!(pdev_queue).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_queue is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (((((*(cmd)).cmd_type) > ((0 as u32)))) && (((ser_reason) == ((0 as u32))))) {
            ser_vdev_obj = wlan_serialization_get_vdev_obj(wlan_serialization_get_vdev_from_cmd(cmd));
            if (!(!(ser_vdev_obj).is_null())) {
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                break '__lbl_error;
            }
            vdev_queue = wlan_serialization_get_vdev_queue_obj(ser_vdev_obj, (*(cmd)).cmd_type);
            if (!(!(vdev_queue).is_null())) {
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                break '__lbl_error;
            }
            if (*(vdev_queue)).queue_disable {
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d queue is disabled, reject cmd id %d type %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cmd)).cmd_id, (*(cmd)).cmd_type);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
        }
        active_queue = wlan_serialization_is_active_cmd_allowed(cmd);
        if wlan_serialization_is_cmd_present_queue(cmd, ((active_queue) as u8)) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: duplicate command, reject cmd id %d type %d vdev %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8), (*(cmd)).cmd_id, (*(cmd)).cmd_type, ((vdev_id) as i32));
            break '__lbl_error;
        }
        if ((wlan_serialization_remove_front((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (nnode))) as *mut *mut list_head))) != ((0 as u32))) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get cmd buffer from global pool cmd id %d type %d vdev %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8), (*(cmd)).cmd_id, (*(cmd)).cmd_type, ((vdev_id) as i32));
            status = (((3 as i32)) as u32);
            break '__lbl_error;
        }
        __qdf_trace_noop((((76 as i32)) as u32), ((b"Type %d id %d vdev %d high_priority %d blocking %d timeout %d allowed %d\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, (*(cmd)).cmd_id, ((vdev_id) as i32), ((wlan_serialization_command::__bf_get_is_high_priority(((cmd) as *const wlan_serialization_command))) as i32), ((wlan_serialization_command::__bf_get_is_blocking(((cmd) as *const wlan_serialization_command))) as i32), (*(cmd)).cmd_timeout_duration, ((active_queue) as i32));
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        qdf_mem_copy((((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), (((48u64)) as u32));
        if (((*(cmd)).cmd_type) < ((((1 as i32)) as u32))) {
            status = wlan_ser_add_scan_cmd(ser_pdev_obj, cmd_list, ((active_queue) as u8));
        } else {
            status = wlan_ser_add_non_scan_cmd(ser_pdev_obj, cmd_list, ((active_queue) as u8));
        }
        if ((((status) != ((0 as u32)))) && (((status) != ((((1 as i32)) as u32))))) {
            qdf_mem_zero((((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((48u64)) as u32));
            (*(cmd_list)).cmd_in_use = (0 as u64);
            wlan_serialization_insert_back((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (*(cmd_list)).pdev_node)) as *mut list_head));
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add cmd id %d type %d to active/pending queue\0".as_ptr()) as *const u8), ((b"wlan_serialization_enqueue_cmd\0".as_ptr()) as *const u8), (*(cmd)).cmd_id, (*(cmd)).cmd_type);
            break '__lbl_error;
        }
        if (((((1 as i32)) as u32)) == (status)) {
            qdf_atomic_set_bit((1 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
        }
        wlan_ser_update_cmd_history(pdev_queue, (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), ser_reason, ((1 as i32)) != 0, active_queue);
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (((((1 as i32)) as u32)) == (status)) {
            wlan_serialization_activate_cmd(cmd_list, ser_pdev_obj, ser_reason);
        }
    } // label: error
    return status;
    0 as u32
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_activate_cmd(mut cmd_list: *mut wlan_serialization_command_list, mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut ser_reason: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_error: {
        '__lbl_timer_failed: {
            status = (((16 as i32)) as u32);
            psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
            pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, ((*(cmd_list)).cmd).cmd_type);
            psoc = wlan_vdev_get_psoc(((*(cmd_list)).cmd).vdev);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_activate_cmd\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            vdev_id = wlan_vdev_get_id(((*(cmd_list)).cmd).vdev);
            status = wlan_serialization_find_and_start_timer(psoc, (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), ser_reason);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start timer cmd type %d id %d vdev %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_activate_cmd\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id, ((vdev_id) as i32));
                break '__lbl_timer_failed;
            }
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Activate type %d id %d vdev %d\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id, ((vdev_id) as i32));
            wlan_serialization_command::__bf_set_activation_reason((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), ((ser_reason) as u8));
            status = ((((*(cmd_list)).cmd).cmd_cb).unwrap_unchecked())((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), (0 as u32));
        } // label: timer_failed
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        qdf_atomic_clear_bit((1 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
        qdf_atomic_set_bit((2 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (((0 as u32)) != (status)) {
            wlan_serialization_dequeue_cmd((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), (((4 as i32)) as u32), (((1 as i32)) as u8));
            return status;
        }
        if (qdf_atomic_test_bit((4 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64))) != 0 {
            wlan_serialization_dequeue_cmd((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), (((1 as i32)) as u32), (((1 as i32)) as u8));
            return status;
        }
        if (qdf_atomic_test_bit((3 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64))) != 0 {
            wlan_serialization_cmd_cancel_handler(ser_pdev_obj, (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), ((*(cmd_list)).cmd).cmd_type, (((1 as i32)) as u8), (0 as u32));
        }
    } // label: error
    return status;
    0 as u32
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_active_cmd_allowed(mut cmd: *mut wlan_serialization_command) -> bool {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut active_cmd_allowed: bool = false;
    '__lbl_error: {
        active_cmd_allowed = ((0 as i32)) != 0;
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_active_cmd_allowed\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if (((*(cmd)).cmd_type) < ((((1 as i32)) as u32))) {
            active_cmd_allowed = (((((wlan_serialization_is_active_scan_cmd_allowed(cmd)) as i32)) != 0) && ((((wlan_serialization_is_scan_pending_queue_empty(cmd)) as i32)) != 0));
        } else {
            active_cmd_allowed = (((((wlan_serialization_is_active_non_scan_cmd_allowed(cmd)) as i32)) != 0) && ((((wlan_serialization_is_non_scan_pending_queue_empty(cmd)) as i32)) != 0));
        }
    } // label: error
    return active_cmd_allowed;
    false
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_move_pending_to_active(mut cmd_type: u32, mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut vdev: *mut wlan_objmgr_vdev, mut blocking_cmd_removed: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    if ((cmd_type) < ((((1 as i32)) as u32))) {
        status = wlan_ser_move_scan_pending_to_active(ser_pdev_obj);
    } else {
        status = wlan_ser_move_non_scan_pending_to_active(ser_pdev_obj, vdev, blocking_cmd_removed);
    }
    return status;
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_dequeue_cmd(mut cmd: *mut wlan_serialization_command, mut ser_reason: u32, mut active_cmd: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ser_status: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut cmd_bkup: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut blocking_cmd_removed: bool = false;
    '__lbl_error: {
        status = (((4 as i32)) as u32);
        ser_status = (((6 as i32)) as u32);
        blocking_cmd_removed = ((0 as i32)) != 0;
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL command\0".as_ptr()) as *const u8), ((b"wlan_serialization_dequeue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_dequeue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_dequeue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ser_pdev_obj is empty\0".as_ptr()) as *const u8), ((b"wlan_serialization_dequeue_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (*(cmd)).cmd_type);
        __qdf_trace_noop((((76 as i32)) as u32), ((b"Type %d id %d vdev %d blocking %d reason %d active %d\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, (*(cmd)).cmd_id, ((wlan_vdev_get_id((*(cmd)).vdev)) as i32), ((wlan_serialization_command::__bf_get_is_blocking(((cmd) as *const wlan_serialization_command))) as i32), ser_reason, ((active_cmd) as i32));
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (((*(cmd)).cmd_type) < ((((1 as i32)) as u32))) {
            qdf_status = wlan_ser_remove_scan_cmd(ser_pdev_obj, (((&raw mut (cmd_list))) as *mut *mut wlan_serialization_command_list), cmd, active_cmd);
        } else {
            qdf_status = wlan_ser_remove_non_scan_cmd(ser_pdev_obj, (((&raw mut (cmd_list))) as *mut *mut wlan_serialization_command_list), cmd, active_cmd);
        }
        if ((qdf_status) == ((((24 as i32)) as u32))) {
            status = (((3 as i32)) as u32);
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            break '__lbl_error;
        }
        if ((qdf_status) != ((0 as u32))) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        if (active_cmd) != 0 {
            if ((((*(cmd_list)).cmd).cmd_type) >= ((((1 as i32)) as u32))) {
                blocking_cmd_removed = (wlan_serialization_command::__bf_get_is_blocking((((&raw mut (*(cmd_list)).cmd)) as *const wlan_serialization_command))) != 0;
            }
        }
        if (active_cmd) != 0 {
            wlan_serialization_find_and_stop_timer(psoc, (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), ser_reason);
        }
        qdf_mem_copy((((((&raw mut (cmd_bkup))) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command)) as *const core::ffi::c_void), (((48u64)) as u32));
        qdf_mem_zero((((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((48u64)) as u32));
        (*(cmd_list)).cmd_in_use = (0 as u64);
        qdf_status = wlan_serialization_insert_back((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (*(cmd_list)).pdev_node)) as *mut list_head));
        wlan_ser_update_cmd_history(pdev_queue, (((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), ser_reason, ((0 as i32)) != 0, (active_cmd) != 0);
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (active_cmd) != 0 {
            ser_status = wlan_serialization_move_pending_to_active((cmd_bkup).cmd_type, ser_pdev_obj, (cmd_bkup).vdev, blocking_cmd_removed);
        }
        if ((cmd_bkup).cmd_cb).is_some() {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Release memory for type %d id %d vdev %d\0".as_ptr()) as *const u8), (cmd_bkup).cmd_type, (cmd_bkup).cmd_id, ((wlan_vdev_get_id((cmd_bkup).vdev)) as i32));
            (((cmd_bkup).cmd_cb).unwrap_unchecked())((((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), (((2 as i32)) as u32));
        }
        if (active_cmd) != 0 {
            status = (((1 as i32)) as u32);
        } else {
            status = (0 as u32);
        }
    } // label: error
    return status;
    0 as u32
}

// source line 545
unsafe extern "C" fn wlan_serialization_generic_timer_cb(mut arg: *mut core::ffi::c_void) {
    let mut timeout_cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_free: {
        timeout_cmd = ((arg) as *mut wlan_serialization_command);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (!(!(timeout_cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd_info not found\0".as_ptr()) as *const u8), ((b"wlan_serialization_generic_timer_cb\0".as_ptr()) as *const u8));
            return;
        }
        vdev = (*(timeout_cmd)).vdev;
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_generic_timer_cb\0".as_ptr()) as *const u8));
            __qdf_mem_free(((timeout_cmd) as *mut core::ffi::c_void));
            return;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_serialization_generic_timer_cb\0".as_ptr()) as *const u8));
            break '__lbl_free;
        }
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Active cmd timeout for cmd_type[%d] vdev[%d] cmd_id[%d]\0".as_ptr()) as *const u8), ((b"wlan_serialization_generic_timer_cb\0".as_ptr()) as *const u8), (*(timeout_cmd)).cmd_type, ((wlan_vdev_get_id(vdev)) as i32), (*(timeout_cmd)).cmd_id);
        if (!(wlan_serialization_is_cmd_present_in_active_queue(psoc, timeout_cmd))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd_type %d vdev %d not in active queue\0".as_ptr()) as *const u8), ((b"wlan_serialization_generic_timer_cb\0".as_ptr()) as *const u8), (*(timeout_cmd)).cmd_type, ((wlan_vdev_get_id(vdev)) as i32));
            break '__lbl_free;
        }
        if ((*(timeout_cmd)).cmd_cb).is_some() {
            (((*(timeout_cmd)).cmd_cb).unwrap_unchecked())(timeout_cmd, (((3 as i32)) as u32));
        }
        wlan_serialization_dequeue_cmd(timeout_cmd, (((3 as i32)) as u32), (((1 as i32)) as u8));
    } // label: free
    wlan_objmgr_vdev_release_ref((*(timeout_cmd)).vdev, (((9 as i32)) as u32));
    __qdf_mem_free(((timeout_cmd) as *mut core::ffi::c_void));
}

// source line 597
unsafe extern "C" fn wlan_serialization_mc_flush(mut msg: *mut scheduler_msg) -> u32 {
    let mut timeout_cmd: *mut wlan_serialization_command = ((scheduler_qdf_mc_timer_deinit_return_data_ptr((((*(msg)).bodyptr) as *mut sched_qdf_mc_timer_cb_wrapper))) as *mut wlan_serialization_command);
    if (!(!(timeout_cmd).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error failed to release reference for vdev objmgr\0".as_ptr()) as *const u8), ((b"wlan_serialization_mc_flush\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref((*(timeout_cmd)).vdev, (((9 as i32)) as u32));
    __qdf_mem_free(((timeout_cmd) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 614
unsafe extern "C" fn wlan_serialization_timer_cb_mc_ctx(mut cmd: *mut wlan_serialization_command) {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut timeout_cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    let mut mc_timer_wrapper: *mut sched_qdf_mc_timer_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sched_qdf_mc_timer_cb_wrapper);
    let mut status: u32 = 0 as u32;
    '__lbl_failed_mc_allocation: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        (msg).r#type = (0 as u16);
        (msg).reserved = (((64206 as i32)) as u16);
        status = wlan_objmgr_vdev_try_get_ref((*(cmd)).vdev, (((9 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get reference for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_timer_cb_mc_ctx\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cmd)).vdev)) as i32));
            return;
        }
        timeout_cmd = ((__qdf_mem_malloc((48u64), ((b"wlan_serialization_timer_cb_mc_ctx\0".as_ptr()) as *const u8), (((631 as i32)) as u32))) as *mut wlan_serialization_command);
        if (!(!(timeout_cmd).is_null())) {
            wlan_objmgr_vdev_release_ref((*(cmd)).vdev, (((9 as i32)) as u32));
            return;
        }
        qdf_mem_copy(((timeout_cmd) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), (((48u64)) as u32));
        mc_timer_wrapper = scheduler_qdf_mc_timer_init(Some(wlan_serialization_generic_timer_cb), ((timeout_cmd) as *mut core::ffi::c_void));
        if (!(!(mc_timer_wrapper).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate sched_qdf_mc_timer_cb_wrapper\0".as_ptr()) as *const u8), ((b"wlan_serialization_timer_cb_mc_ctx\0".as_ptr()) as *const u8));
            break '__lbl_failed_mc_allocation;
        }
        (msg).callback = Some(scheduler_qdf_mc_timer_callback_t_wrapper);
        (msg).bodyptr = ((mc_timer_wrapper) as *mut core::ffi::c_void);
        (msg).bodyval = (0 as u32);
        (msg).flush_callback = Some(wlan_serialization_mc_flush);
        if ((scheduler_post_message_debug((((76 as i32)) as u32), (((76 as i32)) as u32), (((55 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (655 as i32), ((b"wlan_serialization_timer_cb_mc_ctx\0".as_ptr()) as *const u8))) == ((0 as u32))) {
            return;
        }
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not enqueue timer to timer queue\0".as_ptr()) as *const u8), ((b"wlan_serialization_timer_cb_mc_ctx\0".as_ptr()) as *const u8));
        __qdf_mem_free(((mc_timer_wrapper) as *mut core::ffi::c_void));
    } // label: failed_mc_allocation
    wlan_objmgr_vdev_release_ref((*(timeout_cmd)).vdev, (((9 as i32)) as u32));
    __qdf_mem_free(((timeout_cmd) as *mut core::ffi::c_void));
}

// source line 667
unsafe extern "C" fn wlan_serialization_timer_handler(mut arg: *mut core::ffi::c_void) {
    let mut timer: *mut wlan_serialization_timer = ((arg) as *mut wlan_serialization_timer);
    let mut cmd: *mut wlan_serialization_command = (*(timer)).cmd;
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not found\0".as_ptr()) as *const u8), ((b"wlan_serialization_timer_handler\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Active cmd timeout for cmd_type %d vdev %d cmd id %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_timer_handler\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, ((wlan_vdev_get_id((*(cmd)).vdev)) as i32), (*(cmd)).cmd_id);
    wlan_serialization_timer_cb_mc_ctx(cmd);
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_find_and_update_timer(mut psoc: *mut wlan_objmgr_psoc, mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut psoc_ser_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut ser_timer: *mut wlan_serialization_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_timer);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_exit: {
        status = (((16 as i32)) as u32);
        i = (0 as i32);
        if (((!(!(psoc).is_null()))) || ((!(!(cmd).is_null())))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_update_timer\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_ser_obj = wlan_serialization_get_psoc_obj(psoc);
        wlan_serialization_acquire_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((((*(psoc_ser_obj)).max_active_cmds) as i32)) > (i))) { break '__kf_loop_1; }
                ser_timer = (((((*(psoc_ser_obj)).timers).wrapping_offset((i) as isize))) as *mut wlan_serialization_timer);
                if (((((((!(!((*(ser_timer)).cmd).is_null()))) || ((((*((*(ser_timer)).cmd)).cmd_id) != ((*(cmd)).cmd_id))))) || ((((*((*(ser_timer)).cmd)).cmd_type) != ((*(cmd)).cmd_type))))) || ((((*((*(ser_timer)).cmd)).vdev) != ((*(cmd)).vdev)))) {
                    continue '__kf_loop_1;
                }
                qdf_timer_mod((((&raw mut (*(ser_timer)).timer)) as *mut __qdf_timer_t), (((*(cmd)).cmd_timeout_duration) as i32));
                status = (0 as u32);
                break '__kf_loop_1;
            }
        }
        wlan_serialization_release_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Can't find timer for cmd_type %d\0".as_ptr()) as *const u8), (*(cmd)).cmd_type);
        }
    } // label: exit
    return status;
    0 as u32
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_find_and_stop_timer(mut psoc: *mut wlan_objmgr_psoc, mut cmd: *mut wlan_serialization_command, mut ser_reason: u32) -> u32 {
    let mut psoc_ser_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut ser_timer: *mut wlan_serialization_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_timer);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut phy_version: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_exit: {
        status = (((16 as i32)) as u32);
        i = (0 as i32);
        if (((!(!(psoc).is_null()))) || ((!(!(cmd).is_null())))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_stop_timer\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (((*(cmd)).cmd_timeout_duration) == ((0 as u32))) {
            phy_version = wlan_psoc_get_nif_phy_version(psoc);
            if wlan_is_emulation_platform(phy_version) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: [SCAN-EMULATION]: Not performing timer funcs\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_stop_timer\0".as_ptr()) as *const u8));
                status = (0 as u32);
                break '__lbl_exit;
            }
        }
        psoc_ser_obj = wlan_serialization_get_psoc_obj(psoc);
        wlan_serialization_acquire_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((((*(psoc_ser_obj)).max_active_cmds) as i32)) > (i))) { break '__kf_loop_1; }
                ser_timer = (((((*(psoc_ser_obj)).timers).wrapping_offset((i) as isize))) as *mut wlan_serialization_timer);
                if (((((((!(!((*(ser_timer)).cmd).is_null()))) || ((((*((*(ser_timer)).cmd)).cmd_id) != ((*(cmd)).cmd_id))))) || ((((*((*(ser_timer)).cmd)).cmd_type) != ((*(cmd)).cmd_type))))) || ((((*((*(ser_timer)).cmd)).vdev) != ((*(cmd)).vdev)))) {
                    continue '__kf_loop_1;
                }
                vdev = (*((*(ser_timer)).cmd)).vdev;
                status = wlan_serialization_stop_timer(ser_timer);
                wlan_objmgr_vdev_release_ref(vdev, (((9 as i32)) as u32));
                break '__kf_loop_1;
            }
        }
        wlan_serialization_release_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find timer for cmd_type %d cmd id %d\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_stop_timer\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, (*(cmd)).cmd_id);
        }
    } // label: exit
    return status;
    0 as u32
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_find_and_start_timer(mut psoc: *mut wlan_objmgr_psoc, mut cmd: *mut wlan_serialization_command, mut ser_reason: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_ser_obj: *mut wlan_ser_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_psoc_obj);
    let mut ser_timer: *mut wlan_serialization_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_timer);
    let mut i: i32 = 0 as i32;
    let mut nif_phy_ver: u32 = 0 as u32;
    '__lbl_error: {
        status = (((16 as i32)) as u32);
        i = (0 as i32);
        if (((!(!(psoc).is_null()))) || ((!(!(cmd).is_null())))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_start_timer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        nif_phy_ver = wlan_psoc_get_nif_phy_version(psoc);
        if (((((*(cmd)).cmd_timeout_duration) == ((0 as u32)))) && ((((wlan_is_emulation_platform(nif_phy_ver)) as i32)) != 0)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: [SCAN-EMULATION]: Not performing timer functions\n\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_start_timer\0".as_ptr()) as *const u8));
            status = (0 as u32);
            break '__lbl_error;
        }
        psoc_ser_obj = wlan_serialization_get_psoc_obj(psoc);
        wlan_serialization_acquire_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((((*(psoc_ser_obj)).max_active_cmds) as i32)) > (i))) { break '__kf_loop_1; }
                ser_timer = (((((*(psoc_ser_obj)).timers).wrapping_offset((i) as isize))) as *mut wlan_serialization_timer);
                if !((*(ser_timer)).cmd).is_null() {
                    continue '__kf_loop_1;
                }
                (*(ser_timer)).cmd = cmd;
                status = (0 as u32);
                status = wlan_objmgr_vdev_try_get_ref((*((*(ser_timer)).cmd)).vdev, (((9 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    (*(ser_timer)).cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
                    wlan_serialization_release_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unbale to get vdev reference\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_start_timer\0".as_ptr()) as *const u8));
                    status = (((16 as i32)) as u32);
                    break '__lbl_error;
                }
                break '__kf_loop_1;
            }
        }
        wlan_serialization_release_lock((((&raw mut (*(psoc_ser_obj)).timer_lock)) as *mut qdf_spinlock));
        if (((0 as u32)) == (status)) {
            qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(ser_timer)).timer)) as *mut __qdf_timer_t), Some(wlan_serialization_timer_handler), ((ser_timer) as *mut core::ffi::c_void), (0 as u32));
            qdf_timer_mod((((&raw mut (*(ser_timer)).timer)) as *mut __qdf_timer_t), (((*(cmd)).cmd_timeout_duration) as i32));
        } else {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start timer for cmd: type[%d] id[%d] high_priority[%d] blocking[%d]\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_start_timer\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, (*(cmd)).cmd_id, ((wlan_serialization_command::__bf_get_is_high_priority(((cmd) as *const wlan_serialization_command))) as i32), ((wlan_serialization_command::__bf_get_is_blocking(((cmd) as *const wlan_serialization_command))) as i32));
        }
    } // label: error
    return status;
    0 as u32
}

// source line 873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_cmd_cancel_handler(mut ser_obj: *mut wlan_ser_pdev_obj, mut cmd: *mut wlan_serialization_command, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut cmd_type: u32, mut queue_type: u8, mut cmd_attr: u32) -> u32 {
    let mut active_status: u32 = 0 as u32;
    let mut pending_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        active_status = (((4 as i32)) as u32);
        pending_status = (((4 as i32)) as u32);
        status = (((4 as i32)) as u32);
        if (!(!(ser_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid serial object\0".as_ptr()) as *const u8), ((b"wlan_serialization_cmd_cancel_handler\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if (((((queue_type) as i32)) & ((1 as i32)))) != 0 {
            if ((cmd_type) < ((((1 as i32)) as u32))) {
                active_status = wlan_ser_cancel_scan_cmd(ser_obj, pdev, vdev, cmd, cmd_type, (((1 as i32)) as u8));
            } else {
                active_status = wlan_ser_cancel_non_scan_cmd(ser_obj, pdev, vdev, cmd, cmd_type, (((1 as i32)) as u8), cmd_attr);
            }
        }
        if (((((queue_type) as i32)) & ((2 as i32)))) != 0 {
            if ((cmd_type) < ((((1 as i32)) as u32))) {
                pending_status = wlan_ser_cancel_scan_cmd(ser_obj, pdev, vdev, cmd, cmd_type, (0 as u8));
            } else {
                pending_status = wlan_ser_cancel_non_scan_cmd(ser_obj, pdev, vdev, cmd, cmd_type, (0 as u8), cmd_attr);
            }
        }
        if ((((active_status) == ((((1 as i32)) as u32)))) && (((pending_status) == ((0 as u32))))) {
            status = (((2 as i32)) as u32);
        } else {
            if ((active_status) == ((((1 as i32)) as u32))) {
                status = active_status;
            } else {
                if ((pending_status) == ((0 as u32))) {
                    status = pending_status;
                }
            }
        }
    } // label: error
    return status;
    0 as u32
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_find_and_cancel_cmd(mut cmd: *mut wlan_serialization_command, mut req_type: u32, mut queue_type: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ser_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    '__lbl_error: {
        status = (((4 as i32)) as u32);
        ser_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_cancel_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_cancel_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_obj = wlan_serialization_get_pdev_obj(pdev);
        if (!(!(ser_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ser_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_cancel_cmd\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        match ((req_type) as i128) {
            0 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, cmd, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (0 as u32), queue_type, (0 as u32));
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (0 as u32), queue_type, (0 as u32));
                break '__kf_sw_1;
            },
            2 | 3 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (*(cmd)).vdev, (0 as u32), queue_type, (0 as u32));
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, cmd, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (((1 as i32)) as u32), queue_type, (0 as u32));
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (((1 as i32)) as u32), queue_type, (0 as u32));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (*(cmd)).vdev, (((1 as i32)) as u32), queue_type, (0 as u32));
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (*(cmd)).vdev, (*(cmd)).cmd_type, queue_type, (0 as u32));
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                status = wlan_serialization_cmd_cancel_handler(ser_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev), (*(cmd)).vdev, (((1 as i32)) as u32), queue_type, (((2 as i32)) as u32));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid request\0".as_ptr()) as *const u8), ((b"wlan_serialization_find_and_cancel_cmd\0".as_ptr()) as *const u8));
            },
        }
    } // label: error
    return status;
    0 as u32
}

