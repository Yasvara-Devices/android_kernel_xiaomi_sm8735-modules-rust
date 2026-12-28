// ===========================================================================
// LAYER 1: Module Core Logic — osif_vdev_sync
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/sync/src/osif_vdev_sync.c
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
    pub static mut __osif_vdev_sync_arr: [osif_vdev_sync; 9] = [unsafe { core::mem::zeroed() }; 9];
    pub static mut __osif_vdev_sync_lock: qdf_spinlock = unsafe { core::mem::zeroed() };
}
use __globals::__osif_vdev_sync_arr;
use __globals::__osif_vdev_sync_lock;

// source line 41
unsafe extern "C" fn osif_vdev_sync_lookup(mut net_dev: *mut net_device) -> *mut osif_vdev_sync {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            let mut vdev_sync: *mut osif_vdev_sync = ((((&raw mut (__osif_vdev_sync_arr))) as *mut osif_vdev_sync)).wrapping_offset((i) as isize);
            if (!((*(vdev_sync)).in_use)) {
                continue '__kf_loop_1;
            }
            if (((*(vdev_sync)).net_dev) == (net_dev)) {
                return vdev_sync;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_get_vdev_sync_arr() -> *mut osif_vdev_sync {
    return (((&raw mut (__osif_vdev_sync_arr))) as *mut osif_vdev_sync);
}

// source line 63
unsafe extern "C" fn osif_vdev_sync_get() -> *mut osif_vdev_sync {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            let mut vdev_sync: *mut osif_vdev_sync = ((((&raw mut (__osif_vdev_sync_arr))) as *mut osif_vdev_sync)).wrapping_offset((i) as isize);
            if (!((*(vdev_sync)).in_use)) {
                (*(vdev_sync)).in_use = ((1 as i32)) != 0;
                return vdev_sync;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
}

// source line 79
unsafe extern "C" fn osif_vdev_sync_put(mut vdev_sync: *mut osif_vdev_sync) {
    qdf_mem_zero(((vdev_sync) as *mut core::ffi::c_void), (((24u64)) as u32));
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_create(mut dev: *mut device, mut out_vdev_sync: *mut *mut osif_vdev_sync) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut status: u32 = 0 as u32;
    '__lbl_sync_put: {
        {
            if (!(!(dev).is_null())) {
            }
        }
        if (!(!(dev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            if (!(!(out_vdev_sync).is_null())) {
            }
        }
        if (!(!(out_vdev_sync).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"osif_vdev_sync_create\0".as_ptr()) as *const u8));
        vdev_sync = osif_vdev_sync_get();
        qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
        if (!(!(vdev_sync).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        status = osif_psoc_sync_dsc_vdev_create(dev, (((&raw mut (*(vdev_sync)).dsc_vdev)) as *mut *mut dsc_vdev));
        if (((0 as u32)) != (status)) {
            break '__lbl_sync_put;
        }
        (*(out_vdev_sync)) = vdev_sync;
        return (0 as i32);
    } // label: sync_put
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"osif_vdev_sync_create\0".as_ptr()) as *const u8));
    osif_vdev_sync_put(vdev_sync);
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_vdev_sync_create_and_trans(mut dev: *mut device, mut out_vdev_sync: *mut *mut osif_vdev_sync, mut desc: *const u8) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    '__lbl_sync_destroy: {
        errno = osif_vdev_sync_create(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync));
        if (errno) != 0 {
            return errno;
        }
        status = dsc_vdev_trans_start((*(vdev_sync)).dsc_vdev, desc);
        if (((0 as u32)) != (status)) {
            break '__lbl_sync_destroy;
        }
        (*(out_vdev_sync)) = vdev_sync;
        return (0 as i32);
    } // label: sync_destroy
    osif_vdev_sync_destroy(vdev_sync);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_destroy(mut vdev_sync: *mut osif_vdev_sync) {
    {
        if (!(!(vdev_sync).is_null())) {
        }
    }
    if (!(!(vdev_sync).is_null())) {
        return;
    }
    dsc_vdev_destroy((((&raw mut (*(vdev_sync)).dsc_vdev)) as *mut *mut dsc_vdev));
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"osif_vdev_sync_destroy\0".as_ptr()) as *const u8));
    osif_vdev_sync_put(vdev_sync);
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_register(mut net_dev: *mut net_device, mut vdev_sync: *mut osif_vdev_sync) {
    {
        if (!(!(net_dev).is_null())) {
        }
    }
    {
        if (!(!(vdev_sync).is_null())) {
        }
    }
    if (!(!(vdev_sync).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"osif_vdev_sync_register\0".as_ptr()) as *const u8));
    (*(vdev_sync)).net_dev = net_dev;
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_unregister(mut net_dev: *mut net_device) -> *mut osif_vdev_sync {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    {
        if (!(!(net_dev).is_null())) {
        }
    }
    if (!(!(net_dev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    }
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"osif_vdev_sync_unregister\0".as_ptr()) as *const u8));
    vdev_sync = osif_vdev_sync_lookup(net_dev);
    if !(vdev_sync).is_null() {
        (*(vdev_sync)).net_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    }
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
    return vdev_sync;
}

// source line 192
unsafe extern "C" fn __osif_vdev_sync_start_callback(mut net_dev: *mut net_device, mut out_vdev_sync: *mut *mut osif_vdev_sync, mut desc: *const u8, mut vdev_start_cb: Option<unsafe extern "C" fn(*mut dsc_vdev, *const u8) -> u32>) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    (*(out_vdev_sync)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    vdev_sync = osif_vdev_sync_lookup(net_dev);
    if (!(!(vdev_sync).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    (*(out_vdev_sync)) = vdev_sync;
    status = ((vdev_start_cb).unwrap_unchecked())((*(vdev_sync)).dsc_vdev, desc);
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 216
unsafe extern "C" fn __osif_vdev_sync_start_wait_callback(mut net_dev: *mut net_device, mut out_vdev_sync: *mut *mut osif_vdev_sync, mut desc: *const u8, mut vdev_start_cb: Option<unsafe extern "C" fn(*mut dsc_vdev, *const u8) -> u32>) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    (*(out_vdev_sync)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"__osif_vdev_sync_start_wait_callback\0".as_ptr()) as *const u8));
    vdev_sync = osif_vdev_sync_lookup(net_dev);
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
    if (!(!(vdev_sync).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    status = ((vdev_start_cb).unwrap_unchecked())((*(vdev_sync)).dsc_vdev, desc);
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    (*(out_vdev_sync)) = vdev_sync;
    return (0 as i32);
}

// source line 259
unsafe extern "C" fn osif_vdev_sync_wait_for_uptree_ops(mut vdev_sync: *mut osif_vdev_sync) {
    dsc_vdev_wait_for_uptree_ops((*(vdev_sync)).dsc_vdev);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_vdev_sync_trans_start(mut net_dev: *mut net_device, mut out_vdev_sync: *mut *mut osif_vdev_sync, mut desc: *const u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"__osif_vdev_sync_trans_start\0".as_ptr()) as *const u8));
    errno = __osif_vdev_sync_start_callback(net_dev, out_vdev_sync, desc, Some(dsc_vdev_trans_start));
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
    if (!((errno) != 0)) {
        osif_vdev_sync_wait_for_ops((*(out_vdev_sync)));
        osif_vdev_sync_wait_for_uptree_ops((*(out_vdev_sync)));
    }
    return errno;
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_vdev_sync_trans_start_wait(mut net_dev: *mut net_device, mut out_vdev_sync: *mut *mut osif_vdev_sync, mut desc: *const u8) -> i32 {
    let mut errno: i32 = __osif_vdev_sync_start_wait_callback(net_dev, out_vdev_sync, desc, Some(dsc_vdev_trans_start_wait));
    if (!((errno) != 0)) {
        osif_vdev_sync_wait_for_ops((*(out_vdev_sync)));
        osif_vdev_sync_wait_for_uptree_ops((*(out_vdev_sync)));
    }
    return errno;
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_trans_stop(mut vdev_sync: *mut osif_vdev_sync) {
    dsc_vdev_trans_stop((*(vdev_sync)).dsc_vdev);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_assert_trans_protected(mut net_dev: *mut net_device) {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"osif_vdev_sync_assert_trans_protected\0".as_ptr()) as *const u8));
    vdev_sync = osif_vdev_sync_lookup(net_dev);
    {
        if (!(!(vdev_sync).is_null())) {
        }
    }
    if !(vdev_sync).is_null() {
        dsc_vdev_assert_trans_protected((*(vdev_sync)).dsc_vdev);
    }
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_vdev_sync_op_start(mut net_dev: *mut net_device, mut out_vdev_sync: *mut *mut osif_vdev_sync, mut func: *const u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"__osif_vdev_sync_op_start\0".as_ptr()) as *const u8));
    errno = __osif_vdev_sync_start_callback(net_dev, out_vdev_sync, func, Some(_dsc_vdev_op_start));
    qdf_spin_unlock_bh((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
    return errno;
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_vdev_sync_op_stop(mut vdev_sync: *mut osif_vdev_sync, mut func: *const u8) {
    _dsc_vdev_op_stop((*(vdev_sync)).dsc_vdev, func);
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_wait_for_ops(mut vdev_sync: *mut osif_vdev_sync) {
    dsc_vdev_wait_for_ops((*(vdev_sync)).dsc_vdev);
}

// source line 346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_init() {
    qdf_spinlock_create((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock), ((b"osif_vdev_sync_init\0".as_ptr()) as *const u8), (348 as i32));
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_sync_deinit() {
    qdf_spinlock_destroy((((&raw mut (__osif_vdev_sync_lock))) as *mut qdf_spinlock));
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_get_cached_cmd(mut vdev_sync: *mut osif_vdev_sync) -> u8 {
    return dsc_vdev_get_cached_cmd((*(vdev_sync)).dsc_vdev);
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_cache_command(mut vdev_sync: *mut osif_vdev_sync, mut cmd_id: u8) {
    dsc_vdev_cache_command((*(vdev_sync)).dsc_vdev, cmd_id);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Set cache cmd to %d\0".as_ptr()) as *const u8), ((cmd_id) as i32));
}

