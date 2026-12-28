// ===========================================================================
// LAYER 1: Module Core Logic — cam_mem_mgr
// Source: qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t3_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut mass_mem_threshold: u32 = (((20480 as i32)) as u32);
    pub static __param_str_mass_mem_threshold: [u8; 19] = [109u8, 97u8, 115u8, 115u8, 95u8, 109u8, 101u8, 109u8, 95u8, 116u8, 104u8, 114u8, 101u8, 115u8, 104u8, 111u8, 108u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_mass_mem_threshold: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_mass_mem_threshold))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (mass_mem_threshold))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut mem_trace_en: bool = false;
    pub static mut g_trace: cam_mem_heap_trace = unsafe { core::mem::zeroed() };
    pub static mut tbl: cam_mem_table = unsafe { core::mem::zeroed() };
    pub static mut cam_mem_mgr_state: atomic_t = unsafe { { let mut __init: atomic_t = core::mem::zeroed();
__init.counter = (0 as i32);
__init } };
    pub static mut g_cam_mem_mgr_debug: __anon_rec_5c4b4e74cc54 = unsafe { core::mem::zeroed() };
    pub static cam_mem_trace: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(simple_open);
__init.read = Some(cam_mem_trace_read);
__init.write = Some(cam_mem_trace_write);
__init } };
}
use __globals::mass_mem_threshold;
use __globals::__param_str_mass_mem_threshold;
use __globals::__param_mass_mem_threshold;
pub use __globals::mem_trace_en;
use __globals::g_trace;
use __globals::tbl;
use __globals::cam_mem_mgr_state;
use __globals::g_cam_mem_mgr_debug;
use __globals::cam_mem_trace;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_trace_alloc: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_trace_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_trace_free: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_trace_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_memdup_user_trace: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad memdup_user_trace ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_get_io_buf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_get_io_buf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_get_cpu_buf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_get_cpu_buf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_mgr_cache_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_mgr_cache_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_mgr_cpu_access_op: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_mgr_cpu_access_op ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_put_cpu_buf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_put_cpu_buf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_put_kref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_put_kref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_mgr_request_mem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_mgr_request_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_mgr_release_mem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_mgr_release_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_mgr_reserve_memory_region: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_mgr_reserve_memory_region ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_mem_mgr_free_memory_region: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_mem_mgr_free_memory_region ; .previous");

// source line 105
#[inline(always)]
unsafe extern "C" fn cam_mem_mgr_reset_presil_params(mut idx: i32) {
    return;
}

// source line 111
unsafe extern "C" fn cam_mem_shrink_chunk_if_empty(mut idx: i32) {
    let mut i: i32 = 0 as i32;
    let mut chunk: i32 = { let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    let mut chunk_end: i32 = ((((chunk).wrapping_add((1 as i32)))).wrapping_mul((1024 as i32)));
    mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
    if ((atomic_read((((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset((chunk) as isize))) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32))) {
        mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
        return;
    }
    {
        i = ((chunk).wrapping_mul((1024 as i32)));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chunk_end))) { break '__kf_loop_1; }
            mutex_destroy((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))) as *const core::ffi::c_void)); } });
    (*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_queue);
    if ((((chunk_end) as u64)) == ((tbl).bufq_capacity)) {
        {
            i = ((chunk).wrapping_sub((1 as i32)));
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                if !((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((i) as isize))).is_null() {
                    break '__kf_loop_2;
                }
            }
        }
        (tbl).bufq_capacity = (if ((i) >= ((0 as i32))) { ((((((i).wrapping_add((1 as i32)))) as u64)).wrapping_mul((((1024 as i32)) as u64))) } else { (0 as u64) });
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_shrink_chunk_if_empty\0".as_ptr()) as *const u8), (138 as i32), ((b"CHUNK DESTROY: chunk %d freed, bufq capacity now %zu\0".as_ptr()) as *const u8), chunk, (tbl).bufq_capacity);
 };
}
 };
    mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
}

// source line 142
unsafe extern "C" fn cam_mem_mgr_mini_dump_cb(mut dst: *mut core::ffi::c_void, mut len: u64, mut priv_data: *mut core::ffi::c_void) -> u64 {
    let mut md: *mut cam_mem_table_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_table_mini_dump);
    let mut i: i32 = 0 as i32;
    if (!(!(dst).is_null())) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_mini_dump_cb\0".as_ptr()) as *const u8), (149 as i32), ((b"Invalid  params\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    if ((len) < ((557072u64))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_mini_dump_cb\0".as_ptr()) as *const u8), (154 as i32), ((b"Insufficient length %u\0".as_ptr()) as *const u8), len);
 };
        return (0 as u64);
    }
    md = ((dst) as *mut cam_mem_table_mini_dump);
    memset((((((&raw mut (*(md)).bufq)) as *mut cam_mem_buf_queue)) as *mut core::ffi::c_void), (0 as i32), (557056u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((i) as isize))).is_null() {
                memcpy((((((((((&raw mut (*(md)).bufq)) as *mut cam_mem_buf_queue)).wrapping_offset((((i).wrapping_mul((1024 as i32)))) as isize))) as *mut cam_mem_buf_queue)) as *mut core::ffi::c_void), (((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((i) as isize))) as *const core::ffi::c_void), (278528 as u64));
            }
        }
    }
    (*(md)).dbg_buf_idx = (tbl).dbg_buf_idx;
    (*(md)).alloc_profile_enable = (g_cam_mem_mgr_debug).alloc_profile_enable;
    (*(md)).force_cache_allocs = (tbl).force_cache_allocs;
    (*(md)).need_shared_buffer_padding = (tbl).need_shared_buffer_padding;
    return (557072u64);
}

// source line 172
unsafe extern "C" fn cam_mem_mgr_print_tbl() {
    let mut chunk: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_chunks: i32 = 0 as i32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut current_ts: timespec64 = core::mem::zeroed::<timespec64>();
    num_chunks = { let __a: i32 = (((tbl).bufq_capacity) as i32); let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    ktime_get_real_ts64((((&raw mut (current_ts))) as *mut timespec64));
    { let mut tmp: u64 = (((current_ts).tv_sec) as u64);
ms = (({ let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
    { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_mgr_print_tbl\0".as_ptr()) as *const u8), (182 as i32), ((b"***%llu:%llu:%llu:%llu Mem mgr table dump***\0".as_ptr()) as *const u8), hrs, min, sec, ms);
 };
    {
        chunk = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chunk; let __nv = (__old).wrapping_add(1); chunk = __nv; __old }; }
            if !(((chunk) < (num_chunks))) { break '__kf_loop_1; }
            let mut slot_start: i32 = 0 as i32;
            let mut slot_end: i32 = 0 as i32;
            if (!(!((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            slot_start = (if ((chunk) == ((0 as i32))) { (1 as i32) } else { ((chunk).wrapping_mul((1024 as i32))) });
            slot_end = ((((chunk).wrapping_add((1 as i32)))).wrapping_mul((1024 as i32)));
            {
                i = slot_start;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (slot_end))) { break '__kf_loop_2; }
                    if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
                        continue '__kf_loop_2;
                    }
                    { let mut tmp: u64 = ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
                    { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_mgr_print_tbl\0".as_ptr()) as *const u8), (206 as i32), ((b"%llu:%llu:%llu:%llu idx %d fd %d i_ino %lu size %llu active %d buf_handle %d krefCount %d urefCount %d buf_name %s\0".as_ptr()) as *const u8), hrs, min, sec, ms, i, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active) as i32), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref)) as *const kref)), kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref)) as *const kref)), (((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8));
 };
                }
            }
        }
    }
}

// source line 220
#[inline(always)]
unsafe extern "C" fn cam_mem_mgr_get_hwva_entry_idx(mut mem_handle: i32, mut entry_idx: *mut i32) -> bool {
    let mut entry: i32 = ((((((((((mem_handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if core::hint::unlikely(((((entry) < ((0 as i32)))) || (((entry) >= ((tbl).max_hdls_supported))))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_get_hwva_entry_idx\0".as_ptr()) as *const u8), (228 as i32), ((b"Invalid mem_hdl: 0x%x, failed to lookup\0".as_ptr()) as *const u8), mem_handle);
 };
        return ((0 as i32)) != 0;
    }
    (*(entry_idx)) = entry;
    return ((1 as i32)) != 0;
}

// source line 236
unsafe extern "C" fn cam_mem_util_get_dma_dir(mut flags: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((flags) & ((((2 as i32)) as u32)))) != 0 {
        rc = (1 as i32);
    } else {
        if (((flags) & ((((4 as i32)) as u32)))) != 0 {
            rc = (2 as i32);
        } else {
            if (((flags) & ((((1 as i32)) as u32)))) != 0 {
                rc = (0 as i32);
            } else {
                if (((flags) & ((((32 as i32)) as u32)))) != 0 {
                    rc = (0 as i32);
                }
            }
        }
    }
    return rc;
}

// source line 252
unsafe extern "C" fn cam_mem_util_map_cpu_va(mut dmabuf: *mut dma_buf, mut vaddr: *mut u64, mut len: *mut u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = dma_buf_begin_cpu_access(dmabuf, (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_map_cpu_va\0".as_ptr()) as *const u8), (262 as i32), ((b"dma begin access failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_compat_util_get_dmabuf_va(dmabuf, vaddr);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_map_cpu_va\0".as_ptr()) as *const u8), (268 as i32), ((b"kernel vmap failed: rc = %d\0".as_ptr()) as *const u8), rc);
 };
        (*(len)) = (0 as u64);
        dma_buf_end_cpu_access(dmabuf, (0 as u32));
    } else {
        (*(len)) = (*(dmabuf)).size;
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_map_cpu_va\0".as_ptr()) as *const u8), (274 as i32), ((b"vaddr = %llu, len = %zu\0".as_ptr()) as *const u8), (*(vaddr)), (*(len)));
 };
}
 };
    }
    return rc;
}

// source line 280
unsafe extern "C" fn cam_mem_util_unmap_cpu_va(mut dmabuf: *mut dma_buf, mut vaddr: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(dmabuf).is_null()))) || ((!((vaddr) != 0)))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap_cpu_va\0".as_ptr()) as *const u8), (286 as i32), ((b"Invalid input args %pK %llX\0".as_ptr()) as *const u8), dmabuf, vaddr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_compat_util_put_dmabuf_va(dmabuf, ((vaddr) as *mut core::ffi::c_void));
    rc = dma_buf_end_cpu_access(dmabuf, (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap_cpu_va\0".as_ptr()) as *const u8), (300 as i32), ((b"Failed in end cpu access, dmabuf=%pK\0".as_ptr()) as *const u8), dmabuf);
 };
        return rc;
    }
    return rc;
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_trace_init() {
    {
        spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock));
        (*((((&raw mut (g_trace).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (g_trace).trace_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (g_trace).record_page_list)) as *mut list_head));
    (g_trace).total_trace_mem = (0 as u64);
    (g_trace).page_count = (0 as u32);
    (g_trace).trace_premise = ((0 as i32)) != 0;
    mem_trace_en = ((0 as i32)) != 0;
}

// source line 318
unsafe extern "C" fn cam_mem_trace_reset() {
    let mut trace_header: *mut cam_mem_trace_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_header);
    let mut trace_header_tmp: *mut cam_mem_trace_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_header);
    let mut page_header: *mut cam_mem_trace_record_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_record_page);
    let mut page_header_tmp: *mut cam_mem_trace_record_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_record_page);
    {
        { { let __v: *mut cam_mem_trace_record_page = { {
}
((((((((*((((&raw mut (g_trace).record_page_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) }; page_header = __v; __v }; { let __v: *mut cam_mem_trace_record_page = { {
}
(((((((((*(page_header)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) }; page_header_tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_mem_trace_record_page = page_header_tmp; page_header = __v; __v }; { let __v: *mut cam_mem_trace_record_page = { {
}
(((((((((*(page_header_tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) }; page_header_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(page_header)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (g_trace).record_page_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_init((((&raw mut (*(page_header)).list)) as *mut list_head));
            cam_mem_trace_free(((page_header) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut cam_mem_trace_header = { {
}
((((((((*((((&raw mut (g_trace).trace_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_header) }; trace_header = __v; __v }; { let __v: *mut cam_mem_trace_header = { {
}
(((((((((*(trace_header)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_header) }; trace_header_tmp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_mem_trace_header = trace_header_tmp; trace_header = __v; __v }; { let __v: *mut cam_mem_trace_header = { {
}
(((((((((*(trace_header_tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_header) }; trace_header_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(trace_header)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (g_trace).trace_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del_init((((&raw mut (*(trace_header)).list)) as *mut list_head));
        }
    }
    if (((g_trace).total_trace_mem) != ((0 as u64))) {
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_trace_reset\0".as_ptr()) as *const u8), (335 as i32), ((b"Possible leakage: total_trace_mem NOT zero: %lu\0".as_ptr()) as *const u8), (g_trace).total_trace_mem);
 };
    }
    (g_trace).total_trace_mem = (0 as u64);
    (g_trace).page_count = (0 as u32);
    (g_trace).trace_premise = ((0 as i32)) != 0;
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_trace_alloc(mut size: u64, mut gfp_flags: u32, mut owner: *const u8, mut line: i32) -> *mut core::ffi::c_void {
    let mut alloc_sz: u64 = 0 as u64;
    let mut flags: u64 = 0 as u64;
    let mut header_kva: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mem_kva: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut trace_header: *mut cam_mem_trace_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_header);
    let mut trace_footer: *mut cam_mem_trace_footer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_footer);
    alloc_sz = ((((size).wrapping_add((152u64)))).wrapping_add((4u64)));
    header_kva = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(alloc_sz, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), ((gfp_flags) | ((((256 as u64)) as u32))), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(alloc_sz, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), ((gfp_flags) | ((((256 as u64)) as u32))), ((1 as i32)).wrapping_neg());
}
_res } };
    if (!(!(header_kva).is_null())) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_trace_alloc\0".as_ptr()) as *const u8), (355 as i32), ((b"Failed to alloc mem with size: %lu bytes\0".as_ptr()) as *const u8), size);
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    mem_kva = (((header_kva) as *mut u8).wrapping_offset(((152u64)) as isize) as *mut core::ffi::c_void);
    trace_header = ((header_kva) as *mut cam_mem_trace_header);
    (*(trace_header)).magic = (((1545761 as i32)) as u32);
    (*(trace_header)).size = size;
    (*(trace_header)).flags = gfp_flags;
    (*(trace_header)).vaddr_ptr = mem_kva;
    (*(trace_header)).timestamp = ktime_get();
    if !(owner).is_null() {
        snprintf((((&raw mut (*(trace_header)).mem_owner)) as *mut u8), (((100 as i32)) as u64), ((b"%s[%d]\0".as_ptr()) as *const u8), owner, line);
    }
    trace_footer = (((((mem_kva) as *mut u8).wrapping_offset((size) as isize) as *mut core::ffi::c_void)) as *mut cam_mem_trace_footer);
    (*(trace_footer)).magic = (((1545761 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(trace_header)).list)) as *mut list_head));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(trace_header)).list)) as *mut list_head), (((&raw mut (g_trace).trace_list)) as *mut list_head));
    { let __lp = ((&raw mut (g_trace).total_trace_mem)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(alloc_sz); *__lp = __nv; __nv };
    spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
    return mem_kva;
}

// source line 385
#[inline(always)]
unsafe extern "C" fn cam_mem_trace_get_gfp_type(mut flags: u32) -> *mut u8 {
    match ((flags) as i128) {
        3264 => '__kf_sw_1: {
            return ((b"(GFP_KERNEL)\0".as_ptr()) as *mut u8);
        },
        2080 => '__kf_sw_1: {
            return ((b"(GFP_ATOMIC)\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"(GFP_DMA)\0".as_ptr()) as *mut u8);
        },
        1051840 => '__kf_sw_1: {
            return ((b"(GFP_USER)\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 401
unsafe extern "C" fn cam_mem_trace_new_record_page() -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut old_page: *mut cam_mem_trace_record_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_record_page);
    let mut new_page: *mut cam_mem_trace_record_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_record_page);
    if (((!((list_empty((((((&raw mut (g_trace).record_page_list)) as *mut list_head)) as *const list_head))) != 0))) && ((((g_trace).page_count) >= ((((20 as i32)) as u32))))) {
        old_page = { {
}
((((((((*((((&raw mut (g_trace).record_page_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) };
        list_del_init((((&raw mut (*(old_page)).list)) as *mut list_head));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((old_page) as *const core::ffi::c_void)); } } else { { kvfree(((old_page) as *const core::ffi::c_void)); } });
        { let __lp = ((&raw mut (g_trace).page_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    new_page = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((8192 as i32)) as u64), (3264 as u32), ((b"cam_mem_trace_new_record_page\0".as_ptr()) as *const u8), (419 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((8192 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((8192 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_mem_trace_record_page);
    if (!(!(new_page).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(new_page)).size = (((8192 as i32)) as u64);
    (*(new_page)).offset = (40u64);
    (*(new_page)).full = ((0 as i32)) != 0;
    INIT_LIST_HEAD((((&raw mut (*(new_page)).list)) as *mut list_head));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(new_page)).list)) as *mut list_head), (((&raw mut (g_trace).record_page_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
    { let __lp = ((&raw mut (g_trace).page_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_trace_record_mass_mem(mut trace_header: *mut cam_mem_trace_header) {
    let mut now: i64 = 0 as i64;
    let mut need_new_page: bool = false;
    let mut remain_sz: u64 = 0 as u64;
    let mut line_len: u64 = 0 as u64;
    let mut kept_time_ms: u64 = 0 as u64;
    let mut flags: u64 = 0 as u64;
    let mut page_header: *mut cam_mem_trace_record_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_record_page);
    let mut line_buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kept_time_str: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                need_new_page = ((0 as i32)) != 0;
                now = ktime_get();
                kept_time_ms = (({ let __a: i64 = ((now).wrapping_sub((*(trace_header)).timestamp)); let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
                if ((kept_time_ms) >= ((((1000 as i32)) as u64))) {
                    scnprintf((((&raw mut (kept_time_str))) as *mut u8), (((8 as i32)) as u64), ((b"%llds\0".as_ptr()) as *const u8), { let __a: u64 = kept_time_ms; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                } else {
                    scnprintf((((&raw mut (kept_time_str))) as *mut u8), (((8 as i32)) as u64), ((b"%lldms\0".as_ptr()) as *const u8), kept_time_ms);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: again
            1 => {
                if (((list_empty((((((&raw mut (g_trace).record_page_list)) as *mut list_head)) as *const list_head))) != 0) || ((((need_new_page) as i32)) != 0)) {
                    cam_mem_trace_new_record_page();
                    need_new_page = ((0 as i32)) != 0;
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                {
                    page_header = { {
}
((((((((*((((&raw mut (g_trace).record_page_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_mem_trace_record_page = { {
}
(((((((((*(page_header)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) }; page_header = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(page_header)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (g_trace).record_page_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if (*(page_header)).full {
                            continue '__kf_loop_1;
                        }
                        memset((((((&raw mut (line_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
                        line_len = ((scnprintf((((&raw mut (line_buf))) as *mut u8), (((256 as i32)) as u64), ((b"Released mem: owner %s, size %lu bytes, flags %#x%s, kept_time %s$\0".as_ptr()) as *const u8), (((&raw mut (*(trace_header)).mem_owner)) as *mut u8), (*(trace_header)).size, (*(trace_header)).flags, cam_mem_trace_get_gfp_type((*(trace_header)).flags), (((&raw mut (kept_time_str))) as *mut u8))) as u64);
                        remain_sz = (((*(page_header)).size).wrapping_sub((*(page_header)).offset));
                        if ((remain_sz) < (line_len)) {
                            (*(page_header)).full = ((1 as i32)) != 0;
                            need_new_page = ((1 as i32)) != 0;
                            spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        strlcat((((page_header) as *mut u8)).wrapping_offset(((*(page_header)).offset) as isize), (((((&raw mut (line_buf))) as *mut u8)) as *const u8), remain_sz);
                        { let __lp = ((&raw mut (*(page_header)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(line_len); *__lp = __nv; __nv };
                        break '__kf_loop_1;
                    }
                }
                spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_trace_free(mut vaddr_ptr: *const core::ffi::c_void) {
    let mut header_magic: i32 = 0 as i32;
    let mut footer_magic: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut header_kva: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut footer_kva: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut trace_header: *mut cam_mem_trace_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_header);
    if (!(!(vaddr_ptr).is_null())) {
        return;
    }
    header_kva = (((((vaddr_ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void);
    header_magic = (*(((header_kva) as *mut i32)));
    if ((header_magic) != ((1545761 as i32))) {
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_trace_free\0".as_ptr()) as *const u8), (509 as i32), ((b"Likely memory corruption - No header magic detected for %pK\0".as_ptr()) as *const u8), vaddr_ptr);
 };
        kvfree(vaddr_ptr);
        return;
    }
    trace_header = ((header_kva) as *mut cam_mem_trace_header);
    footer_kva = (((((vaddr_ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(trace_header)).size) as isize) as *mut core::ffi::c_void);
    footer_magic = (*(((footer_kva) as *mut i32)));
    if core::hint::unlikely(((footer_magic) != ((1545761 as i32)))) {
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_trace_free\0".as_ptr()) as *const u8), (520 as i32), ((b"Memory overflow likely happened to %s at %pK\0".as_ptr()) as *const u8), (((&raw mut (*(trace_header)).mem_owner)) as *mut u8), footer_kva);
 };
    }
    if (((((mem_trace_en) as i32)) != 0) && ((((*(trace_header)).size) >= (((mass_mem_threshold) as u64))))) {
        cam_mem_trace_record_mass_mem(trace_header);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (list_empty((((((&raw mut (g_trace).trace_list)) as *mut list_head)) as *const list_head))) != 0 {
        spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_trace_free\0".as_ptr()) as *const u8), (528 as i32), ((b"Empty memory trace list. Fallback to kvfree.\0".as_ptr()) as *const u8));
 };
        kvfree(vaddr_ptr);
        return;
    }
    list_del_init((((&raw mut (*(trace_header)).list)) as *mut list_head));
    { let __lp = ((&raw mut (g_trace).total_trace_mem)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((((*(trace_header)).size).wrapping_add((152u64)))).wrapping_add((4u64)))); *__lp = __nv; __nv };
    spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
    kvfree(((header_kva) as *const core::ffi::c_void));
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn memdup_user_trace(mut src: *const core::ffi::c_void, mut len: u64, mut owner: *const u8, mut line: i32) -> *mut core::ffi::c_void {
    let mut p: *mut core::ffi::c_void = cam_mem_trace_alloc(len, (1060032 as u32), owner, line);
    if (!(!(p).is_null())) {
        return __kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64);
    }
    if (copy_from_user(p, src, len)) != 0 {
        kfree(((p) as *const core::ffi::c_void));
        return __kforge_err_ptr((((((14 as i32)).wrapping_neg()) as i64)) as i64);
    }
    return p;
}

// source line 561
unsafe extern "C" fn cam_mem_trace_overview() {
    let mut chunk: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_chunks: i32 = 0 as i32;
    let mut flags: u64 = (0 as u64);
    let mut total_dma_mem: u64 = (0 as u64);
    num_chunks = { let __a: i32 = (((tbl).bufq_capacity) as i32); let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    {
        chunk = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chunk; let __nv = (__old).wrapping_add(1); chunk = __nv; __old }; }
            if !(((chunk) < (num_chunks))) { break '__kf_loop_1; }
            let mut slot_start: i32 = 0 as i32;
            let mut slot_end: i32 = 0 as i32;
            if (!(!((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            slot_start = (if ((chunk) == ((0 as i32))) { (1 as i32) } else { ((chunk).wrapping_mul((1024 as i32))) });
            slot_end = ((((chunk).wrapping_add((1 as i32)))).wrapping_mul((1024 as i32)));
            {
                i = slot_start;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (slot_end))) { break '__kf_loop_2; }
                    if ((((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active) as i32)) != 0) && (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_internal) as i32)) != 0)) {
                        { let __old = total_dma_mem; let __nv = __old.wrapping_add((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len); total_dma_mem = __nv; __nv };
                    }
                }
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_overview\0".as_ptr()) as *const u8), (586 as i32), ((b"Total heap mem: %zu bytes, total dma mem: %zu bytes\0".as_ptr()) as *const u8), (g_trace).total_trace_mem, total_dma_mem);
 };
    spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
    { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_overview\0".as_ptr()) as *const u8), (590 as i32), ((b"\0".as_ptr()) as *const u8));
 };
}

// source line 593
unsafe extern "C" fn cam_mem_trace_query(mut threshold: u64) {
    let mut now: i64 = 0 as i64;
    let mut kept_time_ms: u64 = 0 as u64;
    let mut len: u64 = (0 as u64);
    let mut remain_len: u64 = 0 as u64;
    let mut line_len: u64 = 0 as u64;
    let mut flags: u64 = 0 as u64;
    let mut trace_header: *mut cam_mem_trace_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_header);
    let mut kept_time_str: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut line_buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut log_buf: [u8; 512] = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    now = ktime_get();
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (list_empty((((((&raw mut (g_trace).trace_list)) as *mut list_head)) as *const list_head))) != 0 {
        spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_trace_query\0".as_ptr()) as *const u8), (609 as i32), ((b"Empty memory trace list\0".as_ptr()) as *const u8));
 };
        return;
    }
    {
        trace_header = { {
}
((((((((*((((&raw mut (g_trace).trace_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_header) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_mem_trace_header = { {
}
(((((((((*(trace_header)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_header) }; trace_header = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(trace_header)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (g_trace).trace_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            kept_time_ms = (({ let __a: i64 = ((now).wrapping_sub((*(trace_header)).timestamp)); let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
            if ((kept_time_ms) >= ((((1000 as i32)) as u64))) {
                scnprintf((((&raw mut (kept_time_str))) as *mut u8), (((8 as i32)) as u64), ((b"%llds\0".as_ptr()) as *const u8), { let __a: u64 = kept_time_ms; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
            } else {
                scnprintf((((&raw mut (kept_time_str))) as *mut u8), (((8 as i32)) as u64), ((b"%lldms\0".as_ptr()) as *const u8), kept_time_ms);
            }
            if ((kept_time_ms) >= (((threshold).wrapping_mul((((1000 as i32)) as u64))))) {
                memset((((((&raw mut (line_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
                line_len = ((scnprintf((((&raw mut (line_buf))) as *mut u8), (((256 as i32)) as u64), ((b"Mem owner %s, size %lu bytes, flags %#x%s, kept_time %s\0".as_ptr()) as *const u8), (((&raw mut (*(trace_header)).mem_owner)) as *mut u8), (*(trace_header)).size, (*(trace_header)).flags, cam_mem_trace_get_gfp_type((*(trace_header)).flags), (((&raw mut (kept_time_str))) as *mut u8))) as u64);
                remain_len = (((((512 as i32)) as u64)).wrapping_sub(len));
                if ((remain_len) < (line_len)) {
                    { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_query\0".as_ptr()) as *const u8), (631 as i32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (log_buf))) as *mut u8));
 };
                    memset((((((&raw mut (log_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((512 as i32)) as u64));
                    len = (0 as u64);
                }
                cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((512 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((22 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (line_buf))) as *mut u8));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
    if (((((*((((&raw mut (log_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_query\0".as_ptr()) as *const u8), (642 as i32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (log_buf))) as *mut u8));
 };
    } else {
        { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_query\0".as_ptr()) as *const u8), (644 as i32), ((b"No allocated mem kept >= %llds\0".as_ptr()) as *const u8), threshold);
 };
    }
}

// source line 647
unsafe extern "C" fn cam_mem_trace_query_mass_mem() {
    let mut now: i64 = 0 as i64;
    let mut page: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut kept_time_sec: u64 = 0 as u64;
    let mut flags: u64 = 0 as u64;
    let mut trace_header: *mut cam_mem_trace_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_header);
    let mut page_header: *mut cam_mem_trace_record_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_trace_record_page);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    now = ktime_get();
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((8192 as i32)) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((8192 as i32)) as u64));
}
_res } }) as *mut u8);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_trace).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        page_header = { {
}
((((((((*((((&raw mut (g_trace).record_page_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_mem_trace_record_page = { {
}
(((((((((*(page_header)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_record_page) }; page_header = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(page_header)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (g_trace).record_page_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            page = (((page_header) as *mut u8)).wrapping_offset(((40u64)) as isize);
            memcpy(((buf) as *mut core::ffi::c_void), ((page) as *const core::ffi::c_void), (((8192 as i32)) as u64));
            buf_ptr = buf;
            token = strsep((((&raw mut (buf_ptr))) as *mut *mut u8), ((b"$\0".as_ptr()) as *const u8));
            '__kf_loop_2: while ((token) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_query_mass_mem\0".as_ptr()) as *const u8), (669 as i32), ((b"%s\0".as_ptr()) as *const u8), token);
 };
                token = strsep((((&raw mut (buf_ptr))) as *mut *mut u8), ((b"$\0".as_ptr()) as *const u8));
            }
            memset(((buf) as *mut core::ffi::c_void), (0 as i32), (((8192 as i32)) as u64));
        }
    }
    {
        trace_header = { {
}
((((((((*((((&raw mut (g_trace).trace_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_header) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut cam_mem_trace_header = { {
}
(((((((((*(trace_header)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_trace_header) }; trace_header = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(trace_header)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (g_trace).trace_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            kept_time_sec = (({ let __a: i64 = ((now).wrapping_sub((*(trace_header)).timestamp)); let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
            if (((*(trace_header)).size) > (((mass_mem_threshold) as u64))) {
                { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_query_mass_mem\0".as_ptr()) as *const u8), (684 as i32), ((b"In-use mem: owner %s, size %lu bytes, flags %#x%s, kept_time %llds\n\0".as_ptr()) as *const u8), (((&raw mut (*(trace_header)).mem_owner)) as *mut u8), (*(trace_header)).size, (*(trace_header)).flags, cam_mem_trace_get_gfp_type((*(trace_header)).flags), kept_time_sec);
 };
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (g_trace).lock)) as *mut spinlock), flags);
    vfree(((buf) as *const core::ffi::c_void));
}

// source line 691
unsafe extern "C" fn cam_mem_trace_read(mut file: *mut file, mut ubuf: *mut u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut offset: i32 = 0 as i32;
    let mut display_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    display_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((2048 as i32)) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((2048 as i32)) as u64));
}
_res } }) as *mut u8);
    offset = scnprintf(display_buf, (((2048 as i32)) as u64), ((b"\nHeap mem trace is %s\n\n\0".as_ptr()) as *const u8), (if (((mem_trace_en) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    strlcat(display_buf, ((b"Usage:\n$DEBUGFS_NODE : /sys/kernel/debug/camera/memmgr/mem_trace\n+-----------------------------------+---------------------------------+\n|Print usage or get output info     |cat $DEBUGFS_NODE                |\n+-----------------------------------+---------------------------------+\n|Enable the heap memory trace       |echo enable > $DEBUGFS_NODE      |\n+-----------------------------------+---------------------------------+\n|Disable the heap memory trace      |echo disable > $DEBUGFS_NODE     |\n+-----------------------------------+---------------------------------+\n|Get allocated memory overview      |echo 0 > $DEBUGFS_NODE           |\n+-----------------------------------+---------------------------------+\n|Print all allocated heap mem       |echo 1 > $DEBUGFS_NODE           |\n+-----------------------------------+---------------------------------+\n|Print threshold based sedentary mem|echo 2 $THRESHOLD > $DEBUGFS_NODE|\n+-----------------------------------+---------------------------------+\n|Print records of massive memories  |echo 3 > $DEBUGFS_NODE           |\n+-----------------------------------+---------------------------------+\n\n#For enable/disable cmds - kill camera provider to effect the cmd.\n\n\0".as_ptr()) as *const u8), (((((2048 as i32)).wrapping_sub(offset))) as u64));
    count = ((simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), size, ppos, ((display_buf) as *const core::ffi::c_void), strlen(((display_buf) as *const u8)))) as i32);
    vfree(((display_buf) as *const core::ffi::c_void));
    return ((count) as i64);
}

// source line 710
unsafe extern "C" fn cam_mem_trace_write(mut file: *mut file, mut ubuf: *const u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd: u32 = 0 as u32;
    let mut param: u32 = 0 as u32;
    '__lbl_query: {
        buf = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        param = (0 as u32);
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), (64u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        buf_ptr = (((&raw mut (buf))) as *mut u8);
        token = strsep((((&raw mut (buf_ptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_trace_write\0".as_ptr()) as *const u8), (724 as i32), ((b"Empty input\0".as_ptr()) as *const u8));
 };
        } else {
            if !(strnstr(((token) as *const u8), ((b"enable\0".as_ptr()) as *const u8), (((6 as i32)) as u64))).is_null() {
                (g_trace).trace_premise = ((1 as i32)) != 0;
            } else {
                if !(strnstr(((token) as *const u8), ((b"disable\0".as_ptr()) as *const u8), (((7 as i32)) as u64))).is_null() {
                    (g_trace).trace_premise = ((0 as i32)) != 0;
                } else {
                    if ((kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (cmd))) as *mut u32))) == ((0 as i32))) {
                        break '__lbl_query;
                    } else {
                        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_trace_write\0".as_ptr()) as *const u8), (732 as i32), ((b"Invalid input : %s\0".as_ptr()) as *const u8), token);
 };
                    }
                }
            }
        }
        return ((size) as i64);
    } // label: query
    let __kf_sw_s_1: usize = match ((cmd) as i128) {
        0 => 0,
        2 => 1,
        1 => 2,
        3 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            cam_mem_trace_overview();
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            token = buf_ptr;
            if (((((!(!(token).is_null()))) || (((kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (param))) as *mut u32))) != ((0 as i32)))))) || (((param) == ((0 as u32))))) {
                { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_write\0".as_ptr()) as *const u8), (745 as i32), ((b"Params err: No threshold to query sedentary mem\0".as_ptr()) as *const u8));
 };
                return ((size) as i64);
            }
        }
        if __kf_sw_s_1 <= 2 {
            cam_mem_trace_query(((param) as u64));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            cam_mem_trace_query_mass_mem();
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_trace_write\0".as_ptr()) as *const u8), (756 as i32), ((b"Unsupported param %s\0".as_ptr()) as *const u8), token);
 };
        }
    }
    return ((size) as i64);
    0 as i64
}

// source line 769
unsafe extern "C" fn cam_mem_mgr_create_debug_fs() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        rc = (0 as i32);
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (((!(cam_debugfs_available()))) || (!((g_cam_mem_mgr_debug).dentry).is_null())) {
            return (0 as i32);
        }
        rc = cam_debugfs_create_subdir(((b"memmgr\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_create_debug_fs\0".as_ptr()) as *const u8), (779 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (g_cam_mem_mgr_debug).dentry = dbgfileptr;
        debugfs_create_bool(((b"alloc_profile_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (g_cam_mem_mgr_debug).dentry, (((&raw mut (g_cam_mem_mgr_debug).alloc_profile_enable)) as *mut bool));
        debugfs_create_bool(((b"override_cpu_access_dir\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (g_cam_mem_mgr_debug).dentry, (((&raw mut (g_cam_mem_mgr_debug).override_cpu_access_dir)) as *mut bool));
        debugfs_create_file_full(((b"mem_trace\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (g_cam_mem_mgr_debug).dentry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_mem_trace))) as *const file_operations));
    } // label: end
    return rc;
    0 as i32
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_init() -> i32 {
    let mut bitmap_size: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_put_heaps: {
        '__lbl_clean_bitmap_and_mutex: {
            rc = (0 as i32);
            if (atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0 {
                return (0 as i32);
            }
            if (cam_smmu_need_force_alloc_cached((((&raw mut (tbl).force_cache_allocs)) as *mut bool))) != 0 {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_init\0".as_ptr()) as *const u8), (895 as i32), ((b"Error in getting force cache alloc flag\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (tbl).need_shared_buffer_padding = cam_smmu_need_shared_buffer_padding();
            rc = cam_mem_mgr_get_dma_heaps();
            if (rc) != 0 {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_init\0".as_ptr()) as *const u8), (904 as i32), ((b"Failed in getting dma heaps rc=%d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            bitmap_size = (((256 as u64)) as i32);
            (tbl).bitmap = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((bitmap_size) as u64), (3264 as u32), ((b"cam_mem_mgr_init\0".as_ptr()) as *const u8), (922 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
            if (!(!((tbl).bitmap).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_put_heaps;
            }
            (tbl).bufq_capacity = (0 as u64);
            bitmap_zero((((tbl).bitmap) as *mut u64), (((2048 as i32)) as u32));
            set_bit((0 as i64), (((tbl).bitmap) as *mut u64));
            {
                __mutex_init((((&raw mut (tbl).m_lock)) as *mut mutex), ((b"&tbl.m_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            atomic_set((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t), (1 as i32));
            cam_mem_mgr_create_debug_fs();
            cam_common_register_mini_dump_cb(Some(cam_mem_mgr_mini_dump_cb), ((b"cam_mem\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            rc = cam_smmu_driver_init((((&raw mut (tbl).csf_version)) as *mut cam_csf_version), (((&raw mut (tbl).max_hdls_supported)) as *mut i32));
            if (rc) != 0 {
                break '__lbl_clean_bitmap_and_mutex;
            }
            if (!(((tbl).max_hdls_supported) != 0)) {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_init\0".as_ptr()) as *const u8), (944 as i32), ((b"Invalid number of supported handles\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_clean_bitmap_and_mutex;
            }
            (tbl).max_hdls_info_size = (((40u64)).wrapping_mul((((tbl).max_hdls_supported) as u64)));
            (tbl).buf_smmu_hdls = __kmem_cache_create(((b"buf_smmu_hdls\0".as_ptr()) as *const u8), (((tbl).max_hdls_info_size) as u32), (0 as u32), (0 as u32), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None));
            if (!(!((tbl).buf_smmu_hdls).is_null())) {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_init\0".as_ptr()) as *const u8), (956 as i32), ((b"Failed to create hdls_info slab cache, size=%zu\0".as_ptr()) as *const u8), (tbl).max_hdls_info_size);
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_clean_bitmap_and_mutex;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_init\0".as_ptr()) as *const u8), (961 as i32), ((b"hdls_info slab cache created, object size=%zu\0".as_ptr()) as *const u8), (tbl).max_hdls_info_size);
 };
}
 };
            return (0 as i32);
        } // label: clean_bitmap_and_mutex
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((tbl).bitmap) as *const core::ffi::c_void)); } } else { { kvfree((((tbl).bitmap) as *const core::ffi::c_void)); } });
        (tbl).bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        mutex_destroy((((&raw mut (tbl).m_lock)) as *mut mutex));
        atomic_set((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t), (0 as i32));
    } // label: put_heaps
    cam_mem_mgr_put_dma_heaps();
    return rc;
    0 as i32
}

// source line 979
unsafe extern "C" fn cam_mem_alloc_chunk(mut chunk: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    (*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((278528 as u64), (3264 as u32), ((b"cam_mem_alloc_chunk\0".as_ptr()) as *const u8), (984 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((278528 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((278528 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((1024 as i32)) as u64), (272u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((1024 as i32)) as u64), (272u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_mem_buf_queue);
    if (!(!((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))).is_null())) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_alloc_chunk\0".as_ptr()) as *const u8), (986 as i32), ((b"Failed to grow bufq: chunk %d alloc failed\0".as_ptr()) as *const u8), chunk);
 };
        return ((12 as i32)).wrapping_neg();
    }
    atomic_set((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset((chunk) as isize))) as *mut atomic_t), (0 as i32));
    {
        i = ((chunk).wrapping_mul((1024 as i32)));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((chunk).wrapping_add((1 as i32)))).wrapping_mul((1024 as i32)))))) { break '__kf_loop_1; }
            (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd = ((1 as i32)).wrapping_neg();
            (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle = ((1 as i32)).wrapping_neg();
            cam_mem_mgr_reset_presil_params(i);
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex), ((b"&CAM_BUFQ_GET(i)->q_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                spinlock_check((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
                (*((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
        }
    }
    return (0 as i32);
}

// source line 1003
unsafe extern "C" fn cam_mem_find_free_slot(mut num_chunks: i32, mut idx: *mut i32, mut new_chunk: *mut i32) -> bool {
    let mut j: i32 = 0 as i32;
    let mut start: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    let mut scan_from: u64 = 0 as u64;
    let mut free_slot: u64 = 0 as u64;
    (*(new_chunk)) = num_chunks;
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (num_chunks))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((j) as isize))).is_null())) {
                if (((*(new_chunk))) == (num_chunks)) {
                    (*(new_chunk)) = j;
                }
                continue '__kf_loop_1;
            }
            start = ((((j) as u64)).wrapping_mul((((1024 as i32)) as u64)));
            scan_from = (if (start) != 0 { start } else { (1 as u64) });
            end = ((start).wrapping_add((((1024 as i32)) as u64)));
            free_slot = find_next_zero_bit((((tbl).bitmap) as *const u64), end, scan_from);
            if ((free_slot) < (end)) {
                (*(idx)) = ((free_slot) as i32);
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1036
unsafe extern "C" fn cam_mem_grow_chunk_if_needed(mut idx: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut chunk: i32 = 0 as i32;
    let mut num_chunks: i32 = 0 as i32;
    let mut start: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    let mut scan_from: u64 = 0 as u64;
    num_chunks = (({ let __a: u64 = (tbl).bufq_capacity; let __b: u64 = (((1024 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    if cam_mem_find_free_slot(num_chunks, idx, (((&raw mut (chunk))) as *mut i32)) {
        return (0 as i32);
    }
    if ((chunk) >= ((2 as i32))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_grow_chunk_if_needed\0".as_ptr()) as *const u8), (1048 as i32), ((b"bufq at max capacity %u slots\0".as_ptr()) as *const u8), (2048 as i32));
 };
        return ((28 as i32)).wrapping_neg();
    }
    rc = cam_mem_alloc_chunk(chunk);
    if (rc) != 0 {
        return rc;
    }
    if ((chunk) == (num_chunks)) {
        { let __lp = ((&raw mut (tbl).bufq_capacity)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1024 as i32)) as u64)); *__lp = __nv; __nv };
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_grow_chunk_if_needed\0".as_ptr()) as *const u8), (1059 as i32), ((b"CHUNK CREATE: chunk %d created, %u slots, bufq capacity now %zu\0".as_ptr()) as *const u8), chunk, (1024 as i32), (tbl).bufq_capacity);
 };
}
 };
        (*(idx)) = ((find_first_zero_bit((((tbl).bitmap) as *const u64), (tbl).bufq_capacity)) as i32);
    } else {
        start = ((((chunk) as u64)).wrapping_mul((((1024 as i32)) as u64)));
        scan_from = (if (start) != 0 { start } else { (1 as u64) });
        end = ((start).wrapping_add((((1024 as i32)) as u64)));
        (*(idx)) = ((find_next_zero_bit((((tbl).bitmap) as *const u64), end, scan_from)) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_grow_chunk_if_needed\0".as_ptr()) as *const u8), (1067 as i32), ((b"chunk %d re-allocated, slot %d, bufq capacity now %zu\0".as_ptr()) as *const u8), chunk, (*(idx)), (tbl).bufq_capacity);
 };
}
 };
    }
    return (0 as i32);
}

// source line 1073
unsafe extern "C" fn cam_mem_get_slot() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
        rc = cam_mem_grow_chunk_if_needed((((&raw mut (idx))) as *mut i32));
        if (rc) != 0 {
            mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
            return rc;
        }
        set_bit(((idx) as i64), (((tbl).bitmap) as *mut u64));
        atomic_inc((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut atomic_t));
        mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((tbl).buf_smmu_hdls, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((tbl).buf_smmu_hdls, (3520 as u32));
}
_res } }) as *mut cam_mem_buf_hw_hdl_info);
        if (!(!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).is_null())) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_slot\0".as_ptr()) as *const u8), (1091 as i32), ((b"Failed to allocate hdls_info for slot idx: %d\0".as_ptr()) as *const u8), idx);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active = ((1 as i32)) != 0;
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).release_deferred = ((0 as i32)) != 0;
        ktime_get_real_ts64((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp)) as *mut timespec64));
        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_heap_type = (((2 as i32)) as u32);
        mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        return idx;
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
    clear_bit(((idx) as i64), (((tbl).bitmap) as *mut u64));
    mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
    if atomic_dec_and_test((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut atomic_t)) {
        cam_mem_shrink_chunk_if_empty(idx);
    }
    return rc;
    0 as i32
}

// source line 1115
unsafe extern "C" fn cam_mem_put_slot(mut idx: i32) {
    mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active = ((0 as i32)) != 0;
    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).release_deferred = ((0 as i32)) != 0;
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_internal = ((0 as i32)) != 0;
    memset((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref));
    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref));
    if !((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).is_null() {
        kmem_cache_free((tbl).buf_smmu_hdls, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info) as *mut core::ffi::c_void));
        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
    }
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
    clear_bit(((idx) as i64), (((tbl).bitmap) as *mut u64));
    mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
    if atomic_dec_and_test((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut atomic_t)) {
        cam_mem_shrink_chunk_if_empty(idx);
    }
}

// source line 1139
unsafe extern "C" fn cam_mem_mgr_is_iova_info_updated_locked(mut hw_vaddr_info_arr: *mut cam_mem_buf_hw_hdl_info, mut mmu_hdl: i32) -> bool {
    let mut entry: i32 = 0 as i32;
    let mut iommu_hdl: i32 = 0 as i32;
    let mut vaddr_entry: *mut cam_mem_buf_hw_hdl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
    iommu_hdl = ((((((mmu_hdl) as u64)) & ((268435455 as u64)))) as i32);
    if (!(cam_mem_mgr_get_hwva_entry_idx(iommu_hdl, (((&raw mut (entry))) as *mut i32)))) {
        return ((0 as i32)) != 0;
    }
    vaddr_entry = ((((hw_vaddr_info_arr).wrapping_offset((entry) as isize))) as *mut cam_mem_buf_hw_hdl_info);
    if ((((((*(vaddr_entry)).valid_mapping) as i32)) != 0) && ((((*(vaddr_entry)).iommu_hdl) == (iommu_hdl)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1160
unsafe extern "C" fn cam_mem_mgr_update_iova_info_locked(mut hw_vaddr_info_arr: *mut cam_mem_buf_hw_hdl_info, mut vaddr: u64, mut mmu_hdl: i32, mut len: u64, mut valid_mapping: bool, mut ref_count: *mut kref) {
    let mut entry: i32 = 0 as i32;
    let mut iommu_hdl: i32 = 0 as i32;
    let mut vaddr_entry: *mut cam_mem_buf_hw_hdl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
    iommu_hdl = ((((((mmu_hdl) as u64)) & ((268435455 as u64)))) as i32);
    if (!(cam_mem_mgr_get_hwva_entry_idx(iommu_hdl, (((&raw mut (entry))) as *mut i32)))) {
        return;
    }
    vaddr_entry = ((((hw_vaddr_info_arr).wrapping_offset((entry) as isize))) as *mut cam_mem_buf_hw_hdl_info);
    (*(vaddr_entry)).vaddr = vaddr;
    (*(vaddr_entry)).iommu_hdl = iommu_hdl;
    (*(vaddr_entry)).addr_updated = ((1 as i32)) != 0;
    (*(vaddr_entry)).valid_mapping = valid_mapping;
    (*(vaddr_entry)).len = len;
    (*(vaddr_entry)).ref_count = ref_count;
}

// source line 1185
unsafe extern "C" fn cam_mem_mgr_try_retrieving_hwva_locked(mut idx: i32, mut mmu_handle: i32, mut iova_ptr: *mut u64, mut len_ptr: *mut u64, mut buf_tracker: *mut list_head) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut entry: i32 = 0 as i32;
    let mut iommu_hdl: i32 = 0 as i32;
    let mut hdl_info: *mut cam_mem_buf_hw_hdl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
    iommu_hdl = ((((((mmu_handle) as u64)) & ((268435455 as u64)))) as i32);
    if cam_mem_mgr_get_hwva_entry_idx(iommu_hdl, (((&raw mut (entry))) as *mut i32)) {
        hdl_info = (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).wrapping_offset((entry) as isize))) as *mut cam_mem_buf_hw_hdl_info);
        if (((((*(hdl_info)).iommu_hdl) == (iommu_hdl))) && (((((*(hdl_info)).addr_updated) as i32)) != 0)) {
            (*(iova_ptr)) = (*(hdl_info)).vaddr;
            (*(len_ptr)) = (*(hdl_info)).len;
            if !(buf_tracker).is_null() {
                cam_smmu_add_buf_to_track_list((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (((&raw mut (*(hdl_info)).ref_count)) as *mut *mut kref), buf_tracker, ((((((((((iommu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32));
            }
            rc = (0 as i32);
        }
    }
    return rc;
}

// source line 1213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_get_io_buf(mut buf_handle: i32, mut mmu_handle: i32, mut iova_ptr: *mut u64, mut len_ptr: *mut u64, mut flags: *mut u32, mut buf_tracker: *mut list_head) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut retrieved_iova: bool = false;
    let mut ref_count: *mut kref = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kref);
    '__lbl_err: {
        '__lbl_end: {
            rc = (0 as i32);
            retrieved_iova = ((0 as i32)) != 0;
            (*(len_ptr)) = (0 as u64);
            if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_io_buf\0".as_ptr()) as *const u8), (1224 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            idx = ((buf_handle) & ((32767 as i32)));
            if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
                return ((2 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
            if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_io_buf\0".as_ptr()) as *const u8), (1235 as i32), ((b"Buffer at idx=%d is already unmapped,\0".as_ptr()) as *const u8), idx);
 };
                rc = ((11 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if ((buf_handle) != ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if !(flags).is_null() {
                (*(flags)) = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags;
            }
            rc = cam_mem_mgr_try_retrieving_hwva_locked(idx, mmu_handle, iova_ptr, len_ptr, buf_tracker);
            if (!((rc) != 0)) {
                retrieved_iova = ((1 as i32)) != 0;
                break '__lbl_end;
            }
            if (((((buf_handle) & ((32768 as i32)))) >> (((15 as i32)) as u32))) != 0 {
                rc = cam_smmu_get_stage2_iova(mmu_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, iova_ptr, len_ptr, buf_tracker, (((&raw mut (ref_count))) as *mut *mut kref));
            } else {
                rc = cam_smmu_get_iova(mmu_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, iova_ptr, len_ptr, buf_tracker, (((&raw mut (ref_count))) as *mut *mut kref));
            }
            if (rc) != 0 {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_io_buf\0".as_ptr()) as *const u8), (1266 as i32), ((b"failed to find buf_hdl:0x%x, mmu_hdl: 0x%x for fd:%d i_ino:%lu\0".as_ptr()) as *const u8), buf_handle, mmu_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino);
 };
                break '__lbl_err;
            }
            cam_mem_mgr_update_iova_info_locked((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info, (*(iova_ptr)), mmu_handle, (*(len_ptr)), ((0 as i32)) != 0, ref_count);
        } // label: end
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_get_io_buf\0".as_ptr()) as *const u8), (1278 as i32), ((b"handle:0x%x fd:%d i_ino:%lu iova_ptr:0x%lx len_ptr:%lu retrieved from bufq: %s\0".as_ptr()) as *const u8), mmu_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (*(iova_ptr)), (*(len_ptr)), (if (((retrieved_iova) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    } // label: err
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_get_cpu_buf(mut buf_handle: i32, mut vaddr_ptr: *mut u64, mut len: *mut u64) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (!((!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_cpu_buf\0".as_ptr()) as *const u8), (1292 as i32), ((b"Calling from softirq/atomic context\0".as_ptr()) as *const u8));
 };
            dump_stack();
            return ((22 as i32)).wrapping_neg();
        }
        if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_cpu_buf\0".as_ptr()) as *const u8), (1298 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((!((buf_handle) != 0))) || ((!(!(vaddr_ptr).is_null()))))) || ((!(!(len).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        idx = ((buf_handle) & ((32767 as i32)));
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_cpu_buf\0".as_ptr()) as *const u8), (1313 as i32), ((b"Buffer at idx=%d is already unmapped,\0".as_ptr()) as *const u8), idx);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((buf_handle) != ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_cpu_buf\0".as_ptr()) as *const u8), (1320 as i32), ((b"idx: %d Invalid buf handle %d\0".as_ptr()) as *const u8), idx, buf_handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((8 as i32)) as u32)))) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_cpu_buf\0".as_ptr()) as *const u8), (1327 as i32), ((b"idx: %d Invalid flag 0x%x\0".as_ptr()) as *const u8), idx, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
        if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr) != 0) && ((kref_get_unless_zero((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref))) != 0)) {
            (*(vaddr_ptr)) = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr;
            (*(len)) = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len;
        } else {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_get_cpu_buf\0".as_ptr()) as *const u8), (1338 as i32), ((b"No KMD access requested, kmdvddr= %p, idx= %d, buf_handle= %d\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr, idx, buf_handle);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_cache_ops(mut cmd: *mut cam_mem_cache_ops_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut cache_dir: u32 = 0 as u32;
    let mut dmabuf_flag: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        dmabuf_flag = (0 as u64);
        if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cache_ops\0".as_ptr()) as *const u8), (1355 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(cmd).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        idx = (((*(cmd)).buf_handle) & ((32767 as i32)));
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
        if (!((((generic_test_bit(((idx) as u64), (((tbl).bitmap) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cache_ops\0".as_ptr()) as *const u8), (1369 as i32), ((b"Buffer at idx=%d is already unmapped,\0".as_ptr()) as *const u8), idx);
 };
            mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        if (((*(cmd)).buf_handle) != ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = dma_buf_get_flags((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, (((&raw mut (dmabuf_flag))) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cache_ops\0".as_ptr()) as *const u8), (1383 as i32), ((b"cache get flags failed %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_cache_ops\0".as_ptr()) as *const u8), (1388 as i32), ((b"Calling dmap buf APIs for cache operations\0".as_ptr()) as *const u8));
 };
}
 };
        cache_dir = (0 as u32);
        rc = dma_buf_begin_cpu_access((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, (((if (((*(cmd)).mem_cache_ops) == ((((3 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cache_ops\0".as_ptr()) as *const u8), (1417 as i32), ((b"dma begin access failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        rc = dma_buf_end_cpu_access((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, cache_dir);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cache_ops\0".as_ptr()) as *const u8), (1424 as i32), ((b"dma end access failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_cpu_access_op(mut cmd: *mut cam_mem_cpu_access_op) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut direction: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1440 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(cmd).is_null())) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1445 as i32), ((b"Invalid cmd\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = (((*(cmd)).buf_handle) & ((32767 as i32)));
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1452 as i32), ((b"Invalid idx=%d, buf_handle 0x%x, access=0x%x\0".as_ptr()) as *const u8), idx, (*(cmd)).buf_handle, (*(cmd)).access);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
        if (!((((generic_test_bit(((idx) as u64), (((tbl).bitmap) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1458 as i32), ((b"Buffer at idx=%d is already freed/unmapped\0".as_ptr()) as *const u8), idx);
 };
            mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        if (((*(cmd)).buf_handle) != ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1468 as i32), ((b"Buffer at idx=%d is different incoming handle 0x%x, actual handle 0x%x\0".as_ptr()) as *const u8), idx, (*(cmd)).buf_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1475 as i32), ((b"buf_handle=0x%x, access=0x%x, access_type=0x%x, override_access=%d\0".as_ptr()) as *const u8), (*(cmd)).buf_handle, (*(cmd)).access, (*(cmd)).access_type, (((g_cam_mem_mgr_debug).override_cpu_access_dir) as i32));
 };
}
 };
        if ((((((((*(cmd)).access_type) as u64)) & ((1 as u64)))) != 0) && (((((((*(cmd)).access_type) as u64)) & ((2 as u64)))) != 0)) {
            direction = (0 as u32);
        } else {
            if ((((((*(cmd)).access_type) as u64)) & ((1 as u64)))) != 0 {
                direction = (((2 as i32)) as u32);
            } else {
                if ((((((*(cmd)).access_type) as u64)) & ((2 as u64)))) != 0 {
                    direction = (((1 as i32)) as u32);
                } else {
                    direction = (0 as u32);
                    { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1488 as i32), ((b"Invalid access type buf_handle=0x%x, access=0x%x, access_type=0x%x\0".as_ptr()) as *const u8), (*(cmd)).buf_handle, (*(cmd)).access, (*(cmd)).access_type);
 };
                }
            }
        }
        if (g_cam_mem_mgr_debug).override_cpu_access_dir {
            direction = (0 as u32);
        }
        if ((((((*(cmd)).access) as u64)) & ((1 as u64)))) != 0 {
            rc = dma_buf_begin_cpu_access((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, direction);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1499 as i32), ((b"dma begin cpu access failed rc=%d, buf_handle=0x%x, access=0x%x, access_type=0x%x\0".as_ptr()) as *const u8), rc, (*(cmd)).buf_handle, (*(cmd)).access, (*(cmd)).access_type);
 };
                break '__lbl_end;
            }
        }
        if ((((((*(cmd)).access) as u64)) & ((2 as u64)))) != 0 {
            rc = dma_buf_end_cpu_access((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, direction);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_cpu_access_op\0".as_ptr()) as *const u8), (1509 as i32), ((b"dma end cpu access failed rc=%d, buf_handle=0x%x, access=0x%x, access_type=0x%x\0".as_ptr()) as *const u8), rc, (*(cmd)).buf_handle, (*(cmd)).access, (*(cmd)).access_type);
 };
                break '__lbl_end;
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1524
unsafe extern "C" fn cam_mem_mgr_put_dma_heaps() {
    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_put_dma_heaps\0".as_ptr()) as *const u8), (1526 as i32), ((b"Releasing DMA Buf heaps usage\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 1529
unsafe extern "C" fn cam_mem_mgr_get_dma_heaps() -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_put_heaps: {
        rc = (0 as i32);
        (tbl).system_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).system_movable_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).system_uncached_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).camera_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).camera_uncached_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).secure_display_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).ubwc_p_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).ubwc_p_movable_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        (tbl).system_heap = dma_heap_find(((b"qcom,system\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).system_heap) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((tbl).system_heap) as *const core::ffi::c_void))) as i32);
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1546 as i32), ((b"qcom system heap not found, rc=%d\0".as_ptr()) as *const u8), rc);
 };
            (tbl).system_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
            break '__lbl_put_heaps;
        }
        (tbl).system_movable_heap = dma_heap_find(((b"qcom,system-movable\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).system_movable_heap) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((tbl).system_movable_heap) as *const core::ffi::c_void))) as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1554 as i32), ((b"qcom system heap not found, rc=%d\0".as_ptr()) as *const u8), rc);
 };
}
 };
            (tbl).system_movable_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        }
        (tbl).system_uncached_heap = dma_heap_find(((b"qcom,system-uncached\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).system_uncached_heap) as *const core::ffi::c_void)) {
            if (tbl).force_cache_allocs {
                { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1565 as i32), ((b"qcom system-uncached heap not found, err=%d\0".as_ptr()) as *const u8), __kforge_ptr_err((((tbl).system_uncached_heap) as *const core::ffi::c_void)));
 };
}
 };
                (tbl).system_uncached_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
            } else {
                rc = ((__kforge_ptr_err((((tbl).system_uncached_heap) as *const core::ffi::c_void))) as i32);
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1572 as i32), ((b"qcom system-uncached heap not found, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                (tbl).system_uncached_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
                break '__lbl_put_heaps;
            }
        }
        (tbl).ubwc_p_heap = dma_heap_find(((b"qcom,ubwcp\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).ubwc_p_heap) as *const core::ffi::c_void)) {
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1580 as i32), ((b"qcom ubwcp heap not found, err=%d\0".as_ptr()) as *const u8), __kforge_ptr_err((((tbl).ubwc_p_heap) as *const core::ffi::c_void)));
 };
}
 };
            (tbl).ubwc_p_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        }
        (tbl).ubwc_p_movable_heap = dma_heap_find(((b"qcom,ubwcp-movable\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).ubwc_p_movable_heap) as *const core::ffi::c_void)) {
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1587 as i32), ((b"qcom ubwcp movable heap not found, err=%d\0".as_ptr()) as *const u8), __kforge_ptr_err((((tbl).ubwc_p_movable_heap) as *const core::ffi::c_void)));
 };
}
 };
            (tbl).ubwc_p_movable_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        }
        (tbl).secure_display_heap = dma_heap_find(((b"qcom,display\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).secure_display_heap) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((tbl).secure_display_heap) as *const core::ffi::c_void))) as i32);
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1595 as i32), ((b"qcom,display heap not found, rc=%d\0".as_ptr()) as *const u8), rc);
 };
            (tbl).secure_display_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
            break '__lbl_put_heaps;
        }
        (tbl).camera_heap = dma_heap_find(((b"qcom,camera\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).camera_heap) as *const core::ffi::c_void)) {
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1604 as i32), ((b"qcom camera heap not found, err=%d\0".as_ptr()) as *const u8), __kforge_ptr_err((((tbl).camera_heap) as *const core::ffi::c_void)));
 };
}
 };
            (tbl).camera_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        }
        (tbl).camera_uncached_heap = dma_heap_find(((b"qcom,camera-uncached\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((tbl).camera_uncached_heap) as *const core::ffi::c_void)) {
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1612 as i32), ((b"qcom camera heap not found, err=%d\0".as_ptr()) as *const u8), __kforge_ptr_err((((tbl).camera_uncached_heap) as *const core::ffi::c_void)));
 };
}
 };
            (tbl).camera_uncached_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
        }
        { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_mgr_get_dma_heaps\0".as_ptr()) as *const u8), (1620 as i32), ((b"Heaps : system=%pK %pK, system_uncached=%pK, camera=%pK, camera-uncached=%pK, secure_display=%pK, ubwc_p=%pK %pK\0".as_ptr()) as *const u8), (tbl).system_heap, (tbl).system_movable_heap, (tbl).system_uncached_heap, (tbl).camera_heap, (tbl).camera_uncached_heap, (tbl).secure_display_heap, (tbl).ubwc_p_heap, (tbl).ubwc_p_movable_heap);
 };
        return (0 as i32);
    } // label: put_heaps
    cam_mem_mgr_put_dma_heaps();
    return rc;
    0 as i32
}

// source line 1651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_check_for_supported_heaps(mut heap_mask: *mut u64) -> i32 {
    let mut heap_caps: u64 = (0 as u64);
    if (!(!(heap_mask).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if !((tbl).ubwc_p_heap).is_null() {
        { let __old = heap_caps; let __nv = (__old | ((1 as u64))); heap_caps = __nv; __nv };
    }
    if ((!((tbl).camera_heap).is_null()) || (!((tbl).camera_uncached_heap).is_null())) {
        { let __old = heap_caps; let __nv = (__old | ((2 as u64))); heap_caps = __nv; __nv };
    }
    (*(heap_mask)) = heap_caps;
    return (0 as i32);
}

// source line 1668
unsafe extern "C" fn cam_mem_util_get_dma_buf(mut len: u64, mut cam_flags: u32, mut alloc_type: u32, mut buf: *mut *mut dma_buf, mut i_ino: *mut u64, mut heap_type: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut heap: *mut dma_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
    let mut try_heap: *mut dma_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut use_cached_heap: bool = false;
    let mut arg: mem_buf_lend_kernel_arg = core::mem::zeroed::<mem_buf_lend_kernel_arg>();
    let mut vmids: [i32; 4] = core::mem::zeroed::<[i32; 4]>();
    let mut perms: [i32; 4] = core::mem::zeroed::<[i32; 4]>();
    let mut num_vmids: i32 = 0 as i32;
    '__lbl_release_heap: {
        '__lbl_end: {
            rc = (0 as i32);
            heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
            try_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
            microsec = (0 as i64);
            use_cached_heap = ((0 as i32)) != 0;
            num_vmids = (0 as i32);
            if (!(!(buf).is_null())) {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1688 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (g_cam_mem_mgr_debug).alloc_profile_enable {
                ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
            }
            if (((((cam_flags) & ((((1024 as i32)) as u32)))) != 0) || (((((((tbl).force_cache_allocs) as i32)) != 0) && ((!((((cam_flags) & ((((32 as i32)) as u32)))) != 0)))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1701 as i32), ((b"Using CACHED heap, cam_flags=0x%x, force_cache_allocs=%d\0".as_ptr()) as *const u8), cam_flags, (((tbl).force_cache_allocs) as i32));
 };
}
 };
                use_cached_heap = ((1 as i32)) != 0;
            } else {
                if (((cam_flags) & ((((32 as i32)) as u32)))) != 0 {
                    use_cached_heap = ((1 as i32)) != 0;
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1707 as i32), ((b"Using CACHED heap for secure, cam_flags=0x%x, force_cache_allocs=%d\0".as_ptr()) as *const u8), cam_flags, (((tbl).force_cache_allocs) as i32));
 };
}
 };
                } else {
                    use_cached_heap = ((0 as i32)) != 0;
                    if (((!(!((tbl).system_uncached_heap).is_null()))) && ((!(!((tbl).camera_uncached_heap).is_null())))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1713 as i32), ((b"Using UNCACHED heap not supported, cam_flags=0x%x, force_cache_allocs=%d\0".as_ptr()) as *const u8), cam_flags, (((tbl).force_cache_allocs) as i32));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            if (((cam_flags) & ((((32 as i32)) as u32)))) != 0 {
                if ((if ((((((tbl).csf_version).arch_ver) == ((((2 as i32)) as u32)))) && (((((tbl).csf_version).max_ver) == ((((5 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                    heap = (tbl).system_heap;
                    len = cam_align_dma_buf_size(len);
                } else {
                    heap = (tbl).secure_display_heap;
                    (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset((num_vmids) as isize)) = (13 as i32);
                    (*((((&raw mut (perms))) as *mut i32)).wrapping_offset((num_vmids) as isize)) = (6 as i32);
                    { let __old = num_vmids; let __nv = (__old).wrapping_add(1); num_vmids = __nv; __old };
                }
                if (((cam_flags) & ((((4096 as i32)) as u32)))) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1730 as i32), ((b"Secure mode CDSP flags\0".as_ptr()) as *const u8));
 };
}
 };
                    (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset((num_vmids) as isize)) = (42 as i32);
                    (*((((&raw mut (perms))) as *mut i32)).wrapping_offset((num_vmids) as isize)) = (6 as i32);
                    { let __old = num_vmids; let __nv = (__old).wrapping_add(1); num_vmids = __nv; __old };
                }
            } else {
                if (((cam_flags) & ((((32768 as i32)) as u32)))) != 0 {
                    heap = (tbl).secure_display_heap;
                    (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset((num_vmids) as isize)) = (11 as i32);
                    (*((((&raw mut (perms))) as *mut i32)).wrapping_offset((num_vmids) as isize)) = (6 as i32);
                    { let __old = num_vmids; let __nv = (__old).wrapping_add(1); num_vmids = __nv; __old };
                } else {
                    if (((cam_flags) & ((((131072 as i32)) as u32)))) != 0 {
                        if (!(!((tbl).ubwc_p_heap).is_null())) {
                            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1743 as i32), ((b"ubwc-p heap is not available, can't allocate\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        if ((!((tbl).ubwc_p_movable_heap).is_null()) && (((alloc_type) == ((0 as u32))))) {
                            heap = (tbl).ubwc_p_movable_heap;
                        } else {
                            heap = (tbl).ubwc_p_heap;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1752 as i32), ((b"Allocating from ubwc-p heap %pK, size=%d, flags=0x%x\0".as_ptr()) as *const u8), heap, len, cam_flags);
 };
}
 };
                    } else {
                        if use_cached_heap {
                            if (!((((cam_flags) & ((((524288 as i32)) as u32)))) != 0)) {
                                try_heap = (tbl).camera_heap;
                            }
                            if (!((((cam_flags) & ((((262144 as i32)) as u32)))) != 0)) {
                                if ((!((tbl).system_movable_heap).is_null()) && (((alloc_type) == ((0 as u32))))) {
                                    heap = (tbl).system_movable_heap;
                                } else {
                                    heap = (tbl).system_heap;
                                }
                            }
                        } else {
                            if (!((((cam_flags) & ((((524288 as i32)) as u32)))) != 0)) {
                                try_heap = (tbl).camera_uncached_heap;
                            }
                            if (!((((cam_flags) & ((((262144 as i32)) as u32)))) != 0)) {
                                heap = (tbl).system_uncached_heap;
                            }
                        }
                    }
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1817 as i32), ((b"Using heaps : try=%pK, heap=%pK\0".as_ptr()) as *const u8), try_heap, heap);
 };
}
 };
            (*(buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
            if (((!(!(try_heap).is_null()))) && ((!(!(heap).is_null())))) {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1824 as i32), ((b"No heap available for allocation, can't allocate flag: 0x%x\0".as_ptr()) as *const u8), cam_flags);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_release_heap;
            }
            if !(try_heap).is_null() {
                (*(buf)) = dma_heap_buffer_alloc(try_heap, len, (((2 as i32)) as u32), (0 as u64));
                if __kforge_is_err((((*(buf))) as *const core::ffi::c_void)) {
                    { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1834 as i32), ((b"Failed in allocating from try heap, heap=%pK, len=%zu, err=%d\0".as_ptr()) as *const u8), try_heap, len, __kforge_ptr_err((((*(buf))) as *const core::ffi::c_void)));
 };
                    (*(buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                }
            }
            if (((*(buf))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf))) {
                if (!(!(heap).is_null())) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1842 as i32), ((b"No default heap selected, flags = 0x%x\0".as_ptr()) as *const u8), cam_flags);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_release_heap;
                }
                if !(heap).is_null() {
                    (*(buf)) = dma_heap_buffer_alloc(heap, len, (((2 as i32)) as u32), (0 as u64));
                }
                if __kforge_is_err((((*(buf))) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err((((*(buf))) as *const core::ffi::c_void))) as i32);
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1854 as i32), ((b"Failed in allocating from heap, heap=%pK, len=%zu, err=%d\0".as_ptr()) as *const u8), heap, len, rc);
 };
                    (*(buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    break '__lbl_release_heap;
                }
            }
            (*(i_ino)) = (*(file_inode((((*((*(buf)))).file) as *const file)))).i_ino;
            if (((((((cam_flags) & ((((32 as i32)) as u32)))) != 0) && ((!(((if ((((((tbl).csf_version).arch_ver) == ((((2 as i32)) as u32)))) && (((((tbl).csf_version).max_ver) == ((((5 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0))))) || ((((cam_flags) & ((((32768 as i32)) as u32)))) != 0)) {
                if ((num_vmids) >= ((4 as i32))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1866 as i32), ((b"Insufficient array size for vmids %d\0".as_ptr()) as *const u8), num_vmids);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (arg).nr_acl_entries = ((num_vmids) as u32);
                (arg).vmids = (((&raw mut (vmids))) as *mut i32);
                (arg).perms = (((&raw mut (perms))) as *mut i32);
                rc = mem_buf_lend((*(buf)), (((&raw mut (arg))) as *mut mem_buf_lend_kernel_arg));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1879 as i32), ((b"Failed in buf lend rc=%d, buf=%pK, vmids [0]=0x%x, [1]=0x%x, [2]=0x%x\0".as_ptr()) as *const u8), rc, (*(buf)), (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)));
 };
                    break '__lbl_end;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_get_dma_buf\0".as_ptr()) as *const u8), (1884 as i32), ((b"Allocate success, len=%zu, *buf=%pK, i_ino=%lu\0".as_ptr()) as *const u8), len, (*(buf)), (*(i_ino)));
 };
}
 };
            if (g_cam_mem_mgr_debug).alloc_profile_enable {
                ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
                { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                trace_cam_log_event(((b"IONAllocProfile\0".as_ptr()) as *const u8), ((b"size and time in micro\0".as_ptr()) as *const u8), len, ((microsec) as u64));
            }
            return rc;
        } // label: end
        dma_buf_put((*(buf)));
    } // label: release_heap
    return rc;
    0 as i32
}

// source line 1986
unsafe extern "C" fn cam_mem_util_buffer_alloc(mut len: u64, mut flags: u32, mut dmabuf: *mut *mut dma_buf, mut fd: *mut i32, mut i_ino: *mut u64, mut heap_type: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_put_buf: {
        rc = cam_mem_util_get_dma_buf(len, flags, (0 as u32), dmabuf, i_ino, heap_type);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_buffer_alloc\0".as_ptr()) as *const u8), (1999 as i32), ((b"Error allocating dma buf : len=%llu, flags=0x%x\0".as_ptr()) as *const u8), len, flags);
 };
            return rc;
        }
        get_dma_buf((*(dmabuf)));
        (*(fd)) = dma_buf_fd((*(dmabuf)), (524288 as i32));
        if (((*(fd))) < ((0 as i32))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_buffer_alloc\0".as_ptr()) as *const u8), (2012 as i32), ((b"get fd fail, *fd=%d\0".as_ptr()) as *const u8), (*(fd)));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_buf;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_buffer_alloc\0".as_ptr()) as *const u8), (2018 as i32), ((b"Alloc success : len=%zu, *dmabuf=%pK, fd=%d, i_ino=%lu\0".as_ptr()) as *const u8), len, (*(dmabuf)), (*(fd)), (*(i_ino)));
 };
}
 };
        return rc;
    } // label: put_buf
    dma_buf_put((*(dmabuf)));
    return rc;
    0 as i32
}

// source line 2027
unsafe extern "C" fn cam_mem_util_check_alloc_flags(mut cmd: *mut cam_mem_mgr_alloc_cmd_v2) -> i32 {
    if (((*(cmd)).num_hdl) > ((((16 as i32)) as u32))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_alloc_flags\0".as_ptr()) as *const u8), (2031 as i32), ((b"Num of mmu hdl exceeded maximum(%d)\0".as_ptr()) as *const u8), (16 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0) && (((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0)) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_alloc_flags\0".as_ptr()) as *const u8), (2037 as i32), ((b"Kernel mapping in secure mode not allowed\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(cmd)).flags) & ((((32768 as i32)) as u32)))) != 0) && (((((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0) || (((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0)))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_alloc_flags\0".as_ptr()) as *const u8), (2045 as i32), ((b"Kernel mapping and secure mode not allowed in no pixel mode\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(cmd)).flags) & ((((131072 as i32)) as u32)))) != 0) && (((((((((((((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0) || (((((*(cmd)).flags) & ((((32768 as i32)) as u32)))) != 0))) || (((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0))) || (((((*(cmd)).flags) & ((((64 as i32)) as u32)))) != 0))) || (((((*(cmd)).flags) & ((((2048 as i32)) as u32)))) != 0))) || (((((*(cmd)).flags) & ((((65536 as i32)) as u32)))) != 0)))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_alloc_flags\0".as_ptr()) as *const u8), (2058 as i32), ((b"UBWC-P buffer not supported with this combinatation of flags 0x%x\0".as_ptr()) as *const u8), (*(cmd)).flags);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2065
unsafe extern "C" fn cam_mem_util_check_map_flags(mut cmd: *mut cam_mem_mgr_map_cmd_v2) -> i32 {
    if (!(((*(cmd)).flags) != 0)) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_map_flags\0".as_ptr()) as *const u8), (2068 as i32), ((b"Invalid flags\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cmd)).num_hdl) > ((((16 as i32)) as u32))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_map_flags\0".as_ptr()) as *const u8), (2074 as i32), ((b"Num of mmu hdl %d exceeded maximum(%d)\0".as_ptr()) as *const u8), (*(cmd)).num_hdl, (16 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0) && (((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0)) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_map_flags\0".as_ptr()) as *const u8), (2082 as i32), ((b"Kernel mapping in secure mode not allowed, flags=0x%x\0".as_ptr()) as *const u8), (*(cmd)).flags);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(cmd)).flags) & ((((2048 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_check_map_flags\0".as_ptr()) as *const u8), (2088 as i32), ((b"Shared memory buffers are not allowed to be mapped\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2095
unsafe extern "C" fn cam_mem_util_map_hw_va(mut flags: u32, mut mmu_hdls: *mut i32, mut num_hdls: i32, mut fd: i32, mut dmabuf: *mut dma_buf, mut hw_vaddr_info_arr: *mut cam_mem_buf_hw_hdl_info, mut len: *mut u64, mut region: u32, mut is_internal: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut dir: i32 = 0 as i32;
    let mut dis_delayed_unmap: bool = false;
    let mut hw_vaddr: u64 = 0 as u64;
    let mut ref_count: *mut kref = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kref);
    let mut hdl_info: *mut cam_mem_buf_hw_hdl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
    '__lbl_multi_map_fail: {
        rc = ((1 as i32)).wrapping_neg();
        dir = cam_mem_util_get_dma_dir(flags);
        dis_delayed_unmap = ((0 as i32)) != 0;
        hdl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
        if ((dir) < ((0 as i32))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_map_hw_va\0".as_ptr()) as *const u8), (2114 as i32), ((b"fail to map DMA direction, dir=%d\0".as_ptr()) as *const u8), dir);
 };
            return dir;
        }
        if (((flags) & ((((8192 as i32)) as u32)))) != 0 {
            dis_delayed_unmap = ((1 as i32)) != 0;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_map_hw_va\0".as_ptr()) as *const u8), (2123 as i32), ((b"map_hw_va : fd = %d, flags = 0x%x, dir=%d, num_hdls=%d\0".as_ptr()) as *const u8), fd, flags, dir, num_hdls);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_hdls))) { break '__kf_loop_1; }
                if cam_mem_mgr_is_iova_info_updated_locked(hw_vaddr_info_arr, (*(mmu_hdls).wrapping_offset((i) as isize))) {
                    continue '__kf_loop_1;
                }
                if (((((((cam_smmu_is_expanded_memory()) as i32)) != 0) && ((((cam_smmu_supports_shared_region((*(mmu_hdls).wrapping_offset((i) as isize)))) as i32)) != 0))) && ((((((flags) & ((((64 as i32)) as u32)))) != 0) || ((((flags) & ((((65536 as i32)) as u32)))) != 0)))) {
                    region = (((1 as i32)) as u32);
                }
                if (((flags) & ((((32 as i32)) as u32)))) != 0 {
                    rc = cam_smmu_map_stage2_iova((*(mmu_hdls).wrapping_offset((i) as isize)), fd, dmabuf, ((dir) as u32), (((&raw mut (hw_vaddr))) as *mut u64), len, (((&raw mut (ref_count))) as *mut *mut kref));
                } else {
                    rc = cam_smmu_map_user_iova((*(mmu_hdls).wrapping_offset((i) as isize)), fd, dmabuf, dis_delayed_unmap, ((dir) as u32), (((&raw mut (hw_vaddr))) as *mut u64), len, region, is_internal, (((&raw mut (ref_count))) as *mut *mut kref));
                }
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_map_hw_va\0".as_ptr()) as *const u8), (2146 as i32), ((b"Failed %s map to smmu, i=%d, fd=%d, dir=%d, mmu_hdl=%d, rc=%d\0".as_ptr()) as *const u8), (if (((flags) & ((((32 as i32)) as u32)))) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"secured\0".as_ptr()) as *mut u8) }), i, fd, dir, (*(mmu_hdls).wrapping_offset((i) as isize)), rc);
 };
                    break '__lbl_multi_map_fail;
                }
                cam_mem_mgr_update_iova_info_locked(hw_vaddr_info_arr, hw_vaddr, (*(mmu_hdls).wrapping_offset((i) as isize)), (*(len)), ((1 as i32)) != 0, ref_count);
            }
        }
        return rc;
    } // label: multi_map_fail
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((tbl).max_hdls_supported))) { break '__kf_loop_2; }
            if (!(((*(hw_vaddr_info_arr).wrapping_offset((i) as isize))).valid_mapping)) {
                continue '__kf_loop_2;
            }
            hdl_info = ((((hw_vaddr_info_arr).wrapping_offset((i) as isize))) as *mut cam_mem_buf_hw_hdl_info);
            if (((flags) & ((((32 as i32)) as u32)))) != 0 {
                cam_smmu_unmap_stage2_iova((*(hdl_info)).iommu_hdl, fd, dmabuf, ((0 as i32)) != 0);
            } else {
                cam_smmu_unmap_user_iova((*(hdl_info)).iommu_hdl, fd, dmabuf, (((3 as i32)) as u32), ((0 as i32)) != 0);
            }
        }
    }
    memset(((hw_vaddr_info_arr) as *mut core::ffi::c_void), (0 as i32), (tbl).max_hdls_info_size);
    return rc;
    0 as i32
}

// source line 2175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_alloc_and_map(mut cmd: *mut cam_mem_mgr_alloc_cmd_v2) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut fd: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut kvaddr: u64 = 0 as u64;
    let mut klen: u64 = 0 as u64;
    let mut i_ino: u64 = 0 as u64;
    let mut heap_type: u32 = 0 as u32;
    let mut region: u32 = 0 as u32;
    '__lbl_slot_fail: {
        '__lbl_map_hw_fail: {
            '__lbl_map_kernel_fail: {
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                fd = ((1 as i32)).wrapping_neg();
                kvaddr = (0 as u64);
                i_ino = (0 as u64);
                if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2188 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(!(cmd).is_null())) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2193 as i32), ((b" Invalid argument\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(cmd)).num_hdl) > ((((tbl).max_hdls_supported) as u32))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2199 as i32), ((b"Num of mmu hdl %d exceeded maximum(%d)\0".as_ptr()) as *const u8), (*(cmd)).num_hdl, (tbl).max_hdls_supported);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                len = (*(cmd)).len;
                if ((((((tbl).need_shared_buffer_padding) as i32)) != 0) && (((((*(cmd)).flags) & ((((2048 as i32)) as u32)))) != 0)) {
                    { let __old = len; let __nv = __old.wrapping_add((((4096 as i32)) as u64)); len = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2209 as i32), ((b"Pad 4k size, actual %llu, allocating %zu\0".as_ptr()) as *const u8), (*(cmd)).len, len);
 };
}
 };
                }
                if cam_presil_mode_enabled() {
                    { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2214 as i32), ((b"PRESIL BUF add KMD_ACCESS, need for bufcopy 0x%08x\0".as_ptr()) as *const u8), (*(cmd)).flags);
 };
}
 };
                }
                rc = cam_mem_util_check_alloc_flags(cmd);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2219 as i32), ((b"Invalid flags: flags = 0x%X, rc=%d\0".as_ptr()) as *const u8), (*(cmd)).flags, rc);
 };
                    return rc;
                }
                rc = cam_mem_util_buffer_alloc(len, (*(cmd)).flags, (((&raw mut (dmabuf))) as *mut *mut dma_buf), (((&raw mut (fd))) as *mut i32), (((&raw mut (i_ino))) as *mut u64), (((&raw mut (heap_type))) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2228 as i32), ((b"Ion Alloc failed, len=%llu, align=%llu, flags=0x%x, num_hdl=%d\0".as_ptr()) as *const u8), len, (*(cmd)).align, (*(cmd)).flags, (*(cmd)).num_hdl);
 };
                    cam_mem_mgr_print_tbl();
                    return rc;
                }
                if (!(!(dmabuf).is_null())) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2234 as i32), ((b"Ion Alloc return NULL dmabuf! fd=%d, i_ino=%lu, len=%d\0".as_ptr()) as *const u8), fd, i_ino, len);
 };
                    cam_mem_mgr_print_tbl();
                    return rc;
                }
                idx = cam_mem_get_slot();
                if ((idx) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2241 as i32), ((b"Failed in getting mem slot, idx=%d\0".as_ptr()) as *const u8), idx);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    cam_mem_mgr_print_tbl();
                    break '__lbl_slot_fail;
                }
                if (cam_dma_buf_set_name(dmabuf, (((((&raw mut (*(cmd)).buf_name)) as *mut u8)) as *const u8))) != 0 {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2248 as i32), ((b"set dma buffer name(%s) failed\0".as_ptr()) as *const u8), (((&raw mut (*(cmd)).buf_name)) as *mut u8));
 };
                }
                if ((((((((*(cmd)).flags) & ((((1 as i32)) as u32)))) != 0) || (((((*(cmd)).flags) & ((((2048 as i32)) as u32)))) != 0))) || (((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0)) {
                    if ((((*(cmd)).flags) & ((((1 as i32)) as u32)))) != 0 {
                        region = (((3 as i32)) as u32);
                    }
                    if ((((*(cmd)).flags) & ((((2048 as i32)) as u32)))) != 0 {
                        region = (((1 as i32)) as u32);
                    }
                    if ((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0 {
                        region = (((3 as i32)) as u32);
                    }
                    rc = cam_mem_util_map_hw_va((*(cmd)).flags, (((&raw mut (*(cmd)).mmu_hdls)) as *mut i32), (((*(cmd)).num_hdl) as i32), fd, dmabuf, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info, (((&raw mut (len))) as *mut u64), region, ((1 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2280 as i32), ((b"Failed in map_hw_va len=%llu, flags=0x%x, fd=%d, region=%d, num_hdl=%d, rc=%d\0".as_ptr()) as *const u8), len, (*(cmd)).flags, fd, region, (*(cmd)).num_hdl, rc);
 };
                        if ((rc) == (((114 as i32)).wrapping_neg())) {
                            if (((*(dmabuf)).size) != (len)) {
                                rc = ((53 as i32)).wrapping_neg();
                            }
                            cam_mem_mgr_print_tbl();
                        }
                        break '__lbl_map_hw_fail;
                    }
                }
                mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd = fd;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino = i_ino;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags = (*(cmd)).flags;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle = ((((idx) & ((32767 as i32)))) | (((fd) << (((16 as i32)) as u32))));
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_internal = ((1 as i32)) != 0;
                if ((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0 {
                    { let __lp = ((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)) as *mut i32; let __old = *__lp; let __nv = (__old | ((32768 as i32))); *__lp = __nv; __nv };
                }
                if ((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0 {
                    rc = cam_mem_util_map_cpu_va(dmabuf, (((&raw mut (kvaddr))) as *mut u64), (((&raw mut (klen))) as *mut u64));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2304 as i32), ((b"dmabuf: %pK mapping failed: %d\0".as_ptr()) as *const u8), dmabuf, rc);
 };
                        break '__lbl_map_kernel_fail;
                    }
                }
                if ((((*(cmd)).flags) & ((((16384 as i32)) as u32)))) != 0 {
                    (tbl).dbg_buf_idx = ((idx) as u64);
                }
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr = kvaddr;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = dmabuf;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len = len;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls = (((*(cmd)).num_hdl) as i32);
                cam_mem_mgr_reset_presil_params(idx);
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_imported = ((0 as i32)) != 0;
                if ((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0 {
                    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref));
                }
                kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref));
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).smmu_mapping_client = (0 as u32);
                sized_strscpy((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8), (((((&raw mut (*(cmd)).buf_name)) as *mut u8)) as *const u8), (128 as u64));
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_heap_type = heap_type;
                mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                ((*(cmd)).out).buf_handle = (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle) as u32);
                ((*(cmd)).out).fd = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd;
                ((*(cmd)).out).vaddr = (0 as u64);
                { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_alloc_and_map\0".as_ptr()) as *const u8), (2336 as i32), ((b"fd=%d, flags=0x%x, num_hdl=%d, idx=%d, buf handle=%x, len=%zu, i_ino=%lu, name:%s\0".as_ptr()) as *const u8), ((*(cmd)).out).fd, (*(cmd)).flags, (*(cmd)).num_hdl, idx, ((*(cmd)).out).buf_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (((&raw mut (*(cmd)).buf_name)) as *mut u8));
 };
}
 };
                return rc;
            } // label: map_kernel_fail
            mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        } // label: map_hw_fail
        cam_mem_put_slot(idx);
    } // label: slot_fail
    dma_buf_put(dmabuf);
    return rc;
    0 as i32
}

// source line 2349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_alloc_presil_copy_buf(mut presil_copy_buffer_len: u32, mut p_retrieve_buffer_dma_buf: *mut *mut dma_buf, mut p_buf_handle: *mut u32, mut p_kvaddr: *mut u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut fd: i32 = ((1 as i32)).wrapping_neg();
    let mut kvaddr: u64 = (0 as u64);
    let mut klen: u64 = 0 as u64;
    let mut i_ino: u64 = (0 as u64);
    let mut heap_type: u32 = 0 as u32;
    if (((((!(!(p_buf_handle).is_null()))) || ((!(!(p_retrieve_buffer_dma_buf).is_null()))))) || ((!(!(p_kvaddr).is_null())))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_presil_copy_buf\0".as_ptr()) as *const u8), (2364 as i32), ((b"Invalid argument %pK %pK %pK\0".as_ptr()) as *const u8), p_buf_handle, p_retrieve_buffer_dma_buf, p_kvaddr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_mem_util_buffer_alloc(((presil_copy_buffer_len) as u64), (((24 as i32)) as u32), (((&raw mut (dmabuf))) as *mut *mut dma_buf), (((&raw mut (fd))) as *mut i32), (((&raw mut (i_ino))) as *mut u64), (((&raw mut (heap_type))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_presil_copy_buf\0".as_ptr()) as *const u8), (2378 as i32), ((b"Ion Alloc failed len=%llu flags=0x%x dmabuf=0x%x fd=%d i_no=%d heap_type=0x%x\0".as_ptr()) as *const u8), presil_copy_buffer_len, (24 as i32), dmabuf, fd, i_ino, heap_type);
 };
        return rc;
    }
    rc = cam_mem_util_map_cpu_va(dmabuf, (((&raw mut (kvaddr))) as *mut u64), (((&raw mut (klen))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_alloc_presil_copy_buf\0".as_ptr()) as *const u8), (2384 as i32), ((b"dmabuf: %pK mapping failed: %d\0".as_ptr()) as *const u8), dmabuf, rc);
 };
        dma_buf_put(dmabuf);
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_alloc_presil_copy_buf\0".as_ptr()) as *const u8), (2392 as i32), ((b"Success len=%llu flags=0x%x dmabuf 0x%x fd=%d i_no=%d heap_type=0x%x kvaddr %pK klen %d\0".as_ptr()) as *const u8), presil_copy_buffer_len, (24 as i32), dmabuf, fd, i_ino, heap_type, kvaddr, klen);
 };
}
 };
    (*(p_retrieve_buffer_dma_buf)) = dmabuf;
    (*(p_kvaddr)) = kvaddr;
    (*(p_buf_handle)) = (((((32767 as i32)) | (((fd) << (((16 as i32)) as u32))))) as u32);
    return (0 as i32);
}

// source line 2401
unsafe extern "C" fn cam_mem_util_is_map_internal(mut fd: i32, mut i_ino: u32) -> bool {
    let mut i: u32 = 0 as u32;
    let mut is_internal: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((tbl).bitmap) as *const u64), (tbl).bufq_capacity, ((i) as u64))) as u32); i = __v; __v }; ((((i) as u64)) < ((tbl).bufq_capacity)) }) { break '__kf_loop_1; }
            if (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd) == (fd))) && ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino) == (((i_ino) as u64))))) {
                is_internal = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_internal;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
    return is_internal;
}

// source line 2418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_map(mut cmd: *mut cam_mem_mgr_map_cmd_v2) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut len: u64 = 0 as u64;
    let mut is_internal: bool = false;
    let mut i_ino: u64 = 0 as u64;
    let mut kvaddr: u64 = 0 as u64;
    let mut klen: u64 = 0 as u64;
    '__lbl_slot_fail: {
        '__lbl_map_fail: {
            '__lbl_map_kernel_fail: {
                len = (0 as u64);
                is_internal = ((0 as i32)) != 0;
                kvaddr = (0 as u64);
                if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2430 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((!(!(cmd).is_null()))) || ((((*(cmd)).fd) < ((0 as i32))))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2435 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(cmd)).num_hdl) > ((((tbl).max_hdls_supported) as u32))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2441 as i32), ((b"Num of mmu hdl %d exceeded maximum(%d)\0".as_ptr()) as *const u8), (*(cmd)).num_hdl, (tbl).max_hdls_supported);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if cam_presil_mode_enabled() {
                    { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2447 as i32), ((b"presil kmd access 0x%08x\0".as_ptr()) as *const u8), (*(cmd)).flags);
 };
}
 };
                }
                rc = cam_mem_util_check_map_flags(cmd);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2452 as i32), ((b"Invalid flags: flags = %X\0".as_ptr()) as *const u8), (*(cmd)).flags);
 };
                    return rc;
                }
                dmabuf = dma_buf_get((*(cmd)).fd);
                if IS_ERR_OR_NULL(((((dmabuf) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2458 as i32), ((b"Failed to import dma_buf fd\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                i_ino = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
                is_internal = cam_mem_util_is_map_internal((*(cmd)).fd, ((i_ino) as u32));
                idx = cam_mem_get_slot();
                if ((idx) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2469 as i32), ((b"Failed in getting mem slot, idx=%d, fd=%d\0".as_ptr()) as *const u8), idx, (*(cmd)).fd);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    cam_mem_mgr_print_tbl();
                    break '__lbl_slot_fail;
                }
                if (cam_dma_buf_set_name(dmabuf, (((((&raw mut (*(cmd)).buf_name)) as *mut u8)) as *const u8))) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2476 as i32), ((b"Dma buffer (%s) busy\0".as_ptr()) as *const u8), (((&raw mut (*(cmd)).buf_name)) as *mut u8));
 };
}
 };
                }
                if ((((((*(cmd)).flags) & ((((1 as i32)) as u32)))) != 0) || (((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0)) {
                    rc = cam_mem_util_map_hw_va((*(cmd)).flags, (((&raw mut (*(cmd)).mmu_hdls)) as *mut i32), (((*(cmd)).num_hdl) as i32), (*(cmd)).fd, dmabuf, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info, (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), is_internal);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2493 as i32), ((b"Failed in map_hw_va, flags=0x%x, fd=%d, len=%llu, region=%d, num_hdl=%d, rc=%d\0".as_ptr()) as *const u8), (*(cmd)).flags, (*(cmd)).fd, len, (3 as i32), (*(cmd)).num_hdl, rc);
 };
                        if ((rc) == (((114 as i32)).wrapping_neg())) {
                            if (((*(dmabuf)).size) != (len)) {
                                rc = ((53 as i32)).wrapping_neg();
                                cam_mem_mgr_print_tbl();
                            }
                        }
                        break '__lbl_map_fail;
                    }
                }
                mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd = (*(cmd)).fd;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino = i_ino;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags = (*(cmd)).flags;
                { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle = ((((idx) & ((32767 as i32)))) | ((((*(cmd)).fd) << (((16 as i32)) as u32))));
                { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
                if ((((*(cmd)).flags) & ((((32 as i32)) as u32)))) != 0 {
                    { let __lp = ((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)) as *mut i32; let __old = *__lp; let __nv = (__old | ((32768 as i32))); *__lp = __nv; __nv };
                }
                if cam_presil_mode_enabled() {
                    if ((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0 {
                        rc = cam_mem_util_map_cpu_va(dmabuf, (((&raw mut (kvaddr))) as *mut u64), (((&raw mut (klen))) as *mut u64));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2521 as i32), ((b"dmabuf: %pK mapping failed: %d\0".as_ptr()) as *const u8), dmabuf, rc);
 };
                            break '__lbl_map_kernel_fail;
                        }
                    }
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr = kvaddr;
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2529 as i32), ((b"mapped presil fd=%dflags=0x%x idx=%d len=%zu klen=%zu i_ino=%lu name:%s\0".as_ptr()) as *const u8), (*(cmd)).fd, (*(cmd)).flags, idx, len, klen, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (((&raw mut (*(cmd)).buf_name)) as *mut u8));
 };
}
 };
                } else {
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr = (0 as u64);
                }
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = dmabuf;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len = len;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls = (((*(cmd)).num_hdl) as i32);
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_imported = ((1 as i32)) != 0;
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_internal = is_internal;
                if ((((*(cmd)).flags) & ((((8 as i32)) as u32)))) != 0 {
                    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref));
                }
                kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref));
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).smmu_mapping_client = (0 as u32);
                sized_strscpy((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8), (((((&raw mut (*(cmd)).buf_name)) as *mut u8)) as *const u8), (128 as u64));
                mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                ((*(cmd)).out).buf_handle = (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle) as u32);
                ((*(cmd)).out).vaddr = (0 as u64);
                ((*(cmd)).out).size = ((len) as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_map\0".as_ptr()) as *const u8), (2552 as i32), ((b"fd=%d, flags=0x%x, num_hdl=%d, idx=%d, buf handle=%x, len=%zu, i_ino=%lu, name:%s\0".as_ptr()) as *const u8), (*(cmd)).fd, (*(cmd)).flags, (*(cmd)).num_hdl, idx, ((*(cmd)).out).buf_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (((&raw mut (*(cmd)).buf_name)) as *mut u8));
 };
}
 };
                return rc;
            } // label: map_kernel_fail
            mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        } // label: map_fail
        cam_mem_put_slot(idx);
    } // label: slot_fail
    dma_buf_put(dmabuf);
    return rc;
    0 as i32
}

// source line 2565
unsafe extern "C" fn cam_mem_util_unmap_hw_va(mut idx: i32, mut region: u32, mut client: u32, mut force_unmap: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut fd: i32 = 0 as i32;
    let mut num_hdls: i32 = 0 as i32;
    let mut flags: u32 = 0 as u32;
    let mut hdl_info: *mut cam_mem_buf_hw_hdl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut i_ino: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        hdl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
        rc = (0 as i32);
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap_hw_va\0".as_ptr()) as *const u8), (2577 as i32), ((b"Incorrect index\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        flags = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags;
        num_hdls = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls;
        fd = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd;
        dma_buf = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf;
        i_ino = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino;
        if core::hint::unlikely((!((num_hdls) != 0))) {
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_unmap_hw_va\0".as_ptr()) as *const u8), (2588 as i32), ((b"No valid handles to unmap\0".as_ptr()) as *const u8));
 };
}
 };
            return (0 as i32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_unmap_hw_va\0".as_ptr()) as *const u8), (2594 as i32), ((b"unmap_hw_va : idx=%d, fd=%x, i_ino=%lu flags=0x%x, num_hdls=%d, client=%d\0".as_ptr()) as *const u8), idx, fd, i_ino, flags, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls, client);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((tbl).max_hdls_supported))) { break '__kf_loop_1; }
                if (!(((*((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).wrapping_offset((i) as isize))).valid_mapping)) {
                    continue '__kf_loop_1;
                }
                hdl_info = (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).wrapping_offset((i) as isize))) as *mut cam_mem_buf_hw_hdl_info);
                if (((flags) & ((((32 as i32)) as u32)))) != 0 {
                    rc = cam_smmu_unmap_stage2_iova((*(hdl_info)).iommu_hdl, fd, dma_buf, force_unmap);
                } else {
                    if ((client) == ((0 as u32))) {
                        rc = cam_smmu_unmap_user_iova((*(hdl_info)).iommu_hdl, fd, dma_buf, region, force_unmap);
                    } else {
                        if ((client) == ((((1 as i32)) as u32))) {
                            rc = cam_smmu_unmap_kernel_iova((*(hdl_info)).iommu_hdl, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, region);
                        } else {
                            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap_hw_va\0".as_ptr()) as *const u8), (2612 as i32), ((b"invalid caller for unmapping : %d\0".as_ptr()) as *const u8), client);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                    }
                }
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap_hw_va\0".as_ptr()) as *const u8), (2621 as i32), ((b"Failed in %s unmap, i=%d, fd=%d, i_ino=%lu, mmu_hdl=%d, rc=%d\0".as_ptr()) as *const u8), (if (((flags) & ((((32 as i32)) as u32)))) != 0 { ((b"secure\0".as_ptr()) as *mut u8) } else { ((b"non-secure\0".as_ptr()) as *mut u8) }), i, fd, i_ino, (*(hdl_info)).iommu_hdl, rc);
 };
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_unmap_hw_va\0".as_ptr()) as *const u8), (2628 as i32), ((b"i: %d unmap_hw_va : idx=%d, fd=%x, i_ino=%lu flags=0x%x, num_hdls=%d, client=%d hdl: %d\0".as_ptr()) as *const u8), i, idx, fd, i_ino, flags, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls, client, (*(hdl_info)).iommu_hdl);
 };
}
 };
                if (!(({ let __old = num_hdls; let __nv = (__old).wrapping_sub(1); num_hdls = __nv; __nv }) != 0)) {
                    break '__kf_loop_1;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2639
unsafe extern "C" fn cam_mem_mgr_unmap_active_buf(mut idx: i32) {
    let mut region: u32 = (((1 as i32)) as u32);
    if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((2048 as i32)) as u32)))) != 0 {
        region = (((1 as i32)) as u32);
    } else {
        if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((1 as i32)) as u32)))) != 0 {
            region = (((3 as i32)) as u32);
        }
    }
    cam_mem_util_unmap_hw_va(idx, region, (0 as u32), ((1 as i32)) != 0);
    if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((8 as i32)) as u32)))) != 0 {
        cam_mem_util_unmap_cpu_va((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr);
    }
}

// source line 2655
unsafe extern "C" fn cam_mem_mgr_cleanup_table() -> i32 {
    let mut chunk: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_chunks: i32 = 0 as i32;
    if cam_presil_mode_enabled() {
        { cam_print_log((3 as i32), (22 as i32), (3 as i32), ((b"cam_mem_mgr_cleanup_table\0".as_ptr()) as *const u8), (2660 as i32), ((b"PRESIL-HACK  not cleaning up table, HFI not free/alloc hack\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    num_chunks = { let __a: i32 = (((tbl).bufq_capacity) as i32); let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    {
        chunk = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chunk; let __nv = (__old).wrapping_add(1); chunk = __nv; __old }; }
            if !(((chunk) < (num_chunks))) { break '__kf_loop_1; }
            let mut slot_start: i32 = 0 as i32;
            let mut slot_end: i32 = 0 as i32;
            if (!(!((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            slot_start = (if ((chunk) == ((0 as i32))) { (1 as i32) } else { ((chunk).wrapping_mul((1024 as i32))) });
            slot_end = ((((chunk).wrapping_add((1 as i32)))).wrapping_mul((1024 as i32)));
            {
                i = slot_start;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (slot_end))) { break '__kf_loop_2; }
                    mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
                    if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_cleanup_table\0".as_ptr()) as *const u8), (2680 as i32), ((b"Buffer inactive at idx=%d, continuing\0".as_ptr()) as *const u8), i);
 };
}
 };
                        spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
                        mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                        mutex_destroy((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                        continue '__kf_loop_2;
                    } else {
                        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_cleanup_table\0".as_ptr()) as *const u8), (2691 as i32), ((b"Buffer active at idx=%d fd=0x%x handle:0x%x kref:%d name: %s\0".as_ptr()) as *const u8), i, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount, (((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8));
 };
}
 };
                        spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
                        cam_mem_mgr_unmap_active_buf(i);
                    }
                    if !((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf).is_null() {
                        dma_buf_put((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf);
                        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    }
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd = ((1 as i32)).wrapping_neg();
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino = (0 as u64);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags = (0 as u32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle = ((1 as i32)).wrapping_neg();
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len = (0 as u64);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls = (0 as i32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active = ((0 as i32)) != 0;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).release_deferred = ((0 as i32)) != 0;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_internal = ((0 as i32)) != 0;
                    if !((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).is_null() {
                        kmem_cache_free((tbl).buf_smmu_hdls, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info) as *mut core::ffi::c_void));
                        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
                    }
                    cam_mem_mgr_reset_presil_params(i);
                    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref));
                    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref));
                    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                    mutex_destroy((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                }
            }
        }
    }
    mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
    {
        chunk = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = chunk; let __nv = (__old).wrapping_add(1); chunk = __nv; __old }; }
            if !(((chunk) < ((2 as i32)))) { break '__kf_loop_3; }
            atomic_set((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset((chunk) as isize))) as *mut atomic_t), (0 as i32));
        }
    }
    bitmap_zero((((tbl).bitmap) as *mut u64), (((2048 as i32)) as u32));
    set_bit((0 as i64), (((tbl).bitmap) as *mut u64));
    mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_deinit() {
    let mut chunk: i32 = 0 as i32;
    if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        return;
    }
    atomic_set((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t), (0 as i32));
    cam_mem_mgr_cleanup_table();
    cam_smmu_driver_deinit();
    mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
    bitmap_zero((((tbl).bitmap) as *mut u64), (((2048 as i32)) as u32));
    (tbl).dbg_buf_idx = ((((1 as i32)).wrapping_neg()) as u64);
    kmem_cache_destroy((tbl).buf_smmu_hdls);
    (tbl).buf_smmu_hdls = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((tbl).bitmap) as *const core::ffi::c_void)); } } else { { kvfree((((tbl).bitmap) as *const core::ffi::c_void)); } });
    (tbl).bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        chunk = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chunk; let __nv = (__old).wrapping_add(1); chunk = __nv; __old }; }
            if !(((chunk) < ((2 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))).is_null() {
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))) as *const core::ffi::c_void)); } });
                (*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_queue);
                { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_deinit\0".as_ptr()) as *const u8), (2800 as i32), ((b"DEINIT: chunk %d freed\0".as_ptr()) as *const u8), chunk);
 };
}
 };
            }
        }
    }
    mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (tbl).m_lock)) as *mut mutex));
    mem_trace_en = ((if ((((g_trace).trace_premise) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (!(mem_trace_en)) {
        cam_mem_trace_reset();
    }
}

// source line 2811
unsafe extern "C" fn cam_mem_util_unmap_dummy(mut kref: *mut kref) {
    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_unmap_dummy\0".as_ptr()) as *const u8), (2813 as i32), ((b"Cam mem util unmap dummy\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 2816
unsafe extern "C" fn cam_mem_util_unmap(mut idx: i32) {
    let mut rc: i32 = (0 as i32);
    let mut region: u32 = (((1 as i32)) as u32);
    let mut client: u32 = 0 as u32;
    if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap\0".as_ptr()) as *const u8), (2823 as i32), ((b"Incorrect index\0".as_ptr()) as *const u8));
 };
        return;
    }
    client = (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).smmu_mapping_client;
    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_unmap\0".as_ptr()) as *const u8), (2829 as i32), ((b"Flags = %X idx %d\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags, idx);
 };
}
 };
    if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_util_unmap\0".as_ptr()) as *const u8), (2832 as i32), ((b"Buffer at idx=%d is already unmapped\0".as_ptr()) as *const u8), idx);
 };
        return;
    }
    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active = ((0 as i32)) != 0;
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle = ((1 as i32)).wrapping_neg();
    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).release_deferred = ((0 as i32)) != 0;
    if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((8 as i32)) as u32)))) != 0 {
        if ((!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf).is_null()) && (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr) != 0)) {
            rc = cam_mem_util_unmap_cpu_va((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap\0".as_ptr()) as *const u8), (2851 as i32), ((b"Failed, dmabuf=%pK, kmdvaddr=%pK\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr) as *mut core::ffi::c_void));
 };
            }
        }
    }
    if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((2048 as i32)) as u32)))) != 0 {
        region = (((1 as i32)) as u32);
    } else {
        if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((1 as i32)) as u32)))) != 0 {
            region = (((3 as i32)) as u32);
        }
    }
    if ((((((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((1 as i32)) as u32)))) != 0) || (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((2048 as i32)) as u32)))) != 0))) || (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((32 as i32)) as u32)))) != 0)) {
        rc = cam_mem_util_unmap_hw_va(idx, region, client, ((0 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap\0".as_ptr()) as *const u8), (2869 as i32), ((b"Failed, dmabuf=%pK\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf);
 };
        }
    }
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_unmap\0".as_ptr()) as *const u8), (2877 as i32), ((b"Ion buf at idx = %d freeing fd = %d, imported %d, dma_buf %pK, i_ino %lu\0".as_ptr()) as *const u8), idx, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_imported) as i32), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino);
 };
}
 };
    if !((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf).is_null() {
        dma_buf_put((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf);
    }
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd = ((1 as i32)).wrapping_neg();
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino = (0 as u64);
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_imported = ((0 as i32)) != 0;
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_internal = ((0 as i32)) != 0;
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len = (0 as u64);
    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls = (0 as i32);
    if !((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).is_null() {
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_util_unmap\0".as_ptr()) as *const u8), (2913 as i32), ((b"Freeing hdls_info for slot idx=%d, buf_name=%s\0".as_ptr()) as *const u8), idx, (((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8));
 };
}
 };
        kmem_cache_free((tbl).buf_smmu_hdls, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info) as *mut core::ffi::c_void));
        (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_hw_hdl_info);
    }
    cam_mem_mgr_reset_presil_params(idx);
    memset((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    mutex_lock((((&raw mut (tbl).m_lock)) as *mut mutex));
    clear_bit(((idx) as i64), (((tbl).bitmap) as *mut u64));
    mutex_unlock((((&raw mut (tbl).m_lock)) as *mut mutex));
}

// source line 2928
unsafe extern "C" fn cam_mem_util_unmap_wrapper(mut kref: *mut kref) {
    let mut idx: i32 = 0 as i32;
    let mut bufq: *mut cam_mem_buf_queue = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_mem_buf_queue) };
    idx = (((*(bufq)).buf_handle) & ((32767 as i32)));
    if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_util_unmap_wrapper\0".as_ptr()) as *const u8), (2935 as i32), ((b"idx: %d not valid\0".as_ptr()) as *const u8), idx);
 };
        return;
    }
    cam_mem_util_unmap(idx);
}

// source line 2942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_put_cpu_buf(mut buf_handle: i32) {
    let mut idx: i32 = 0 as i32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut current_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut krefcount: u32 = 0 as u32;
    let mut urefcount: u32 = 0 as u32;
    let mut unmap: bool = false;
    let mut tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    let mut tmp__5: u64 = 0 as u64;
    let mut __base__6: u32 = 0 as u32;
    let mut __rem__7: u32 = 0 as u32;
    let mut __base__8: u32 = 0 as u32;
    let mut __rem__9: u32 = 0 as u32;
    let mut __base__10: u32 = 0 as u32;
    let mut __rem__11: u32 = 0 as u32;
    let mut tmp__12: u64 = 0 as u64;
    let mut __base__13: u32 = 0 as u32;
    let mut __rem__14: u32 = 0 as u32;
    let mut __base__15: u32 = 0 as u32;
    let mut __rem__16: u32 = 0 as u32;
    let mut __base__17: u32 = 0 as u32;
    let mut __rem__18: u32 = 0 as u32;
    '__lbl_end: {
        krefcount = (0 as u32);
        urefcount = (0 as u32);
        unmap = ((0 as i32)) != 0;
        if (!((!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (2952 as i32), ((b"Calling from softirq/atomic context\0".as_ptr()) as *const u8));
 };
            dump_stack();
            return;
        }
        if (!((buf_handle) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (2958 as i32), ((b"Invalid buf_handle\0".as_ptr()) as *const u8));
 };
            return;
        }
        idx = ((buf_handle) & ((32767 as i32)));
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (2964 as i32), ((b"idx: %d not valid\0".as_ptr()) as *const u8), idx);
 };
            return;
        }
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
        if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (2971 as i32), ((b"idx: %d not active\0".as_ptr()) as *const u8), idx);
 };
            { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
            break '__lbl_end;
        }
        if ((buf_handle) != ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (2978 as i32), ((b"idx: %d Invalid buf handle %d\0".as_ptr()) as *const u8), idx, buf_handle);
 };
            { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
            break '__lbl_end;
        }
        kref_put((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref), Some(cam_mem_util_unmap_dummy));
        krefcount = kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref)) as *const kref));
        urefcount = kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref)) as *const kref));
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
        if ((((krefcount) == ((((1 as i32)) as u32)))) && (((urefcount) == ((0 as u32))))) {
            unmap = ((1 as i32)) != 0;
        }
        if unmap {
            cam_mem_util_unmap(idx);
            ktime_get_real_ts64((((&raw mut (current_ts))) as *mut timespec64));
            { let mut tmp: u64 = (((current_ts).tv_sec) as u64);
ms = (({ let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base__1: u32 = (((60 as i32)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 }) as u64);
{ let __v: u64 = (({ let mut __base__3: u32 = (((24 as i32)) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 }) as u64); hrs = __v; __v } };
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (2998 as i32), ((b"%llu:%llu:%llu:%llu  Called unmap from here, buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), hrs, min, sec, ms, buf_handle, idx);
 };
}
 };
        } else {
            if (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).release_deferred {
                { let mut tmp__5: u64 = ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base__6: u32 = (((60 as i32)) as u32);
let mut __rem__7: u32 = (({ let __a: u64 = tmp__5; let __b: u64 = ((__base__6) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__5 = { let __a: u64 = tmp__5; let __b: u64 = ((__base__6) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__7 }) as u64);
min = (({ let mut __base__8: u32 = (((60 as i32)) as u32);
let mut __rem__9: u32 = (({ let __a: u64 = tmp__5; let __b: u64 = ((__base__8) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__5 = { let __a: u64 = tmp__5; let __b: u64 = ((__base__8) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__9 }) as u64);
{ let __v: u64 = (({ let mut __base__10: u32 = (((24 as i32)) as u32);
let mut __rem__11: u32 = (({ let __a: u64 = tmp__5; let __b: u64 = ((__base__10) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__5 = { let __a: u64 = tmp__5; let __b: u64 = ((__base__10) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__11 }) as u64); hrs = __v; __v } };
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (3006 as i32), ((b"%llu:%llu:%llu:%llu idx %d fd %d i_ino %lu size %llu active %d buf_handle %d krefCount %d urefCount %d buf_name %s\0".as_ptr()) as *const u8), hrs, min, sec, ms, idx, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active) as i32), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, krefcount, urefcount, (((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8));
 };
                ktime_get_real_ts64((((&raw mut (current_ts))) as *mut timespec64));
                { let mut tmp__12: u64 = (((current_ts).tv_sec) as u64);
ms = (({ let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base__13: u32 = (((60 as i32)) as u32);
let mut __rem__14: u32 = (({ let __a: u64 = tmp__12; let __b: u64 = ((__base__13) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__12 = { let __a: u64 = tmp__12; let __b: u64 = ((__base__13) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__14 }) as u64);
min = (({ let mut __base__15: u32 = (((60 as i32)) as u32);
let mut __rem__16: u32 = (({ let __a: u64 = tmp__12; let __b: u64 = ((__base__15) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__12 = { let __a: u64 = tmp__12; let __b: u64 = ((__base__15) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__16 }) as u64);
{ let __v: u64 = (({ let mut __base__17: u32 = (((24 as i32)) as u32);
let mut __rem__18: u32 = (({ let __a: u64 = tmp__12; let __b: u64 = ((__base__17) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__12 = { let __a: u64 = tmp__12; let __b: u64 = ((__base__17) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__18 }) as u64); hrs = __v; __v } };
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (3011 as i32), ((b"%llu:%llu:%llu:%llu  Not unmapping even after defer, buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), hrs, min, sec, ms, buf_handle, idx);
 };
            } else {
                if ((krefcount) == ((0 as u32))) {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_cpu_buf\0".as_ptr()) as *const u8), (3015 as i32), ((b"Unbalanced release Called buf_handle: %u, idx: %d kref: %d\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, idx, krefcount);
 };
                }
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    if unmap {
        if atomic_dec_and_test((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut atomic_t)) {
            cam_mem_shrink_chunk_if_empty(idx);
        }
    }
}

// source line 3026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_put_kref(mut buf_handle: i32) {
    let mut idx: i32 = 0 as i32;
    let mut krefcount: u32 = 0 as u32;
    let mut urefcount: u32 = 0 as u32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    '__lbl_warn: {
        krefcount = (0 as u32);
        urefcount = (0 as u32);
        if (!((buf_handle) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_kref\0".as_ptr()) as *const u8), (3033 as i32), ((b"Invalid buf_handle\0".as_ptr()) as *const u8));
 };
            return;
        }
        idx = ((buf_handle) & ((32767 as i32)));
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_kref\0".as_ptr()) as *const u8), (3039 as i32), ((b"idx: %d not valid\0".as_ptr()) as *const u8), idx);
 };
            return;
        }
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
        if ((((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active) as i32)) != 0) && (((buf_handle) == ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle)))) {
            urefcount = kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref)) as *const kref));
            krefcount = kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref)) as *const kref));
            if ((urefcount) == ((0 as u32))) {
                { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
                break '__lbl_warn;
            } else {
                kref_put((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref), Some(cam_mem_util_unmap_dummy));
            }
        }
        { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
        return;
    } // label: warn
    { let mut tmp: u64 = ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base__1: u32 = (((60 as i32)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 }) as u64);
{ let __v: u64 = (({ let mut __base__3: u32 = (((24 as i32)) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 }) as u64); hrs = __v; __v } };
    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_kref\0".as_ptr()) as *const u8), (3062 as i32), ((b"%llu:%llu:%llu:%llu idx %d fd %d i_ino %lu size %llu active %d buf_handle %d krefCount %d urefCount %d buf_name %s\0".as_ptr()) as *const u8), hrs, min, sec, ms, idx, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active) as i32), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, krefcount, urefcount, (((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8));
 };
    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_put_kref\0".as_ptr()) as *const u8), (3063 as i32), ((b"Buffer unmap called from UMD before KMD , not unmapping!\0".as_ptr()) as *const u8));
 };
}

// source line 3068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_release(mut cmd: *mut cam_mem_mgr_release_cmd) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut current_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut krefcount: u32 = 0 as u32;
    let mut urefcount: u32 = 0 as u32;
    let mut unmap: bool = false;
    let mut tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    let mut tmp__5: u64 = 0 as u64;
    let mut __base__6: u32 = 0 as u32;
    let mut __rem__7: u32 = 0 as u32;
    let mut __base__8: u32 = 0 as u32;
    let mut __rem__9: u32 = 0 as u32;
    let mut __base__10: u32 = 0 as u32;
    let mut __rem__11: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        krefcount = (0 as u32);
        urefcount = (0 as u32);
        unmap = ((0 as i32)) != 0;
        if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3078 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(cmd).is_null())) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3083 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = (((*(cmd)).buf_handle) & ((32767 as i32)));
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3090 as i32), ((b"Incorrect index %d extracted from mem handle\0".as_ptr()) as *const u8), idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3095 as i32), ((b"Released buffer state should be active\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle) != ((*(cmd)).buf_handle)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3103 as i32), ((b"Released buf handle %d not matching within table %d, idx=%d\0".as_ptr()) as *const u8), (*(cmd)).buf_handle, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3108 as i32), ((b"Releasing hdl = %x, idx = %d\0".as_ptr()) as *const u8), (*(cmd)).buf_handle, idx);
 };
}
 };
        kref_put((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref), Some(cam_mem_util_unmap_dummy));
        urefcount = kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).urefcount)) as *mut kref)) as *const kref));
        if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((8 as i32)) as u32)))) != 0 {
            krefcount = kref_read((((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref)) as *const kref));
            if ((((krefcount) == ((((1 as i32)) as u32)))) && (((urefcount) == ((0 as u32))))) {
                unmap = ((1 as i32)) != 0;
            }
        } else {
            if ((urefcount) == ((0 as u32))) {
                unmap = ((1 as i32)) != 0;
            }
        }
        if unmap {
            cam_mem_util_unmap(idx);
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3126 as i32), ((b"Called unmap from here, buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), (*(cmd)).buf_handle, idx);
 };
}
 };
        } else {
            if ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags) & ((((8 as i32)) as u32)))) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                ktime_get_real_ts64((((&raw mut (current_ts))) as *mut timespec64));
                { let mut tmp: u64 = (((current_ts).tv_sec) as u64);
ms = (({ let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base__1: u32 = (((60 as i32)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 }) as u64);
{ let __v: u64 = (({ let mut __base__3: u32 = (((24 as i32)) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 }) as u64); hrs = __v; __v } };
                { let mut tmp__5: u64 = ((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = ((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base__6: u32 = (((60 as i32)) as u32);
let mut __rem__7: u32 = (({ let __a: u64 = tmp__5; let __b: u64 = ((__base__6) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__5 = { let __a: u64 = tmp__5; let __b: u64 = ((__base__6) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__7 }) as u64);
min = (({ let mut __base__8: u32 = (((60 as i32)) as u32);
let mut __rem__9: u32 = (({ let __a: u64 = tmp__5; let __b: u64 = ((__base__8) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__5 = { let __a: u64 = tmp__5; let __b: u64 = ((__base__8) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__9 }) as u64);
{ let __v: u64 = (({ let mut __base__10: u32 = (((24 as i32)) as u32);
let mut __rem__11: u32 = (({ let __a: u64 = tmp__5; let __b: u64 = ((__base__10) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp__5 = { let __a: u64 = tmp__5; let __b: u64 = ((__base__10) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__11 }) as u64); hrs = __v; __v } };
                { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3137 as i32), ((b"%llu:%llu:%llu:%llu idx %d fd %d i_ino %lu size %llu active %d buf_handle %d krefCount %d urefCount %d buf_name %s\0".as_ptr()) as *const u8), hrs, min, sec, ms, idx, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino, (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len, (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active) as i32), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, krefcount, urefcount, (((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_name)) as *mut u8));
 };
                if (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).release_deferred {
                    { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release\0".as_ptr()) as *const u8), (3140 as i32), ((b"Unbalanced release Called buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, idx);
 };
                }
                (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).release_deferred = ((1 as i32)) != 0;
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    if unmap {
        if atomic_dec_and_test((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut atomic_t)) {
            cam_mem_shrink_chunk_if_empty(idx);
        }
    }
    return rc;
    0 as i32
}

// source line 3152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_request_mem(mut inp: *mut cam_mem_mgr_request_desc, mut out: *mut cam_mem_mgr_memory_desc) -> i32 {
    let mut buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut ion_fd: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut kvaddr: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    let mut request_len: u64 = 0 as u64;
    let mut mem_handle: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    let mut smmu_hdl: i32 = 0 as i32;
    let mut i_ino: u64 = 0 as u64;
    let mut heap_type: u32 = 0 as u32;
    let mut region: u32 = 0 as u32;
    '__lbl_ion_fail: {
        '__lbl_map_fail: {
            '__lbl_smmu_fail: {
                '__lbl_slot_fail: {
                    buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    ion_fd = ((1 as i32)).wrapping_neg();
                    rc = (0 as i32);
                    iova = (0 as u64);
                    request_len = (0 as u64);
                    smmu_hdl = (0 as i32);
                    i_ino = (0 as u64);
                    region = (((1 as i32)) as u32);
                    if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3169 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((!(!(inp).is_null()))) || ((!(!(out).is_null())))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3174 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(((((((((*(inp)).flags) & ((((1 as i32)) as u32)))) != 0) || (((((*(inp)).flags) & ((((2048 as i32)) as u32)))) != 0))) || (((((*(inp)).flags) & ((((1024 as i32)) as u32)))) != 0)))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3181 as i32), ((b"Invalid flags for request mem\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = cam_mem_util_get_dma_buf((*(inp)).size, (*(inp)).flags, (((1 as i32)) as u32), (((&raw mut (buf))) as *mut *mut dma_buf), (((&raw mut (i_ino))) as *mut u64), (((&raw mut (heap_type))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3189 as i32), ((b"ION alloc failed for shared buffer\0".as_ptr()) as *const u8));
 };
                        break '__lbl_ion_fail;
                    } else {
                        if (!(!(buf).is_null())) {
                            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3192 as i32), ((b"ION alloc returned NULL buffer\0".as_ptr()) as *const u8));
 };
                            break '__lbl_ion_fail;
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3195 as i32), ((b"Got dma_buf = %pK\0".as_ptr()) as *const u8), buf);
 };
}
 };
                        }
                    }
                    { let __lp = ((&raw mut (*(inp)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                    rc = cam_mem_util_map_cpu_va(buf, (((&raw mut (kvaddr))) as *mut u64), (((&raw mut (request_len))) as *mut u64));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3205 as i32), ((b"Failed to get kernel vaddr\0".as_ptr()) as *const u8));
 };
                        break '__lbl_map_fail;
                    }
                    if (!(((*(inp)).smmu_hdl) != 0)) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3210 as i32), ((b"Invalid SMMU handle\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_smmu_fail;
                    }
                    if ((((*(inp)).flags) & ((((2048 as i32)) as u32)))) != 0 {
                        region = (((1 as i32)) as u32);
                    } else {
                        if ((((*(inp)).flags) & ((((1 as i32)) as u32)))) != 0 {
                            region = (((3 as i32)) as u32);
                        }
                    }
                    rc = cam_smmu_map_kernel_iova((*(inp)).smmu_hdl, buf, (((2 as i32)) as u32), (((&raw mut (iova))) as *mut u64), (((&raw mut (request_len))) as *mut u64), region);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3231 as i32), ((b"SMMU mapping failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_smmu_fail;
                    }
                    smmu_hdl = (*(inp)).smmu_hdl;
                    idx = cam_mem_get_slot();
                    if ((idx) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3239 as i32), ((b"Failed in getting mem slot, idx=%d\0".as_ptr()) as *const u8), idx);
 };
                        rc = ((12 as i32)).wrapping_neg();
                        cam_mem_mgr_print_tbl();
                        break '__lbl_slot_fail;
                    }
                    mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                    mem_handle = ((((((idx) & ((32767 as i32)))) | (((ion_fd) << (((16 as i32)) as u32))))) as u32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = buf;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd = ((1 as i32)).wrapping_neg();
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino = i_ino;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags = (*(inp)).flags;
                    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle = ((mem_handle) as i32);
                    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr = kvaddr;
                    cam_mem_mgr_update_iova_info_locked((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info, iova, (*(inp)).smmu_hdl, (*(inp)).size, ((1 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kref));
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len = (*(inp)).size;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls = (1 as i32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_imported = ((0 as i32)) != 0;
                    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref));
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).smmu_mapping_client = (((1 as i32)) as u32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_heap_type = heap_type;
                    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                    (*(out)).kva = kvaddr;
                    (*(out)).iova = ((iova) as u32);
                    (*(out)).smmu_hdl = smmu_hdl;
                    (*(out)).mem_handle = mem_handle;
                    (*(out)).len = (*(inp)).size;
                    (*(out)).region = region;
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_request_mem\0".as_ptr()) as *const u8), (3275 as i32), ((b"idx=%d, dmabuf=%pK, i_ino=%lu, flags=0x%x, mem_handle=0x%x\0".as_ptr()) as *const u8), idx, buf, i_ino, (*(inp)).flags, mem_handle);
 };
}
 };
                    return rc;
                } // label: slot_fail
                cam_smmu_unmap_kernel_iova((*(inp)).smmu_hdl, buf, region);
            } // label: smmu_fail
            cam_mem_util_unmap_cpu_va(buf, kvaddr);
        } // label: map_fail
        dma_buf_put(buf);
    } // label: ion_fail
    return rc;
    0 as i32
}

// source line 3290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_release_mem(mut inp: *mut cam_mem_mgr_memory_desc) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut unmap: bool = false;
    '__lbl_end: {
        rc = (0 as i32);
        unmap = ((0 as i32)) != 0;
        if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3297 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(inp).is_null())) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3302 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = (((((*(inp)).mem_handle) & ((((32767 as i32)) as u32)))) as i32);
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3308 as i32), ((b"Incorrect index extracted from mem handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3313 as i32), ((b"Released buffer state should be active\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle) as u32)) != ((*(inp)).mem_handle)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3320 as i32), ((b"Released buf handle not matching within table\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3325 as i32), ((b"Releasing hdl = %X\0".as_ptr()) as *const u8), (*(inp)).mem_handle);
 };
}
 };
        if (kref_put((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref), Some(cam_mem_util_unmap_wrapper))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3329 as i32), ((b"Called unmap from here, buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, idx);
 };
}
 };
            unmap = ((1 as i32)) != 0;
        } else {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_release_mem\0".as_ptr()) as *const u8), (3334 as i32), ((b"Unbalanced release Called buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle, idx);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    if unmap {
        if atomic_dec_and_test((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut atomic_t)) {
            cam_mem_shrink_chunk_if_empty(idx);
        }
    }
    return rc;
    0 as i32
}

// source line 3346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_reserve_memory_region(mut inp: *mut cam_mem_mgr_request_desc, mut region: u32, mut out: *mut cam_mem_mgr_memory_desc) -> i32 {
    let mut buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut rc: i32 = 0 as i32;
    let mut ion_fd: i32 = 0 as i32;
    let mut iova: u64 = 0 as u64;
    let mut request_len: u64 = 0 as u64;
    let mut mem_handle: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    let mut smmu_hdl: i32 = 0 as i32;
    let mut kvaddr: u64 = 0 as u64;
    let mut i_ino: u64 = 0 as u64;
    let mut heap_type: u32 = 0 as u32;
    '__lbl_ion_fail: {
        '__lbl_kmap_fail: {
            '__lbl_smmu_fail: {
                '__lbl_slot_fail: {
                    buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    rc = (0 as i32);
                    ion_fd = ((1 as i32)).wrapping_neg();
                    iova = (0 as u64);
                    request_len = (0 as u64);
                    smmu_hdl = (0 as i32);
                    kvaddr = (0 as u64);
                    i_ino = (0 as u64);
                    if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3362 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((!(!(inp).is_null()))) || ((!(!(out).is_null())))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3367 as i32), ((b"Invalid param(s)\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(((*(inp)).smmu_hdl) != 0)) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3372 as i32), ((b"Invalid SMMU handle\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if ((((region) != ((((4 as i32)) as u32)))) && (((region) != ((((6 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3378 as i32), ((b"Only secondary heap supported\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = cam_mem_util_get_dma_buf((*(inp)).size, (0 as u32), (((1 as i32)) as u32), (((&raw mut (buf))) as *mut *mut dma_buf), (((&raw mut (i_ino))) as *mut u64), (((&raw mut (heap_type))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3386 as i32), ((b"ION alloc failed for sec heap buffer\0".as_ptr()) as *const u8));
 };
                        break '__lbl_ion_fail;
                    } else {
                        if (!(!(buf).is_null())) {
                            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3389 as i32), ((b"ION alloc returned NULL buffer\0".as_ptr()) as *const u8));
 };
                            break '__lbl_ion_fail;
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3392 as i32), ((b"Got dma_buf = %pK\0".as_ptr()) as *const u8), buf);
 };
}
 };
                        }
                    }
                    if ((((*(inp)).flags) & ((((8 as i32)) as u32)))) != 0 {
                        rc = cam_mem_util_map_cpu_va(buf, (((&raw mut (kvaddr))) as *mut u64), (((&raw mut (request_len))) as *mut u64));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3398 as i32), ((b"Failed to get kernel vaddr\0".as_ptr()) as *const u8));
 };
                            break '__lbl_kmap_fail;
                        }
                    }
                    rc = cam_smmu_reserve_buf_region(region, (*(inp)).smmu_hdl, buf, (((&raw mut (iova))) as *mut u64), (((&raw mut (request_len))) as *mut u64));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3407 as i32), ((b"Reserving secondary heap failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_smmu_fail;
                    }
                    smmu_hdl = (*(inp)).smmu_hdl;
                    idx = cam_mem_get_slot();
                    if ((idx) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3415 as i32), ((b"Failed in getting mem slot, idx=%d\0".as_ptr()) as *const u8), idx);
 };
                        rc = ((12 as i32)).wrapping_neg();
                        cam_mem_mgr_print_tbl();
                        break '__lbl_slot_fail;
                    }
                    mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                    mem_handle = ((((((idx) & ((32767 as i32)))) | (((ion_fd) << (((16 as i32)) as u32))))) as u32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).fd = ((1 as i32)).wrapping_neg();
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).i_ino = i_ino;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_buf = buf;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).flags = (*(inp)).flags;
                    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_lock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle = ((mem_handle) as i32);
                    { if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
    spin_unlock_bh((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
} else {
    spin_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).idx_lock)) as *mut spinlock));
}
 };
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).kmdvaddr = kvaddr;
                    cam_mem_mgr_update_iova_info_locked((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info, iova, (*(inp)).smmu_hdl, request_len, ((1 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kref));
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).len = request_len;
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls = (1 as i32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).is_imported = ((0 as i32)) != 0;
                    kref_init((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref));
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).smmu_mapping_client = (((1 as i32)) as u32);
                    (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).dma_heap_type = heap_type;
                    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                    (*(out)).kva = kvaddr;
                    (*(out)).iova = ((iova) as u32);
                    (*(out)).smmu_hdl = smmu_hdl;
                    (*(out)).mem_handle = mem_handle;
                    (*(out)).len = request_len;
                    (*(out)).region = region;
                    { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_reserve_memory_region\0".as_ptr()) as *const u8), (3451 as i32), ((b"Alloc success idx: %lu len: %zu mem_handle: 0x%x\0".as_ptr()) as *const u8), idx, request_len, mem_handle);
 };
}
 };
                    return rc;
                } // label: slot_fail
                cam_smmu_release_buf_region(region, smmu_hdl);
            } // label: smmu_fail
            if ((region) == ((((6 as i32)) as u32))) {
                cam_mem_util_unmap_cpu_va(buf, kvaddr);
            }
        } // label: kmap_fail
        dma_buf_put(buf);
    } // label: ion_fail
    return rc;
    0 as i32
}

// source line 3467
unsafe extern "C" fn cam_mem_mgr_user_dump_buf(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut buf: *mut cam_mem_buf_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_mem_buf_queue);
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut i: i32 = (0 as i32);
    buf = ((dump_struct) as *mut cam_mem_buf_queue);
    addr = ((addr_ptr) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(buf)).timestamp).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = ((*(buf)).timestamp).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(buf)).fd) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(buf)).i_ino;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(buf)).buf_handle) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(buf)).len;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(buf)).align) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(buf)).flags) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(buf)).kmdvaddr;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(buf)).is_imported) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(buf)).is_internal) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(buf)).num_hdls) as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((tbl).max_hdls_supported))) { break '__kf_loop_1; }
            if (!(((*((*(buf)).hdls_info).wrapping_offset((i) as isize))).addr_updated)) {
                continue '__kf_loop_1;
            }
            (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*((*(buf)).hdls_info).wrapping_offset((i) as isize))).iommu_hdl) as u64);
            (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((*((*(buf)).hdls_info).wrapping_offset((i) as isize))).vaddr;
        }
    }
    return ((addr) as *mut core::ffi::c_void);
}

// source line 3501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_dump_user(mut dump_req: *mut cam_dump_req_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut chunk: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_chunks: i32 = 0 as i32;
    let mut dump_args: cam_common_hw_dump_args = core::mem::zeroed::<cam_common_hw_dump_args>();
    let mut buf_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut min_len: u32 = 0 as u32;
    let mut cpu_addr: u64 = 0 as u64;
    rc = cam_mem_get_cpu_buf((((*(dump_req)).buf_handle) as i32), (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_dump_user\0".as_ptr()) as *const u8), (3515 as i32), ((b"Invalid handle %u rc %d\0".as_ptr()) as *const u8), (*(dump_req)).buf_handle, rc);
 };
        return rc;
    }
    if ((buf_len) <= ((*(dump_req)).offset)) {
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_mgr_dump_user\0".as_ptr()) as *const u8), (3520 as i32), ((b"Dump buffer overshoot len %zu offset %zu\0".as_ptr()) as *const u8), buf_len, (*(dump_req)).offset);
 };
        cam_mem_put_cpu_buf((((*(dump_req)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    remain_len = ((buf_len).wrapping_sub((*(dump_req)).offset));
    min_len = (((770048 as u64)) as u32);
    if ((remain_len) < (((min_len) as u64))) {
        { cam_print_log((3 as i32), (22 as i32), (2 as i32), ((b"cam_mem_mgr_dump_user\0".as_ptr()) as *const u8), (3533 as i32), ((b"Dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
        cam_mem_put_cpu_buf((((*(dump_req)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    (dump_args).req_id = (*(dump_req)).issue_req_id;
    (dump_args).cpu_addr = cpu_addr;
    (dump_args).buf_len = buf_len;
    (dump_args).offset = (*(dump_req)).offset;
    (dump_args).ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    num_chunks = { let __a: i32 = (((tbl).bufq_capacity) as i32); let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    {
        chunk = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chunk; let __nv = (__old).wrapping_add(1); chunk = __nv; __old }; }
            if !(((chunk) < (num_chunks))) { break '__kf_loop_1; }
            let mut slot_start: i32 = 0 as i32;
            let mut slot_end: i32 = 0 as i32;
            if (!(!((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset((chunk) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            slot_start = (if ((chunk) == ((0 as i32))) { (1 as i32) } else { ((chunk).wrapping_mul((1024 as i32))) });
            slot_end = ((((chunk).wrapping_add((1 as i32)))).wrapping_mul((1024 as i32)));
            {
                i = slot_start;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (slot_end))) { break '__kf_loop_2; }
                    mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                    if (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active {
                        rc = cam_common_user_dump_helper((((((&raw mut (dump_args))) as *mut cam_common_hw_dump_args)) as *mut core::ffi::c_void), Some(cam_mem_mgr_user_dump_buf), (((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue)) as *mut core::ffi::c_void), (8u64), ((b"MEM_MGR_BUF.%d:\0".as_ptr()) as *const u8), i);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_mem_mgr_dump_user\0".as_ptr()) as *const u8), (3566 as i32), ((b"Dump state info failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                            return rc;
                        }
                    }
                    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
                }
            }
        }
    }
    (*(dump_req)).offset = (dump_args).offset;
    cam_mem_put_cpu_buf((((*(dump_req)).buf_handle) as i32));
    return rc;
}

// source line 3582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_free_memory_region(mut inp: *mut cam_mem_mgr_memory_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut entry_idx: i32 = 0 as i32;
    let mut unmap: bool = false;
    '__lbl_end: {
        rc = (0 as i32);
        unmap = ((0 as i32)) != 0;
        if (!((atomic_read((((((&raw mut (cam_mem_mgr_state))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3588 as i32), ((b"failed. mem_mgr not initialized\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(inp).is_null())) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3593 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(inp)).region) != ((((4 as i32)) as u32)))) && ((((*(inp)).region) != ((((6 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3599 as i32), ((b"Only secondary heap supported\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = (((((*(inp)).mem_handle) & ((((32767 as i32)) as u32)))) as i32);
        if ((((idx) >= ((2048 as i32)))) || (((idx) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3605 as i32), ((b"Incorrect index extracted from mem handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
        if (!((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).active)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3611 as i32), ((b"Released buffer state should be active\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).buf_handle) as u32)) != ((*(inp)).mem_handle)) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3618 as i32), ((b"Released buf handle not matching within table\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).num_hdls) != ((1 as i32))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3625 as i32), ((b"Sec heap region should have only one smmu hdl\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(cam_mem_mgr_get_hwva_entry_idx((*(inp)).smmu_hdl, (((&raw mut (entry_idx))) as *mut i32)))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3632 as i32), ((b"Passed SMMU handle not a valid handle\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((((*(inp)).smmu_hdl) as u64)) & ((268435455 as u64)))) != (((((*((*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).hdls_info).wrapping_offset((entry_idx) as isize))).iommu_hdl) as u64))) {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3640 as i32), ((b"Passed SMMU handle doesn't match with internal hdl\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = cam_smmu_release_buf_region((*(inp)).region, (*(inp)).smmu_hdl);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3648 as i32), ((b"Sec heap region release failed\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3653 as i32), ((b"Releasing hdl = %X\0".as_ptr()) as *const u8), (*(inp)).mem_handle);
 };
}
 };
        if (kref_put((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).krefcount)) as *mut kref), Some(cam_mem_util_unmap_wrapper))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3657 as i32), ((b"Called unmap from here, buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), (*(inp)).mem_handle, idx);
 };
}
 };
            unmap = ((1 as i32)) != 0;
        } else {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_mem_mgr_free_memory_region\0".as_ptr()) as *const u8), (3662 as i32), ((b"Unbalanced release Called buf_handle: %u, idx: %d\0".as_ptr()) as *const u8), (*(inp)).mem_handle, idx);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    } // label: end
    mutex_unlock((((&raw mut (*((((((*((((&raw mut (tbl).bufq)) as *mut *mut cam_mem_buf_queue)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut cam_mem_buf_queue))).q_lock)) as *mut mutex));
    if unmap {
        if atomic_dec_and_test((((((((&raw mut (tbl).chunk_slot_cnt)) as *mut atomic_t)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (1024 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut atomic_t)) {
            cam_mem_shrink_chunk_if_empty(idx);
        }
    }
    return rc;
    0 as i32
}

// source line 4039
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_get_dma_buf(mut fd: i32) -> *mut dma_buf {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
}

// source line 4044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_send_all_buffers_to_presil(mut iommu_hdl: i32) -> i32 {
    return (0 as i32);
}

// source line 4049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_send_buffer_to_presil(mut iommu_hdl: i32, mut buf_handle: i32) -> i32 {
    return (0 as i32);
}

// source line 4054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mem_mgr_retrieve_buffer_from_presil(mut buf_handle: i32, mut buf_size: u32, mut offset: u32, mut iommu_hdl: i32) -> i32 {
    return (0 as i32);
}

