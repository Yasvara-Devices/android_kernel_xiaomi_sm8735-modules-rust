// ===========================================================================
// LAYER 1: Module Core Logic — wma_fw_state
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_fw_state.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_fw_state(mut wma_handle: *mut t_wma_handle) -> u32 {
    let mut cmd: *mut wmi_echo_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_echo_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((8u64)) as u32);
    if (__wma_validate_handle(wma_handle, ((b"wma_get_fw_state\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), len, ((b"wma_get_fw_state\0".as_ptr()) as *const u8), (((37 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_echo_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (9764868 as u32);
    (*(cmd)).value = (((1 as i32)) as u32);
    if (wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), wmi_buf, len, (((118785 as i32)) as u32), ((b"wma_get_fw_state\0".as_ptr()) as *const u8), (((49 as i32)) as u32))) != 0 {
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 67
unsafe extern "C" fn wma_echo_event_handler(mut handle: *mut core::ffi::c_void, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (((5272 as i32)) as u16);
__init };
    let mut qdf_status: u32 = 0 as u32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Received Echo reply from firmware!\0".as_ptr()) as *const u8));
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (78 as i32), ((b"wma_echo_event_handler\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to post fw state reply msg\0".as_ptr()) as *const u8), ((b"wma_echo_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_register_fw_state_events(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_register_event_handler(wmi_handle, (((4 as i32)) as u32), Some(wma_echo_event_handler), (((2 as i32)) as u8));
}

