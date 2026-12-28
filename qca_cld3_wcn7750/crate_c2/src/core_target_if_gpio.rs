// ===========================================================================
// LAYER 1: Module Core Logic — target_if_gpio
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/gpio/target_if_gpio.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn target_if_set_gpio_config(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut gpio_config_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_set_gpio_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_gpio_config_cmd_send(wmi_handle, param);
}

// source line 59
unsafe extern "C" fn target_if_set_gpio_output(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut gpio_output_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_set_gpio_output\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_gpio_output_cmd_send(wmi_handle, param);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_gpio_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut gpio_ops: *mut wlan_lmac_if_gpio_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_gpio_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_gpio_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    gpio_ops = (((&raw mut (*(tx_ops)).gpio_ops)) as *mut wlan_lmac_if_gpio_tx_ops);
    (*(gpio_ops)).set_gpio_config = Some(target_if_set_gpio_config);
    (*(gpio_ops)).set_gpio_output = Some(target_if_set_gpio_output);
    return (0 as u32);
}

