// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_log_buffer
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_log_buffer.c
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
    pub static mut log_buffer_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"log_buffer\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_sysfs_log_buffer_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
}
use __globals::log_buffer_attribute;

// source line 23
unsafe extern "C" fn hdd_sysfs_log_buffer_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut ctx: hdd_sysfs_print_ctx = core::mem::zeroed::<hdd_sysfs_print_ctx>();
    (ctx).buf = buf;
    (ctx).idx = (0 as i32);
    (ctx).new_line = ((1 as i32)) != 0;
    hdd_dump_log_buffer((((((&raw mut (ctx))) as *mut hdd_sysfs_print_ctx)) as *mut core::ffi::c_void), Some(hdd_sysfs_print));
    return (((ctx).idx) as i64);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_log_buffer_create(mut driver_kobject: *mut kobject) -> i32 {
    let mut error: i32 = 0 as i32;
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_log_buffer_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (log_buffer_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create log_buffer sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_log_buffer_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_log_buffer_destroy(mut driver_kobject: *mut kobject) {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_log_buffer_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (log_buffer_attribute).attr)) as *mut attribute)) as *const attribute));
}

