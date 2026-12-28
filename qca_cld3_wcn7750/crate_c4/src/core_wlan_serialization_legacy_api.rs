// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_legacy_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_legacy_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn wlan_serialization_get_first_pdev(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_objmgr_pdev {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut i: u8 = (0 as u8);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_first_pdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((1 as i32)))) { break '__kf_loop_1; }
            pdev = wlan_objmgr_get_pdev_by_id(psoc, i, (((9 as i32)) as u32));
            if !(pdev).is_null() {
                break '__kf_loop_1;
            }
        }
    }
    return pdev;
}

// source line 54
unsafe extern "C" fn wlan_serialization_get_pdev_priv_obj_using_psoc(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_ser_pdev_obj {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pdev_priv_obj_using_psoc\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    }
    pdev = wlan_serialization_get_first_pdev(psoc);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pdev_priv_obj_using_psoc\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    }
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    wlan_objmgr_pdev_release_ref(pdev, (((9 as i32)) as u32));
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pdev_priv_obj_using_psoc\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    }
    return ser_pdev_obj;
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_pending_list_count(mut psoc: *mut wlan_objmgr_psoc, mut is_cmd_from_pending_scan_queue: u8) -> u32 {
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut count: u32 = (0 as u32);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    ser_pdev_obj = wlan_serialization_get_pdev_priv_obj_using_psoc(psoc);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pending_list_count\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (is_cmd_from_pending_scan_queue) != 0 {
        pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    } else {
        pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    }
    queue = (((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s);
    wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    count = qdf_list_size(queue);
    wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    return count;
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_peek_head_active_cmd_using_psoc(mut psoc: *mut wlan_objmgr_psoc, mut is_cmd_from_active_scan_queue: u8) -> *mut wlan_serialization_command {
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    let mut nnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_end: {
        cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
        cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
        nnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        ser_pdev_obj = wlan_serialization_get_pdev_priv_obj_using_psoc(psoc);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_peek_head_active_cmd_using_psoc\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
        }
        if (is_cmd_from_active_scan_queue) != 0 {
            pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
        } else {
            pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
        }
        queue = (((&raw mut (*(pdev_queue)).active_list)) as *mut qdf_list_s);
        if wlan_serialization_list_empty(queue) {
            __qdf_trace_noop_ret((((76 as i32)) as u32), ((b"Empty Queue\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (((0 as u32)) != (wlan_serialization_get_cmd_from_queue(queue, (((&raw mut (nnode))) as *mut *mut list_head)))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get command from queue\0".as_ptr()) as *const u8), ((b"wlan_serialization_peek_head_active_cmd_using_psoc\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        cmd = (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command);
    } // label: end
    return cmd;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command)
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_peek_head_pending_cmd_using_psoc(mut psoc: *mut wlan_objmgr_psoc, mut is_cmd_from_pending_scan_queue: u8) -> *mut wlan_serialization_command {
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    let mut nnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_end: {
        cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
        cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
        nnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        ser_pdev_obj = wlan_serialization_get_pdev_priv_obj_using_psoc(psoc);
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_peek_head_pending_cmd_using_psoc\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
        }
        if (is_cmd_from_pending_scan_queue) != 0 {
            pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
        } else {
            pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
        }
        queue = (((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s);
        if wlan_serialization_list_empty(queue) {
            break '__lbl_end;
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (((0 as u32)) != (wlan_serialization_get_cmd_from_queue(queue, (((&raw mut (nnode))) as *mut *mut list_head)))) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get command from queue\0".as_ptr()) as *const u8), ((b"wlan_serialization_peek_head_pending_cmd_using_psoc\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        cmd = (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command);
        __qdf_trace_noop((((76 as i32)) as u32), ((b"cmd_type[%d] cmd_id[%d]matched\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
    } // label: end
    return cmd;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command)
}

// source line 197
unsafe extern "C" fn wlan_serialization_get_list_next_node(mut queue: *mut qdf_list_s, mut cmd: *mut wlan_serialization_command, mut ser_pdev_obj: *mut wlan_ser_pdev_obj) -> *mut wlan_serialization_command {
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut pnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut nnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut found: bool = ((0 as i32)) != 0;
    let mut i: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut ret_cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    i = wlan_serialization_list_size(queue);
    if ((i) == ((0 as u32))) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Empty Queue\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_list_next_node\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    }
    '__kf_loop_1: while ({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }) != 0 {
        if (!(!(cmd_list).is_null())) {
            status = wlan_serialization_peek_front(queue, (((&raw mut (nnode))) as *mut *mut list_head));
        } else {
            status = wlan_serialization_peek_next(queue, pnode, (((&raw mut (nnode))) as *mut *mut list_head));
        }
        if ((((status) != ((0 as u32)))) || ((((found) as i32)) != 0)) {
            break '__kf_loop_1;
        }
        pnode = nnode;
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        if (((((wlan_serialization_match_cmd_id_type(nnode, cmd, (0 as u32))) as i32)) != 0) && ((((wlan_serialization_match_cmd_vdev(nnode, (*(cmd)).vdev, (0 as u32))) as i32)) != 0)) {
            found = ((1 as i32)) != 0;
        }
        nnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    if ((!(nnode).is_null()) && ((((found) as i32)) != 0)) {
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        ret_cmd = (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command);
    }
    if (!(found)) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't locate next command\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_list_next_node\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    }
    if (!(!(nnode).is_null())) {
        __qdf_trace_noop((((76 as i32)) as u32), ((b"next node is empty, so fine\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    }
    return ret_cmd;
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_get_pending_list_next_node_using_psoc(mut psoc: *mut wlan_objmgr_psoc, mut prev_cmd: *mut wlan_serialization_command, mut is_cmd_for_pending_scan_queue: u8) -> *mut wlan_serialization_command {
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    if (!(!(prev_cmd).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid prev_cmd\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pending_list_next_node_using_psoc\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    }
    ser_pdev_obj = wlan_serialization_get_pdev_priv_obj_using_psoc(psoc);
    if (!(!(ser_pdev_obj).is_null())) {
        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_serialization_get_pending_list_next_node_using_psoc\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    }
    if (is_cmd_for_pending_scan_queue) != 0 {
        pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    } else {
        pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
    }
    queue = (((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s);
    wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    cmd = wlan_serialization_get_list_next_node(queue, prev_cmd, ser_pdev_obj);
    wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    return cmd;
}

