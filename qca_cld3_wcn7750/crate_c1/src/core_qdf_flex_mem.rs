// ===========================================================================
// LAYER 1: Module Core Logic — qdf_flex_mem
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_flex_mem.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_flex_mem_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_flex_mem_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_flex_mem_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_flex_mem_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_flex_mem_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_flex_mem_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_flex_mem_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_flex_mem_free ; .previous");

// source line 29
unsafe extern "C" fn qdf_flex_mem_seg_alloc(mut pool: *mut qdf_flex_mem_pool) -> *mut qdf_flex_mem_segment {
    let mut seg: *mut qdf_flex_mem_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_flex_mem_segment);
    let mut total_size: u64 = (((32u64)).wrapping_add((((((*(pool)).item_size) as u64)).wrapping_mul((32 as u64)))));
    seg = ((__qdf_talloc_fl(((pool) as *const core::ffi::c_void), total_size, ((b"qdf_flex_mem_seg_alloc\0".as_ptr()) as *const u8), (((35 as i32)) as u16))) as *mut qdf_flex_mem_segment);
    if (!(!(seg).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_flex_mem_segment);
    }
    (*(seg)).dynamic = ((1 as i32)) != 0;
    (*(seg)).bytes = (((seg).wrapping_offset(((1 as i32)) as isize)) as *mut u8);
    (*(seg)).used_bitmap = (0 as u32);
    qdf_list_insert_back((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s), (((&raw mut (*(seg)).node)) as *mut list_head));
    return seg;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_flex_mem_init(mut pool: *mut qdf_flex_mem_pool) {
    let mut i: i32 = 0 as i32;
    qdf_spinlock_create((((&raw mut (*(pool)).lock)) as *mut qdf_spinlock), ((b"qdf_flex_mem_init\0".as_ptr()) as *const u8), (51 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pool)).reduction_limit) as i32)))) { break '__kf_loop_1; }
            qdf_flex_mem_seg_alloc(pool);
        }
    }
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_flex_mem_deinit(mut pool: *mut qdf_flex_mem_pool) {
    let mut seg: *mut qdf_flex_mem_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_flex_mem_segment);
    let mut next: *mut qdf_flex_mem_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_flex_mem_segment);
    qdf_spinlock_destroy((((&raw mut (*(pool)).lock)) as *mut qdf_spinlock));
    {
        { { let __v: *mut qdf_flex_mem_segment = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment) }; seg = __v; __v }; { let __v: *mut qdf_flex_mem_segment = { {
}
(((((((((*(seg)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qdf_flex_mem_segment = next; seg = __v; __v }; { let __v: *mut qdf_flex_mem_segment = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(seg)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if (!((!(((*(seg)).used_bitmap) != 0)))) {
                }
            }
            if ((*(seg)).used_bitmap) != 0 {
                continue '__kf_loop_1;
            }
            qdf_list_remove_node((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s), (((&raw mut (*(seg)).node)) as *mut list_head));
            if (*(seg)).dynamic {
                __qdf_tfree_fl(((seg) as *mut core::ffi::c_void), ((b"qdf_flex_mem_deinit\0".as_ptr()) as *const u8), (((71 as i32)) as u16));
                seg = (((((1 as i32)) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment);
            }
        }
    }
}

// source line 76
unsafe extern "C" fn __qdf_flex_mem_alloc(mut pool: *mut qdf_flex_mem_pool) -> *mut core::ffi::c_void {
    let mut seg: *mut qdf_flex_mem_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_flex_mem_segment);
    {
        seg = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qdf_flex_mem_segment = { {
}
(((((((((*(seg)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment) }; seg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(seg)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut index: i32 = 0 as i32;
            let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            index = (((if (((!((*(seg)).used_bitmap))) == ((0 as u32))) { ((((1 as i32)).wrapping_neg()) as u32) } else { __ffs((((!((*(seg)).used_bitmap))) as u64)) })) as i32);
            if ((index) < ((0 as i32))) {
                continue '__kf_loop_1;
            }
            {
                if (!(((((index) as u64)) < ((32 as u64))))) {
                }
            }
            { let __lp = ((&raw mut (*(seg)).used_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old ^ ((((((1 as i32)) as u32)) << ((index) as u32)))); *__lp = __nv; __nv };
            ptr = (((((((*(seg)).bytes).wrapping_offset((((index).wrapping_mul((((*(pool)).item_size) as i32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void);
            qdf_mem_zero(ptr, (((*(pool)).item_size) as u32));
            return ptr;
        }
    }
    seg = qdf_flex_mem_seg_alloc(pool);
    if (!(!(seg).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(seg)).used_bitmap = (((1 as i32)) as u32);
    return (((*(seg)).bytes) as *mut core::ffi::c_void);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_flex_mem_alloc(mut pool: *mut qdf_flex_mem_pool) -> *mut core::ffi::c_void {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        if (!(!(pool).is_null())) {
        }
    }
    if (!(!(pool).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_spin_lock_bh((((&raw mut (*(pool)).lock)) as *mut qdf_spinlock), ((b"qdf_flex_mem_alloc\0".as_ptr()) as *const u8));
    ptr = __qdf_flex_mem_alloc(pool);
    qdf_spin_unlock_bh((((&raw mut (*(pool)).lock)) as *mut qdf_spinlock));
    return ptr;
}

// source line 122
unsafe extern "C" fn qdf_flex_mem_seg_free(mut pool: *mut qdf_flex_mem_pool, mut seg: *mut qdf_flex_mem_segment) {
    if (!((*(seg)).dynamic)) {
        return;
    }
    if ((qdf_list_size((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s))) <= ((((*(pool)).reduction_limit) as u32))) {
        return;
    }
    qdf_list_remove_node((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s), (((&raw mut (*(seg)).node)) as *mut list_head));
    {
        __qdf_tfree_fl(((seg) as *mut core::ffi::c_void), ((b"qdf_flex_mem_seg_free\0".as_ptr()) as *const u8), (((132 as i32)) as u16));
        seg = (((((1 as i32)) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment);
    }
}

// source line 135
unsafe extern "C" fn __qdf_flex_mem_free(mut pool: *mut qdf_flex_mem_pool, mut ptr: *mut core::ffi::c_void) {
    let mut seg: *mut qdf_flex_mem_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_flex_mem_segment);
    let mut low_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut high_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut index: u64 = 0 as u64;
    {
        seg = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qdf_flex_mem_segment = { {
}
(((((((((*(seg)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_flex_mem_segment) }; seg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(seg)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(pool)).seg_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            low_addr = (((*(seg)).bytes) as *mut core::ffi::c_void);
            high_addr = (((low_addr) as *mut u8).wrapping_offset(((((((*(pool)).item_size) as u64)).wrapping_mul((32 as u64)))) as isize) as *mut core::ffi::c_void);
            if ((((ptr) < (low_addr))) || (((ptr) > (high_addr)))) {
                continue '__kf_loop_1;
            }
            index = (({ let __a: i64 = (((((ptr) as usize as isize).wrapping_sub((low_addr) as usize as isize))) as i64); let __b: i64 = (((*(pool)).item_size) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
            {
                if (!(((index) < ((32 as u64))))) {
                }
            }
            { let __lp = ((&raw mut (*(seg)).used_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old ^ ((((((1 as i32)) as u32)) << ((index) as u32)))); *__lp = __nv; __nv };
            if (!(((*(seg)).used_bitmap) != 0)) {
                qdf_flex_mem_seg_free(pool, seg);
            }
            return;
        }
    }
    {
    }
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_flex_mem_free(mut pool: *mut qdf_flex_mem_pool, mut ptr: *mut core::ffi::c_void) {
    {
        if (!(!(pool).is_null())) {
        }
    }
    if (!(!(pool).is_null())) {
        return;
    }
    {
        if (!(!(ptr).is_null())) {
        }
    }
    if (!(!(ptr).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(pool)).lock)) as *mut qdf_spinlock), ((b"qdf_flex_mem_free\0".as_ptr()) as *const u8));
    __qdf_flex_mem_free(pool, ptr);
    qdf_spin_unlock_bh((((&raw mut (*(pool)).lock)) as *mut qdf_spinlock));
}

