// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_wifi_features
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_wifi_features.c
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
    pub static mut feature_set_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"feature\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = Some(hdd_sysfs_feature_set_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
}
use __globals::feature_set_attribute;

// source line 30
unsafe extern "C" fn __hdd_sysfs_feature_set_show(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut ret_val: i64 = (0 as i64);
    let mut i: u8 = (0 as u8);
    let mut solution_provider: *const u8 = ((b"QCT\0".as_ptr()) as *const u8);
    if (!(((*(hdd_ctx)).oem_data_len) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Feature info is not available\0".as_ptr()) as *const u8));
        return (0 as i64);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(hdd_ctx)).oem_data_len) as i32)))) { break '__kf_loop_1; }
            if ((((i) as i32)) == ((2 as i32))) {
                { let __old = ret_val; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"%s\0".as_ptr()) as *const u8), solution_provider)) as i64)); ret_val = __nv; __nv };
                i = ((((((i) as i32)).wrapping_add((2 as i32)))) as u8);
                continue '__kf_loop_1;
            }
            { let __old = ret_val; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"%.2X\0".as_ptr()) as *const u8), (((*((((&raw mut (*(hdd_ctx)).oem_data)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as i64)); ret_val = __nv; __nv };
        }
    }
    (*(buf).wrapping_offset((ret_val) as isize)) = (((10 as i32)) as u8);
    return ret_val;
}

// source line 60
unsafe extern "C" fn hdd_sysfs_feature_set_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_feature_set_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_feature_set_show\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_feature_set_show\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_feature_set_show(hdd_ctx, attr, buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_feature_set_show\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_create_wifi_feature_interface(mut wifi_kobject: *mut kobject) {
    let mut error: i32 = 0 as i32;
    if (!(!(wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_wifi_feature_interface\0".as_ptr()) as *const u8));
        return;
    }
    error = sysfs_create_file(wifi_kobject, (((((&raw mut (feature_set_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create dump in progress sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_wifi_feature_interface\0".as_ptr()) as *const u8));
    }
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_destroy_wifi_feature_interface(mut wifi_kobject: *mut kobject) {
    if (!(!(wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_wifi_feature_interface\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(wifi_kobject, (((((&raw mut (feature_set_attribute).attr)) as *mut attribute)) as *const attribute));
}

