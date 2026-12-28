// ===========================================================================
// LAYER 1: Module Core Logic — qdf_idr
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_idr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_idr_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_idr_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_idr_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_idr_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_idr_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_idr_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_idr_remove: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_idr_remove ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_idr_find: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_idr_find ; .previous");

// source line 31
unsafe extern "C" fn qdf_idr_gpf_flag() -> i32 {
    if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0))) || (((preempt_count()) != ((0 as i32))))) {
        return (((2080 as u32)) as i32);
    }
    return (((3264 as u32)) as i32);
}

// source line 60
#[inline(always)]
unsafe extern "C" fn __qdf_idr_alloc(mut idp: *mut __qdf_idr_s, mut ptr: *mut core::ffi::c_void, mut start: i32, mut end: i32) -> i32 {
    return idr_alloc((((&raw mut (*(idp)).idr)) as *mut idr), ptr, start, end, ((qdf_idr_gpf_flag()) as u32));
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_idr_create(mut idp: *mut __qdf_idr_s) -> u32 {
    if (!(!(idp).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock), ((b"qdf_idr_create\0".as_ptr()) as *const u8), (71 as i32));
    idr_init((((&raw mut (*(idp)).idr)) as *mut idr));
    return (0 as u32);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_idr_destroy(mut idp: *mut __qdf_idr_s) -> u32 {
    if (!(!(idp).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_destroy((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock));
    idr_destroy((((&raw mut (*(idp)).idr)) as *mut idr));
    return (0 as u32);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_idr_alloc(mut idp: *mut __qdf_idr_s, mut ptr: *mut core::ffi::c_void, mut id: *mut i32) -> u32 {
    let mut local_id: i32 = 0 as i32;
    if (((!(!(idp).is_null()))) || ((!(!(ptr).is_null())))) {
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_acquire((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock));
    local_id = __qdf_idr_alloc(idp, ptr, (256 as i32), (0 as i32));
    qdf_spinlock_release((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock));
    if ((local_id) < ((256 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(id)) = local_id;
    return (0 as u32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_idr_remove(mut idp: *mut __qdf_idr_s, mut id: i32) -> u32 {
    if (((!(!(idp).is_null()))) || (((id) < ((256 as i32))))) {
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_acquire((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock));
    if !(idr_find((((((&raw mut (*(idp)).idr)) as *mut idr)) as *const idr), ((id) as u64))).is_null() {
        idr_remove((((&raw mut (*(idp)).idr)) as *mut idr), ((id) as u64));
    }
    qdf_spinlock_release((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_idr_find(mut idp: *mut __qdf_idr_s, mut id: i32, mut ptr: *mut *mut core::ffi::c_void) -> u32 {
    if (((!(!(ptr).is_null()))) || (((id) < ((256 as i32))))) {
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_acquire((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock));
    (*(ptr)) = idr_find((((((&raw mut (*(idp)).idr)) as *mut idr)) as *const idr), ((id) as u64));
    qdf_spinlock_release((((&raw mut (*(idp)).lock)) as *mut qdf_spinlock));
    if (!(!((*(ptr))).is_null())) {
        return (((4 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

