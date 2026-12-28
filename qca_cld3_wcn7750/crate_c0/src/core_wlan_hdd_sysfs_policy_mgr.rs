// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_policy_mgr
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_policy_mgr.c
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
    pub static mut pm_pcl_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"pm_pcl\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(hdd_sysfs_pm_pcl_store);
__init } };
    pub static mut pm_cinfo_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"pm_cinfo\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_sysfs_pm_cminfo_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
}
use __globals::pm_pcl_attribute;
use __globals::pm_cinfo_attribute;

// source line 26
unsafe extern "C" fn hdd_pm_cinfo_show(mut hdd_ctx: *mut hdd_context) -> i64 {
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut i: u32 = (0 as u32);
    let mut len: u32 = (0 as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    conn_info = policy_mgr_get_conn_info((((&raw mut (len))) as *mut u32));
    { {
}
_printk(((b"\x016+--------------------------+\n\0".as_ptr()) as *const u8)) };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            if (!((*(conn_info)).in_use)) {
                continue '__kf_loop_1;
            }
            { {
}
_printk(((b"\x016|table_index[%d]\t\t\n\0".as_ptr()) as *const u8), i) };
            { {
}
_printk(((b"\x016|\t|vdev_id - %-10d|\n\0".as_ptr()) as *const u8), (*(conn_info)).vdev_id) };
            { {
}
_printk(((b"\x016|\t|freq    - %-10d|\n\0".as_ptr()) as *const u8), (*(conn_info)).freq) };
            { {
}
_printk(((b"\x016|\t|bw      - %-10d|\n\0".as_ptr()) as *const u8), (*(conn_info)).bw) };
            { {
}
_printk(((b"\x016|\t|mode    - %-10d|\n\0".as_ptr()) as *const u8), (*(conn_info)).mode) };
            { {
}
_printk(((b"\x016|\t|mac_id  - %-10d|\n\0".as_ptr()) as *const u8), (((*(conn_info)).mac) as i32)) };
            { {
}
_printk(((b"\x016|\t|in_use  - %-10d|\n\0".as_ptr()) as *const u8), (((*(conn_info)).in_use) as i32)) };
            { {
}
_printk(((b"\x016+--------------------------+\n\0".as_ptr()) as *const u8)) };
            { let __old = conn_info; let __nv = (__old).wrapping_offset(1); conn_info = __nv; __old };
        }
    }
    { {
}
_printk(((b"\x016|\t|current state dbs - %-10d, sbs - %-10d|\n\0".as_ptr()) as *const u8), ((policy_mgr_is_current_hwmode_dbs((*(hdd_ctx)).psoc)) as i32), ((policy_mgr_is_current_hwmode_sbs((*(hdd_ctx)).psoc)) as i32)) };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i64);
}

// source line 61
unsafe extern "C" fn hdd_sysfs_pm_cminfo_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_pm_cminfo_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut err_size: i64 = 0 as i64;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_pm_cminfo_show\0".as_ptr()) as *const u8))) != 0 {
        return (0 as i64);
    }
    err_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_pm_cminfo_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = hdd_pm_cinfo_show(hdd_ctx);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_pm_cminfo_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 84
unsafe extern "C" fn __hdd_sysfs_pm_pcl_store(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut weight_list: [u8; 102] = { let mut __init: [u8; 102] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut pcl: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut pcl_len: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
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
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_pm_pcl_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"pm_pcl: count %zu buf_local:(%s)\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!((*((*(hdd_ctx)).config)).is_unit_test_framework_enabled)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: UT framework is disabled\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_pm_pcl_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    status = policy_mgr_get_pcl((*(hdd_ctx)).psoc, val, (((&raw mut (pcl))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), (((&raw mut (weight_list))) as *mut u8), (((102 as u64)) as u32), (((255 as i32)) as u8));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get pcl policy manager\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_pm_pcl_store\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"PCL Freq list for role[%d] is {\0".as_ptr()) as *const u8), val);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pcl_len))) { break '__kf_loop_1; }
            __qdf_trace_noop((((51 as i32)) as u32), ((b" %d, \0".as_ptr()) as *const u8), (*((((&raw mut (pcl))) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"}--------->\n\0".as_ptr()) as *const u8));
    return ((count) as i64);
}

// source line 141
unsafe extern "C" fn hdd_sysfs_pm_pcl_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_pm_pcl_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_pm_pcl_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_pm_pcl_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_pm_pcl_store(hdd_ctx, attr, buf, count);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_pm_pcl_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_pm_pcl_create(mut driver_kobject: *mut kobject) -> i32 {
    let mut error: i32 = 0 as i32;
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_pm_pcl_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (pm_pcl_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create pm_pcl sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_pm_pcl_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_pm_pcl_destroy(mut driver_kobject: *mut kobject) {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_pm_pcl_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (pm_pcl_attribute).attr)) as *mut attribute)) as *const attribute));
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_pm_cinfo_create(mut driver_kobject: *mut kobject) {
    if (sysfs_create_file(driver_kobject, (((((&raw mut (pm_cinfo_attribute).attr)) as *mut attribute)) as *const attribute))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create pktlog sysfs entry\0".as_ptr()) as *const u8), ((b"hdd_sysfs_pm_cinfo_create\0".as_ptr()) as *const u8));
    }
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_pm_cinfo_destroy(mut driver_kobject: *mut kobject) {
    sysfs_remove_file(driver_kobject, (((((&raw mut (pm_cinfo_attribute).attr)) as *mut attribute)) as *const attribute));
}

