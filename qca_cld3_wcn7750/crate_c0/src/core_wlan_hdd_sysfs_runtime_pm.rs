// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_runtime_pm
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_runtime_pm.c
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
    pub static mut runtime_pm_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"runtime_pm\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_sysfs_runtime_pm_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut rtpm_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"runtime_pm\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(hdd_sysfs_rtpm_store);
__init } };
}
use __globals::runtime_pm_attribute;
use __globals::rtpm_attribute;

// source line 24
unsafe extern "C" fn hdd_sysfs_runtime_pm_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    return ((hif_rtpm_log_debug_stats(((buf) as *mut core::ffi::c_void), (0 as u32))) as i64);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_runtime_pm_create(mut driver_kobject: *mut kobject) -> i32 {
    let mut error: i32 = 0 as i32;
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_runtime_pm_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (runtime_pm_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create runtime_pm sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_runtime_pm_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_runtime_pm_destroy(mut driver_kobject: *mut kobject) {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_runtime_pm_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (runtime_pm_attribute).attr)) as *mut attribute)) as *const attribute));
}

// source line 63
unsafe extern "C" fn __hdd_sysfs_rtpm_store(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delay: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_rtpm_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    if (!(hdd_is_any_sta_connected(hdd_ctx))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No STA is connected\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_rtpm_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtos32(((token) as *const u8), (0 as u32), (((&raw mut (delay))) as *mut i32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"rtpm %d\0".as_ptr()) as *const u8), delay);
    if (!((delay) != 0)) {
        hif_rtpm_set_autosuspend_delay(((1 as i32)).wrapping_neg());
    } else {
        if ((delay) == (((1 as i32)).wrapping_neg())) {
            hif_rtpm_restore_autosuspend_delay();
        } else {
            hif_rtpm_set_autosuspend_delay(delay);
        }
    }
    return ((count) as i64);
}

// source line 109
unsafe extern "C" fn hdd_sysfs_rtpm_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_rtpm_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_rtpm_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_rtpm_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_rtpm_store(hdd_ctx, attr, buf, count);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_rtpm_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_create_rtpm_interface(mut wifi_kobject: *mut kobject) -> i32 {
    let mut error: i32 = 0 as i32;
    if (!(!(wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_rtpm_interface\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(wifi_kobject, (((((&raw mut (rtpm_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create runtime_pm sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_rtpm_interface\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_destroy_rtpm_interface(mut wifi_kobject: *mut kobject) {
    if (!(!(wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_rtpm_interface\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(wifi_kobject, (((((&raw mut (rtpm_attribute).attr)) as *mut attribute)) as *const attribute));
}

