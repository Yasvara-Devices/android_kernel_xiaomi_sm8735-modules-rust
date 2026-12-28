// ===========================================================================
// LAYER 1: Module Core Logic — osif_psoc_sync
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/sync/src/osif_psoc_sync.c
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
    pub static mut __osif_psoc_sync_arr: [osif_psoc_sync; 1] = [unsafe { core::mem::zeroed() }; 1];
    pub static mut __osif_psoc_sync_lock: qdf_spinlock = unsafe { core::mem::zeroed() };
}
use __globals::__osif_psoc_sync_arr;
use __globals::__osif_psoc_sync_lock;

// source line 52
unsafe extern "C" fn osif_psoc_sync_lookup(mut dev: *mut device) -> *mut osif_psoc_sync {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            let mut psoc_sync: *mut osif_psoc_sync = ((((&raw mut (__osif_psoc_sync_arr))) as *mut osif_psoc_sync)).wrapping_offset((i) as isize);
            if (!((*(psoc_sync)).in_use)) {
                continue '__kf_loop_1;
            }
            if (((*(psoc_sync)).dev) == (dev)) {
                return psoc_sync;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
}

// source line 69
unsafe extern "C" fn osif_psoc_sync_get() -> *mut osif_psoc_sync {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            let mut psoc_sync: *mut osif_psoc_sync = ((((&raw mut (__osif_psoc_sync_arr))) as *mut osif_psoc_sync)).wrapping_offset((i) as isize);
            if (!((*(psoc_sync)).in_use)) {
                (*(psoc_sync)).in_use = ((1 as i32)) != 0;
                return psoc_sync;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
}

// source line 85
unsafe extern "C" fn osif_psoc_sync_put(mut psoc_sync: *mut osif_psoc_sync) {
    qdf_mem_zero(((psoc_sync) as *mut core::ffi::c_void), (((24u64)) as u32));
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_create(mut out_psoc_sync: *mut *mut osif_psoc_sync) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    '__lbl_sync_put: {
        {
            if (!(!(out_psoc_sync).is_null())) {
            }
        }
        if (!(!(out_psoc_sync).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_create\0".as_ptr()) as *const u8));
        psoc_sync = osif_psoc_sync_get();
        qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
        if (!(!(psoc_sync).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        status = osif_driver_sync_dsc_psoc_create((((&raw mut (*(psoc_sync)).dsc_psoc)) as *mut *mut dsc_psoc));
        if (((0 as u32)) != (status)) {
            break '__lbl_sync_put;
        }
        (*(out_psoc_sync)) = psoc_sync;
        return (0 as i32);
    } // label: sync_put
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_create\0".as_ptr()) as *const u8));
    osif_psoc_sync_put(psoc_sync);
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_psoc_sync_create_and_trans(mut out_psoc_sync: *mut *mut osif_psoc_sync, mut desc: *const u8) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    '__lbl_sync_destroy: {
        errno = osif_psoc_sync_create((((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync));
        if (errno) != 0 {
            return errno;
        }
        status = dsc_psoc_trans_start((*(psoc_sync)).dsc_psoc, desc);
        if (((0 as u32)) != (status)) {
            break '__lbl_sync_destroy;
        }
        (*(out_psoc_sync)) = psoc_sync;
        return (0 as i32);
    } // label: sync_destroy
    osif_psoc_sync_destroy(psoc_sync);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_destroy(mut psoc_sync: *mut osif_psoc_sync) {
    {
        if (!(!(psoc_sync).is_null())) {
        }
    }
    if (!(!(psoc_sync).is_null())) {
        return;
    }
    dsc_psoc_destroy((((&raw mut (*(psoc_sync)).dsc_psoc)) as *mut *mut dsc_psoc));
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_destroy\0".as_ptr()) as *const u8));
    osif_psoc_sync_put(psoc_sync);
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_register(mut dev: *mut device, mut psoc_sync: *mut osif_psoc_sync) {
    {
        if (!(!(dev).is_null())) {
        }
    }
    {
        if (!(!(psoc_sync).is_null())) {
        }
    }
    if (!(!(psoc_sync).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_register\0".as_ptr()) as *const u8));
    (*(psoc_sync)).dev = dev;
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_unregister(mut dev: *mut device) -> *mut osif_psoc_sync {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    {
        if (!(!(dev).is_null())) {
        }
    }
    if (!(!(dev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    }
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_unregister\0".as_ptr()) as *const u8));
    psoc_sync = osif_psoc_sync_lookup(dev);
    if !(psoc_sync).is_null() {
        (*(psoc_sync)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
    return psoc_sync;
}

// source line 192
unsafe extern "C" fn __osif_psoc_sync_start_callback(mut dev: *mut device, mut out_psoc_sync: *mut *mut osif_psoc_sync, mut desc: *const u8, mut psoc_start_cb: Option<unsafe extern "C" fn(*mut dsc_psoc, *const u8) -> u32>) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    (*(out_psoc_sync)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    psoc_sync = osif_psoc_sync_lookup(dev);
    if (!(!(psoc_sync).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    status = ((psoc_start_cb).unwrap_unchecked())((*(psoc_sync)).dsc_psoc, desc);
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    (*(out_psoc_sync)) = psoc_sync;
    return (0 as i32);
}

// source line 216
unsafe extern "C" fn __osif_psoc_sync_start_wait_callback(mut dev: *mut device, mut out_psoc_sync: *mut *mut osif_psoc_sync, mut desc: *const u8, mut psoc_start_cb: Option<unsafe extern "C" fn(*mut dsc_psoc, *const u8) -> u32>) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    (*(out_psoc_sync)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"__osif_psoc_sync_start_wait_callback\0".as_ptr()) as *const u8));
    psoc_sync = osif_psoc_sync_lookup(dev);
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
    if (!(!(psoc_sync).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    status = ((psoc_start_cb).unwrap_unchecked())((*(psoc_sync)).dsc_psoc, desc);
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    (*(out_psoc_sync)) = psoc_sync;
    return (0 as i32);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_psoc_sync_trans_start(mut dev: *mut device, mut out_psoc_sync: *mut *mut osif_psoc_sync, mut desc: *const u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"__osif_psoc_sync_trans_start\0".as_ptr()) as *const u8));
    errno = __osif_psoc_sync_start_callback(dev, out_psoc_sync, desc, Some(dsc_psoc_trans_start));
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
    return errno;
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_psoc_sync_trans_start_wait(mut dev: *mut device, mut out_psoc_sync: *mut *mut osif_psoc_sync, mut desc: *const u8) -> i32 {
    let mut errno: i32 = __osif_psoc_sync_start_wait_callback(dev, out_psoc_sync, desc, Some(dsc_psoc_trans_start_wait));
    return errno;
}

// source line 268
unsafe extern "C" fn __assert_trans_cb(mut dsc_psoc: *mut dsc_psoc, mut desc: *const u8) -> u32 {
    dsc_psoc_assert_trans_protected(dsc_psoc);
    return (0 as u32);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_trans_resume(mut dev: *mut device, mut out_psoc_sync: *mut *mut osif_psoc_sync) -> i32 {
    let mut errno: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_trans_resume\0".as_ptr()) as *const u8));
    errno = __osif_psoc_sync_start_callback(dev, out_psoc_sync, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), Some(__assert_trans_cb));
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
    return errno;
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_trans_stop(mut psoc_sync: *mut osif_psoc_sync) {
    dsc_psoc_trans_stop((*(psoc_sync)).dsc_psoc);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_assert_trans_protected(mut dev: *mut device) {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_assert_trans_protected\0".as_ptr()) as *const u8));
    psoc_sync = osif_psoc_sync_lookup(dev);
    {
        if (!(!(psoc_sync).is_null())) {
        }
    }
    if !(psoc_sync).is_null() {
        dsc_psoc_assert_trans_protected((*(psoc_sync)).dsc_psoc);
    }
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_psoc_sync_op_start(mut dev: *mut device, mut out_psoc_sync: *mut *mut osif_psoc_sync, mut func: *const u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"__osif_psoc_sync_op_start\0".as_ptr()) as *const u8));
    errno = __osif_psoc_sync_start_callback(dev, out_psoc_sync, func, Some(_dsc_psoc_op_start));
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
    if (errno) != 0 {
    }
    return errno;
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_psoc_sync_op_stop(mut psoc_sync: *mut osif_psoc_sync, mut func: *const u8) {
    _dsc_psoc_op_stop((*(psoc_sync)).dsc_psoc, func);
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_wait_for_ops(mut psoc_sync: *mut osif_psoc_sync) {
    dsc_psoc_wait_for_ops((*(psoc_sync)).dsc_psoc);
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_init() {
    qdf_spinlock_create((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_init\0".as_ptr()) as *const u8), (336 as i32));
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_deinit() {
    qdf_spinlock_destroy((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
}

// source line 345
unsafe extern "C" fn __osif_psoc_sync_dsc_vdev_create(mut dev: *mut device, mut out_dsc_vdev: *mut *mut dsc_vdev) -> u32 {
    let mut psoc_sync: *mut osif_psoc_sync = osif_psoc_sync_lookup(dev);
    if (!(!(psoc_sync).is_null())) {
        return (((4 as i32)) as u32);
    }
    return dsc_vdev_create((*(psoc_sync)).dsc_psoc, out_dsc_vdev);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_psoc_sync_dsc_vdev_create(mut dev: *mut device, mut out_dsc_vdev: *mut *mut dsc_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock), ((b"osif_psoc_sync_dsc_vdev_create\0".as_ptr()) as *const u8));
    status = __osif_psoc_sync_dsc_vdev_create(dev, out_dsc_vdev);
    qdf_spin_unlock_bh((((&raw mut (__osif_psoc_sync_lock))) as *mut qdf_spinlock));
    return status;
}

