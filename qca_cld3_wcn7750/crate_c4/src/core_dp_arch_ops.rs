// ===========================================================================
// LAYER 1: Module Core Logic — dp_arch_ops
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_arch_ops.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 41
unsafe extern "C" fn dp_initialize_default_arch_ops(mut arch_ops: *mut dp_arch_ops) {
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_soc_context_size(mut device_id: u16) -> u64 {
    match ((cdp_get_arch_type_from_devid(device_id)) as i128) {
        1 => '__kf_sw_1: {
            return dp_get_soc_context_size_be();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
        },
    }
    return (0 as u64);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_configure_arch_ops(mut soc: *mut dp_soc) {
    dp_initialize_default_arch_ops((((&raw mut (*(soc)).arch_ops)) as *mut dp_arch_ops));
    match ((cdp_get_arch_type_from_devid((((*(soc)).device_id) as u16))) as i128) {
        1 => '__kf_sw_1: {
            dp_initialize_arch_ops_be((((&raw mut (*(soc)).arch_ops)) as *mut dp_arch_ops));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
        },
    }
}

