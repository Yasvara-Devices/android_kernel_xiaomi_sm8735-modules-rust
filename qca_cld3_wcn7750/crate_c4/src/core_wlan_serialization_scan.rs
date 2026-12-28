// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_scan
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_scan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_active_scan_cmd_count_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((obj) as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut count: *mut u32 = ((arg) as *mut u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_active_scan_cmd_count_handler\0".as_ptr()) as *const u8));
        return;
    }
    ser_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((2 as i32)) as u32))) as *mut wlan_ser_pdev_obj);
    pdev_q = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    { let __lp = (count) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(wlan_serialization_list_size((((&raw mut (*(pdev_q)).active_list)) as *mut qdf_list_s))); *__lp = __nv; __nv };
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_scan_pending_queue_empty(mut cmd: *mut wlan_serialization_command) -> bool {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut status: bool = ((0 as i32)) != 0;
    pdev = wlan_serialization_get_pdev_from_cmd(cmd);
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    pdev_q = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    if qdf_list_empty((((&raw mut (*(pdev_q)).pending_list)) as *mut qdf_list_s)) {
        status = ((1 as i32)) != 0;
    }
    return status;
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_active_scan_cmd_allowed(mut cmd: *mut wlan_serialization_command) -> bool {
    let mut count: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: bool = false;
    '__lbl_error: {
        count = (0 as u32);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        status = ((0 as i32)) != 0;
        pdev = wlan_serialization_get_pdev_from_cmd(cmd);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_active_scan_cmd_allowed\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_active_scan_cmd_allowed\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(wlan_serialization_active_scan_cmd_count_handler), (((((&raw mut (count))) as *mut u32)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((9 as i32)) as u32));
        if ((count) < (ucfg_scan_get_max_active_scans(psoc))) {
            status = ((1 as i32)) != 0;
        }
    } // label: error
    return status;
    false
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_match_cmd_scan_id(mut nnode: *mut list_head, mut cmd: *mut *mut wlan_serialization_command, mut scan_id: u16, mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut match_found: bool = ((0 as i32)) != 0;
    cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
    if ((((((*(cmd_list)).cmd).cmd_id) == (((scan_id) as u32)))) && (((((*(cmd_list)).cmd).vdev) == (vdev)))) {
        (*(cmd)) = (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command);
        match_found = ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((76 as i32)) as u32), ((b"match found: %d\0".as_ptr()) as *const u8), ((match_found) as i32));
    return match_found;
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_add_scan_cmd(mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut cmd_list: *mut wlan_serialization_command_list, mut is_cmd_for_active_queue: u8) -> u32 {
    let mut status: u32 = wlan_serialization_add_cmd_to_pdev_queue(ser_pdev_obj, cmd_list, is_cmd_for_active_queue);
    return status;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_remove_scan_cmd(mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut pcmd_list: *mut *mut wlan_serialization_command_list, mut cmd: *mut wlan_serialization_command, mut is_active_cmd: u8) -> u32 {
    let mut status: u32 = wlan_serialization_remove_cmd_from_pdev_queue(ser_pdev_obj, pcmd_list, cmd, is_active_cmd);
    return status;
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_cancel_scan_cmd(mut ser_obj: *mut wlan_ser_pdev_obj, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut cmd: *mut wlan_serialization_command, mut cmd_type: u32, mut is_active_queue: u8) -> u32 {
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut qsize: u32 = 0 as u32;
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut cmd_bkup: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut nnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = (((4 as i32)) as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut qdf_status: u32 = 0 as u32;
    pdev_q = (((((((&raw mut (*(ser_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    if (is_active_queue) != 0 {
        queue = (((&raw mut (*(pdev_q)).active_list)) as *mut qdf_list_s);
    } else {
        queue = (((&raw mut (*(pdev_q)).pending_list)) as *mut qdf_list_s);
    }
    if !(pdev).is_null() {
        psoc = wlan_pdev_get_psoc(pdev);
    } else {
        if !(vdev).is_null() {
            psoc = wlan_vdev_get_psoc(vdev);
        } else {
            if ((!(cmd).is_null()) && (!((*(cmd)).vdev).is_null())) {
                psoc = wlan_vdev_get_psoc((*(cmd)).vdev);
            } else {
                __qdf_trace_noop((((76 as i32)) as u32), ((b"Can't find psoc\0".as_ptr()) as *const u8));
            }
        }
    }
    wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    qsize = wlan_serialization_list_size(queue);
    '__kf_loop_1: while (((!(wlan_serialization_list_empty(queue)))) && (({ let __old = qsize; let __nv = (__old).wrapping_sub(1); qsize = __nv; __old }) != 0)) {
        if ((wlan_serialization_get_cmd_from_queue(queue, (((&raw mut (nnode))) as *mut *mut list_head))) != ((0 as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't read cmd from queue\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_scan_cmd\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__kf_loop_1;
        }
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        if ((!(cmd).is_null()) && ((!(wlan_serialization_match_cmd_id_type(nnode, cmd, (0 as u32)))))) {
            pnode = nnode;
            continue '__kf_loop_1;
        }
        if ((!(vdev).is_null()) && ((!(wlan_serialization_match_cmd_vdev(nnode, vdev, (0 as u32)))))) {
            pnode = nnode;
            continue '__kf_loop_1;
        }
        if ((!(pdev).is_null()) && ((!(wlan_serialization_match_cmd_pdev(nnode, pdev, (0 as u32)))))) {
            pnode = nnode;
            continue '__kf_loop_1;
        }
        if (is_active_queue) != 0 {
            if (((!(!(psoc).is_null()))) || ((!(!(cmd_list).is_null())))) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc:0x%pK, cmd_list:0x%pK\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_scan_cmd\0".as_ptr()) as *const u8), psoc, cmd_list);
                status = (((4 as i32)) as u32);
                break '__kf_loop_1;
            }
            if (qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64))) != 0 {
                qdf_atomic_set_bit((3 as i32), (((((&raw mut (*(cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
                status = (((3 as i32)) as u32);
                continue '__kf_loop_1;
            }
            qdf_status = wlan_serialization_find_and_stop_timer(psoc, (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), (((2 as i32)) as u32));
            if (((0 as u32)) != (qdf_status)) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't fix timer for active cmd\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_scan_cmd\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                {
                    {
                    }
                }
                break '__kf_loop_1;
            }
            status = (((1 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut (cmd_bkup))) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command)) as *const core::ffi::c_void), (((48u64)) as u32));
        qdf_status = wlan_serialization_remove_node(queue, (((&raw mut (*(cmd_list)).pdev_node)) as *mut list_head));
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't remove cmd from pdev queue\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_scan_cmd\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__kf_loop_1;
        }
        qdf_mem_zero((((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((48u64)) as u32));
        (*(cmd_list)).cmd_in_use = (0 as u64);
        qdf_status = wlan_serialization_insert_back((((&raw mut (*(pdev_q)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (*(cmd_list)).pdev_node)) as *mut list_head));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't remove cmd from queue\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_scan_cmd\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__kf_loop_1;
        }
        nnode = pnode;
        wlan_ser_update_cmd_history(pdev_q, (((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), (((2 as i32)) as u32), ((0 as i32)) != 0, (is_active_queue) != 0);
        wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
        if ((cmd_bkup).cmd_cb).is_some() {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Cancel command: type %d id %d vdev %d and Release memory\0".as_ptr()) as *const u8), (cmd_bkup).cmd_type, (cmd_bkup).cmd_id, ((wlan_vdev_get_id((cmd_bkup).vdev)) as i32));
            (((cmd_bkup).cmd_cb).unwrap_unchecked())((((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), (((1 as i32)) as u32));
            (((cmd_bkup).cmd_cb).unwrap_unchecked())((((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), (((2 as i32)) as u32));
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (!((is_active_queue) != 0)) {
            status = (0 as u32);
        }
    }
    wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_move_scan_pending_to_active(mut ser_pdev_obj: *mut wlan_ser_pdev_obj) -> u32 {
    let mut pending_cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut active_cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut cmd_to_remove: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut status: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut pending_queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pending_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_error: {
        pending_cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
        status = (((6 as i32)) as u32);
        pending_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_move_scan_pending_to_active\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        pending_queue = (((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s);
        if wlan_serialization_list_empty(pending_queue) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            break '__lbl_error;
        }
        qdf_status = wlan_serialization_peek_front(pending_queue, (((&raw mut (pending_node))) as *mut *mut list_head));
        if (((0 as u32)) != (qdf_status)) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't read from pending queue\0".as_ptr()) as *const u8), ((b"wlan_ser_move_scan_pending_to_active\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pending_cmd_list = { {
}
(((((((pending_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        if (!(!(pending_cmd_list).is_null())) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            break '__lbl_error;
        }
        qdf_mem_copy((((((&raw mut (cmd_to_remove))) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((((&raw mut (*(pending_cmd_list)).cmd)) as *mut wlan_serialization_command)) as *const core::ffi::c_void), (((48u64)) as u32));
        if (!(wlan_serialization_is_active_scan_cmd_allowed((((&raw mut (cmd_to_remove))) as *mut wlan_serialization_command)))) {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"active scan command not allowed\0".as_ptr()) as *const u8));
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            break '__lbl_error;
        }
        qdf_status = wlan_ser_remove_scan_cmd(ser_pdev_obj, (((&raw mut (pending_cmd_list))) as *mut *mut wlan_serialization_command_list), (((&raw mut (cmd_to_remove))) as *mut wlan_serialization_command), (0 as u8));
        wlan_ser_update_cmd_history(pdev_queue, (((&raw mut (*(pending_cmd_list)).cmd)) as *mut wlan_serialization_command), (((5 as i32)) as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
        if (((0 as u32)) != (qdf_status)) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't remove from pendingQ id %d type %d\0".as_ptr()) as *const u8), ((b"wlan_ser_move_scan_pending_to_active\0".as_ptr()) as *const u8), ((*(pending_cmd_list)).cmd).cmd_id, ((*(pending_cmd_list)).cmd).cmd_type);
            {
                {
                }
            }
            status = (((6 as i32)) as u32);
            break '__lbl_error;
        }
        active_cmd_list = pending_cmd_list;
        status = wlan_ser_add_scan_cmd(ser_pdev_obj, active_cmd_list, (((1 as i32)) as u8));
        if (((((1 as i32)) as u32)) != (status)) {
            wlan_serialization_insert_back((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (*(active_cmd_list)).pdev_node)) as *mut list_head));
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            status = (((6 as i32)) as u32);
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't add cmd to activeQ id-%d type-%d\0".as_ptr()) as *const u8), ((b"wlan_ser_move_scan_pending_to_active\0".as_ptr()) as *const u8), ((*(active_cmd_list)).cmd).cmd_id, ((*(active_cmd_list)).cmd).cmd_type);
            {
                {
                }
            }
            break '__lbl_error;
        }
        qdf_atomic_set_bit((1 as i32), (((((&raw mut (*(active_cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
        wlan_ser_update_cmd_history(pdev_queue, (((&raw mut (*(active_cmd_list)).cmd)) as *mut wlan_serialization_command), (((5 as i32)) as u32), ((1 as i32)) != 0, ((1 as i32)) != 0);
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        wlan_serialization_activate_cmd(active_cmd_list, ser_pdev_obj, (((5 as i32)) as u32));
    } // label: error
    return status;
    0 as u32
}

