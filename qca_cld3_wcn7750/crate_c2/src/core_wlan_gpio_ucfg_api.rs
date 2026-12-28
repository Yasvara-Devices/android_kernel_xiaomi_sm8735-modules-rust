// ===========================================================================
// LAYER 1: Module Core Logic — wlan_gpio_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/gpio/dispatcher/src/wlan_gpio_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_set_gpio_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_set_gpio_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_set_gpio_output: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_set_gpio_output ; .previous");

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_gpio_config(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut gpio_config_params) -> u32 {
    return tgt_set_gpio_config_req(psoc, param);
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_gpio_output(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut gpio_output_params) -> u32 {
    return tgt_set_gpio_output_req(psoc, param);
}

