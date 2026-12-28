// ===========================================================================
// LAYER 1: Module Core Logic — wlan_global_lmac_if
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/global_lmac_if/src/wlan_global_lmac_if.c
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
    #[unsafe(no_mangle)]
    pub static mut wlan_global_lmac_if_tx_ops_register: [Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>; 2] = [None; 2];
}
pub use __globals::wlan_global_lmac_if_tx_ops_register;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_global_lmac_if_open: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_global_lmac_if_open ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_global_lmac_if_close: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_global_lmac_if_close ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_global_lmac_if_set_txops_registration_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_global_lmac_if_set_txops_registration_cb ; .previous");

// source line 66
unsafe extern "C" fn wlan_spectral_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    wlan_lmac_if_sptrl_register_rx_ops(rx_ops);
}

// source line 106
unsafe extern "C" fn wlan_iot_sim_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
}

// source line 138
unsafe extern "C" fn wlan_son_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_global_lmac_if_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) -> u32 {
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac if rx ops pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_global_lmac_if_rx_ops_register\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_lmac_if_umac_rx_ops_register(rx_ops);
    wlan_spectral_register_rx_ops(rx_ops);
    wlan_iot_sim_register_rx_ops(rx_ops);
    wlan_son_register_rx_ops(rx_ops);
    return (0 as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_global_lmac_if_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dev_type: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_global_lmac_if_open\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = ((__qdf_mem_malloc((2192u64), ((b"wlan_global_lmac_if_open\0".as_ptr()) as *const u8), (((200 as i32)) as u32))) as *mut wlan_lmac_if_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_global_lmac_if_open\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    rx_ops = ((__qdf_mem_malloc((1368u64), ((b"wlan_global_lmac_if_open\0".as_ptr()) as *const u8), (((206 as i32)) as u32))) as *mut wlan_lmac_if_rx_ops);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_global_lmac_if_open\0".as_ptr()) as *const u8));
        __qdf_mem_free(((tx_ops) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    wlan_psoc_set_lmac_if_txops(psoc, tx_ops);
    wlan_psoc_set_lmac_if_rxops(psoc, rx_ops);
    dev_type = ((*(psoc)).soc_nif).phy_type;
    if ((dev_type) == ((((1 as i32)) as u32))) {
        (((*((((&raw mut (wlan_global_lmac_if_tx_ops_register))) as *mut Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>)).wrapping_offset((dev_type) as isize))).unwrap_unchecked())(tx_ops);
    } else {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device type\0".as_ptr()) as *const u8), ((b"wlan_global_lmac_if_open\0".as_ptr()) as *const u8));
        __qdf_mem_free(((tx_ops) as *mut core::ffi::c_void));
        __qdf_mem_free(((rx_ops) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    wlan_global_lmac_if_rx_ops_register(rx_ops);
    target_if_wake_lock_init(psoc);
    return (0 as u32);
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_global_lmac_if_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_global_lmac_if_close\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    target_if_wake_lock_deinit(psoc);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    wlan_psoc_set_lmac_if_txops(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops));
    wlan_psoc_set_lmac_if_rxops(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops));
    __qdf_mem_free(((tx_ops) as *mut core::ffi::c_void));
    __qdf_mem_free(((rx_ops) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_global_lmac_if_set_txops_registration_cb(mut dev_type: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>) -> u32 {
    (*((((&raw mut (wlan_global_lmac_if_tx_ops_register))) as *mut Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>)).wrapping_offset((dev_type) as isize)) = handler;
    return (0 as u32);
}

