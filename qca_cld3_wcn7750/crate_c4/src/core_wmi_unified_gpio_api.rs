// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_gpio_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_gpio_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_gpio_config_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut gpio_config_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_gpio_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_gpio_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_gpio_output_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut gpio_output_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_gpio_output_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_gpio_output_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

