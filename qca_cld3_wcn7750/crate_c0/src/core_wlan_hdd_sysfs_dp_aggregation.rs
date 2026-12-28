// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_dp_aggregation
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_dp_aggregation.c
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
    pub static mut dp_aggregation_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"dp_aggregation\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(hdd_sysfs_dp_aggregation_show);
__init.store = Some(hdd_sysfs_dp_aggregation_store);
__init } };
}
use __globals::dp_aggregation_attribute;

// source line 33
unsafe extern "C" fn __hdd_sysfs_dp_aggregation_show(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dp_aggregation: %d\0".as_ptr()) as *const u8), ucfg_dp_get_rx_aggregation_val((*(hdd_ctx)).psoc));
    return (0 as i64);
}

// source line 45
unsafe extern "C" fn hdd_sysfs_dp_aggregation_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_dp_aggregation_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_dp_aggregation_show\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_dp_aggregation_show\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_dp_aggregation_show(hdd_ctx, attr, buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_dp_aggregation_show\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 71
unsafe extern "C" fn __hdd_sysfs_dp_aggregation_store(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value: u32 = 0 as u32;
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
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_dp_aggregation_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (value))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dp_aggregation: %d\0".as_ptr()) as *const u8), value);
    ucfg_dp_rx_skip_fisa(value);
    ucfg_dp_set_rx_aggregation_val((*(hdd_ctx)).psoc, (((!((!((value) != 0))))) as u32));
    return ((count) as i64);
}

// source line 107
unsafe extern "C" fn hdd_sysfs_dp_aggregation_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_dp_aggregation_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_dp_aggregation_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_dp_aggregation_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_dp_aggregation_store(hdd_ctx, attr, buf, count);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_dp_aggregation_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_dp_aggregation_create(mut driver_kobject: *mut kobject) -> i32 {
    let mut error: i32 = 0 as i32;
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_dp_aggregation_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (dp_aggregation_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create dp_aggregation sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_dp_aggregation_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_dp_aggregation_destroy(mut driver_kobject: *mut kobject) {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_dp_aggregation_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (dp_aggregation_attribute).attr)) as *mut attribute)) as *const attribute));
}

