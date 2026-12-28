// ===========================================================================
// LAYER 1: Module Core Logic — dp_bridge_hpd
// Source: qcom/opensource/display-drivers/msm/dp/dp_bridge_hpd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
unsafe extern "C" fn dp_bridge_hpd_connect(mut bridge_hpd: *mut dp_bridge_hpd_private, mut hpd: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(bridge_hpd).is_null())) {
            { {
}
_printk(((b"\x013[drm-dp] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"dp_bridge_hpd_connect\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(bridge_hpd)).base).hpd_high = hpd;
        ((*(bridge_hpd)).base).alt_mode_cfg_done = hpd;
        ((*(bridge_hpd)).base).hpd_irq = ((0 as i32)) != 0;
        if (((((!(!((*(bridge_hpd)).cb).is_null()))) || ((!(((*((*(bridge_hpd)).cb)).configure).is_some()))))) || ((!(((*((*(bridge_hpd)).cb)).disconnect).is_some())))) {
            { {
}
_printk(((b"\x013[drm-dp] %s: invalid cb\n\0".as_ptr()) as *const u8), ((b"dp_bridge_hpd_connect\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if hpd {
            rc = (((*((*(bridge_hpd)).cb)).configure).unwrap_unchecked())((*(bridge_hpd)).dev);
        } else {
            rc = (((*((*(bridge_hpd)).cb)).disconnect).unwrap_unchecked())((*(bridge_hpd)).dev);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 67
unsafe extern "C" fn dp_bridge_hpd_attention(mut bridge_hpd: *mut dp_bridge_hpd_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(bridge_hpd).is_null())) {
            { {
}
_printk(((b"\x013[drm-dp] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"dp_bridge_hpd_attention\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(bridge_hpd)).base).hpd_irq = ((1 as i32)) != 0;
        if ((!((*(bridge_hpd)).cb).is_null()) && (((*((*(bridge_hpd)).cb)).attention).is_some())) {
            rc = (((*((*(bridge_hpd)).cb)).attention).unwrap_unchecked())((*(bridge_hpd)).dev);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 86
unsafe extern "C" fn dp_bridge_hpd_work(mut work: *mut work_struct) {
    let mut dw: *mut delayed_work = to_delayed_work(work);
    let mut bridge_hpd: *mut dp_bridge_hpd_private = { {
}
(((((((dw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge_hpd_private) };
    mutex_lock((((&raw mut (*(bridge_hpd)).hpd_lock)) as *mut mutex));
    if (*(bridge_hpd)).hpd_irq {
        dp_bridge_hpd_attention(bridge_hpd);
    } else {
        dp_bridge_hpd_connect(bridge_hpd, (*(bridge_hpd)).hpd);
    }
    mutex_unlock((((&raw mut (*(bridge_hpd)).hpd_lock)) as *mut mutex));
}

// source line 102
unsafe extern "C" fn dp_bridge_hpd_simulate_connect(mut dp_hpd: *mut dp_hpd, mut hpd: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bridge_hpd: *mut dp_bridge_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge_hpd_private);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dp_hpd).is_null())) {
            { {
}
_printk(((b"\x013[drm-dp] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"dp_bridge_hpd_simulate_connect\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        bridge_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge_hpd_private) };
        dp_bridge_hpd_connect(bridge_hpd, hpd);
    } // label: error
    return rc;
    0 as i32
}

// source line 120
unsafe extern "C" fn dp_bridge_hpd_simulate_attention(mut dp_hpd: *mut dp_hpd, mut vdo: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bridge_hpd: *mut dp_bridge_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge_hpd_private);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dp_hpd).is_null())) {
            { {
}
_printk(((b"\x013[drm-dp] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"dp_bridge_hpd_simulate_attention\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        bridge_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge_hpd_private) };
        dp_bridge_hpd_attention(bridge_hpd);
    } // label: error
    return rc;
    0 as i32
}

// source line 138
unsafe extern "C" fn dp_bridge_hpd_cb(mut dp_hpd: *mut core::ffi::c_void, mut hpd: bool, mut hpd_irq: bool) -> i32 {
    let mut bridge_hpd: *mut dp_bridge_hpd_private = ((dp_hpd) as *mut dp_bridge_hpd_private);
    mutex_lock((((&raw mut (*(bridge_hpd)).hpd_lock)) as *mut mutex));
    (*(bridge_hpd)).hpd = hpd;
    (*(bridge_hpd)).hpd_irq = hpd_irq;
    queue_delayed_work(system_wq, (((&raw mut (*(bridge_hpd)).work)) as *mut delayed_work), (0 as u64));
    mutex_unlock((((&raw mut (*(bridge_hpd)).hpd_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 153
unsafe extern "C" fn dp_bridge_hpd_register(mut dp_hpd: *mut dp_hpd) -> i32 {
    let mut bridge_hpd: *mut dp_bridge_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    bridge_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge_hpd_private) };
    return (((*((*(bridge_hpd)).bridge)).register_hpd).unwrap_unchecked())((*(bridge_hpd)).bridge, Some(dp_bridge_hpd_cb), ((bridge_hpd) as *mut core::ffi::c_void));
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bridge_hpd_get(mut dev: *mut device, mut cb: *mut dp_hpd_cb, mut aux_bridge: *mut dp_aux_bridge) -> *mut dp_hpd {
    let mut rc: i32 = 0 as i32;
    let mut bridge_hpd: *mut dp_bridge_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge_hpd_private);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(dev).is_null()))) || ((!(!(cb).is_null())))) {
            { {
}
_printk(((b"\x013[drm-dp] %s: invalid device\n\0".as_ptr()) as *const u8), ((b"dp_bridge_hpd_get\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        bridge_hpd = ((devm_kzalloc(dev, (216u64), (3264 as u32))) as *mut dp_bridge_hpd_private);
        if (!(!(bridge_hpd).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(bridge_hpd)).dev = dev;
        (*(bridge_hpd)).cb = cb;
        (*(bridge_hpd)).bridge = aux_bridge;
        {
            __mutex_init((((&raw mut (*(bridge_hpd)).hpd_lock)) as *mut mutex), ((b"&bridge_hpd->hpd_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            {
                {
                    __init_work((((&raw mut (*((((&raw mut (*(bridge_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*((((&raw mut (*(bridge_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(bridge_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*((((&raw mut (*(bridge_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(dp_bridge_hpd_work);
                }
            }
            timer_init_key((((&raw mut (*((((&raw mut (*(bridge_hpd)).work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        }
        ((*(bridge_hpd)).base).simulate_connect = Some(dp_bridge_hpd_simulate_connect);
        ((*(bridge_hpd)).base).simulate_attention = Some(dp_bridge_hpd_simulate_attention);
        ((*(bridge_hpd)).base).register_hpd = Some(dp_bridge_hpd_register);
        return (((&raw mut (*(bridge_hpd)).base)) as *mut dp_hpd);
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_hpd);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd)
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bridge_hpd_put(mut dp_hpd: *mut dp_hpd) {
    let mut bridge_hpd: *mut dp_bridge_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        return;
    }
    bridge_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge_hpd_private) };
    devm_kfree((*(bridge_hpd)).dev, ((bridge_hpd) as *const core::ffi::c_void));
}

