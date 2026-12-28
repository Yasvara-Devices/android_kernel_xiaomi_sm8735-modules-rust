// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_txrx_stats_console
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_txrx_stats_console.c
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
    pub static mut dp_txrx_stats_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"txrx_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(hdd_sysfs_dp_txrx_stats_show);
__init.store = Some(hdd_sysfs_dp_txrx_stats_store);
__init } };
}
use __globals::dp_txrx_stats_attribute;

// source line 47
unsafe extern "C" fn __hdd_wlan_txrx_stats_store(mut hdd_ctx: *mut hdd_context, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 11] = core::mem::zeroed::<[u8; 11]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut stat_type_requested: u32 = 0 as u32;
    let mut mac_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"__hdd_wlan_txrx_stats_store\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if (!(!(soc).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is NULL\0".as_ptr()) as *const u8), ((b"__hdd_wlan_txrx_stats_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((count) > ((((10 as i32)) as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (11u64), buf, count);
    if (ret) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (stat_type_requested))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (mac_id))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(((*((*((*(soc)).ops)).cmn_drv_ops)).txrx_sysfs_set_stat_type).is_some())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txrx_sysfs_set_stat_type is NULL\0".as_ptr()) as *const u8), ((b"__hdd_wlan_txrx_stats_store\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (((*((*((*(soc)).ops)).cmn_drv_ops)).txrx_sysfs_set_stat_type).unwrap_unchecked())(soc, stat_type_requested, mac_id);
    return ((count) as i64);
}

// source line 108
unsafe extern "C" fn __hdd_wlan_txrx_stats_show(mut buf: *mut u8) -> i64 {
    let mut size_of_output: u32 = (0 as u32);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"__hdd_wlan_txrx_stats_show\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if (!(!(soc).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd dp_soc cds_get_context returned NULL\0".as_ptr()) as *const u8), ((b"__hdd_wlan_txrx_stats_show\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(((*((*((*(soc)).ops)).cmn_drv_ops)).txrx_sysfs_fill_stats).is_some())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txrx_sysfs_fill_stats is NULL\0".as_ptr()) as *const u8), ((b"__hdd_wlan_txrx_stats_show\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (((*((*((*(soc)).ops)).cmn_drv_ops)).txrx_sysfs_fill_stats).unwrap_unchecked())(soc, buf, (((4096 as u64)) as u32));
    size_of_output = ((strlen(((buf) as *const u8))) as u32);
    return ((size_of_output) as i64);
}

// source line 138
unsafe extern "C" fn hdd_sysfs_dp_txrx_stats_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_dp_txrx_stats_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut length: i64 = (0 as i64);
    let mut errno: i64 = (0 as i64);
    errno = ((__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_dp_txrx_stats_show\0".as_ptr()) as *const u8))) as i64);
    if (errno) != 0 {
        return errno;
    }
    errno = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_dp_txrx_stats_show\0".as_ptr()) as *const u8))) as i64);
    if (errno) != 0 {
        return errno;
    }
    length = __hdd_wlan_txrx_stats_show(buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_dp_txrx_stats_show\0".as_ptr()) as *const u8));
    return length;
}

// source line 172
unsafe extern "C" fn hdd_sysfs_dp_txrx_stats_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_dp_txrx_stats_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i64 = (0 as i64);
    errno = ((__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_dp_txrx_stats_store\0".as_ptr()) as *const u8))) as i64);
    if (errno) != 0 {
        return errno;
    }
    errno = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_dp_txrx_stats_store\0".as_ptr()) as *const u8))) as i64);
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_wlan_txrx_stats_store(hdd_ctx, buf, count);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_dp_txrx_stats_store\0".as_ptr()) as *const u8));
    return errno;
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_dp_txrx_stats_sysfs_create(mut driver_kobject: *mut kobject) -> i32 {
    let mut error: i32 = (0 as i32);
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject\0".as_ptr()) as *const u8), ((b"hdd_sysfs_dp_txrx_stats_sysfs_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (dp_txrx_stats_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create txrx_stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_dp_txrx_stats_sysfs_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_dp_txrx_stats_sysfs_destroy(mut driver_kobject: *mut kobject) {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get driver kobject\0".as_ptr()) as *const u8), ((b"hdd_sysfs_dp_txrx_stats_sysfs_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (dp_txrx_stats_attribute).attr)) as *mut attribute)) as *const attribute));
}

