// ===========================================================================
// LAYER 1: Module Core Logic — wma_fips_api
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_fips_api.c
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
    pub static mut fips_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)> = None;
    pub static mut fips_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}
use __globals::fips_callback;
use __globals::fips_context;

// source line 33
unsafe extern "C" fn wma_fips_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param: wmi_host_fips_event_param = core::mem::zeroed::<wmi_host_fips_event_param>();
    let mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)>::None);
    let mut status: u32 = 0 as u32;
    wma_handle = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma_handle, ((b"wma_fips_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return (4 as i32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_fips_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return (4 as i32);
    }
    status = wmi_extract_fips_event_data(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (param))) as *mut wmi_host_fips_event_param));
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Received FIPS event, pdev:%u status:%u data_len:%u\0".as_ptr()) as *const u8), ((b"wma_fips_event_handler\0".as_ptr()) as *const u8), (param).pdev_id, (param).error_status, (param).data_len);
    if (((0 as u32)) != (status)) {
        (param).error_status = (((1 as i32)) as u32);
    }
    callback = fips_callback;
    fips_callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)>::None);
    if (callback).is_some() {
        ((callback).unwrap_unchecked())(fips_context, (((&raw mut (param))) as *mut wmi_host_fips_event_param));
    }
    return (0 as i32);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_fips_request(mut handle: *mut core::ffi::c_void, mut param: *mut fips_params, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    if (__wma_validate_handle(wma_handle, ((b"wma_fips_request\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_fips_request\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    fips_callback = callback;
    fips_context = context;
    status = wmi_unified_pdev_fips_cmd_send(wmi_handle, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_pdev_fips_cmd_send() error: %u\0".as_ptr()) as *const u8), ((b"wma_fips_request\0".as_ptr()) as *const u8), status);
        fips_callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut wmi_host_fips_event_param)>::None);
    }
    return status;
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_fips_register_event_handlers(mut handle: *mut core::ffi::c_void) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    return wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((44 as i32)) as u32), Some(wma_fips_event_handler), (0 as u8));
}

