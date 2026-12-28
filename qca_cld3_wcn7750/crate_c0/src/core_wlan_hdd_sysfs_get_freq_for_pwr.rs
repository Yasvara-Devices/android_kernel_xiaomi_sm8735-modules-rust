// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_get_freq_for_pwr
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_get_freq_for_pwr.c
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
    pub static mut valid_freq_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"valid_freq\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(wlan_hdd_sysfs_freq_show);
__init.store = Some(wlan_hdd_sysfs_power_store);
__init } };
}
use __globals::valid_freq_attribute;

// source line 32
unsafe extern "C" fn __hdd_sysfs_power_level_store(mut hdd_ctx: *mut hdd_context, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_power_level_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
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
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_power_level_store\0".as_ptr()) as *const u8));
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
    if (!((strncasecmp(((token) as *const u8), ((b"VLP\0".as_ptr()) as *const u8), strlen(((b"VLP\0".as_ptr()) as *const u8)))) != 0)) {
        (*(hdd_ctx)).power_type = (((2 as i32)) as u8);
    } else {
        if (!((strncasecmp(((token) as *const u8), ((b"LP\0".as_ptr()) as *const u8), strlen(((b"LP\0".as_ptr()) as *const u8)))) != 0)) {
            (*(hdd_ctx)).power_type = (0 as u8);
        } else {
            if (!((strncasecmp(((token) as *const u8), ((b"SP\0".as_ptr()) as *const u8), strlen(((b"SP\0".as_ptr()) as *const u8)))) != 0)) {
                (*(hdd_ctx)).power_type = (((1 as i32)) as u8);
            } else {
                (*(hdd_ctx)).power_type = (((3 as i32)) as u8);
            }
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"power level %s(%d)\0".as_ptr()) as *const u8), token, (((*(hdd_ctx)).power_type) as i32));
    return ((count) as i64);
}

// source line 73
unsafe extern "C" fn wlan_hdd_sysfs_power_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_sysfs_power_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut err_size: i64 = 0 as i64;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_sysfs_power_store\0".as_ptr()) as *const u8))) != 0 {
        return (0 as i64);
    }
    err_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_sysfs_power_store\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_power_level_store(hdd_ctx, buf, count);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_sysfs_power_store\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 96
unsafe extern "C" fn __wlan_hdd_sysfs_freq_show(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut len_6g: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_err: {
        ret = (0 as i32);
        len_6g = (((2160 as u64)) as u32);
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_sysfs_freq_show\0".as_ptr()) as *const u8));
        if ((ret) != ((0 as i32))) {
            return ((ret) as i64);
        }
        if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ret = scnprintf(buf, (4096 as u64), ((b"freq list for power type %s\n\0".as_ptr()) as *const u8), wlan_reg_get_power_string((((*(hdd_ctx)).power_type) as u32)));
        if (!((strcmp(wlan_reg_get_power_string((((*(hdd_ctx)).power_type) as u32)), ((b"INVALID\0".as_ptr()) as *const u8))) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        chan_list = ((__qdf_mem_malloc(((len_6g) as u64), ((b"__wlan_hdd_sysfs_freq_show\0".as_ptr()) as *const u8), (((119 as i32)) as u32))) as *mut regulatory_channel);
        if (!(!(chan_list).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        status = wlan_reg_get_6g_ap_master_chan_list((*(hdd_ctx)).pdev, (((*(hdd_ctx)).power_type) as u32), chan_list);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((60 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((((((*(chan_list).wrapping_offset((i) as isize))).state) != ((0 as u32)))) && ((!((((((((*(chan_list).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)))) {
                    if (((((4096 as u64)).wrapping_sub(((ret) as u64)))) <= ((0 as u64))) {
                        break '__lbl_err;
                    }
                    { let __old = ret; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret) as isize), (((4096 as u64)).wrapping_sub(((ret) as u64))), ((b"%d  \0".as_ptr()) as *const u8), ((*(chan_list).wrapping_offset((i) as isize))).center_freq)); ret = __nv; __nv };
                }
            }
        }
    } // label: err
    __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
    return ((ret) as i64);
    0 as i64
}

// source line 143
unsafe extern "C" fn wlan_hdd_sysfs_freq_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_sysfs_freq_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut err_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_sysfs_freq_show\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    err_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_sysfs_freq_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_sysfs_freq_show(hdd_ctx, attr, buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_sysfs_freq_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_get_valid_freq_for_power_create(mut driver_kobject: *mut kobject) -> i32 {
    let mut error: i32 = sysfs_create_file(driver_kobject, (((((&raw mut (valid_freq_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create valid_freq sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_get_valid_freq_for_power_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_get_valid_freq_for_power_destroy(mut driver_kobject: *mut kobject) {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_get_valid_freq_for_power_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (valid_freq_attribute).attr)) as *mut attribute)) as *const attribute));
}

