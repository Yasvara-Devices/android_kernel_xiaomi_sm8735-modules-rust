// ===========================================================================
// LAYER 1: Module Core Logic — smci_kernel
// Source: qcom/opensource/securemsm-kernel/smcinvoke/si_core_xts/smci_kernel.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_client_env_object: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_client_env_object ; .previous");

// source line 32
unsafe extern "C" fn marshal_in(mut u: *mut si_arg, mut args: *mut ObjectArg, mut counts: u32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *mut *mut core::ffi::c_void, (((*(args).wrapping_offset((i) as isize))).b).ptr);
            core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, (((*(args).wrapping_offset((i) as isize))).b).size);
            ((*(u).wrapping_offset((i) as isize))).r#type = (((1 as i32)) as u32);
        }
    }
    {
        i = (((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_2; }
            core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *mut *mut core::ffi::c_void, (((*(args).wrapping_offset((i) as isize))).b).ptr);
            core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, (((*(args).wrapping_offset((i) as isize))).b).size);
            ((*(u).wrapping_offset((i) as isize))).r#type = (((2 as i32)) as u32);
        }
    }
    {
        i = (((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_3; }
            ((*(u).wrapping_offset((i) as isize))).o = (((((*(args).wrapping_offset((i) as isize))).o).context) as *mut si_object);
            ((*(u).wrapping_offset((i) as isize))).r#type = (((3 as i32)) as u32);
        }
    }
    {
        i = (((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_4; }
            ((*(u).wrapping_offset((i) as isize))).r#type = (((4 as i32)) as u32);
        }
    }
}

// source line 62
unsafe extern "C" fn marshal_out(mut args: *mut ObjectArg, mut u: *mut si_arg, mut counts: u32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_1; }
        }
    }
    {
        i = (((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_2; }
            (((*(args).wrapping_offset((i) as isize))).b).size = core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64);
        }
    }
    {
        i = (((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_3; }
        }
    }
    {
        i = (((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_4; }
            (((*(args).wrapping_offset((i) as isize))).o).context = ((((*(u).wrapping_offset((i) as isize))).o) as *mut core::ffi::c_void);
            (((*(args).wrapping_offset((i) as isize))).o).invoke = Some(do_invoke);
        }
    }
}

// source line 86
unsafe extern "C" fn do_invoke(mut context: *mut core::ffi::c_void, mut op: u32, mut args: *mut ObjectArg, mut counts: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut object: *mut si_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
    let mut u: *mut si_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg);
    let mut oic: *mut si_object_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object_invoke_ctx);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out_failed: {
        object = ((context) as *mut si_object);
        if ((((op) & ((32768 as u32)))) != ((0 as u32))) {
            match ((((op) & ((65535 as u32)))) as i128) {
                65534 => '__kf_sw_1: {
                    get_si_object(object);
                    return (0 as i32);
                },
                65535 => '__kf_sw_1: {
                    put_si_object(object);
                    return (0 as i32);
                },
                _ => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
            }
            return ((98 as i32)).wrapping_neg();
        }
        oic = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1704u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1704u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut si_object_invoke_ctx);
        if (!(!(oic).is_null())) {
            return (((97 as i32)).wrapping_neg()).wrapping_neg();
        }
        u = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add((((1 as i32)) as u64))), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add((((1 as i32)) as u64))), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut si_arg);
        if (!(!(u).is_null())) {
            ret = (((97 as i32)).wrapping_neg()).wrapping_neg();
            break '__lbl_out_failed;
        }
        { {
}
_printk(((b"\x016smcinvoke_kernel: %s: %s object invocation with %zu arguments (%04x) and op %d.\n\0".as_ptr()) as *const u8), ((b"do_invoke\0".as_ptr()) as *const u8), si_object_name(object), (((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64))), counts, op) };
        marshal_in(u, args, counts);
        ret = si_object_do_invoke(oic, object, ((op) as u64), u, (((&raw mut (result))) as *mut i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013smcinvoke_kernel: %s: si_object_do_invoke failed with %d.\n\0".as_ptr()) as *const u8), ((b"do_invoke\0".as_ptr()) as *const u8), ret) };
            ret = ((96 as i32)).wrapping_neg();
            break '__lbl_out_failed;
        }
        if (!((result) != 0)) {
            marshal_out(args, u, counts);
        }
        ret = result;
    } // label: out_failed
    { {
}
_printk(((b"\x016smcinvoke_kernel: %s: %s object invocation returned with %d.\n\0".as_ptr()) as *const u8), ((b"do_invoke\0".as_ptr()) as *const u8), si_object_name(object), ret) };
    kfree(((u) as *const core::ffi::c_void));
    kfree(((oic) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_root_obj(mut rootObj: *mut Object) -> i32 {
    (*(rootObj)).context = (((((1 as i32)) as *mut si_object)) as *mut core::ffi::c_void);
    (*(rootObj)).invoke = Some(do_invoke);
    return (0 as i32);
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_client_env_object(mut clientEnvObj: *mut Object) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rootObj: Object = core::mem::zeroed::<Object>();
    get_root_obj((((&raw mut (rootObj))) as *mut Object));
    ret = IClientEnv_registerWithCredentials(rootObj, { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init }, clientEnvObj);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013smcinvoke_kernel: %s: Failed to get ClientEnvObject (ret = %d).\n\0".as_ptr()) as *const u8), ((b"get_client_env_object\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

