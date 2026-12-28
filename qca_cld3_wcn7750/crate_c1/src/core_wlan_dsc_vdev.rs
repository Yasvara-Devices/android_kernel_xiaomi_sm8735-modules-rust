// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dsc_vdev
// Source: qcom/opensource/wlan/qcacld-3.0/components/dsc/src/wlan_dsc_vdev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
unsafe extern "C" fn __dsc_vdev_create(mut psoc: *mut dsc_psoc, mut out_vdev: *mut *mut dsc_vdev) -> u32 {
    let mut vdev: *mut dsc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    if (!(__dsc_assert(!(psoc).is_null(), ((b"psoc\0".as_ptr()) as *const u8), ((b"__dsc_vdev_create\0".as_ptr()) as *const u8), (((36 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    if (!(__dsc_assert(!(out_vdev).is_null(), ((b"out_vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_create\0".as_ptr()) as *const u8), (((39 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    (*(out_vdev)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    vdev = ((__qdf_talloc_fl(((psoc) as *const core::ffi::c_void), (112u64), ((b"__dsc_vdev_create\0".as_ptr()) as *const u8), (((44 as i32)) as u16))) as *mut dsc_vdev);
    if (!(!(vdev).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(vdev)).psoc = psoc;
    __dsc_trans_init((((&raw mut (*(vdev)).trans)) as *mut dsc_trans));
    __dsc_ops_init((((&raw mut (*(vdev)).ops)) as *mut dsc_ops));
    __dsc_lock((*((*(vdev)).psoc)).driver);
    qdf_list_insert_back((((&raw mut (*(psoc)).vdevs)) as *mut qdf_list_s), (((&raw mut (*(vdev)).node)) as *mut list_head));
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    (*(out_vdev)) = vdev;
    return (0 as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_create(mut psoc: *mut dsc_psoc, mut out_vdev: *mut *mut dsc_vdev) -> u32 {
    let mut status: u32 = __dsc_vdev_create(psoc, out_vdev);
    return status;
}

// source line 72
unsafe extern "C" fn __dsc_vdev_destroy(mut out_vdev: *mut *mut dsc_vdev) {
    let mut vdev: *mut dsc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    if (!(__dsc_assert(!(out_vdev).is_null(), ((b"out_vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_destroy\0".as_ptr()) as *const u8), (((76 as i32)) as u32)))) {
        return;
    }
    vdev = (*(out_vdev));
    if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_destroy\0".as_ptr()) as *const u8), (((80 as i32)) as u32)))) {
        return;
    }
    (*(out_vdev)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_vdev);
    '__kf_loop_1: while __dsc_trans_abort((((&raw mut (*(vdev)).trans)) as *mut dsc_trans)) {
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    qdf_list_remove_node((((&raw mut (*((*(vdev)).psoc)).vdevs)) as *mut qdf_list_s), (((&raw mut (*(vdev)).node)) as *mut list_head));
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    __dsc_ops_deinit((((&raw mut (*(vdev)).ops)) as *mut dsc_ops));
    __dsc_trans_deinit((((&raw mut (*(vdev)).trans)) as *mut dsc_trans));
    (*(vdev)).psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_psoc);
    {
        __qdf_tfree_fl(((vdev) as *mut core::ffi::c_void), ((b"__dsc_vdev_destroy\0".as_ptr()) as *const u8), (((99 as i32)) as u16));
        vdev = (((((1 as i32)) as *mut core::ffi::c_void)) as *mut dsc_vdev);
    }
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_destroy(mut out_vdev: *mut *mut dsc_vdev) {
    __dsc_vdev_destroy(out_vdev);
}

// source line 107
unsafe extern "C" fn __dsc_vdev_wait_for_uptree_ops(mut vdev: *mut dsc_vdev) {
    let mut wait: bool = false;
    if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_wait_for_uptree_ops\0".as_ptr()) as *const u8), (((111 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    wait = ((((*((*(vdev)).psoc)).ops).count) > ((0 as u32)));
    if wait {
        qdf_event_reset((((&raw mut ((*((*(vdev)).psoc)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    if wait {
        qdf_wait_single_event((((&raw mut ((*((*(vdev)).psoc)).ops).event)) as *mut qdf_evt), (0 as u32));
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    wait = ((((*((*((*(vdev)).psoc)).driver)).ops).count) > ((0 as u32)));
    if wait {
        qdf_event_reset((((&raw mut ((*((*((*(vdev)).psoc)).driver)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    if wait {
        qdf_wait_single_event((((&raw mut ((*((*((*(vdev)).psoc)).driver)).ops).event)) as *mut qdf_evt), (0 as u32));
    }
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_wait_for_uptree_ops(mut vdev: *mut dsc_vdev) {
    __dsc_vdev_wait_for_uptree_ops(vdev);
}

// source line 168
unsafe extern "C" fn __dsc_vdev_can_trans(mut vdev: *mut dsc_vdev) -> u32 {
    if __dsc_trans_active_or_queued((((&raw mut (*((*((*(vdev)).psoc)).driver)).trans)) as *mut dsc_trans)) {
        return (((4 as i32)) as u32);
    }
    if qdf_is_recovering() {
        return (((4 as i32)) as u32);
    }
    if __dsc_trans_active_or_queued((((&raw mut (*((*(vdev)).psoc)).trans)) as *mut dsc_trans)) {
        if qdf_is_driver_unloading() {
            return (((4 as i32)) as u32);
        } else {
            return (((8 as i32)) as u32);
        }
    }
    if __dsc_trans_active_or_queued((((&raw mut (*(vdev)).trans)) as *mut dsc_trans)) {
        return (((8 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 196
unsafe extern "C" fn __dsc_vdev_trans_start_nolock(mut vdev: *mut dsc_vdev, mut desc: *const u8) -> u32 {
    let mut status: u32 = (0 as u32);
    status = __dsc_vdev_can_trans(vdev);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return __dsc_trans_start((((&raw mut (*(vdev)).trans)) as *mut dsc_trans), desc);
}

// source line 208
unsafe extern "C" fn __dsc_vdev_trans_start(mut vdev: *mut dsc_vdev, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_trans_start\0".as_ptr()) as *const u8), (((212 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    if (!(__dsc_assert(!(desc).is_null(), ((b"desc\0".as_ptr()) as *const u8), ((b"__dsc_vdev_trans_start\0".as_ptr()) as *const u8), (((215 as i32)) as u32)))) {
        return (((4 as i32)) as u32);
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    status = __dsc_vdev_trans_start_nolock(vdev, desc);
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    return status;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_trans_start(mut vdev: *mut dsc_vdev, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    status = __dsc_vdev_trans_start(vdev, desc);
    if (((0 as u32)) != (status)) {
    }
    return status;
}

// source line 238
unsafe extern "C" fn __dsc_vdev_trans_start_wait(mut vdev: *mut dsc_vdev, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tran: dsc_tran = core::mem::zeroed::<dsc_tran>();
    '__lbl_unlock: {
        tran = { let mut __init: dsc_tran = core::mem::zeroed();
__init.abort = ((0 as i32)) != 0;
__init };
        if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_trans_start_wait\0".as_ptr()) as *const u8), (((243 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        if (!(__dsc_assert(!(desc).is_null(), ((b"desc\0".as_ptr()) as *const u8), ((b"__dsc_vdev_trans_start_wait\0".as_ptr()) as *const u8), (((246 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        __dsc_lock((*((*(vdev)).psoc)).driver);
        status = __dsc_vdev_trans_start_nolock(vdev, desc);
        if (((((0 as u32)) == (status))) || (((status) == ((((4 as i32)) as u32))))) {
            break '__lbl_unlock;
        }
        status = __dsc_trans_queue((((&raw mut (*(vdev)).trans)) as *mut dsc_trans), (((&raw mut (tran))) as *mut dsc_tran), desc);
        if (((0 as u32)) != (status)) {
            break '__lbl_unlock;
        }
        __dsc_unlock((*((*(vdev)).psoc)).driver);
        return __dsc_tran_wait((((&raw mut (tran))) as *mut dsc_tran));
    } // label: unlock
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    return status;
    0 as u32
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_trans_start_wait(mut vdev: *mut dsc_vdev, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    status = __dsc_vdev_trans_start_wait(vdev, desc);
    if (((0 as u32)) != (status)) {
    }
    return status;
}

// source line 282
unsafe extern "C" fn __dsc_vdev_trigger_trans(mut vdev: *mut dsc_vdev) {
    if __dsc_driver_trans_trigger_checked((*((*(vdev)).psoc)).driver) {
        return;
    }
    if __dsc_psoc_trans_trigger_checked((*(vdev)).psoc) {
        return;
    }
    __dsc_trans_trigger((((&raw mut (*(vdev)).trans)) as *mut dsc_trans));
}

// source line 293
unsafe extern "C" fn __dsc_vdev_trans_stop(mut vdev: *mut dsc_vdev) {
    if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_trans_stop\0".as_ptr()) as *const u8), (((295 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    __dsc_trans_stop((((&raw mut (*(vdev)).trans)) as *mut dsc_trans));
    __dsc_vdev_trigger_trans(vdev);
    __dsc_unlock((*((*(vdev)).psoc)).driver);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_trans_stop(mut vdev: *mut dsc_vdev) {
    __dsc_vdev_trans_stop(vdev);
}

// source line 311
unsafe extern "C" fn __dsc_vdev_assert_trans_protected(mut vdev: *mut dsc_vdev) {
    if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_assert_trans_protected\0".as_ptr()) as *const u8), (((313 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    __dsc_assert((((((((__dsc_trans_active((((&raw mut (*(vdev)).trans)) as *mut dsc_trans))) as i32)) != 0) || ((((__dsc_trans_active((((&raw mut (*((*(vdev)).psoc)).trans)) as *mut dsc_trans))) as i32)) != 0))) || ((((__dsc_trans_active((((&raw mut (*((*((*(vdev)).psoc)).driver)).trans)) as *mut dsc_trans))) as i32)) != 0)), ((b"__dsc_trans_active(&vdev->trans) || __dsc_trans_active(&vdev->psoc->trans) || __dsc_trans_active(&vdev->psoc->driver->trans)\0".as_ptr()) as *const u8), ((b"__dsc_vdev_assert_trans_protected\0".as_ptr()) as *const u8), (((319 as i32)) as u32));
    __dsc_unlock((*((*(vdev)).psoc)).driver);
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_assert_trans_protected(mut vdev: *mut dsc_vdev) {
    __dsc_vdev_assert_trans_protected(vdev);
}

// source line 328
unsafe extern "C" fn __dsc_vdev_op_start(mut vdev: *mut dsc_vdev, mut func: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_unlock: {
        if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_op_start\0".as_ptr()) as *const u8), (((332 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        if (!(__dsc_assert(!(func).is_null(), ((b"func\0".as_ptr()) as *const u8), ((b"__dsc_vdev_op_start\0".as_ptr()) as *const u8), (((335 as i32)) as u32)))) {
            return (((4 as i32)) as u32);
        }
        __dsc_lock((*((*(vdev)).psoc)).driver);
        status = __dsc_vdev_can_trans(vdev);
        if (((0 as u32)) != (status)) {
            break '__lbl_unlock;
        }
        status = __dsc_ops_insert((((&raw mut (*(vdev)).ops)) as *mut dsc_ops), func);
    } // label: unlock
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    return status;
    0 as u32
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dsc_vdev_op_start(mut vdev: *mut dsc_vdev, mut func: *const u8) -> u32 {
    let mut status: u32 = __dsc_vdev_op_start(vdev, func);
    return status;
}

// source line 365
unsafe extern "C" fn __dsc_vdev_op_stop(mut vdev: *mut dsc_vdev, mut func: *const u8) {
    if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_op_stop\0".as_ptr()) as *const u8), (((367 as i32)) as u32)))) {
        return;
    }
    if (!(__dsc_assert(!(func).is_null(), ((b"func\0".as_ptr()) as *const u8), ((b"__dsc_vdev_op_stop\0".as_ptr()) as *const u8), (((370 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    if __dsc_ops_remove((((&raw mut (*(vdev)).ops)) as *mut dsc_ops), func) {
        qdf_event_set_all((((&raw mut ((*(vdev)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock((*((*(vdev)).psoc)).driver);
}

// source line 379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dsc_vdev_op_stop(mut vdev: *mut dsc_vdev, mut func: *const u8) {
    __dsc_vdev_op_stop(vdev, func);
}

// source line 387
unsafe extern "C" fn __dsc_vdev_wait_for_ops(mut vdev: *mut dsc_vdev) {
    let mut wait: bool = false;
    if (!(__dsc_assert(!(vdev).is_null(), ((b"vdev\0".as_ptr()) as *const u8), ((b"__dsc_vdev_wait_for_ops\0".as_ptr()) as *const u8), (((391 as i32)) as u32)))) {
        return;
    }
    __dsc_lock((*((*(vdev)).psoc)).driver);
    wait = ((((*(vdev)).ops).count) > ((0 as u32)));
    if wait {
        qdf_event_reset((((&raw mut ((*(vdev)).ops).event)) as *mut qdf_evt));
    }
    __dsc_unlock((*((*(vdev)).psoc)).driver);
    if wait {
        qdf_wait_single_event((((&raw mut ((*(vdev)).ops).event)) as *mut qdf_evt), (0 as u32));
    }
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_wait_for_ops(mut vdev: *mut dsc_vdev) {
    __dsc_vdev_wait_for_ops(vdev);
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_get_cached_cmd(mut vdev: *mut dsc_vdev) -> u8 {
    return (*(vdev)).nb_cmd_during_ssr;
}

// source line 416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsc_vdev_cache_command(mut vdev: *mut dsc_vdev, mut cmd_id: u8) {
    (*(vdev)).nb_cmd_during_ssr = cmd_id;
}

