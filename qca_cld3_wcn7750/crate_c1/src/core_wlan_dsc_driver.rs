// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dsc_driver
// Source: qcom/opensource/wlan/qcacld-3.0/components/dsc/src/wlan_dsc_driver.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_lock(mut driver: *mut dsc_driver) {
    __dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_lock\0".as_ptr()) as *const u8), (((29 as i32)) as u32));
    qdf_spin_lock_bh((((&raw mut (*(driver)).lock)) as *mut qdf_spinlock), ((b"__dsc_lock\0".as_ptr()) as *const u8));
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_unlock(mut driver: *mut dsc_driver) {
    __dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_unlock\0".as_ptr()) as *const u8), (((35 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(driver)).lock)) as *mut qdf_spinlock));
}

// source line 39
unsafe extern "C" fn __dsc_driver_create(mut out_driver: *mut *mut dsc_driver) -> u32 {
    let mut driver: *mut dsc_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_driver);
    if (!(__dsc_assert(!(out_driver).is_null(), ((b"out_driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_create\0".as_ptr()) as *const u8), (((43 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    (*(out_driver)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_driver);
    driver = ((__qdf_mem_malloc((120u64), ((b"__dsc_driver_create\0".as_ptr()) as *const u8), (((48 as i32)) as u32))) as *mut dsc_driver);
    if (!(!(driver).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(driver)).lock)) as *mut qdf_spinlock), ((b"__dsc_driver_create\0".as_ptr()) as *const u8), (52 as i32));
    qdf_list_create((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s), (0 as u32));
    __dsc_trans_init((((&raw mut (*(driver)).trans)) as *mut dsc_trans));
    __dsc_ops_init((((&raw mut (*(driver)).ops)) as *mut dsc_ops));
    (*(out_driver)) = driver;
    return (0 as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_driver_create(mut out_driver: *mut *mut dsc_driver) -> u32 {
    let mut status: u32 = __dsc_driver_create(out_driver);
    return status;
}

// source line 71
unsafe extern "C" fn __dsc_driver_destroy(mut out_driver: *mut *mut dsc_driver) {
    let mut driver: *mut dsc_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_driver);
    if (!(__dsc_assert(!(out_driver).is_null(), ((b"out_driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_destroy\0".as_ptr()) as *const u8), (((75 as i32)) as u32)))) {
        return;
    }
    driver = (*(out_driver));
    if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_destroy\0".as_ptr()) as *const u8), (((79 as i32)) as u32)))) {
        return;
    }
    (*(out_driver)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_driver);
    __dsc_assert(qdf_list_empty((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s)), ((b"qdf_list_empty(&driver->psocs)\0".as_ptr()) as *const u8), ((b"__dsc_driver_destroy\0".as_ptr()) as *const u8), (((85 as i32)) as u32));
    '__kf_loop_1: while __dsc_trans_abort((((&raw mut (*(driver)).trans)) as *mut dsc_trans)) {
    }
    __dsc_ops_deinit((((&raw mut (*(driver)).ops)) as *mut dsc_ops));
    __dsc_trans_deinit((((&raw mut (*(driver)).trans)) as *mut dsc_trans));
    qdf_list_destroy((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s));
    qdf_spinlock_destroy((((&raw mut (*(driver)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((driver) as *mut core::ffi::c_void));
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_driver_destroy(mut out_driver: *mut *mut dsc_driver) {
    __dsc_driver_destroy(out_driver);
}

// source line 105
unsafe extern "C" fn __dsc_driver_trans_active_down_tree(mut driver: *mut dsc_driver) -> bool {
    let mut psoc: *mut dsc_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    let mut vdev: *mut dsc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    {
        psoc = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_psoc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsc_psoc = { {
}
(((((((((*(psoc)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_psoc) }; psoc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(psoc)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if __dsc_trans_active((((&raw mut (*(psoc)).trans)) as *mut dsc_trans)) {
                return ((1 as i32)) != 0;
            }
            {
                vdev = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dsc_vdev = { {
}
(((((((((*(vdev)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) }; vdev = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(vdev)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if __dsc_trans_active((((&raw mut (*(vdev)).trans)) as *mut dsc_trans)) {
                        return ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 125
unsafe extern "C" fn __dsc_driver_can_trans(mut driver: *mut dsc_driver) -> bool {
    return (((!(__dsc_trans_active_or_queued((((&raw mut (*(driver)).trans)) as *mut dsc_trans))))) && ((!(__dsc_driver_trans_active_down_tree(driver)))));
}

// source line 131
unsafe extern "C" fn __dsc_driver_can_trigger(mut driver: *mut dsc_driver) -> bool {
    return (((!(__dsc_trans_active((((&raw mut (*(driver)).trans)) as *mut dsc_trans))))) && ((!(__dsc_driver_trans_active_down_tree(driver)))));
}

// source line 138
unsafe extern "C" fn __dsc_driver_trans_start_nolock(mut driver: *mut dsc_driver, mut desc: *const u8) -> u32 {
    if (!(__dsc_driver_can_trans(driver))) {
        return (((3 as i32)) as u32);
    }
    return __dsc_trans_start((((&raw mut (*(driver)).trans)) as *mut dsc_trans), desc);
}

// source line 147
unsafe extern "C" fn __dsc_driver_trans_start(mut driver: *mut dsc_driver, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_trans_start\0".as_ptr()) as *const u8), (((151 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    if (!(__dsc_assert(!(desc).is_null(), ((b"desc\0".as_ptr()) as *const u8), ((b"__dsc_driver_trans_start\0".as_ptr()) as *const u8), (((154 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    __dsc_lock(driver);
    status = __dsc_driver_trans_start_nolock(driver, desc);
    __dsc_unlock(driver);
    return status;
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_driver_trans_start(mut driver: *mut dsc_driver, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    status = __dsc_driver_trans_start(driver, desc);
    if (((0 as u32)) != (status)) {
    }
    return status;
}

// source line 177
unsafe extern "C" fn __dsc_driver_trans_start_wait(mut driver: *mut dsc_driver, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tran: dsc_tran = core::mem::zeroed::<dsc_tran>();
    '__lbl_unlock: {
        tran = { let mut __init: dsc_tran = core::mem::zeroed();
__init.abort = ((0 as i32)) != 0;
__init };
        if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_trans_start_wait\0".as_ptr()) as *const u8), (((182 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        if (!(__dsc_assert(!(desc).is_null(), ((b"desc\0".as_ptr()) as *const u8), ((b"__dsc_driver_trans_start_wait\0".as_ptr()) as *const u8), (((185 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        __dsc_lock(driver);
        status = __dsc_driver_trans_start_nolock(driver, desc);
        if (((0 as u32)) == (status)) {
            break '__lbl_unlock;
        }
        status = __dsc_trans_queue((((&raw mut (*(driver)).trans)) as *mut dsc_trans), (((&raw mut (tran))) as *mut dsc_tran), desc);
        if (((0 as u32)) != (status)) {
            break '__lbl_unlock;
        }
        __dsc_unlock(driver);
        return __dsc_tran_wait((((&raw mut (tran))) as *mut dsc_tran));
    } // label: unlock
    __dsc_unlock(driver);
    return status;
    0 as u32
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_driver_trans_start_wait(mut driver: *mut dsc_driver, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    status = __dsc_driver_trans_start_wait(driver, desc);
    if (((0 as u32)) != (status)) {
    }
    return status;
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_driver_trans_trigger_checked(mut driver: *mut dsc_driver) -> bool {
    if (!(__dsc_trans_queued((((&raw mut (*(driver)).trans)) as *mut dsc_trans)))) {
        return ((0 as i32)) != 0;
    }
    if (!(__dsc_driver_can_trigger(driver))) {
        return ((1 as i32)) != 0;
    }
    return __dsc_trans_trigger((((&raw mut (*(driver)).trans)) as *mut dsc_trans));
}

// source line 234
unsafe extern "C" fn __dsc_driver_trigger_trans(mut driver: *mut dsc_driver) {
    let mut psoc: *mut dsc_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    let mut vdev: *mut dsc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    if __dsc_trans_trigger((((&raw mut (*(driver)).trans)) as *mut dsc_trans)) {
        return;
    }
    {
        psoc = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_psoc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsc_psoc = { {
}
(((((((((*(psoc)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_psoc) }; psoc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(psoc)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if __dsc_trans_trigger((((&raw mut (*(psoc)).trans)) as *mut dsc_trans)) {
                continue '__kf_loop_1;
            }
            {
                vdev = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dsc_vdev = { {
}
(((((((((*(vdev)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_vdev) }; vdev = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(vdev)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    __dsc_trans_trigger((((&raw mut (*(vdev)).trans)) as *mut dsc_trans));
                }
            }
        }
    }
}

// source line 251
unsafe extern "C" fn __dsc_driver_trans_stop(mut driver: *mut dsc_driver) {
    if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_trans_stop\0".as_ptr()) as *const u8), (((253 as i32)) as u32)))) {
        return;
    }
    __dsc_lock(driver);
    __dsc_trans_stop((((&raw mut (*(driver)).trans)) as *mut dsc_trans));
    __dsc_driver_trigger_trans(driver);
    __dsc_unlock(driver);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_driver_trans_stop(mut driver: *mut dsc_driver) {
    __dsc_driver_trans_stop(driver);
}

// source line 269
unsafe extern "C" fn __dsc_driver_assert_trans_protected(mut driver: *mut dsc_driver) {
    if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_assert_trans_protected\0".as_ptr()) as *const u8), (((271 as i32)) as u32)))) {
        return;
    }
    __dsc_lock(driver);
    __dsc_assert(__dsc_trans_active((((&raw mut (*(driver)).trans)) as *mut dsc_trans)), ((b"__dsc_trans_active(&driver->trans)\0".as_ptr()) as *const u8), ((b"__dsc_driver_assert_trans_protected\0".as_ptr()) as *const u8), (((275 as i32)) as u32));
    __dsc_unlock(driver);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_driver_assert_trans_protected(mut driver: *mut dsc_driver) {
    __dsc_driver_assert_trans_protected(driver);
}

// source line 285
unsafe extern "C" fn __dsc_driver_op_start(mut driver: *mut dsc_driver, mut func: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_unlock: {
        if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_op_start\0".as_ptr()) as *const u8), (((289 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        if (!(__dsc_assert(!(func).is_null(), ((b"func\0".as_ptr()) as *const u8), ((b"__dsc_driver_op_start\0".as_ptr()) as *const u8), (((292 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        __dsc_lock(driver);
        if (!(__dsc_driver_can_trans(driver))) {
            status = (((3 as i32)) as u32);
            break '__lbl_unlock;
        }
        status = __dsc_ops_insert((((&raw mut (*(driver)).ops)) as *mut dsc_ops), func);
    } // label: unlock
    __dsc_unlock(driver);
    return status;
    0 as u32
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dsc_driver_op_start(mut driver: *mut dsc_driver, mut func: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    status = __dsc_driver_op_start(driver, func);
    if (((0 as u32)) != (status)) {
    }
    return status;
}

// source line 322
unsafe extern "C" fn __dsc_driver_op_stop(mut driver: *mut dsc_driver, mut func: *const u8) {
    if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_op_stop\0".as_ptr()) as *const u8), (((324 as i32)) as u32)))) {
        return;
    }
    if (!(__dsc_assert(!(func).is_null(), ((b"func\0".as_ptr()) as *const u8), ((b"__dsc_driver_op_stop\0".as_ptr()) as *const u8), (((327 as i32)) as u32)))) {
        return;
    }
    __dsc_lock(driver);
    if __dsc_ops_remove((((&raw mut (*(driver)).ops)) as *mut dsc_ops), func) {
        qdf_event_set_all((((&raw mut ((*(driver)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock(driver);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dsc_driver_op_stop(mut driver: *mut dsc_driver, mut func: *const u8) {
    __dsc_driver_op_stop(driver, func);
}

// source line 341
unsafe extern "C" fn __dsc_driver_wait_for_ops(mut driver: *mut dsc_driver) {
    let mut psoc: *mut dsc_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    let mut wait: bool = false;
    if (!(__dsc_assert(!(driver).is_null(), ((b"driver\0".as_ptr()) as *const u8), ((b"__dsc_driver_wait_for_ops\0".as_ptr()) as *const u8), (((346 as i32)) as u32)))) {
        return;
    }
    __dsc_lock(driver);
    __dsc_assert((!(__dsc_driver_can_trans(driver))), ((b"!__dsc_driver_can_op(driver)\0".as_ptr()) as *const u8), ((b"__dsc_driver_wait_for_ops\0".as_ptr()) as *const u8), (((352 as i32)) as u32));
    wait = ((((*(driver)).ops).count) > ((0 as u32)));
    if wait {
        qdf_event_reset((((&raw mut ((*(driver)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock(driver);
    if wait {
        qdf_wait_single_event((((&raw mut ((*(driver)).ops).event)) as *mut qdf_evt), (0 as u32));
    }
    {
        psoc = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_psoc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsc_psoc = { {
}
(((((((((*(psoc)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_psoc) }; psoc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(psoc)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(driver)).psocs)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            dsc_psoc_wait_for_ops(psoc);
        }
    }
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_driver_wait_for_ops(mut driver: *mut dsc_driver) {
    __dsc_driver_wait_for_ops(driver);
}

