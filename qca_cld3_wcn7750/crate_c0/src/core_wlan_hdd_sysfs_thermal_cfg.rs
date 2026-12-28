// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_thermal_cfg
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_thermal_cfg.c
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
    pub static mut thermal_cfg_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"thermal_cfg\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(hdd_sysfs_thermal_cfg_store);
__init } };
}
use __globals::thermal_cfg_attribute;

// source line 37
unsafe extern "C" fn hdd_send_thermal_mgmt_cmd(mut mac_handle: *mut opaque_mac_handle, mut lower_thresh_deg: u16, mut higher_thresh_deg: u16) -> u32 {
    return sme_set_thermal_mgmt(mac_handle, lower_thresh_deg, higher_thresh_deg);
}

// source line 55
unsafe extern "C" fn __hdd_sysfs_thermal_cfg_store(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val1: u32 = 0 as u32;
    let mut val2: u32 = 0 as u32;
    let mut val3: u32 = 0 as u32;
    let mut val4: u32 = 0 as u32;
    let mut val7: u32 = 0 as u32;
    let mut val5: u16 = 0 as u16;
    let mut val6: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut therm_cfg_params: thermal_mitigation_params = core::mem::zeroed::<thermal_mitigation_params>();
    let mut thermal_temp: wlan_fwol_thermal_temp = { let mut __init: wlan_fwol_thermal_temp = core::mem::zeroed();
__init.thermal_mitigation_enable = ((0 as i32)) != 0;
__init };
    status = ucfg_fwol_get_thermal_temp((*(hdd_ctx)).psoc, (((&raw mut (thermal_temp))) as *mut wlan_fwol_thermal_temp));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol thermal obj\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_thermal_cfg_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((status) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_thermal_cfg_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"thermal_cfg: count %zu buf_local:(%s)\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val1))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val2))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val3))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val4))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (val5))) as *mut u16))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (val6))) as *mut u16))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val7))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((((((((((((((((((((val1) < ((0 as u32)))) || (((val1) > ((((1 as i32)) as u32)))))) || (((val2) < ((0 as u32)))))) || (((val3) < ((0 as u32)))))) || (((val3) > ((((100 as i32)) as u32)))))) || (((val4) < ((0 as u32)))))) || (((val4) > ((((3 as i32)) as u32)))))) || (((((val5) as i32)) < ((0 as i32)))))) || (((((val6) as i32)) < ((0 as i32)))))) || (((val7) < ((0 as u32)))))) || (((((val6) as i32)) <= (((val5) as i32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (therm_cfg_params).enable = val1;
    (therm_cfg_params).dc = val2;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).dcoffpercent = val3;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).priority = val4;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).tmplwm = val7;
    hdd_thermal_fill_clientid_priority(hdd_ctx, (((1 as i32)) as u8), (thermal_temp).priority_apps, (thermal_temp).priority_wpps, (((&raw mut (therm_cfg_params))) as *mut thermal_mitigation_params));
    status = sme_set_thermal_throttle_cfg((*(hdd_ctx)).mac_handle, (((&raw mut (therm_cfg_params))) as *mut thermal_mitigation_params));
    if (((0 as u32)) != (status)) {
        return ((qdf_status_to_os_return(status)) as i64);
    }
    if (!((val7) != 0)) {
        status = hdd_send_thermal_mgmt_cmd((*(hdd_ctx)).mac_handle, val5, val6);
        if (((0 as u32)) != (status)) {
            return ((qdf_status_to_os_return(status)) as i64);
        }
    }
    return ((count) as i64);
}

// source line 173
unsafe extern "C" fn hdd_sysfs_thermal_cfg_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_thermal_cfg_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_thermal_cfg_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_thermal_cfg_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_thermal_cfg_store(hdd_ctx, attr, buf, count);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_thermal_cfg_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_thermal_cfg_create(mut driver_kobject: *mut kobject) -> i32 {
    let mut error: i32 = 0 as i32;
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_thermal_cfg_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (thermal_cfg_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create thermal_cfg sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_thermal_cfg_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_thermal_cfg_destroy(mut driver_kobject: *mut kobject) {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_thermal_cfg_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (thermal_cfg_attribute).attr)) as *mut attribute)) as *const attribute));
}

