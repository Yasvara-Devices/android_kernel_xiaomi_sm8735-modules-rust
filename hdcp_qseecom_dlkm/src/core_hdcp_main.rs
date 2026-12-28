// ===========================================================================
// LAYER 1: Module Core Logic — hdcp_main
// Source: qcom/opensource/securemsm-kernel/hdcp/hdcp_main.c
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
    pub static mut ta_interface: hdcp_ta_interface = unsafe { core::mem::zeroed() };
    pub static mut hdcp1_mutex_g: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut hdcp2_mutex_g: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
}
pub use __globals::ta_interface;
use __globals::hdcp1_mutex_g;
use __globals::hdcp2_mutex_g;

core::arch::global_asm!(".globl init_module\n.set init_module, hdcp_module_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, hdcp_module_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_feature_supported: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_feature_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_force_encryption: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_force_encryption ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_app_comm: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_app_comm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_open_stream: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_open_stream ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_close_stream: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_close_stream ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_init: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_set_hdcp_key_verify_retries: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_set_hdcp_key_verify_retries ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp2_deinit: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp2_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_init: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_set_hdcp_key_verify_retries: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_set_hdcp_key_verify_retries ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_deinit: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_feature_supported: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_feature_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_set_enc: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_set_enc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_ops_notify: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_ops_notify ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_start: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hdcp1_stop: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hdcp1_stop ; .previous");

// source line 14
#[unsafe(no_mangle)]
pub unsafe extern "C" fn select_interface(mut use_smcinvoke: bool) {
    if use_smcinvoke {
        (ta_interface).trusted_app_hdcp1_init = Some(hdcp1_init_smcinvoke);
        (ta_interface).trusted_app_hdcp1_feature_supported = Some(hdcp1_feature_supported_smcinvoke);
        (ta_interface).trusted_app_hdcp1_set_enc = Some(hdcp1_set_enc_smcinvoke);
        (ta_interface).trusted_app_hdcp1_ops_notify = Some(hdcp1_ops_notify_smcinvoke);
        (ta_interface).trusted_app_hdcp1_start = Some(hdcp1_start_smcinvoke);
        (ta_interface).trusted_app_hdcp1_stop = Some(hdcp1_stop_smcinvoke);
        (ta_interface).trusted_app_hdcp2_init = Some(hdcp2_init_smcinvoke);
        (ta_interface).trusted_app_hdcp2_deinit = Some(hdcp2_deinit_smcinvoke);
        (ta_interface).trusted_app_hdcp2_app_start = Some(hdcp2_app_start_smcinvoke);
        (ta_interface).trusted_app_hdcp2_app_start_auth = Some(hdcp2_app_start_auth_smcinvoke);
        (ta_interface).trusted_app_hdcp2_app_process_msg = Some(hdcp2_app_process_msg_smcinvoke);
        (ta_interface).trusted_app_hdcp2_app_enable_encryption = Some(hdcp2_app_enable_encryption_smcinvoke);
        (ta_interface).trusted_app_hdcp2_app_timeout = Some(hdcp2_app_timeout_smcinvoke);
        (ta_interface).trusted_app_hdcp2_app_query_stream = Some(hdcp2_app_query_stream_smcinvoke);
        (ta_interface).trusted_app_hdcp2_app_stop = Some(hdcp2_app_stop_smcinvoke);
        (ta_interface).trusted_app_hdcp2_feature_supported = Some(hdcp2_feature_supported_smcinvoke);
        (ta_interface).trusted_app_hdcp2_force_encryption = Some(hdcp2_force_encryption_smcinvoke);
        (ta_interface).trusted_app_hdcp2_open_stream = Some(hdcp2_open_stream_smcinvoke);
        (ta_interface).trusted_app_hdcp2_close_stream = Some(hdcp2_close_stream_smcinvoke);
        (ta_interface).trusted_app_hdcp2_update_app_data = Some(hdcp2_update_app_data_smcinvoke);
    } else {
        (ta_interface).trusted_app_hdcp1_init = Some(hdcp1_init_qseecom);
        (ta_interface).trusted_app_hdcp1_feature_supported = Some(hdcp1_feature_supported_qseecom);
        (ta_interface).trusted_app_hdcp1_set_enc = Some(hdcp1_set_enc_qseecom);
        (ta_interface).trusted_app_hdcp1_ops_notify = Some(hdcp1_ops_notify_qseecom);
        (ta_interface).trusted_app_hdcp1_start = Some(hdcp1_start_qseecom);
        (ta_interface).trusted_app_hdcp1_stop = Some(hdcp1_stop_qseecom);
        (ta_interface).trusted_app_hdcp2_init = Some(hdcp2_init_qseecom);
        (ta_interface).trusted_app_hdcp2_deinit = Some(hdcp2_deinit_qseecom);
        (ta_interface).trusted_app_hdcp2_app_start = Some(hdcp2_app_start_qseecom);
        (ta_interface).trusted_app_hdcp2_app_start_auth = Some(hdcp2_app_start_auth_qseecom);
        (ta_interface).trusted_app_hdcp2_app_process_msg = Some(hdcp2_app_process_msg_qseecom);
        (ta_interface).trusted_app_hdcp2_app_timeout = Some(hdcp2_app_timeout_qseecom);
        (ta_interface).trusted_app_hdcp2_app_enable_encryption = Some(hdcp2_app_enable_encryption_qseecom);
        (ta_interface).trusted_app_hdcp2_app_query_stream = Some(hdcp2_app_query_stream_qseecom);
        (ta_interface).trusted_app_hdcp2_app_stop = Some(hdcp2_app_stop_qseecom);
        (ta_interface).trusted_app_hdcp2_feature_supported = Some(hdcp2_feature_supported_qseecom);
        (ta_interface).trusted_app_hdcp2_force_encryption = Some(hdcp2_force_encryption_qseecom);
        (ta_interface).trusted_app_hdcp2_open_stream = Some(hdcp2_open_stream_qseecom);
        (ta_interface).trusted_app_hdcp2_close_stream = Some(hdcp2_close_stream_qseecom);
        (ta_interface).trusted_app_hdcp2_update_app_data = Some(hdcp2_update_app_data_qseecom);
    }
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_count_ones(mut array: *mut u8, mut len: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((len) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((8 as i32)))) { break '__kf_loop_2; }
                    { let __old = count; let __nv = __old.wrapping_add((if ((((((((*(array).wrapping_offset((i) as isize))) as i32)) >> ((j) as u32))) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })); count = __nv; __nv };
                }
            }
        }
    }
    return count;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_validate_aksv(mut aksv_msb: u32, mut aksv_lsb: u32) -> i32 {
    let mut number_of_ones: i32 = (20 as i32);
    let mut aksv: [u8; 5] = { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    (0 as i32);
    (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((aksv_lsb) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((aksv_lsb) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((aksv_lsb) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((((aksv_lsb) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((aksv_msb) & ((((255 as i32)) as u32)))) as u8);
    if ((hdcp1_count_ones((((&raw mut (aksv))) as *mut u8), (((5 as i32)) as u8))) != (number_of_ones)) {
        { {
}
_printk(((b"\x013AKSV bit count failed\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_feature_supported(mut data: *mut core::ffi::c_void) -> bool {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    ret = (((((ta_interface).trusted_app_hdcp2_feature_supported).unwrap_unchecked())(data)) as i32);
    mutex_unlock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    return (ret) != 0;
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_force_encryption(mut ctx: *mut core::ffi::c_void, mut enable: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    ret = (((ta_interface).trusted_app_hdcp2_force_encryption).unwrap_unchecked())(ctx, enable);
    mutex_unlock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    return ret;
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_comm(mut ctx: *mut core::ffi::c_void, mut cmd: u32, mut app_data: *mut hdcp2_app_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req_len: u32 = 0 as u32;
    '__lbl_error: {
        ret = (0 as i32);
        req_len = (0 as u32);
        if (((!(!(ctx).is_null()))) || ((!(!(app_data).is_null())))) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        req_len = ((*(app_data)).request).length;
        mutex_lock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
        match ((cmd) as i128) {
            0 => '__kf_sw_1: {
                ret = (((ta_interface).trusted_app_hdcp2_app_start).unwrap_unchecked())(ctx, req_len);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = (((ta_interface).trusted_app_hdcp2_app_start_auth).unwrap_unchecked())(ctx, req_len);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                ret = (((ta_interface).trusted_app_hdcp2_app_process_msg).unwrap_unchecked())(ctx, req_len);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                ret = (((ta_interface).trusted_app_hdcp2_app_timeout).unwrap_unchecked())(ctx, req_len);
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                ret = (((ta_interface).trusted_app_hdcp2_app_enable_encryption).unwrap_unchecked())(ctx, req_len);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                ret = (((ta_interface).trusted_app_hdcp2_app_query_stream).unwrap_unchecked())(ctx, req_len);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                ret = (((ta_interface).trusted_app_hdcp2_app_stop).unwrap_unchecked())(ctx);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_error;
            },
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013Failed to complete cmd %d ret: %d\n\0".as_ptr()) as *const u8), cmd, ret) };
            break '__lbl_error;
        }
        ret = (((ta_interface).trusted_app_hdcp2_update_app_data).unwrap_unchecked())(ctx, app_data);
    } // label: error
    mutex_unlock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_open_stream(mut ctx: *mut core::ffi::c_void, mut vc_payload_id: u8, mut stream_number: u8, mut stream_id: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    ret = (((ta_interface).trusted_app_hdcp2_open_stream).unwrap_unchecked())(ctx, vc_payload_id, stream_number, stream_id);
    mutex_unlock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    return ret;
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_close_stream(mut ctx: *mut core::ffi::c_void, mut stream_id: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    ret = (((ta_interface).trusted_app_hdcp2_close_stream).unwrap_unchecked())(ctx, stream_id);
    mutex_unlock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    return ret;
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_init(mut device_type: u32) -> *mut core::ffi::c_void {
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    mutex_lock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    data = (((ta_interface).trusted_app_hdcp2_init).unwrap_unchecked())(device_type);
    mutex_unlock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    return data;
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_set_hdcp_key_verify_retries(mut ctx: *mut core::ffi::c_void, mut max_hdcp_key_verify_retries: u32) {
    let mut handle: *mut hdcp2_qsee_handle = ((ctx) as *mut hdcp2_qsee_handle);
    if (!(!(handle).is_null())) {
        return;
    }
    (*(handle)).max_hdcp_key_verify_retries = max_hdcp_key_verify_retries;
    (0 as i32);
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_deinit(mut ctx: *mut core::ffi::c_void) {
    mutex_lock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
    (((ta_interface).trusted_app_hdcp2_deinit).unwrap_unchecked())(ctx);
    mutex_unlock((((&raw mut (hdcp2_mutex_g))) as *mut mutex));
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_init() -> *mut core::ffi::c_void {
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    mutex_lock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    data = (((ta_interface).trusted_app_hdcp1_init).unwrap_unchecked())();
    mutex_unlock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    return data;
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_set_hdcp_key_verify_retries(mut ctx: *mut core::ffi::c_void, mut max_hdcp_key_verify_retries: u32) {
    let mut handle: *mut hdcp1_qsee_handle = ((ctx) as *mut hdcp1_qsee_handle);
    if (!(!(handle).is_null())) {
        return;
    }
    (*(handle)).max_hdcp_key_verify_retries = max_hdcp_key_verify_retries;
    (0 as i32);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_deinit(mut data: *mut core::ffi::c_void) {
    mutex_lock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    kfree(((data) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_feature_supported(mut data: *mut core::ffi::c_void) -> bool {
    let mut supported: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    supported = (((ta_interface).trusted_app_hdcp1_feature_supported).unwrap_unchecked())(data);
    mutex_unlock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    return supported;
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_set_enc(mut data: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    ret = (((ta_interface).trusted_app_hdcp1_set_enc).unwrap_unchecked())(data, enable);
    mutex_unlock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    return ret;
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_ops_notify(mut data: *mut core::ffi::c_void, mut topo: *mut core::ffi::c_void, mut is_authenticated: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = (((ta_interface).trusted_app_hdcp1_ops_notify).unwrap_unchecked())(data, topo, is_authenticated);
    return ret;
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_start(mut data: *mut core::ffi::c_void, mut aksv_msb: *mut u32, mut aksv_lsb: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    ret = (((ta_interface).trusted_app_hdcp1_start).unwrap_unchecked())(data, aksv_msb, aksv_lsb);
    mutex_unlock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    return ret;
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_stop(mut data: *mut core::ffi::c_void) {
    mutex_lock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
    (((ta_interface).trusted_app_hdcp1_stop).unwrap_unchecked())(data);
    mutex_unlock((((&raw mut (hdcp1_mutex_g))) as *mut mutex));
}

// source line 317
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn hdcp_module_init() -> i32 {
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut use_smcinvoke: bool = ((0 as i32)) != 0;
    np = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,hdcp\0".as_ptr()) as *const u8));
    if (!(!(np).is_null())) {
        select_interface(use_smcinvoke);
        return (0 as i32);
    }
    use_smcinvoke = of_property_read_bool(((np) as *const device_node), ((b"qcom,use-smcinvoke\0".as_ptr()) as *const u8));
    select_interface(use_smcinvoke);
    return (0 as i32);
}

// source line 338
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn hdcp_module_exit() {
}

