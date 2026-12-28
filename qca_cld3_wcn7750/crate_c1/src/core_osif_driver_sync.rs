// ===========================================================================
// LAYER 1: Module Core Logic — osif_driver_sync
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/sync/src/osif_driver_sync.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut __osif_driver_sync: osif_driver_sync = unsafe { core::mem::zeroed() };
    pub static mut __osif_driver_sync_lock: qdf_spinlock = unsafe { core::mem::zeroed() };
}
use __globals::__osif_driver_sync;
use __globals::__osif_driver_sync_lock;

// source line 50
unsafe extern "C" fn osif_driver_sync_lookup() -> *mut osif_driver_sync {
    if (!((__osif_driver_sync).is_registered)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    }
    return (((&raw mut (__osif_driver_sync))) as *mut osif_driver_sync);
}

// source line 58
unsafe extern "C" fn osif_driver_sync_get() -> *mut osif_driver_sync {
    if (__osif_driver_sync).in_use {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    }
    (__osif_driver_sync).in_use = ((1 as i32)) != 0;
    return (((&raw mut (__osif_driver_sync))) as *mut osif_driver_sync);
}

// source line 68
unsafe extern "C" fn osif_driver_sync_put(mut driver_sync: *mut osif_driver_sync) {
    qdf_mem_zero(((driver_sync) as *mut core::ffi::c_void), (((16u64)) as u32));
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_create(mut out_driver_sync: *mut *mut osif_driver_sync) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut driver_sync: *mut osif_driver_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    '__lbl_sync_put: {
        {
            if (!(!(out_driver_sync).is_null())) {
            }
        }
        if (!(!(out_driver_sync).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_create\0".as_ptr()) as *const u8));
        driver_sync = osif_driver_sync_get();
        qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
        if (!(!(driver_sync).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        status = dsc_driver_create((((&raw mut (*(driver_sync)).dsc_driver)) as *mut *mut dsc_driver));
        if (((0 as u32)) != (status)) {
            break '__lbl_sync_put;
        }
        (*(out_driver_sync)) = driver_sync;
        return (0 as i32);
    } // label: sync_put
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_create\0".as_ptr()) as *const u8));
    osif_driver_sync_put(driver_sync);
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_driver_sync_create_and_trans(mut out_driver_sync: *mut *mut osif_driver_sync, mut desc: *const u8) -> i32 {
    let mut driver_sync: *mut osif_driver_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    '__lbl_sync_destroy: {
        errno = osif_driver_sync_create((((&raw mut (driver_sync))) as *mut *mut osif_driver_sync));
        if (errno) != 0 {
            return errno;
        }
        status = dsc_driver_trans_start((*(driver_sync)).dsc_driver, desc);
        if (((0 as u32)) != (status)) {
            break '__lbl_sync_destroy;
        }
        (*(out_driver_sync)) = driver_sync;
        return (0 as i32);
    } // label: sync_destroy
    osif_driver_sync_destroy(driver_sync);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_destroy(mut driver_sync: *mut osif_driver_sync) {
    {
        if (!(!(driver_sync).is_null())) {
        }
    }
    if (!(!(driver_sync).is_null())) {
        return;
    }
    dsc_driver_destroy((((&raw mut (*(driver_sync)).dsc_driver)) as *mut *mut dsc_driver));
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_destroy\0".as_ptr()) as *const u8));
    osif_driver_sync_put(driver_sync);
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_register(mut driver_sync: *mut osif_driver_sync) {
    {
        if (!(!(driver_sync).is_null())) {
        }
    }
    if (!(!(driver_sync).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_register\0".as_ptr()) as *const u8));
    (*(driver_sync)).is_registered = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_unregister() -> *mut osif_driver_sync {
    let mut driver_sync: *mut osif_driver_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_unregister\0".as_ptr()) as *const u8));
    driver_sync = osif_driver_sync_lookup();
    if !(driver_sync).is_null() {
        (*(driver_sync)).is_registered = ((0 as i32)) != 0;
    }
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
    return driver_sync;
}

// source line 170
unsafe extern "C" fn __osif_driver_sync_start_callback(mut out_driver_sync: *mut *mut osif_driver_sync, mut desc: *const u8, mut driver_start_cb: Option<unsafe extern "C" fn(*mut dsc_driver, *const u8) -> u32>) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut driver_sync: *mut osif_driver_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    (*(out_driver_sync)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    driver_sync = osif_driver_sync_lookup();
    if (!(!(driver_sync).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    status = ((driver_start_cb).unwrap_unchecked())((*(driver_sync)).dsc_driver, desc);
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    (*(out_driver_sync)) = driver_sync;
    return (0 as i32);
}

// source line 193
unsafe extern "C" fn __osif_driver_sync_start_wait_callback(mut out_driver_sync: *mut *mut osif_driver_sync, mut desc: *const u8, mut driver_start_cb: Option<unsafe extern "C" fn(*mut dsc_driver, *const u8) -> u32>) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut driver_sync: *mut osif_driver_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    (*(out_driver_sync)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"__osif_driver_sync_start_wait_callback\0".as_ptr()) as *const u8));
    driver_sync = osif_driver_sync_lookup();
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
    if (!(!(driver_sync).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    status = ((driver_start_cb).unwrap_unchecked())((*(driver_sync)).dsc_driver, desc);
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    (*(out_driver_sync)) = driver_sync;
    return (0 as i32);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_driver_sync_trans_start(mut out_driver_sync: *mut *mut osif_driver_sync, mut desc: *const u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"__osif_driver_sync_trans_start\0".as_ptr()) as *const u8));
    errno = __osif_driver_sync_start_callback(out_driver_sync, desc, Some(dsc_driver_trans_start));
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
    return errno;
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_driver_sync_trans_start_wait(mut out_driver_sync: *mut *mut osif_driver_sync, mut desc: *const u8) -> i32 {
    let mut errno: i32 = __osif_driver_sync_start_wait_callback(out_driver_sync, desc, Some(dsc_driver_trans_start_wait));
    return errno;
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_trans_stop(mut driver_sync: *mut osif_driver_sync) {
    dsc_driver_trans_stop((*(driver_sync)).dsc_driver);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_assert_trans_protected() {
    let mut driver_sync: *mut osif_driver_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_assert_trans_protected\0".as_ptr()) as *const u8));
    driver_sync = osif_driver_sync_lookup();
    {
        if (!(!(driver_sync).is_null())) {
        }
    }
    if !(driver_sync).is_null() {
        dsc_driver_assert_trans_protected((*(driver_sync)).dsc_driver);
    }
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_driver_sync_op_start(mut out_driver_sync: *mut *mut osif_driver_sync, mut func: *const u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"__osif_driver_sync_op_start\0".as_ptr()) as *const u8));
    errno = __osif_driver_sync_start_callback(out_driver_sync, func, Some(_dsc_driver_op_start));
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
    return errno;
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_driver_sync_op_stop(mut driver_sync: *mut osif_driver_sync, mut func: *const u8) {
    _dsc_driver_op_stop((*(driver_sync)).dsc_driver, func);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_wait_for_ops(mut driver_sync: *mut osif_driver_sync) {
    dsc_driver_wait_for_ops((*(driver_sync)).dsc_driver);
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_init() {
    qdf_spinlock_create((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_init\0".as_ptr()) as *const u8), (288 as i32));
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_deinit() {
    qdf_spinlock_destroy((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
}

// source line 297
unsafe extern "C" fn __osif_driver_sync_dsc_psoc_create(mut out_dsc_psoc: *mut *mut dsc_psoc) -> u32 {
    let mut driver_sync: *mut osif_driver_sync = osif_driver_sync_lookup();
    if (!(!(driver_sync).is_null())) {
        return (((4 as i32)) as u32);
    }
    return dsc_psoc_create((*(driver_sync)).dsc_driver, out_dsc_psoc);
}

// source line 308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_driver_sync_dsc_psoc_create(mut out_dsc_psoc: *mut *mut dsc_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock), ((b"osif_driver_sync_dsc_psoc_create\0".as_ptr()) as *const u8));
    status = __osif_driver_sync_dsc_psoc_create(out_dsc_psoc);
    qdf_spin_unlock_bh((((&raw mut (__osif_driver_sync_lock))) as *mut qdf_spinlock));
    return status;
}

