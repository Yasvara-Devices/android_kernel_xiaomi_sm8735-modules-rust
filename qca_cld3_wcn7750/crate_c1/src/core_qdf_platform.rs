// ===========================================================================
// LAYER 1: Module Core Logic — qdf_platform
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_platform.c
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
    pub static mut self_recovery_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *const u8, u32)> = None;
    pub static mut is_fw_down_cb: Option<unsafe extern "C" fn() -> bool> = None;
    pub static mut is_driver_unloading_cb: Option<unsafe extern "C" fn() -> bool> = None;
    pub static mut is_driver_state_module_stop_cb: Option<unsafe extern "C" fn() -> bool> = None;
    pub static mut is_recovering_cb: Option<unsafe extern "C" fn() -> bool> = None;
    pub static mut is_drv_connected_cb: Option<unsafe extern "C" fn() -> bool> = None;
    pub static mut _wmi_send_recv_qmi_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> u32> = None;
    pub static mut _qmi_indication_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> u32> = None;
    pub static mut _get_dump_inprogress_cb: Option<unsafe extern "C" fn(*mut u8) -> u32> = None;
    pub static mut is_drv_supported_cb: Option<unsafe extern "C" fn() -> bool> = None;
    pub static mut update_recovery_reason_cb: Option<unsafe extern "C" fn(u32)> = None;
    pub static mut get_bus_reg_dump: Option<unsafe extern "C" fn(*mut device, *mut u8, u32)> = None;
    pub static mut __on_op_protect: Option<unsafe extern "C" fn(*mut *mut core::ffi::c_void, *const u8) -> i32> = None;
    pub static mut __on_op_unprotect: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8)> = None;
}
use __globals::self_recovery_cb;
use __globals::is_fw_down_cb;
use __globals::is_driver_unloading_cb;
use __globals::is_driver_state_module_stop_cb;
use __globals::is_recovering_cb;
use __globals::is_drv_connected_cb;
use __globals::_wmi_send_recv_qmi_cb;
use __globals::_qmi_indication_cb;
use __globals::_get_dump_inprogress_cb;
use __globals::is_drv_supported_cb;
use __globals::update_recovery_reason_cb;
use __globals::get_bus_reg_dump;
use __globals::__on_op_protect;
use __globals::__on_op_unprotect;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_fw_down_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_fw_down_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_is_fw_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_is_fw_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_wmi_send_recv_qmi_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_wmi_send_recv_qmi_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_qmi_indication_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_qmi_indication_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wmi_send_recv_qmi: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wmi_send_recv_qmi ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_reg_qmi_indication: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_reg_qmi_indication ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_dump_inprogress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_dump_inprogress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_is_driver_unloading_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_is_driver_unloading_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_is_driver_state_module_stop_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_is_driver_state_module_stop_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_self_recovery_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_self_recovery_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_trigger_self_recovery: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_trigger_self_recovery ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_is_driver_unloading: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_is_driver_unloading ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_is_driver_state_module_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_is_driver_state_module_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_is_recovering: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_is_recovering ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_op_callbacks_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_op_callbacks_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_op_protect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_op_protect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_op_unprotect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_op_unprotect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_drv_connected_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_drv_connected_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_is_drv_connected: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_is_drv_connected ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_check_state_before_panic: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_check_state_before_panic ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_drv_supported_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_drv_supported_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_is_drv_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_is_drv_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_recovery_reason_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_recovery_reason_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_recovery_reason_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_recovery_reason_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_get_bus_reg_dump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_get_bus_reg_dump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_bus_reg_dump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_bus_reg_dump ; .previous");

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_fw_down_callback(mut is_fw_down: Option<unsafe extern "C" fn() -> bool>) {
    is_fw_down_cb = is_fw_down;
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_is_fw_down() -> bool {
    if (!((is_fw_down_cb).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"fw down callback is not registered\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((is_fw_down_cb).unwrap_unchecked())();
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_wmi_send_recv_qmi_callback(mut wmi_send_recv_qmi_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> u32>) {
    _wmi_send_recv_qmi_cb = wmi_send_recv_qmi_cb;
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_qmi_indication_callback(mut cds_qmi_indication: Option<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> u32>) {
    _qmi_indication_cb = cds_qmi_indication;
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_get_dump_inprogress_cb(mut cb: Option<unsafe extern "C" fn(*mut u8) -> u32>) {
    _get_dump_inprogress_cb = cb;
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wmi_send_recv_qmi(mut buf: *mut core::ffi::c_void, mut len: u32, mut cb_ctx: *mut core::ffi::c_void, mut wmi_recv_qmi_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> u32 {
    if (!((_wmi_send_recv_qmi_cb).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Platform callback for WMI over QMI not registered\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return ((_wmi_send_recv_qmi_cb).unwrap_unchecked())(buf, len, cb_ctx, wmi_recv_qmi_cb);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_reg_qmi_indication(mut cb_ctx: *mut core::ffi::c_void, mut qmi_ind_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> u32 {
    if (!((_qmi_indication_cb).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Platform callback for QMI indication not registered\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return ((_qmi_indication_cb).unwrap_unchecked())(cb_ctx, qmi_ind_cb);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_dump_inprogress(mut val: *mut u8) -> u32 {
    if (!((_get_dump_inprogress_cb).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Error getting dump_inprogress\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return ((_get_dump_inprogress_cb).unwrap_unchecked())(val);
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_is_driver_unloading_callback(mut callback: Option<unsafe extern "C" fn() -> bool>) {
    is_driver_unloading_cb = callback;
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_is_driver_state_module_stop_callback(mut callback: Option<unsafe extern "C" fn() -> bool>) {
    is_driver_state_module_stop_cb = callback;
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_self_recovery_callback(mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *const u8, u32)>) {
    self_recovery_cb = callback;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_trigger_self_recovery(mut psoc: *mut core::ffi::c_void, mut reason: u32, mut func: *const u8, mut line: u32) {
    if (self_recovery_cb).is_some() {
        ((self_recovery_cb).unwrap_unchecked())(psoc, reason, func, line);
    } else {
    }
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_recovering_state_query_callback(mut is_recovering: Option<unsafe extern "C" fn() -> bool>) {
    is_recovering_cb = is_recovering;
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_is_driver_unloading() -> bool {
    if (is_driver_unloading_cb).is_some() {
        return ((is_driver_unloading_cb).unwrap_unchecked())();
    }
    return ((0 as i32)) != 0;
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_is_driver_state_module_stop() -> bool {
    if (is_driver_state_module_stop_cb).is_some() {
        return ((is_driver_state_module_stop_cb).unwrap_unchecked())();
    }
    return ((0 as i32)) != 0;
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_is_recovering() -> bool {
    if (is_recovering_cb).is_some() {
        return ((is_recovering_cb).unwrap_unchecked())();
    }
    return ((0 as i32)) != 0;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_op_callbacks_register(mut on_protect: Option<unsafe extern "C" fn(*mut *mut core::ffi::c_void, *const u8) -> i32>, mut on_unprotect: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8)>) {
    __on_op_protect = on_protect;
    __on_op_unprotect = on_unprotect;
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_op_protect(mut out_sync: *mut *mut qdf_op_sync, mut func: *const u8) -> i32 {
    if (!((__on_op_protect).is_some())) {
        return (0 as i32);
    }
    return ((__on_op_protect).unwrap_unchecked())(((out_sync) as *mut *mut core::ffi::c_void), func);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_op_unprotect(mut sync: *mut qdf_op_sync, mut func: *const u8) {
    if (__on_op_unprotect).is_some() {
        ((__on_op_unprotect).unwrap_unchecked())(((sync) as *mut core::ffi::c_void), func);
    }
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_drv_connected_callback(mut is_drv_connected: Option<unsafe extern "C" fn() -> bool>) {
    is_drv_connected_cb = is_drv_connected;
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_is_drv_connected() -> bool {
    if (!((is_drv_connected_cb).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: drv connected callback is not registered\0".as_ptr()) as *const u8), ((b"qdf_is_drv_connected\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((is_drv_connected_cb).unwrap_unchecked())();
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_check_state_before_panic(mut func: *const u8, mut line: u32) {
    if (((!(qdf_is_recovering()))) && ((!(qdf_is_fw_down())))) {
    }
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_drv_supported_callback(mut is_drv_supported: Option<unsafe extern "C" fn() -> bool>) {
    is_drv_supported_cb = is_drv_supported;
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_is_drv_supported() -> bool {
    if (!((is_drv_supported_cb).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: drv supported callback is not registered\0".as_ptr()) as *const u8), ((b"qdf_is_drv_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((is_drv_supported_cb).unwrap_unchecked())();
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_recovery_reason_update(mut callback: Option<unsafe extern "C" fn(u32)>) {
    update_recovery_reason_cb = callback;
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_recovery_reason_update(mut reason: u32) {
    if (!((update_recovery_reason_cb).is_some())) {
        return;
    }
    ((update_recovery_reason_cb).unwrap_unchecked())(reason);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_get_bus_reg_dump(mut callback: Option<unsafe extern "C" fn(*mut device, *mut u8, u32)>) {
    get_bus_reg_dump = callback;
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_bus_reg_dump(mut dev: *mut device, mut buf: *mut u8, mut len: u32) {
    if (!((get_bus_reg_dump).is_some())) {
        return;
    }
    ((get_bus_reg_dump).unwrap_unchecked())(dev, buf, len);
}

