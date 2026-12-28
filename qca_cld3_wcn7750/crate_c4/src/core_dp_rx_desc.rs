// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_desc
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_desc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_desc_pool_is_allocated: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_desc_pool_is_allocated ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_desc_pool_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_desc_pool_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_desc_pool_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_desc_pool_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_desc_nbuf_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_desc_nbuf_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_desc_pool_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_desc_pool_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_desc_pool_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_desc_pool_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_get_free_desc_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_get_free_desc_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_add_desc_list_to_free_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_add_desc_list_to_free_list ; .previous");

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_is_allocated(mut rx_desc_pool: *mut rx_desc_pool) -> u32 {
    if (!((((*(rx_desc_pool)).desc_pages).num_pages) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi page alloc fail, size=%d, elem=%d\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_is_allocated\0".as_ptr()) as *const u8), (((*(rx_desc_pool)).elem_size) as i32), (*(rx_desc_pool)).pool_size);
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_alloc(mut soc: *mut dp_soc, mut num_elem: u32, mut rx_desc_pool: *mut rx_desc_pool) -> u32 {
    let mut desc_size: u32 = 0 as u32;
    let mut rx_desc_elem: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    '__lbl_free_rx_desc_pool: {
        desc_size = (((32u64)) as u32);
        (*(rx_desc_pool)).elem_size = ((desc_size) as u16);
        ((*(rx_desc_pool)).desc_pages).page_size = (((4096 as i32)) as u64);
        dp_desc_multi_pages_mem_alloc(soc, (*(rx_desc_pool)).desc_type, (((&raw mut (*(rx_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), ((desc_size) as u64), num_elem, (0 as u64), ((1 as i32)) != 0);
        if (!((((*(rx_desc_pool)).desc_pages).num_pages) != 0)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi page alloc fail,size=%d, elem=%d\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_alloc\0".as_ptr()) as *const u8), desc_size, num_elem);
            return (((2 as i32)) as u32);
        }
        if (qdf_mem_multi_page_link((*(soc)).osdev, (((&raw mut (*(rx_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), desc_size, num_elem, (((1 as i32)) as u8))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: overflow num link,size=%d, elem=%d\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_alloc\0".as_ptr()) as *const u8), desc_size, num_elem);
            break '__lbl_free_rx_desc_pool;
        }
        return (0 as u32);
    } // label: free_rx_desc_pool
    dp_rx_desc_pool_free(soc, rx_desc_pool);
    return (((5 as i32)) as u32);
    0 as u32
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_init_generic(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut pool_id: u32) -> u32 {
    let mut id: u32 = 0 as u32;
    let mut page_id: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut num_desc_per_page: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut rx_desc_elem: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    num_desc_per_page = ((((*(rx_desc_pool)).desc_pages).num_element_per_page) as u32);
    rx_desc_elem = (*(rx_desc_pool)).freelist;
    '__kf_loop_1: while !(rx_desc_elem).is_null() {
        page_id = { let __a: u32 = count; let __b: u32 = num_desc_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        offset = { let __a: u32 = count; let __b: u32 = num_desc_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        id = ((((((pool_id) << (((16 as i32)) as u32))) | (((page_id) << (((8 as i32)) as u32))))) | (offset));
        ((*(rx_desc_elem)).rx_desc).cookie = id;
        ((*(rx_desc_elem)).rx_desc).pool_id = ((pool_id) as u8);
        dp_rx_desc::__bf_set_in_use((((&raw mut (*(rx_desc_elem)).rx_desc)) as *mut dp_rx_desc), (0 as u8));
        rx_desc_elem = (*(rx_desc_elem)).next;
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    return (0 as u32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_init(mut soc: *mut dp_soc, mut pool_id: u32, mut pool_size: u32, mut rx_desc_pool: *mut rx_desc_pool) {
    let mut status: u32 = 0 as u32;
    qdf_spinlock_create((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_rx_desc_pool_init\0".as_ptr()) as *const u8), (119 as i32));
    qdf_spin_lock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_rx_desc_pool_init\0".as_ptr()) as *const u8));
    (*(rx_desc_pool)).pool_size = pool_size;
    (*(rx_desc_pool)).freelist = (((*(((*(rx_desc_pool)).desc_pages).cacheable_pages))) as *mut dp_rx_desc_list_elem_t);
    status = ((((*(soc)).arch_ops).dp_rx_desc_pool_init).unwrap_unchecked())(soc, rx_desc_pool, pool_id);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX desc pool initialization failed\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_init\0".as_ptr()) as *const u8));
    }
    qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_find(mut page_id: u16, mut offset: u16, mut rx_desc_pool: *mut rx_desc_pool) -> *mut dp_rx_desc_list_elem_t {
    return ((((((*(((*(rx_desc_pool)).desc_pages).cacheable_pages).wrapping_offset((page_id) as isize))) as *mut u8).wrapping_offset(((((((*(rx_desc_pool)).elem_size) as i32)).wrapping_mul(((offset) as i32)))) as isize) as *mut core::ffi::c_void)) as *mut dp_rx_desc_list_elem_t);
}

// source line 144
unsafe extern "C" fn dp_rx_desc_nbuf_collect(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut nbuf_unmap_list: *mut *mut sk_buff, mut nbuf_free_list: *mut *mut sk_buff) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut num_desc: u32 = 0 as u32;
    let mut page_id: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut num_desc_per_page: u32 = 0 as u32;
    let mut rx_desc_elem: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    if core::hint::unlikely((!(!(((*(rx_desc_pool)).desc_pages).cacheable_pages).is_null()))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No pages found on this desc pool\0".as_ptr()) as *const u8), ((b"dp_rx_desc_nbuf_collect\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    num_desc = (*(rx_desc_pool)).pool_size;
    num_desc_per_page = ((((*(rx_desc_pool)).desc_pages).num_element_per_page) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_desc))) { break '__kf_loop_1; }
            page_id = { let __a: u32 = i; let __b: u32 = num_desc_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            offset = { let __a: u32 = i; let __b: u32 = num_desc_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            rx_desc_elem = dp_rx_desc_find(((page_id) as u16), ((offset) as u16), rx_desc_pool);
            rx_desc = (((&raw mut (*(rx_desc_elem)).rx_desc)) as *mut dp_rx_desc);
            dp_rx_desc_free_dbg_info(rx_desc);
            if (dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0 {
                if (!((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) != 0)) {
                    {
                        qdf_nbuf_set_next((*(rx_desc)).nbuf, (*(nbuf_unmap_list)));
                        (*(nbuf_unmap_list)) = (*(rx_desc)).nbuf;
                    }
                    dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                } else {
                    {
                        qdf_nbuf_set_next((*(rx_desc)).nbuf, (*(nbuf_free_list)));
                        (*(nbuf_free_list)) = (*(rx_desc)).nbuf;
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 179
unsafe extern "C" fn dp_rx_desc_nbuf_cleanup(mut soc: *mut dp_soc, mut nbuf_unmap_list: *mut sk_buff, mut nbuf_free_list: *mut sk_buff, mut buf_size: u16, mut is_mon_pool: bool) {
    let mut nbuf: *mut sk_buff = nbuf_unmap_list;
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__kf_loop_1: while !(nbuf).is_null() {
        next = (*(nbuf)).next;
        if (!(is_mon_pool)) {
            dp_audio_smmu_unmap(soc, nbuf, ((buf_size) as u64));
        }
        if (dp_ipa_handle_rx_buf_smmu_mapping(soc, nbuf, ((buf_size) as u32), ((0 as i32)) != 0, ((b"dp_rx_desc_nbuf_cleanup\0".as_ptr()) as *const u8), (((196 as i32)) as u32), (0 as u8))) != 0 {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unable to unmap nbuf: %pK\0".as_ptr()) as *const u8), ((b"dp_rx_desc_nbuf_cleanup\0".as_ptr()) as *const u8), nbuf);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, nbuf, (0 as u32), ((buf_size) as i32));
        dp_rx_nbuf_free(nbuf);
        nbuf = next;
    }
    nbuf = nbuf_free_list;
    '__kf_loop_2: while !(nbuf).is_null() {
        next = (*(nbuf)).next;
        dp_rx_nbuf_free(nbuf);
        nbuf = next;
    }
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_nbuf_and_pool_free(mut soc: *mut dp_soc, mut pool_id: u32, mut rx_desc_pool: *mut rx_desc_pool) {
    let mut nbuf_unmap_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf_free_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    qdf_spin_lock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_rx_desc_nbuf_and_pool_free\0".as_ptr()) as *const u8));
    dp_rx_desc_nbuf_collect(soc, rx_desc_pool, (((&raw mut (nbuf_unmap_list))) as *mut *mut sk_buff), (((&raw mut (nbuf_free_list))) as *mut *mut sk_buff));
    qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
    dp_rx_desc_nbuf_cleanup(soc, nbuf_unmap_list, nbuf_free_list, (*(rx_desc_pool)).buf_size, ((0 as i32)) != 0);
    qdf_spinlock_destroy((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_nbuf_free(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut is_mon_pool: bool) {
    let mut nbuf_unmap_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf_free_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    qdf_spin_lock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_rx_desc_nbuf_free\0".as_ptr()) as *const u8));
    dp_rx_desc_nbuf_collect(soc, rx_desc_pool, (((&raw mut (nbuf_unmap_list))) as *mut *mut sk_buff), (((&raw mut (nbuf_free_list))) as *mut *mut sk_buff));
    qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
    dp_rx_desc_nbuf_cleanup(soc, nbuf_unmap_list, nbuf_free_list, (*(rx_desc_pool)).buf_size, is_mon_pool);
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_free(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool) {
    if core::hint::unlikely((!(!(((*(rx_desc_pool)).desc_pages).cacheable_pages).is_null()))) {
        return;
    }
    dp_desc_multi_pages_mem_free(soc, (*(rx_desc_pool)).desc_type, (((&raw mut (*(rx_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), (0 as u64), ((1 as i32)) != 0);
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_deinit(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut pool_id: u32) {
    qdf_spin_lock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_rx_desc_pool_deinit\0".as_ptr()) as *const u8));
    (*(rx_desc_pool)).freelist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    (*(rx_desc_pool)).pool_size = (0 as u32);
    (*(rx_desc_pool)).rx_mon_dest_frag_enable = ((0 as i32)) != 0;
    qdf_frag_cache_drain((((&raw mut (*(rx_desc_pool)).pf_cache)) as *mut page_frag_cache));
    ((((*(soc)).arch_ops).dp_rx_desc_pool_deinit).unwrap_unchecked())(soc, rx_desc_pool, pool_id);
    qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_deinit_generic(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut pool_id: u32) {
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_get_free_desc_list(mut soc: *mut dp_soc, mut pool_id: u32, mut rx_desc_pool: *mut rx_desc_pool, mut num_descs: u16, mut desc_list: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t) -> u16 {
    let mut count: u16 = 0 as u16;
    qdf_spin_lock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_rx_get_free_desc_list\0".as_ptr()) as *const u8));
    (*(desc_list)) = { let __lp = (tail) as *mut *mut dp_rx_desc_list_elem_t; let __v: *mut dp_rx_desc_list_elem_t = (*(rx_desc_pool)).freelist; *__lp = __v; __v };
    {
        count = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((((count) as i32)) < (((num_descs) as i32)))) { break '__kf_loop_1; }
            if core::hint::unlikely((!(!((*(rx_desc_pool)).freelist).is_null()))) {
                qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
                return count;
            }
            (*(tail)) = (*(rx_desc_pool)).freelist;
            (*(rx_desc_pool)).freelist = (*((*(rx_desc_pool)).freelist)).next;
        }
    }
    (*((*(tail)))).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
    dp_rx_desc_inc_in_use_count(rx_desc_pool, ((count) as u32));
    return count;
}

// source line 515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_add_desc_list_to_free_list(mut soc: *mut dp_soc, mut local_desc_list: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t, mut pool_id: u16, mut rx_desc_pool: *mut rx_desc_pool) {
    let mut temp_list: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    qdf_spin_lock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_rx_add_desc_list_to_free_list\0".as_ptr()) as *const u8));
    temp_list = (*(rx_desc_pool)).freelist;
    qdf_trace_msg((((69 as i32)) as u32), (((8 as i32)) as u32), ((b"temp_list: %pK, *local_desc_list: %pK, *tail: %pK (*tail)->next: %pK\0".as_ptr()) as *const u8), temp_list, (*(local_desc_list)), (*(tail)), (*((*(tail)))).next);
    (*(rx_desc_pool)).freelist = (*(local_desc_list));
    (*((*(tail)))).next = temp_list;
    (*(tail)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    (*(local_desc_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
}

// source line 542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffers_is_skip_replenish(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut desc_list: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t, mut num_req_buffers: *mut u32, mut mac_id: u32) -> bool {
    let mut required_count: u64 = 0 as u64;
    let mut in_use_count: u64 = 0 as u64;
    let mut reclaim_count: u64 = 0 as u64;
    let mut num_alloc_buffers: u32 = (*(num_req_buffers));
    required_count = ((qdf_atomic_read((((&raw mut (*(rx_desc_pool)).required_count)) as *mut atomic_t))) as u64);
    if (!((required_count) != 0)) {
        return ((0 as i32)) != 0;
    }
    in_use_count = ((qdf_atomic_read((((&raw mut (*(rx_desc_pool)).in_use_count)) as *mut atomic_t))) as u64);
    if ((in_use_count) > (required_count)) {
        if (!(!((*(desc_list))).is_null())) {
            return ((1 as i32)) != 0;
        }
        dp_rx_add_desc_list_to_free_list(soc, desc_list, tail, ((mac_id) as u16), rx_desc_pool);
        qdf_atomic_sub(((num_alloc_buffers) as i32), (((&raw mut (*(rx_desc_pool)).in_use_count)) as *mut atomic_t));
        reclaim_count = ((in_use_count).wrapping_sub(required_count));
        if core::hint::unlikely(((reclaim_count) < (((num_alloc_buffers) as u64)))) {
            { let __old = num_alloc_buffers; let __nv = __old.wrapping_sub(((reclaim_count) as u32)); num_alloc_buffers = __nv; __nv };
            (*(desc_list)) = { let __lp = (tail) as *mut *mut dp_rx_desc_list_elem_t; let __v: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t); *__lp = __v; __v };
            num_alloc_buffers = ((dp_rx_get_free_desc_list(soc, mac_id, rx_desc_pool, ((num_alloc_buffers) as u16), desc_list, tail)) as u32);
            (*(num_req_buffers)) = num_alloc_buffers;
            if (!((num_alloc_buffers) != 0)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx descriptors not available\0".as_ptr()) as *const u8), ((b"dp_rx_buffers_is_skip_replenish\0".as_ptr()) as *const u8));
                return ((1 as i32)) != 0;
            }
            return ((0 as i32)) != 0;
        }
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

