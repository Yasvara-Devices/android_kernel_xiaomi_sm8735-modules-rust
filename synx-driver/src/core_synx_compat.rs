// ===========================================================================
// LAYER 1: Module Core Logic — synx_compat
// Source: qcom/opensource/synx-kernel/msm/synx/synx_compat.c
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
    pub static mut synx_hwfence_ops: synx_ops = unsafe { { let mut __init: synx_ops = core::mem::zeroed();
__init.uninitialize = (Option::<unsafe extern "C" fn(*mut synx_session) -> i32>::None);
__init.create = (Option::<unsafe extern "C" fn(*mut synx_session, *mut synx_create_params) -> i32>::None);
__init.release = (Option::<unsafe extern "C" fn(*mut synx_session, u32) -> i32>::None);
__init.signal = (Option::<unsafe extern "C" fn(*mut synx_session, u32, u32) -> i32>::None);
__init.async_wait = (Option::<unsafe extern "C" fn(*mut synx_session, *mut synx_callback_params) -> i32>::None);
__init.get_fence = (Option::<unsafe extern "C" fn(*mut synx_session, u32) -> *mut core::ffi::c_void>::None);
__init.import = (Option::<unsafe extern "C" fn(*mut synx_session, *mut synx_import_params) -> i32>::None);
__init.get_status = (Option::<unsafe extern "C" fn(*mut synx_session, u32) -> i32>::None);
__init.merge = (Option::<unsafe extern "C" fn(*mut synx_session, *mut synx_merge_params) -> i32>::None);
__init.wait = (Option::<unsafe extern "C" fn(*mut synx_session, u32, u64) -> i32>::None);
__init.cancel_async_wait = (Option::<unsafe extern "C" fn(*mut synx_session, *mut synx_callback_params) -> i32>::None);
__init.get = (Option::<unsafe extern "C" fn(*mut synx_session, *mut synx_get_params) -> i32>::None);
__init } };
    pub static mut synx_internal_ops: synx_ops = unsafe { { let mut __init: synx_ops = core::mem::zeroed();
__init.uninitialize = Some(synx_internal_uninitialize);
__init.create = Some(synx_internal_create);
__init.release = Some(synx_internal_release);
__init.signal = Some(synx_internal_signal);
__init.async_wait = Some(synx_internal_async_wait);
__init.get_fence = Some(synx_internal_get_fence);
__init.import = Some(synx_internal_import);
__init.get_status = Some(synx_internal_get_status);
__init.merge = Some(synx_internal_merge);
__init.wait = Some(synx_internal_wait);
__init.cancel_async_wait = Some(synx_internal_cancel_async_wait);
__init.get = (Option::<unsafe extern "C" fn(*mut synx_session, *mut synx_get_params) -> i32>::None);
__init } };
}
pub use __globals::synx_hwfence_ops;
use __globals::synx_internal_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_initialize: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_initialize ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_uninitialize: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_uninitialize ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_release_n: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_release_n ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_signal: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_signal ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_async_wait: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_async_wait ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_recover: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_recover ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_get_fence: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_get_fence ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_import: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_import ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_get_status: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_get_status ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_merge: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_merge ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_wait: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_wait ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_cancel_async_wait: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_cancel_async_wait ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_enable_resources: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_enable_resources ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_get: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_get ; .previous");

// source line 42
unsafe extern "C" fn is_hw_fence_client(mut synx_client_id: u32) -> bool {
    return ((((synx_client_id) >= ((((1024 as i32)) as u32)))) && (((synx_client_id) < ((((4096 as i32)) as u32)))));
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_initialize(mut params: *mut synx_initialization_params) -> *mut synx_session {
    let mut session: *mut synx_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
    if IS_ERR_OR_NULL(((params) as *const core::ffi::c_void)) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    if is_hw_fence_client((*(params)).id) {
        session = synx_hwfence_initialize(params);
        if IS_ERR_OR_NULL(((session) as *const core::ffi::c_void)) {
            return session;
        }
        (*(session)).ops = (((((&raw mut (synx_hwfence_ops))) as *mut synx_ops)) as *const synx_ops);
    } else {
        session = synx_internal_initialize(params);
        if IS_ERR_OR_NULL(((session) as *const core::ffi::c_void)) {
            return session;
        }
        (*(session)).ops = (((((&raw mut (synx_internal_ops))) as *mut synx_ops)) as *const synx_ops);
    }
    return session;
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_uninitialize(mut session: *mut synx_session) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).uninitialize).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).uninitialize).unwrap_unchecked())(session);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_create(mut session: *mut synx_session, mut params: *mut synx_create_params) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).create).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).create).unwrap_unchecked())(session, params);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_release(mut session: *mut synx_session, mut h_synx: u32) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).release).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).release).unwrap_unchecked())(session, h_synx);
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_release_n(mut session: *mut synx_session, mut pParams: *mut synx_release_n_params) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).release_n).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).release_n).unwrap_unchecked())(session, pParams);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_signal(mut session: *mut synx_session, mut h_synx: u32, mut status: u32) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).signal).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).signal).unwrap_unchecked())(session, h_synx, status);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_async_wait(mut session: *mut synx_session, mut params: *mut synx_callback_params) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).async_wait).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).async_wait).unwrap_unchecked())(session, params);
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_recover(mut id: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    {
        if (((synx_debug) & ((2 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: Subsystem restart for core_id: %d\n\0".as_ptr()) as *const u8), synx_debug_str((2 as i32)), ((b"synx_recover\0".as_ptr()) as *const u8), (122 as i32), id) };
        }
    }
    if is_hw_fence_client(id) {
        ret = synx_hwfence_recover(id);
    } else {
        ret = synx_internal_recover(id);
    }
    return ret;
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_get_fence(mut session: *mut synx_session, mut h_synx: u32) -> *mut core::ffi::c_void {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).get_fence).is_some())))) {
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    return (((*((*(session)).ops)).get_fence).unwrap_unchecked())(session, h_synx);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_import(mut session: *mut synx_session, mut params: *mut synx_import_params) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).import).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).import).unwrap_unchecked())(session, params);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_get_status(mut session: *mut synx_session, mut h_synx: u32) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).get_status).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).get_status).unwrap_unchecked())(session, h_synx);
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_merge(mut session: *mut synx_session, mut params: *mut synx_merge_params) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).merge).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).merge).unwrap_unchecked())(session, params);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_wait(mut session: *mut synx_session, mut h_synx: u32, mut timeout_ms: u64) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).wait).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).wait).unwrap_unchecked())(session, h_synx, timeout_ms);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_cancel_async_wait(mut session: *mut synx_session, mut params: *mut synx_callback_params) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).cancel_async_wait).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).cancel_async_wait).unwrap_unchecked())(session, params);
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_enable_resources(mut id: u32, mut resource: u32, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if is_hw_fence_client(id) {
        ret = synx_hwfence_enable_resources(id, resource, enable);
    } else {
        ret = (0 as i32);
    }
    return ret;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_get(mut session: *mut synx_session, mut params: *mut synx_get_params) -> i32 {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*(session)).ops).is_null()))))) || ((!(((*((*(session)).ops)).get).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(session)).ops)).get).unwrap_unchecked())(session, params);
}

