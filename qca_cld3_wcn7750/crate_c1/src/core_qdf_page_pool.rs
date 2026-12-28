// ===========================================================================
// LAYER 1: Module Core Logic — qdf_page_pool
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_page_pool.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_is_pp_nbuf(mut skb: *mut sk_buff) -> bool {
    return (!((!((sk_buff::__bf_get_pp_recycle(((skb) as *const sk_buff))) != 0))));
}

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_alloc_page(mut pp: *mut page_pool) -> *mut page {
    return page_pool_dev_alloc_pages(pp);
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_get_dma_addr(mut page: *mut page) -> u64 {
    return page_pool_get_dma_addr(((page) as *const page));
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_full_bh(mut pp: *mut page_pool) -> bool {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    if (!((((*(pp)).alloc).count) != 0)) {
        return ptr_ring_full_bh((((&raw mut (*(pp)).ring)) as *mut ptr_ring));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(pp)).ring).size))) { break '__kf_loop_1; }
            if !((*(((*(pp)).ring).queue).wrapping_offset((i) as isize))).is_null() {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    return ((((((((*(pp)).ring).size).wrapping_sub(count))) as u32)) == (((*(pp)).alloc).count));
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_empty(mut pp: *mut page_pool) -> bool {
    return (((!((((*(pp)).alloc).count) != 0))) && ((((ptr_ring_empty((((&raw mut (*(pp)).ring)) as *mut ptr_ring))) as i32)) != 0));
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_alloc_frag(mut pp: *mut page_pool, mut offset: *mut u32, mut size: u64) -> *mut page {
    return page_pool_dev_alloc_frag(pp, offset, ((size) as u32));
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_put_page(mut pp: *mut page_pool, mut page: *mut page, mut direct_recycle: bool) {
    page_pool_put_full_page(pp, page, direct_recycle);
    return;
}

// source line 77
unsafe extern "C" fn set_page_param_frag_flag(mut pp_params: *mut page_pool_params) {
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_create(mut osdev: *mut __qdf_device, mut pool_size: u64, mut pp_page_size: u64, mut dir: u32) -> *mut page_pool {
    let mut pp_params: page_pool_params = { let mut __init: page_pool_params = core::mem::zeroed();
__init.order = (0 as u32);
__init };
    let mut pp: *mut page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    let mut ret: i32 = 0 as i32;
    (pp_params).order = ((get_order(pp_page_size)) as u32);
    { { { { { { let __lp = ((&raw mut (pp_params).flags)) as *mut u32; let __v: u32 = (((3 as u64)) as u32); *__lp = __v; __v }; { let __lp = ((&raw mut (pp_params).nid)) as *mut i32; let __v: i32 = ((1 as i32)).wrapping_neg(); *__lp = __v; __v } }; { let __lp = ((&raw mut (pp_params).dev)) as *mut *mut device; let __v: *mut device = (*(osdev)).dev; *__lp = __v; __v } }; { let __lp = ((&raw mut (pp_params).dma_dir)) as *mut u32; let __v: u32 = __qdf_dma_dir_to_os(dir); *__lp = __v; __v } }; { let __lp = ((&raw mut (pp_params).offset)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v } }; { let __lp = ((&raw mut (pp_params).max_len)) as *mut u32; let __v: u32 = ((pp_page_size) as u32); *__lp = __v; __v } };
    (pp_params).pool_size = ((pool_size) as u32);
    set_page_param_frag_flag((((&raw mut (pp_params))) as *mut page_pool_params));
    pp = page_pool_create((((((&raw mut (pp_params))) as *mut page_pool_params)) as *const page_pool_params));
    if __kforge_is_err(((pp) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((pp) as *const core::ffi::c_void))) as i32);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to create page pool: %d\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    }
    return pp;
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_page_pool_destroy(mut pp: *mut page_pool) {
    page_pool_destroy(pp);
    return;
}

