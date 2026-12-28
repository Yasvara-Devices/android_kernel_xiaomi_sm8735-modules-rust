// ===========================================================================
// LAYER 1: Module Core Logic — wlan_gpio_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/gpio/dispatcher/src/wlan_gpio_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_gpio_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_gpio_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_gpio_output: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_gpio_output ; .previous");

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_set_gpio_config_req(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut gpio_config_params) -> u32 {
    let mut gpio_tx_ops: *mut wlan_lmac_if_gpio_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_gpio_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"tgt_set_gpio_config_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    gpio_tx_ops = wlan_psoc_get_gpio_txops(psoc);
    if (!(!(gpio_tx_ops).is_null())) {
        return (((29 as i32)) as u32);
    }
    return (((*(gpio_tx_ops)).set_gpio_config).unwrap_unchecked())(psoc, param);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_set_gpio_output_req(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut gpio_output_params) -> u32 {
    let mut gpio_tx_ops: *mut wlan_lmac_if_gpio_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_gpio_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"tgt_set_gpio_output_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    gpio_tx_ops = wlan_psoc_get_gpio_txops(psoc);
    if (!(!(gpio_tx_ops).is_null())) {
        return (((29 as i32)) as u32);
    }
    return (((*(gpio_tx_ops)).set_gpio_output).unwrap_unchecked())(psoc, param);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_gpio_config(mut psoc: *mut wlan_objmgr_psoc, mut gpio_num: u32, mut input: u32, mut pull_type: u32, mut intr_mode: u32, mut mux_config_val: u32, mut drive: u32, mut init_enable: u32) -> u32 {
    let mut param: gpio_config_params = core::mem::zeroed::<gpio_config_params>();
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_obj is null\0".as_ptr()) as *const u8), ((b"tgt_gpio_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_set((((((&raw mut (param))) as *mut gpio_config_params)) as *mut core::ffi::c_void), (((28u64)) as u32), (0 as u32));
    (param).pin_pull_type = pull_type;
    (param).pin_num = gpio_num;
    (param).pin_dir = input;
    (param).pin_intr_mode = intr_mode;
    (param).mux_config_val = mux_config_val;
    (param).drive = drive;
    (param).init_enable = init_enable;
    return tgt_set_gpio_config_req(psoc, (((&raw mut (param))) as *mut gpio_config_params));
}

// source line 87
unsafe extern "C" fn tgt_gpio_disabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut target_type: u32 = (0 as u32);
    let mut target_type_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_gpio_disabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    target_type_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    if ((*(target_type_tx_ops)).tgt_get_tgt_type).is_some() {
        target_type = (((*(target_type_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
    }
    if ((((((((((((((((((((target_type) == ((((20 as i32)) as u32)))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((24 as i32)) as u32)))))) || (((target_type) == ((((33 as i32)) as u32)))))) || (((target_type) == ((((35 as i32)) as u32)))))) || (((target_type) == ((((39 as i32)) as u32)))))) || (((target_type) == ((((41 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((25 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_gpio_output(mut psoc: *mut wlan_objmgr_psoc, mut gpio_num: u32, mut set: u32) -> u32 {
    let mut param: gpio_output_params = core::mem::zeroed::<gpio_output_params>();
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_obj is null\0".as_ptr()) as *const u8), ((b"tgt_gpio_output\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if tgt_gpio_disabled(psoc) {
        return (((4 as i32)) as u32);
    }
    qdf_mem_set((((((&raw mut (param))) as *mut gpio_output_params)) as *mut core::ffi::c_void), (((8u64)) as u32), (0 as u32));
    (param).pin_num = gpio_num;
    (param).pin_set = set;
    return tgt_set_gpio_output_req(psoc, (((&raw mut (param))) as *mut gpio_output_params));
}

