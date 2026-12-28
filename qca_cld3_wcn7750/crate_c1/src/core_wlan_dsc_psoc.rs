// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dsc_psoc
// Source: qcom/opensource/wlan/qcacld-3.0/components/dsc/src/wlan_dsc_psoc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn __dsc_psoc_create(mut driver: *mut dsc_driver, mut out_psoc: *mut *mut dsc_psoc) -> u32 {
    let mut psoc: *mut dsc_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_psoc_create\0".as_ptr()) as *const u8), (((35 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    if (!(__dsc_assert(!(out_psoc).is_null(), ((b"out_psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_create\0".as_ptr()) as *const u8), (((38 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    (*(out_psoc)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    psoc = ((__qdf_talloc_fl(((driver) as *const core::ffi::c_void), (128u64), ((b"__dsc_psoc_create\0".as_ptr()) as *const u8), (((43 as i32)) as u16))) as *mut dsc_psoc);
    if (!(!(psoc).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(psoc)).driver = driver;
    qdf_list_create((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s), (0 as u32));
    __dsc_trans_init((((&raw mut (*(psoc)).trans)) as *mut dsc_trans));
    __dsc_ops_init((((&raw mut (*(psoc)).ops)) as *mut dsc_ops));
    __dsc_lock((*(psoc)).driver);
    qdf_list_insert_back((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s), (((&raw mut (*(psoc)).node)) as *mut list_head));
    __dsc_unlock((*(psoc)).driver);
    (*(out_psoc)) = psoc;
    return (0 as u32);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_psoc_create(mut driver: *mut dsc_driver, mut out_psoc: *mut *mut dsc_psoc) -> u32 {
    let mut status: u32 = __dsc_psoc_create(driver, out_psoc);
    return status;
}

// source line 73
unsafe extern "C" fn __dsc_psoc_destroy(mut out_psoc: *mut *mut dsc_psoc) {
    let mut psoc: *mut dsc_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    if (!(__dsc_assert(!(out_psoc).is_null(), ((b"out_psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_destroy\0".as_ptr()) as *const u8), (((77 as i32)) as u32)))) {
        return;
    }
    psoc = (*(out_psoc));
    if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_destroy\0".as_ptr()) as *const u8), (((81 as i32)) as u32)))) {
        return;
    }
    __dsc_assert(qdf_list_empty((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s)), ((b"qdf_list_empty(&psoc->vdevs)\0".as_ptr()) as *const u8), ((b"__dsc_psoc_destroy\0".as_ptr()) as *const u8), (((85 as i32)) as u32));
    '__kf_loop_1: while __dsc_trans_abort((((&raw mut (*(psoc)).trans)) as *mut dsc_trans)) {
    }
    __dsc_lock((*(psoc)).driver);
    qdf_list_remove_node((((&raw mut (*((*(psoc)).driver)).psocs)) as *mut qdf_list_s), (((&raw mut (*(psoc)).node)) as *mut list_head));
    __dsc_unlock((*(psoc)).driver);
    __dsc_ops_deinit((((&raw mut (*(psoc)).ops)) as *mut dsc_ops));
    __dsc_trans_deinit((((&raw mut (*(psoc)).trans)) as *mut dsc_trans));
    qdf_list_destroy((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s));
    (*(psoc)).driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_driver);
    (*(out_psoc)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    {
        __qdf_tfree_fl(((psoc) as *mut core::ffi::c_void), ((b"__dsc_psoc_destroy\0".as_ptr()) as *const u8), (((104 as i32)) as u16));
        psoc = (((((1 as i32)) as *mut core::ffi::c_void)) as *mut dsc_psoc);
    }
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_psoc_destroy(mut out_psoc: *mut *mut dsc_psoc) {
    __dsc_psoc_destroy(out_psoc);
}

// source line 112
unsafe extern "C" fn __dsc_psoc_trans_active_down_tree(mut psoc: *mut dsc_psoc) -> bool {
    let mut vdev: *mut dsc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    {
        vdev = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsc_vdev = { {
}
(((((((((*(vdev)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) }; vdev = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vdev)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if __dsc_trans_active((((&raw mut (*(vdev)).trans)) as *mut dsc_trans)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 144
unsafe extern "C" fn __dsc_psoc_can_trans(mut psoc: *mut dsc_psoc) -> u32 {
    if __dsc_trans_active_or_queued((((&raw mut (*((*(psoc)).driver)).trans)) as *mut dsc_trans)) {
        return (((4 as i32)) as u32);
    }
    if (((((__dsc_trans_active_or_queued((((&raw mut (*(psoc)).trans)) as *mut dsc_trans))) as i32)) != 0) || ((((__dsc_psoc_trans_active_down_tree(psoc)) as i32)) != 0)) {
        return (((3 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 156
unsafe extern "C" fn __dsc_psoc_can_trigger(mut psoc: *mut dsc_psoc) -> bool {
    return (((((!(__dsc_trans_active_or_queued((((&raw mut (*((*(psoc)).driver)).trans)) as *mut dsc_trans))))) && ((!(__dsc_trans_active((((&raw mut (*(psoc)).trans)) as *mut dsc_trans))))))) && ((!(__dsc_psoc_trans_active_down_tree(psoc)))));
}

// source line 164
unsafe extern "C" fn __dsc_psoc_trans_start_nolock(mut psoc: *mut dsc_psoc, mut desc: *const u8) -> u32 {
    let mut status: u32 = __dsc_psoc_can_trans(psoc);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return __dsc_trans_start((((&raw mut (*(psoc)).trans)) as *mut dsc_trans), desc);
}

// source line 176
unsafe extern "C" fn __dsc_psoc_trans_start(mut psoc: *mut dsc_psoc, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_trans_start\0".as_ptr()) as *const u8), (((180 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    if (!(__dsc_assert(!(desc).is_null(), ((b"desc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_trans_start\0".as_ptr()) as *const u8), (((183 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    __dsc_lock((*(psoc)).driver);
    status = __dsc_psoc_trans_start_nolock(psoc, desc);
    __dsc_unlock((*(psoc)).driver);
    return status;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_psoc_trans_start(mut psoc: *mut dsc_psoc, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    status = __dsc_psoc_trans_start(psoc, desc);
    if (((0 as u32)) != (status)) {
    }
    return status;
}

// source line 206
unsafe extern "C" fn __dsc_psoc_trans_start_wait(mut psoc: *mut dsc_psoc, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tran: dsc_tran = core::mem::zeroed::<dsc_tran>();
    '__lbl_unlock: {
        tran = { let mut __init: dsc_tran = core::mem::zeroed();
__init.abort = ((0 as i32)) != 0;
__init };
        if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_trans_start_wait\0".as_ptr()) as *const u8), (((211 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        if (!(__dsc_assert(!(desc).is_null(), ((b"desc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_trans_start_wait\0".as_ptr()) as *const u8), (((214 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        __dsc_lock((*(psoc)).driver);
        status = __dsc_psoc_trans_start_nolock(psoc, desc);
        if (((((0 as u32)) == (status))) || (((status) == ((((4 as i32)) as u32))))) {
            break '__lbl_unlock;
        }
        status = __dsc_trans_queue((((&raw mut (*(psoc)).trans)) as *mut dsc_trans), (((&raw mut (tran))) as *mut dsc_tran), desc);
        if (((0 as u32)) != (status)) {
            break '__lbl_unlock;
        }
        __dsc_unlock((*(psoc)).driver);
        return __dsc_tran_wait((((&raw mut (tran))) as *mut dsc_tran));
    } // label: unlock
    __dsc_unlock((*(psoc)).driver);
    return status;
    0 as u32
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_psoc_trans_start_wait(mut psoc: *mut dsc_psoc, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    status = __dsc_psoc_trans_start_wait(psoc, desc);
    if (((0 as u32)) != (status)) {
    }
    return status;
}

// source line 250
unsafe extern "C" fn __dsc_psoc_trigger_trans(mut psoc: *mut dsc_psoc) {
    let mut vdev: *mut dsc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    if __dsc_driver_trans_trigger_checked((*(psoc)).driver) {
        return;
    }
    if __dsc_trans_trigger((((&raw mut (*(psoc)).trans)) as *mut dsc_trans)) {
        return;
    }
    {
        vdev = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsc_vdev = { {
}
(((((((((*(vdev)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) }; vdev = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vdev)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            __dsc_trans_trigger((((&raw mut (*(vdev)).trans)) as *mut dsc_trans));
        }
    }
}

// source line 264
unsafe extern "C" fn __dsc_psoc_trans_stop(mut psoc: *mut dsc_psoc) {
    if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_trans_stop\0".as_ptr()) as *const u8), (((266 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*(psoc)).driver);
    if __dsc_trans_active((((&raw mut (*(psoc)).trans)) as *mut dsc_trans)) {
        __dsc_trans_stop((((&raw mut (*(psoc)).trans)) as *mut dsc_trans));
    } else {
        __dsc_trans_stop((((&raw mut (*((*(psoc)).driver)).trans)) as *mut dsc_trans));
    }
    __dsc_psoc_trigger_trans(psoc);
    __dsc_unlock((*(psoc)).driver);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_psoc_trans_stop(mut psoc: *mut dsc_psoc) {
    __dsc_psoc_trans_stop(psoc);
}

// source line 286
unsafe extern "C" fn __dsc_psoc_assert_trans_protected(mut psoc: *mut dsc_psoc) {
    if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_assert_trans_protected\0".as_ptr()) as *const u8), (((288 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*(psoc)).driver);
    __dsc_assert((((((__dsc_trans_active((((&raw mut (*(psoc)).trans)) as *mut dsc_trans))) as i32)) != 0) || ((((__dsc_trans_active((((&raw mut (*((*(psoc)).driver)).trans)) as *mut dsc_trans))) as i32)) != 0)), ((b"__dsc_trans_active(&psoc->trans) || __dsc_trans_active(&psoc->driver->trans)\0".as_ptr()) as *const u8), ((b"__dsc_psoc_assert_trans_protected\0".as_ptr()) as *const u8), (((293 as i32)) as u32));
    __dsc_unlock((*(psoc)).driver);
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_psoc_assert_trans_protected(mut psoc: *mut dsc_psoc) {
    __dsc_psoc_assert_trans_protected(psoc);
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_psoc_trans_trigger_checked(mut psoc: *mut dsc_psoc) -> bool {
    if qdf_list_empty((((&raw mut ((*(psoc)).trans).queue)) as *mut qdf_list_s)) {
        return ((0 as i32)) != 0;
    }
    if (!(__dsc_psoc_can_trigger(psoc))) {
        return ((1 as i32)) != 0;
    }
    return __dsc_trans_trigger((((&raw mut (*(psoc)).trans)) as *mut dsc_trans));
}

// source line 314
unsafe extern "C" fn __dsc_psoc_op_start(mut psoc: *mut dsc_psoc, mut func: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_unlock: {
        if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_op_start\0".as_ptr()) as *const u8), (((318 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        if (!(__dsc_assert(!(func).is_null(), ((b"func\0".as_ptr()) as *const u8), ((b"__dsc_psoc_op_start\0".as_ptr()) as *const u8), (((321 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        __dsc_lock((*(psoc)).driver);
        status = __dsc_psoc_can_trans(psoc);
        if (((0 as u32)) != (status)) {
            break '__lbl_unlock;
        }
        status = __dsc_ops_insert((((&raw mut (*(psoc)).ops)) as *mut dsc_ops), func);
    } // label: unlock
    __dsc_unlock((*(psoc)).driver);
    return status;
    0 as u32
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dsc_psoc_op_start(mut psoc: *mut dsc_psoc, mut func: *const u8) -> u32 {
    let mut status: u32 = __dsc_psoc_op_start(psoc, func);
    return status;
}

// source line 347
unsafe extern "C" fn __dsc_psoc_op_stop(mut psoc: *mut dsc_psoc, mut func: *const u8) {
    if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_op_stop\0".as_ptr()) as *const u8), (((349 as i32)) as u32)))) {
        return;
    }
    if (!(__dsc_assert(!(func).is_null(), ((b"func\0".as_ptr()) as *const u8), ((b"__dsc_psoc_op_stop\0".as_ptr()) as *const u8), (((352 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*(psoc)).driver);
    if __dsc_ops_remove((((&raw mut (*(psoc)).ops)) as *mut dsc_ops), func) {
        qdf_event_set_all((((&raw mut ((*(psoc)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock((*(psoc)).driver);
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dsc_psoc_op_stop(mut psoc: *mut dsc_psoc, mut func: *const u8) {
    __dsc_psoc_op_stop(psoc, func);
}

// source line 366
unsafe extern "C" fn __dsc_psoc_wait_for_ops(mut psoc: *mut dsc_psoc) {
    let mut vdev: *mut dsc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    let mut wait: bool = false;
    if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_psoc_wait_for_ops\0".as_ptr()) as *const u8), (((371 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*(psoc)).driver);
    wait = ((((*(psoc)).ops).count) > ((0 as u32)));
    if wait {
        qdf_event_reset((((&raw mut ((*(psoc)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock((*(psoc)).driver);
    if wait {
        qdf_wait_single_event((((&raw mut ((*(psoc)).ops).event)) as *mut qdf_evt), (0 as u32));
    }
    {
        vdev = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsc_vdev = { {
}
(((((((((*(vdev)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) }; vdev = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vdev)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            dsc_vdev_wait_for_ops(vdev);
        }
    }
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_psoc_wait_for_ops(mut psoc: *mut dsc_psoc) {
    __dsc_psoc_wait_for_ops(psoc);
}

