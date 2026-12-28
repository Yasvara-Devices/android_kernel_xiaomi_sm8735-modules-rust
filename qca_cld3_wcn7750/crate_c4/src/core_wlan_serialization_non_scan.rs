// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_non_scan
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_non_scan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_non_scan_pending_queue_empty(mut cmd: *mut wlan_serialization_command) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut vdev_q: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut status: bool = false;
    '__lbl_error: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
        status = ((0 as i32)) != 0;
        vdev = wlan_serialization_get_vdev_from_cmd(cmd);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object  is invalid\0".as_ptr()) as *const u8), ((b"wlan_serialization_is_non_scan_pending_queue_empty\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
        vdev_q = (((((((&raw mut (*(ser_vdev_obj)).vdev_q)) as *mut wlan_serialization_vdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_vdev_queue);
        if qdf_list_empty((((&raw mut (*(vdev_q)).pending_list)) as *mut qdf_list_s)) {
            status = ((1 as i32)) != 0;
        }
    } // label: error
    return status;
    false
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_active_non_scan_cmd_allowed(mut cmd: *mut wlan_serialization_command) -> bool {
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut vdev_active_cmd_bitmap: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut blocking_cmd_active: bool = ((0 as i32)) != 0;
    let mut blocking_cmd_waiting: u8 = (0 as u8);
    let mut status: bool = ((0 as i32)) != 0;
    let mut vdev_id: u32 = 0 as u32;
    ser_pdev_obj = wlan_serialization_get_pdev_obj(wlan_serialization_get_pdev_from_cmd(cmd));
    pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (*(cmd)).cmd_type);
    vdev_active_cmd_bitmap = (((&raw mut (*(pdev_queue)).vdev_active_cmd_bitmap)) as *mut u64);
    blocking_cmd_active = (*(pdev_queue)).blocking_cmd_active;
    blocking_cmd_waiting = (((*(pdev_queue)).blocking_cmd_waiting) as u8);
    if (wlan_serialization_command::__bf_get_is_blocking(((cmd) as *const wlan_serialization_command))) != 0 {
        if wlan_serialization_any_vdev_cmd_active(pdev_queue) {
            status = ((0 as i32)) != 0;
            { let __lp = ((&raw mut (*(pdev_queue)).blocking_cmd_waiting)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            status = ((1 as i32)) != 0;
        }
    } else {
        if (((((blocking_cmd_active) as i32)) != 0) || ((((blocking_cmd_waiting) as i32)) != 0)) {
            status = ((0 as i32)) != 0;
        } else {
            vdev_id = ((wlan_vdev_get_id((*(cmd)).vdev)) as u32);
            status = ((if (((__qdf_test_bit(vdev_id, vdev_active_cmd_bitmap)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
            qdf_trace_hex_dump((((76 as i32)) as u32), (((8 as i32)) as u32), ((vdev_active_cmd_bitmap) as *mut core::ffi::c_void), (((8u64)) as i32));
        }
    }
    return status;
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_add_non_scan_cmd(mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut cmd_list: *mut wlan_serialization_command_list, mut is_cmd_for_active_queue: u8) -> u32 {
    let mut pdev_status: u32 = 0 as u32;
    let mut vdev_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut pcmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut vdev_id: u8 = 0 as u8;
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_vdev_error: {
        '__lbl_pdev_error: {
            status = (((6 as i32)) as u32);
            vdev_status = wlan_serialization_add_cmd_to_vdev_queue(ser_pdev_obj, cmd_list, is_cmd_for_active_queue);
            if ((vdev_status) == ((((3 as i32)) as u32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: List is full cannot add type %d cmd id %d\0".as_ptr()) as *const u8), ((b"wlan_ser_add_non_scan_cmd\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                status = vdev_status;
                break '__lbl_vdev_error;
            }
            if (is_cmd_for_active_queue) != 0 {
                if ((vdev_status) != ((((1 as i32)) as u32))) {
                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add type %d cmd id %d to vdev active queue\0".as_ptr()) as *const u8), ((b"wlan_ser_add_non_scan_cmd\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
                    {
                        {
                        }
                    }
                    break '__lbl_vdev_error;
                }
            } else {
                if ((vdev_status) != ((0 as u32))) {
                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add type %d cmd id %d to vdev pending queue\0".as_ptr()) as *const u8), ((b"wlan_ser_add_non_scan_cmd\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
                    {
                        {
                        }
                    }
                    break '__lbl_vdev_error;
                }
            }
            pdev_status = wlan_serialization_add_cmd_to_pdev_queue(ser_pdev_obj, cmd_list, is_cmd_for_active_queue);
            if ((pdev_status) == ((((3 as i32)) as u32))) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev List is full cannot add type %d cmd id %d\0".as_ptr()) as *const u8), ((b"wlan_ser_add_non_scan_cmd\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                status = pdev_status;
                break '__lbl_pdev_error;
            }
            if (is_cmd_for_active_queue) != 0 {
                if ((pdev_status) != ((((1 as i32)) as u32))) {
                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add type %d cmd id %d to pdev active queue\0".as_ptr()) as *const u8), ((b"wlan_ser_add_non_scan_cmd\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
                    {
                        {
                        }
                    }
                    break '__lbl_pdev_error;
                }
            } else {
                if ((pdev_status) != ((0 as u32))) {
                    qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add type %d cmd id %d to pdev pending queue\0".as_ptr()) as *const u8), ((b"wlan_ser_add_non_scan_cmd\0".as_ptr()) as *const u8), ((*(cmd_list)).cmd).cmd_type, ((*(cmd_list)).cmd).cmd_id);
                    {
                        {
                        }
                    }
                    break '__lbl_pdev_error;
                }
            }
        } // label: pdev_error
        if ((pdev_status) != (vdev_status)) {
            wlan_serialization_remove_cmd_from_vdev_queue(ser_pdev_obj, (((&raw mut (pcmd_list))) as *mut *mut wlan_serialization_command_list), (((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command), is_cmd_for_active_queue);
            break '__lbl_vdev_error;
        } else {
            status = pdev_status;
        }
        if (is_cmd_for_active_queue) != 0 {
            pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, ((*(cmd_list)).cmd).cmd_type);
            vdev_id = wlan_vdev_get_id(((*(cmd_list)).cmd).vdev);
            __qdf_set_bit(((vdev_id) as u32), (((&raw mut (*(pdev_queue)).vdev_active_cmd_bitmap)) as *mut u64));
            if (wlan_serialization_command::__bf_get_is_blocking((((&raw mut (*(cmd_list)).cmd)) as *const wlan_serialization_command))) != 0 {
                (*(pdev_queue)).blocking_cmd_active = ((1 as i32)) != 0;
            }
        }
    } // label: vdev_error
    return status;
    0 as u32
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_move_non_scan_pending_to_active(mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut vdev: *mut wlan_objmgr_vdev, mut blocking_cmd_removed: bool) -> u32 {
    let mut pending_cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut next_cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut active_cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut cmd_to_remove: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut status: u32 = 0 as u32;
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut vdev_queue: *mut wlan_serialization_vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    let mut pending_queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pending_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut qdf_status: u32 = 0 as u32;
    let mut blocking_cmd_waiting: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut qsize: u32 = 0 as u32;
    let mut vdev_cmd_active: bool = false;
    let mut vdev_queue_lookup: bool = false;
    '__lbl_error: {
        pending_cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
        next_cmd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
        status = (((6 as i32)) as u32);
        vdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_vdev_queue);
        pending_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        qdf_status = (((16 as i32)) as u32);
        blocking_cmd_waiting = (0 as u32);
        vdev_cmd_active = ((0 as i32)) != 0;
        vdev_queue_lookup = ((0 as i32)) != 0;
        if (!(!(ser_pdev_obj).is_null())) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find ser_pdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_move_non_scan_pending_to_active\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        pdev_queue = (((((((&raw mut (*(ser_pdev_obj)).pdev_q)) as *mut wlan_serialization_pdev_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut wlan_serialization_pdev_queue);
        if !(vdev).is_null() {
            ser_vdev_obj = wlan_serialization_get_vdev_obj(vdev);
            if (!(!(ser_vdev_obj).is_null())) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find ser_vdev_obj\0".as_ptr()) as *const u8), ((b"wlan_ser_move_non_scan_pending_to_active\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            vdev_queue = (((((((&raw mut (*(ser_vdev_obj)).vdev_q)) as *mut wlan_serialization_vdev_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_serialization_vdev_queue);
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
        blocking_cmd_waiting = (((*(pdev_queue)).blocking_cmd_waiting) as u32);
        if (((((!(blocking_cmd_removed))) && ((!((blocking_cmd_waiting) != 0))))) && (!(vdev_queue).is_null())) {
            pending_queue = (((&raw mut (*(vdev_queue)).pending_list)) as *mut qdf_list_s);
            vdev_queue_lookup = ((1 as i32)) != 0;
        } else {
            pending_queue = (((&raw mut (*(pdev_queue)).pending_list)) as *mut qdf_list_s);
        }
        qsize = wlan_serialization_list_size(pending_queue);
        if (!((qsize) != 0)) {
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            break '__lbl_error;
        }
        qdf_status = wlan_serialization_peek_front(pending_queue, (((&raw mut (pending_node))) as *mut *mut list_head));
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't peek cmd\0".as_ptr()) as *const u8), ((b"wlan_ser_move_non_scan_pending_to_active\0".as_ptr()) as *const u8));
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            break '__lbl_error;
        }
        '__kf_loop_1: while ({ let __old = qsize; let __nv = (__old).wrapping_sub(1); qsize = __nv; __old }) != 0 {
            if vdev_queue_lookup {
                pending_cmd_list = { {
}
(((((((pending_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
            } else {
                pending_cmd_list = { {
}
(((((((pending_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
            }
            if (!(!(pending_cmd_list).is_null())) {
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                __qdf_trace_noop((((76 as i32)) as u32), ((b"non scan cmd cannot move frm pendin to actv\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            vdev_id = ((wlan_vdev_get_id(((*(pending_cmd_list)).cmd).vdev)) as u32);
            vdev_cmd_active = __qdf_test_bit(vdev_id, (((&raw mut (*(pdev_queue)).vdev_active_cmd_bitmap)) as *mut u64));
            if (!(vdev_queue_lookup)) {
                if (((((wlan_serialization_command::__bf_get_is_blocking((((&raw mut (*(pending_cmd_list)).cmd)) as *const wlan_serialization_command))) as i32)) != 0) && ((((wlan_serialization_any_vdev_cmd_active(pdev_queue)) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
                if (qsize) != 0 {
                    qdf_status = wlan_serialization_peek_next(pending_queue, pending_node, (((&raw mut (next_node))) as *mut *mut list_head));
                    if ((qdf_status) != ((0 as u32))) {
                        qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't peek cmd\0".as_ptr()) as *const u8), ((b"wlan_ser_move_non_scan_pending_to_active\0".as_ptr()) as *const u8));
                        break '__kf_loop_1;
                    }
                    pending_node = next_node;
                    next_cmd_list = { {
}
(((((((next_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
                    qdf_atomic_set_bit((5 as i32), (((((&raw mut (*(next_cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
                }
                if vdev_cmd_active {
                    qdf_atomic_clear_bit((5 as i32), (((((&raw mut (*(pending_cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
                    continue '__kf_loop_1;
                }
            } else {
                if vdev_cmd_active {
                    break '__kf_loop_1;
                }
                if (qdf_atomic_test_bit((5 as i32), (((((&raw mut (*(pending_cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64))) != 0 {
                    break '__kf_loop_1;
                }
            }
            qdf_mem_copy((((((&raw mut (cmd_to_remove))) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((((&raw mut (*(pending_cmd_list)).cmd)) as *mut wlan_serialization_command)) as *const core::ffi::c_void), (((48u64)) as u32));
            qdf_status = wlan_ser_remove_non_scan_cmd(ser_pdev_obj, (((&raw mut (pending_cmd_list))) as *mut *mut wlan_serialization_command_list), (((&raw mut (cmd_to_remove))) as *mut wlan_serialization_command), (0 as u8));
            wlan_ser_update_cmd_history(pdev_queue, (((&raw mut (*(pending_cmd_list)).cmd)) as *mut wlan_serialization_command), (((5 as i32)) as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
            if (((0 as u32)) != (qdf_status)) {
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't remove cmd from pendingQ id-%d type-%d\0".as_ptr()) as *const u8), ((b"wlan_ser_move_non_scan_pending_to_active\0".as_ptr()) as *const u8), ((*(pending_cmd_list)).cmd).cmd_id, ((*(pending_cmd_list)).cmd).cmd_type);
                {
                    {
                    }
                }
                status = (((6 as i32)) as u32);
                break '__lbl_error;
            }
            active_cmd_list = pending_cmd_list;
            status = wlan_ser_add_non_scan_cmd(ser_pdev_obj, active_cmd_list, (((1 as i32)) as u8));
            if (((((1 as i32)) as u32)) != (status)) {
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't move cmd to activeQ id-%d type-%d\0".as_ptr()) as *const u8), ((b"wlan_ser_move_non_scan_pending_to_active\0".as_ptr()) as *const u8), ((*(pending_cmd_list)).cmd).cmd_id, ((*(pending_cmd_list)).cmd).cmd_type);
                wlan_serialization_insert_back((((&raw mut (*(pdev_queue)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (*(active_cmd_list)).pdev_node)) as *mut list_head));
                status = (((6 as i32)) as u32);
                {
                    {
                    }
                }
                break '__lbl_error;
            }
            wlan_ser_update_cmd_history(pdev_queue, (((&raw mut (*(active_cmd_list)).cmd)) as *mut wlan_serialization_command), (((5 as i32)) as u32), ((1 as i32)) != 0, ((1 as i32)) != 0);
            qdf_atomic_set_bit((1 as i32), (((((&raw mut (*(active_cmd_list)).cmd_in_use)) as *mut u64)) as *mut u64));
            if (wlan_serialization_command::__bf_get_is_blocking((((&raw mut (*(active_cmd_list)).cmd)) as *const wlan_serialization_command))) != 0 {
                { let __lp = ((&raw mut (*(pdev_queue)).blocking_cmd_waiting)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            wlan_serialization_activate_cmd(active_cmd_list, ser_pdev_obj, (((5 as i32)) as u32));
            wlan_serialization_acquire_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
            if (((((vdev_queue_lookup) as i32)) != 0) || (((((*(pdev_queue)).blocking_cmd_active) as i32)) != 0)) {
                break '__kf_loop_1;
            }
            qsize = wlan_serialization_list_size(pending_queue);
            if (!((qsize) != 0)) {
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                break '__lbl_error;
            }
            qdf_status = wlan_serialization_peek_front(pending_queue, (((&raw mut (pending_node))) as *mut *mut list_head));
            if ((qdf_status) != ((0 as u32))) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't peek cmd\0".as_ptr()) as *const u8), ((b"wlan_ser_move_non_scan_pending_to_active\0".as_ptr()) as *const u8));
                wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
                break '__lbl_error;
            }
        }
        wlan_serialization_release_lock((((&raw mut (*(pdev_queue)).pdev_queue_lock)) as *mut qdf_spinlock));
    } // label: error
    return status;
    0 as u32
}

// source line 443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_remove_non_scan_cmd(mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut pcmd_list: *mut *mut wlan_serialization_command_list, mut cmd: *mut wlan_serialization_command, mut is_active_cmd: u8) -> u32 {
    let mut pdev_status: u32 = 0 as u32;
    let mut vdev_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut blocking_cmd_removed: bool = false;
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    '__lbl_error: {
        status = (((16 as i32)) as u32);
        blocking_cmd_removed = ((0 as i32)) != 0;
        vdev_status = wlan_serialization_remove_cmd_from_vdev_queue(ser_pdev_obj, pcmd_list, cmd, is_active_cmd);
        if ((vdev_status) != ((0 as u32))) {
            status = vdev_status;
            if ((vdev_status) != ((((24 as i32)) as u32))) {
                __qdf_trace_noop((((76 as i32)) as u32), ((b"Failed to remove type %d id %d from vdev queue\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, (*(cmd)).cmd_id);
            }
            break '__lbl_error;
        }
        pdev_status = wlan_serialization_remove_cmd_from_pdev_queue(ser_pdev_obj, pcmd_list, cmd, is_active_cmd);
        if ((pdev_status) != ((0 as u32))) {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Failed to remove type %d id %d from pdev active/pending queue\0".as_ptr()) as *const u8), (*(cmd)).cmd_type, (*(cmd)).cmd_id);
            break '__lbl_error;
        }
        if (is_active_cmd) != 0 {
            blocking_cmd_removed = (wlan_serialization_command::__bf_get_is_blocking((((&raw mut (*((*(pcmd_list)))).cmd)) as *const wlan_serialization_command))) != 0;
            pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, ((*((*(pcmd_list)))).cmd).cmd_type);
            if blocking_cmd_removed {
                (*(pdev_queue)).blocking_cmd_active = ((0 as i32)) != 0;
            }
            vdev_id = ((wlan_vdev_get_id((*(cmd)).vdev)) as u32);
            __qdf_clear_bit(vdev_id, (((&raw mut (*(pdev_queue)).vdev_active_cmd_bitmap)) as *mut u64));
        }
        status = (0 as u32);
    } // label: error
    return status;
    0 as u32
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ser_cancel_non_scan_cmd(mut ser_pdev_obj: *mut wlan_ser_pdev_obj, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut cmd: *mut wlan_serialization_command, mut cmd_type: u32, mut is_active_queue: u8, mut cmd_attr: u32) -> u32 {
    let mut pdev_queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev_queue: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev_q: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut qsize: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut is_blocking: bool = false;
    let mut cmd_list: *mut wlan_serialization_command_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command_list);
    let mut cmd_bkup: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut nnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pnode: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = (((4 as i32)) as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut qdf_status: u32 = 0 as u32;
    let mut pdev_status: u32 = 0 as u32;
    let mut vdev_status: u32 = 0 as u32;
    let mut ser_vdev_obj: *mut wlan_ser_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_vdev_obj);
    pdev_q = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, cmd_type);
    pdev_queue = wlan_serialization_get_list_from_pdev_queue(ser_pdev_obj, cmd_type, is_active_queue);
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
    qsize = wlan_serialization_list_size(pdev_queue);
    '__kf_loop_1: while (((!(wlan_serialization_list_empty(pdev_queue)))) && (({ let __old = qsize; let __nv = (__old).wrapping_sub(1); qsize = __nv; __old }) != 0)) {
        if ((wlan_serialization_get_cmd_from_queue(pdev_queue, (((&raw mut (nnode))) as *mut *mut list_head))) != ((0 as u32))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't read cmd from queue\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_non_scan_cmd\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__kf_loop_1;
        }
        cmd_list = { {
}
(((((((nnode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_serialization_command_list) };
        if ((!(cmd).is_null()) && ((!((((((wlan_serialization_match_cmd_id_type(nnode, cmd, (0 as u32))) as i32)) != 0) && ((((wlan_serialization_match_cmd_vdev(nnode, (*(cmd)).vdev, (0 as u32))) as i32)) != 0)))))) {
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
        if ((((((cmd_type) > ((((1 as i32)) as u32)))) && (!(vdev).is_null()))) && ((((!(wlan_serialization_match_cmd_type(nnode, cmd_type, (0 as u32))))) || ((!(wlan_serialization_match_cmd_vdev(nnode, vdev, (0 as u32)))))))) {
            pnode = nnode;
            continue '__kf_loop_1;
        }
        if ((((cmd_attr) == ((((2 as i32)) as u32)))) && ((((wlan_serialization_match_cmd_blocking(nnode, (0 as u32))) as i32)) != 0)) {
            pnode = nnode;
            continue '__kf_loop_1;
        }
        if (is_active_queue) != 0 {
            if (((!(!(psoc).is_null()))) || ((!(!(cmd_list).is_null())))) {
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc:0x%pK, cmd_list:0x%pK\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_non_scan_cmd\0".as_ptr()) as *const u8), psoc, cmd_list);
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
                qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find timer for active cmd\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_non_scan_cmd\0".as_ptr()) as *const u8));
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
        pdev_status = wlan_serialization_remove_node(pdev_queue, (((&raw mut (*(cmd_list)).pdev_node)) as *mut list_head));
        ser_vdev_obj = wlan_serialization_get_vdev_obj(((*(cmd_list)).cmd).vdev);
        vdev_queue = wlan_serialization_get_list_from_vdev_queue(ser_vdev_obj, cmd_type, is_active_queue);
        vdev_status = wlan_serialization_remove_node(vdev_queue, (((&raw mut (*(cmd_list)).vdev_node)) as *mut list_head));
        if ((((pdev_status) != ((0 as u32)))) || (((vdev_status) != ((0 as u32))))) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't remove cmd from pdev/vdev queue\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_non_scan_cmd\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__kf_loop_1;
        }
        qdf_mem_zero((((((&raw mut (*(cmd_list)).cmd)) as *mut wlan_serialization_command)) as *mut core::ffi::c_void), (((48u64)) as u32));
        (*(cmd_list)).cmd_in_use = (0 as u64);
        qdf_status = wlan_serialization_insert_back((((&raw mut (*(pdev_q)).cmd_pool_list)) as *mut qdf_list_s), (((&raw mut (*(cmd_list)).pdev_node)) as *mut list_head));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((76 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't remove cmd from queue\0".as_ptr()) as *const u8), ((b"wlan_ser_cancel_non_scan_cmd\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__kf_loop_1;
        }
        nnode = pnode;
        vdev_id = wlan_vdev_get_id((cmd_bkup).vdev);
        is_blocking = (wlan_serialization_command::__bf_get_is_blocking((((&raw mut (cmd_bkup))) as *const wlan_serialization_command))) != 0;
        wlan_ser_update_cmd_history(pdev_q, (((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), (((2 as i32)) as u32), ((0 as i32)) != 0, (is_active_queue) != 0);
        wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
        if ((cmd_bkup).cmd_cb).is_some() {
            __qdf_trace_noop((((76 as i32)) as u32), ((b"Cancel command: type %d id %d vdev %d and Release memory\0".as_ptr()) as *const u8), (cmd_bkup).cmd_type, (cmd_bkup).cmd_id, ((vdev_id) as i32));
            (((cmd_bkup).cmd_cb).unwrap_unchecked())((((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), (((1 as i32)) as u32));
            (((cmd_bkup).cmd_cb).unwrap_unchecked())((((&raw mut (cmd_bkup))) as *mut wlan_serialization_command), (((2 as i32)) as u32));
        }
        wlan_serialization_acquire_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
        if (is_active_queue) != 0 {
            if is_blocking {
                (*(pdev_q)).blocking_cmd_active = ((0 as i32)) != 0;
            }
            __qdf_clear_bit(((vdev_id) as u32), (((&raw mut (*(pdev_q)).vdev_active_cmd_bitmap)) as *mut u64));
            __qdf_trace_noop((((76 as i32)) as u32), ((b"active_cmd_bitmap after resetting vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            qdf_trace_hex_dump((((76 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(pdev_q)).vdev_active_cmd_bitmap)) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as i32));
        } else {
            if is_blocking {
                { let __lp = ((&raw mut (*(pdev_q)).blocking_cmd_waiting)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            status = (0 as u32);
        }
        if (((!(!(vdev).is_null()))) && ((!(!(pdev).is_null())))) {
            break '__kf_loop_1;
        }
    }
    wlan_serialization_release_lock((((&raw mut (*(pdev_q)).pdev_queue_lock)) as *mut qdf_spinlock));
    if (((((((is_active_queue) as i32)) != 0) && ((((wlan_serialization_list_empty(pdev_queue)) as i32)) != 0))) && ((!(wlan_serialization_any_vdev_cmd_active(pdev_q))))) {
        wlan_ser_move_non_scan_pending_to_active(ser_pdev_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), ((0 as i32)) != 0);
    }
    return status;
}

// source line 748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_is_blocking_non_scan_cmd_waiting(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut pdev_queue: *mut wlan_serialization_pdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_pdev_queue);
    let mut ser_pdev_obj: *mut wlan_ser_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ser_pdev_obj);
    let mut blocking_cmd_active: bool = ((0 as i32)) != 0;
    let mut blocking_cmd_waiting: u8 = (0 as u8);
    ser_pdev_obj = wlan_serialization_get_pdev_obj(pdev);
    pdev_queue = wlan_serialization_get_pdev_queue_obj(ser_pdev_obj, (((1 as i32)) as u32));
    blocking_cmd_active = (*(pdev_queue)).blocking_cmd_active;
    blocking_cmd_waiting = (((*(pdev_queue)).blocking_cmd_waiting) as u8);
    if (((((blocking_cmd_active) as i32)) != 0) || ((((blocking_cmd_waiting) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

