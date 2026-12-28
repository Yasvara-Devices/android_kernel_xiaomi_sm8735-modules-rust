// ===========================================================================
// LAYER 1: Module Core Logic — dp_tx_desc
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn dp_tx_desc_pool_counter_initialize(mut tx_desc_pool: *mut dp_tx_desc_pool_s, mut num_elem: u16) {
}

// source line 188
unsafe extern "C" fn dp_tx_desc_pool_alloc_mem(mut soc: *mut dp_soc, mut pool_id: i8, mut spcl_tx_desc: bool) {
}

// source line 193
unsafe extern "C" fn dp_tx_desc_pool_free_mem(mut soc: *mut dp_soc, mut pool_id: i8, mut spcl_tx_desc: bool) {
}

// source line 198
unsafe extern "C" fn dp_tx_ext_desc_pool_alloc_mem(mut soc: *mut dp_soc, mut pool_id: i8) {
}

// source line 202
unsafe extern "C" fn dp_tx_ext_desc_pool_free_mem(mut soc: *mut dp_soc, mut pool_id: i8) {
}

// source line 260
#[inline(always)]
unsafe extern "C" fn dp_tx_desc_pool_comp_alloc_mem(mut soc: *mut dp_soc, mut tx_desc_pool: *mut dp_tx_desc_pool_s) -> u32 {
    return (0 as u32);
}

// source line 267
#[inline(always)]
unsafe extern "C" fn dp_tx_desc_pool_comp_free_mem(mut tx_desc_pool: *mut dp_tx_desc_pool_s) {
}

// source line 272
#[inline(always)]
unsafe extern "C" fn dp_spcl_tx_desc_comp_attach(mut soc: *mut dp_soc, mut pool_id: u8, mut spcl_tx_desc_pool: *mut dp_tx_desc_pool_s) {
}

// source line 278
#[inline(always)]
unsafe extern "C" fn dp_spcl_tx_desc_comp_deattach(mut spcl_tx_desc_pool: *mut dp_tx_desc_pool_s) {
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_alloc(mut soc: *mut dp_soc, mut pool_id: u8, mut num_elem: u32, mut spcl_tx_desc: bool) -> u32 {
    let mut desc_size: u32 = 0 as u32;
    let mut num_elem_t: u32 = 0 as u32;
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut status: u32 = 0 as u32;
    let mut desc_type: u32 = (0 as u32);
    desc_size = ((qdf_get_pwr2((((112u64)) as i32))) as u32);
    dp_tx_desc_pool_alloc_mem(soc, ((pool_id) as i8), spcl_tx_desc);
    if spcl_tx_desc {
        tx_desc_pool = dp_get_spcl_tx_desc_pool(soc, pool_id);
        desc_type = (((1 as i32)) as u32);
        num_elem_t = num_elem;
        dp_spcl_tx_desc_comp_attach(soc, pool_id, tx_desc_pool);
    } else {
        tx_desc_pool = dp_get_tx_desc_pool(soc, pool_id);
        desc_type = (0 as u32);
        num_elem_t = dp_get_updated_tx_desc((*(soc)).ctrl_psoc, pool_id, num_elem);
        status = dp_tx_desc_pool_comp_alloc_mem(soc, tx_desc_pool);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate comp in Tx desc pool\0".as_ptr()) as *const u8), ((b"dp_tx_desc_pool_alloc\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
    }
    ((*(tx_desc_pool)).desc_pages).page_size = (((4096 as i32)) as u64);
    dp_desc_multi_pages_mem_alloc(soc, desc_type, (((&raw mut (*(tx_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), ((desc_size) as u64), num_elem_t, (0 as u64), ((1 as i32)) != 0);
    if (!((((*(tx_desc_pool)).desc_pages).num_pages) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi page alloc fail, tx desc\0".as_ptr()) as *const u8), ((b"dp_tx_desc_pool_alloc\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    status = ((((*(soc)).arch_ops).dp_tx_desc_pool_alloc).unwrap_unchecked())(soc, num_elem_t, pool_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate arch specific descriptors\0".as_ptr()) as *const u8), ((b"dp_tx_desc_pool_alloc\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_free(mut soc: *mut dp_soc, mut pool_id: u8, mut spcl_tx_desc: bool) {
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut desc_type: u32 = (0 as u32);
    if spcl_tx_desc {
        tx_desc_pool = dp_get_spcl_tx_desc_pool(soc, pool_id);
        desc_type = (((1 as i32)) as u32);
        dp_spcl_tx_desc_comp_deattach(tx_desc_pool);
    } else {
        tx_desc_pool = dp_get_tx_desc_pool(soc, pool_id);
        desc_type = (0 as u32);
        dp_tx_desc_pool_comp_free_mem(tx_desc_pool);
    }
    if (((*(tx_desc_pool)).desc_pages).num_pages) != 0 {
        dp_desc_multi_pages_mem_free(soc, (0 as u32), (((&raw mut (*(tx_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), (0 as u64), ((1 as i32)) != 0);
    }
    ((((*(soc)).arch_ops).dp_tx_desc_pool_free).unwrap_unchecked())(soc, pool_id);
    dp_tx_desc_pool_free_mem(soc, ((pool_id) as i8), spcl_tx_desc);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_init(mut soc: *mut dp_soc, mut pool_id: u8, mut num_elem: u32, mut spcl_tx_desc: bool) -> u32 {
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut desc_size: u32 = 0 as u32;
    let mut num_elem_t: u32 = 0 as u32;
    desc_size = ((qdf_get_pwr2((((112u64)) as i32))) as u32);
    if spcl_tx_desc {
        tx_desc_pool = dp_get_spcl_tx_desc_pool(soc, pool_id);
        num_elem_t = num_elem;
    } else {
        tx_desc_pool = dp_get_tx_desc_pool(soc, pool_id);
        num_elem_t = dp_get_updated_tx_desc((*(soc)).ctrl_psoc, pool_id, num_elem);
    }
    if (qdf_mem_multi_page_link((*(soc)).osdev, (((&raw mut (*(tx_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), desc_size, num_elem_t, (((1 as i32)) as u8))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid tx desc allocation -overflow num link\0".as_ptr()) as *const u8), ((b"dp_tx_desc_pool_init\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(tx_desc_pool)).freelist = (((*(((*(tx_desc_pool)).desc_pages).cacheable_pages))) as *mut dp_tx_desc_s);
    if (((0 as u32)) != (((((*(soc)).arch_ops).dp_tx_desc_pool_init).unwrap_unchecked())(soc, num_elem_t, pool_id, spcl_tx_desc))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: initialization per target failed\0".as_ptr()) as *const u8), ((b"dp_tx_desc_pool_init\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(tx_desc_pool)).elem_size = ((qdf_get_pwr2((((112u64)) as i32))) as u16);
    dp_tx_desc_pool_counter_initialize(tx_desc_pool, ((num_elem_t) as u16));
    return (0 as u32);
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_deinit(mut soc: *mut dp_soc, mut pool_id: u8, mut spcl_tx_desc: bool) {
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    if spcl_tx_desc {
        tx_desc_pool = dp_get_spcl_tx_desc_pool(soc, pool_id);
    } else {
        tx_desc_pool = dp_get_tx_desc_pool(soc, pool_id);
    }
    ((((*(soc)).arch_ops).dp_tx_desc_pool_deinit).unwrap_unchecked())(soc, tx_desc_pool, pool_id, spcl_tx_desc);
    dp_tx_flow_pool_member_clean(tx_desc_pool);
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_alloc_by_id(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut memctx: u64 = 0 as u64;
    let mut elem_size: u16 = 0 as u16;
    let mut dp_tx_ext_desc_pool: *mut dp_tx_ext_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_pool_s);
    let mut link_elem_size: u16 = 0 as u16;
    '__lbl_free_ext_desc: {
        memctx = (0 as u64);
        elem_size = (((136 as i32)) as u16);
        link_elem_size = (((56u64)) as u16);
        dp_tx_ext_desc_pool_alloc_mem(soc, ((pool_id) as i8));
        dp_tx_ext_desc_pool = dp_get_tx_ext_desc_pool(soc, pool_id);
        memctx = (*(dp_tx_ext_desc_pool)).memctx;
        dp_desc_multi_pages_mem_alloc(soc, (((3 as i32)) as u32), (((&raw mut (*(dp_tx_ext_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), ((elem_size) as u64), num_elem, memctx, ((0 as i32)) != 0);
        if (!((((*(dp_tx_ext_desc_pool)).desc_pages).num_pages) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"ext desc page alloc fail\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        dp_desc_multi_pages_mem_alloc(soc, (((4 as i32)) as u32), (((&raw mut (*(dp_tx_ext_desc_pool)).desc_link_pages)) as *mut qdf_mem_multi_page_t), ((link_elem_size) as u64), num_elem, (0 as u64), ((1 as i32)) != 0);
        if (!((((*(dp_tx_ext_desc_pool)).desc_link_pages).num_pages) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"ext link desc page alloc fail\0".as_ptr()) as *const u8));
            status = (((2 as i32)) as u32);
            break '__lbl_free_ext_desc;
        }
        return (0 as u32);
    } // label: free_ext_desc
    dp_desc_multi_pages_mem_free(soc, (((3 as i32)) as u32), (((&raw mut (*(dp_tx_ext_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), memctx, ((0 as i32)) != 0);
    return status;
    0 as u32
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_init_by_id(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut c_elem: *mut dp_tx_ext_desc_elem_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_elem_s);
    let mut p_elem: *mut dp_tx_ext_desc_elem_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_elem_s);
    let mut page_info: *mut qdf_mem_dma_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    let mut pages: *mut qdf_mem_multi_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
    let mut dp_tx_ext_desc_pool: *mut dp_tx_ext_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_pool_s);
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        dp_tx_ext_desc_pool = dp_get_tx_ext_desc_pool(soc, pool_id);
        (*(dp_tx_ext_desc_pool)).elem_size = (136 as i32);
        (*(dp_tx_ext_desc_pool)).link_elem_size = (((56u64)) as i32);
        (*(dp_tx_ext_desc_pool)).elem_count = ((num_elem) as u16);
        (*(dp_tx_ext_desc_pool)).freelist = (((*(((*(dp_tx_ext_desc_pool)).desc_link_pages).cacheable_pages))) as *mut dp_tx_ext_desc_elem_s);
        if (qdf_mem_multi_page_link((*(soc)).osdev, (((&raw mut (*(dp_tx_ext_desc_pool)).desc_link_pages)) as *mut qdf_mem_multi_page_t), (((*(dp_tx_ext_desc_pool)).link_elem_size) as u32), (((*(dp_tx_ext_desc_pool)).elem_count) as u32), (((1 as i32)) as u8))) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"ext link desc page linking fail\0".as_ptr()) as *const u8));
            status = (((5 as i32)) as u32);
            break '__lbl_fail;
        }
        pages = (((&raw mut (*(dp_tx_ext_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t);
        page_info = ((*(dp_tx_ext_desc_pool)).desc_pages).dma_pages;
        c_elem = (*(dp_tx_ext_desc_pool)).freelist;
        p_elem = c_elem;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(dp_tx_ext_desc_pool)).elem_count) as u32)))) { break '__kf_loop_1; }
                if (!(({ let __a: u32 = i; let __b: u32 = (((*(pages)).num_element_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                    if (!(!((*((*(pages)).dma_pages)).page_v_addr_start).is_null())) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"link over flow\0".as_ptr()) as *const u8));
                        status = (((5 as i32)) as u32);
                        break '__lbl_fail;
                    }
                    (*(c_elem)).vaddr = (((*(page_info)).page_v_addr_start) as *mut core::ffi::c_void);
                    (*(c_elem)).paddr = (*(page_info)).page_p_addr;
                    { let __old = page_info; let __nv = (__old).wrapping_offset(1); page_info = __nv; __old };
                } else {
                    (*(c_elem)).vaddr = ((((*(p_elem)).vaddr) as *mut u8).wrapping_offset(((*(dp_tx_ext_desc_pool)).elem_size) as isize) as *mut core::ffi::c_void);
                    (*(c_elem)).paddr = (((*(p_elem)).paddr).wrapping_add((((*(dp_tx_ext_desc_pool)).elem_size) as u64)));
                }
                p_elem = c_elem;
                c_elem = (*(c_elem)).next;
                if (!(!(c_elem).is_null())) {
                    break '__kf_loop_1;
                }
            }
        }
        (*(dp_tx_ext_desc_pool)).num_free = ((num_elem) as u16);
        qdf_spinlock_create((((&raw mut (*(dp_tx_ext_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_tx_ext_desc_pool_init_by_id\0".as_ptr()) as *const u8), (530 as i32));
        return (0 as u32);
    } // label: fail
    return status;
    0 as u32
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_free_by_id(mut soc: *mut dp_soc, mut pool_id: u8) {
    let mut dp_tx_ext_desc_pool: *mut dp_tx_ext_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_pool_s);
    let mut memctx: u64 = (0 as u64);
    dp_tx_ext_desc_pool = dp_get_tx_ext_desc_pool(soc, pool_id);
    memctx = (*(dp_tx_ext_desc_pool)).memctx;
    dp_desc_multi_pages_mem_free(soc, (((4 as i32)) as u32), (((&raw mut (*(dp_tx_ext_desc_pool)).desc_link_pages)) as *mut qdf_mem_multi_page_t), (0 as u64), ((1 as i32)) != 0);
    dp_desc_multi_pages_mem_free(soc, (((3 as i32)) as u32), (((&raw mut (*(dp_tx_ext_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), memctx, ((0 as i32)) != 0);
    dp_tx_ext_desc_pool_free_mem(soc, ((pool_id) as i8));
}

// source line 556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_deinit_by_id(mut soc: *mut dp_soc, mut pool_id: u8) {
    let mut dp_tx_ext_desc_pool: *mut dp_tx_ext_desc_pool_s = dp_get_tx_ext_desc_pool(soc, pool_id);
    qdf_spinlock_destroy((((&raw mut (*(dp_tx_ext_desc_pool)).lock)) as *mut qdf_spinlock));
}

// source line 649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_alloc(mut soc: *mut dp_soc, mut num_pool: u8, mut num_elem: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pool_id: u8 = 0 as u8;
    let mut count: u8 = 0 as u8;
    '__lbl_free_ext_desc_pool: {
        {
            pool_id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
                if !(((((pool_id) as i32)) < (((num_pool) as i32)))) { break '__kf_loop_1; }
                status = dp_tx_ext_desc_pool_alloc_by_id(soc, num_elem, pool_id);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate tx ext desc pool %d\0".as_ptr()) as *const u8), ((b"dp_tx_ext_desc_pool_alloc\0".as_ptr()) as *const u8), ((pool_id) as i32));
                    break '__lbl_free_ext_desc_pool;
                }
            }
        }
        return (0 as u32);
    } // label: free_ext_desc_pool
    {
        count = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((((count) as i32)) < (((pool_id) as i32)))) { break '__kf_loop_2; }
            dp_tx_ext_desc_pool_free_by_id(soc, count);
        }
    }
    return status;
    0 as u32
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_init(mut soc: *mut dp_soc, mut num_pool: u8, mut num_elem: u32) -> u32 {
    let mut pool_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        {
            pool_id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
                if !(((((pool_id) as i32)) < (((num_pool) as i32)))) { break '__kf_loop_1; }
                status = dp_tx_ext_desc_pool_init_by_id(soc, num_elem, pool_id);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to init ext desc pool %d\0".as_ptr()) as *const u8), ((b"dp_tx_ext_desc_pool_init\0".as_ptr()) as *const u8), ((pool_id) as i32));
                    break '__lbl_fail;
                }
            }
        }
        return (0 as u32);
    } // label: fail
    return status;
    0 as u32
}

// source line 691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_free(mut soc: *mut dp_soc, mut num_pool: u8) {
    let mut pool_id: u8 = 0 as u8;
    {
        pool_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((((pool_id) as i32)) < (((num_pool) as i32)))) { break '__kf_loop_1; }
            dp_tx_ext_desc_pool_free_by_id(soc, pool_id);
        }
    }
}

// source line 699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ext_desc_pool_deinit(mut soc: *mut dp_soc, mut num_pool: u8) {
    let mut pool_id: u8 = 0 as u8;
    {
        pool_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((((pool_id) as i32)) < (((num_pool) as i32)))) { break '__kf_loop_1; }
            dp_tx_ext_desc_pool_deinit_by_id(soc, pool_id);
        }
    }
}

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_alloc_by_id(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8) -> u32 {
    let mut tso_desc_pool: *mut dp_tx_tso_seg_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_tso_seg_pool_s);
    let mut desc_size: u32 = ((qdf_get_pwr2((((192u64)) as i32))) as u32);
    tso_desc_pool = (((((((&raw mut (*(soc)).tx_tso_desc)) as *mut dp_tx_tso_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_seg_pool_s);
    (*(tso_desc_pool)).num_free = (0 as u16);
    dp_desc_multi_pages_mem_alloc(soc, (((5 as i32)) as u32), (((&raw mut (*(tso_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), ((desc_size) as u64), num_elem, (0 as u64), ((1 as i32)) != 0);
    if (!((((*(tso_desc_pool)).desc_pages).num_pages) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi page alloc fail, tx desc\0".as_ptr()) as *const u8), ((b"dp_tx_tso_desc_pool_alloc_by_id\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_alloc(mut soc: *mut dp_soc, mut num_pool: u8, mut num_elem: u32) -> u32 {
    let mut pool_id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        {
            pool_id = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
                if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
                status = dp_tx_tso_desc_pool_alloc_by_id(soc, num_elem, ((pool_id) as u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate TSO desc pool %d\0".as_ptr()) as *const u8), ((b"dp_tx_tso_desc_pool_alloc\0".as_ptr()) as *const u8), pool_id);
                    break '__lbl_fail;
                }
            }
        }
        return (0 as u32);
    } // label: fail
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pool_id))) { break '__kf_loop_2; }
            dp_tx_tso_desc_pool_free_by_id(soc, ((i) as u8));
        }
    }
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_free_by_id(mut soc: *mut dp_soc, mut pool_id: u8) {
    let mut tso_desc_pool: *mut dp_tx_tso_seg_pool_s = (((((((&raw mut (*(soc)).tx_tso_desc)) as *mut dp_tx_tso_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_seg_pool_s);
    dp_desc_multi_pages_mem_free(soc, (((5 as i32)) as u32), (((&raw mut (*(tso_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), (0 as u64), ((1 as i32)) != 0);
}

// source line 764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_free(mut soc: *mut dp_soc, mut num_pool: u8) {
    let mut pool_id: u32 = 0 as u32;
    {
        pool_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
            dp_tx_tso_desc_pool_free_by_id(soc, ((pool_id) as u8));
        }
    }
}

// source line 772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_init_by_id(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8) -> u32 {
    let mut tso_desc_pool: *mut dp_tx_tso_seg_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_tso_seg_pool_s);
    let mut desc_size: u32 = ((qdf_get_pwr2((((192u64)) as i32))) as u32);
    tso_desc_pool = (((((((&raw mut (*(soc)).tx_tso_desc)) as *mut dp_tx_tso_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_seg_pool_s);
    if (qdf_mem_multi_page_link((*(soc)).osdev, (((&raw mut (*(tso_desc_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), desc_size, num_elem, (((1 as i32)) as u8))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"invalid tso desc allocation - overflow num link\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(tso_desc_pool)).freelist = (((*(((*(tso_desc_pool)).desc_pages).cacheable_pages))) as *mut qdf_tso_seg_elem_t);
    (*(tso_desc_pool)).num_free = ((num_elem) as u16);
    (*(tso_desc_pool)).pool_size = ((num_elem) as u16);
    qdf_spinlock_create((((&raw mut (*(tso_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_tx_tso_desc_pool_init_by_id\0".as_ptr()) as *const u8), (798 as i32));
    return (0 as u32);
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_init(mut soc: *mut dp_soc, mut num_pool: u8, mut num_elem: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pool_id: u32 = 0 as u32;
    {
        pool_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
            status = dp_tx_tso_desc_pool_init_by_id(soc, num_elem, ((pool_id) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to initialise TSO desc pool %d\0".as_ptr()) as *const u8), ((b"dp_tx_tso_desc_pool_init\0".as_ptr()) as *const u8), pool_id);
                return status;
            }
        }
    }
    return (0 as u32);
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_deinit_by_id(mut soc: *mut dp_soc, mut pool_id: u8) {
    let mut tso_desc_pool: *mut dp_tx_tso_seg_pool_s = (((((((&raw mut (*(soc)).tx_tso_desc)) as *mut dp_tx_tso_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_seg_pool_s);
    if ((*(tso_desc_pool)).pool_size) != 0 {
        qdf_spin_lock_bh((((&raw mut (*(tso_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_tx_tso_desc_pool_deinit_by_id\0".as_ptr()) as *const u8));
        (*(tso_desc_pool)).freelist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
        (*(tso_desc_pool)).num_free = (0 as u16);
        (*(tso_desc_pool)).pool_size = (0 as u16);
        qdf_spin_unlock_bh((((&raw mut (*(tso_desc_pool)).lock)) as *mut qdf_spinlock));
        qdf_spinlock_destroy((((&raw mut (*(tso_desc_pool)).lock)) as *mut qdf_spinlock));
    }
}

// source line 837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_desc_pool_deinit(mut soc: *mut dp_soc, mut num_pool: u8) {
    let mut pool_id: u32 = 0 as u32;
    {
        pool_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
            dp_tx_tso_desc_pool_deinit_by_id(soc, ((pool_id) as u8));
        }
    }
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_alloc_by_id(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8) -> u32 {
    let mut tso_num_seg_pool: *mut dp_tx_tso_num_seg_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_tso_num_seg_pool_s);
    let mut desc_size: u32 = ((qdf_get_pwr2((((16u64)) as i32))) as u32);
    tso_num_seg_pool = (((((((&raw mut (*(soc)).tx_tso_num_seg)) as *mut dp_tx_tso_num_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_num_seg_pool_s);
    (*(tso_num_seg_pool)).num_free = (0 as u16);
    dp_desc_multi_pages_mem_alloc(soc, (((6 as i32)) as u32), (((&raw mut (*(tso_num_seg_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), ((desc_size) as u64), num_elem, (0 as u64), ((1 as i32)) != 0);
    if (!((((*(tso_num_seg_pool)).desc_pages).num_pages) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi page alloc fail, tso_num_seg_pool\0".as_ptr()) as *const u8), ((b"dp_tx_tso_num_seg_pool_alloc_by_id\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_alloc(mut soc: *mut dp_soc, mut num_pool: u8, mut num_elem: u32) -> u32 {
    let mut pool_id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        {
            pool_id = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
                if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
                status = dp_tx_tso_num_seg_pool_alloc_by_id(soc, num_elem, ((pool_id) as u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate TSO num seg pool %d\0".as_ptr()) as *const u8), ((b"dp_tx_tso_num_seg_pool_alloc\0".as_ptr()) as *const u8), pool_id);
                    break '__lbl_fail;
                }
            }
        }
        return (0 as u32);
    } // label: fail
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pool_id))) { break '__kf_loop_2; }
            dp_tx_tso_num_seg_pool_free_by_id(soc, ((pool_id) as u8));
        }
    }
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_free_by_id(mut soc: *mut dp_soc, mut pool_id: u8) {
    let mut tso_num_seg_pool: *mut dp_tx_tso_num_seg_pool_s = (((((((&raw mut (*(soc)).tx_tso_num_seg)) as *mut dp_tx_tso_num_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_num_seg_pool_s);
    dp_desc_multi_pages_mem_free(soc, (((6 as i32)) as u32), (((&raw mut (*(tso_num_seg_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), (0 as u64), ((1 as i32)) != 0);
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_free(mut soc: *mut dp_soc, mut num_pool: u8) {
    let mut pool_id: u32 = 0 as u32;
    {
        pool_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
            dp_tx_tso_num_seg_pool_free_by_id(soc, ((pool_id) as u8));
        }
    }
}

// source line 912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_init_by_id(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8) -> u32 {
    let mut tso_num_seg_pool: *mut dp_tx_tso_num_seg_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_tso_num_seg_pool_s);
    let mut desc_size: u32 = ((qdf_get_pwr2((((16u64)) as i32))) as u32);
    tso_num_seg_pool = (((((((&raw mut (*(soc)).tx_tso_num_seg)) as *mut dp_tx_tso_num_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_num_seg_pool_s);
    if (qdf_mem_multi_page_link((*(soc)).osdev, (((&raw mut (*(tso_num_seg_pool)).desc_pages)) as *mut qdf_mem_multi_page_t), desc_size, num_elem, (((1 as i32)) as u8))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"invalid tso desc allocation - overflow num link\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(tso_num_seg_pool)).freelist = (((*(((*(tso_num_seg_pool)).desc_pages).cacheable_pages))) as *mut qdf_tso_num_seg_elem_t);
    (*(tso_num_seg_pool)).num_free = ((num_elem) as u16);
    (*(tso_num_seg_pool)).num_seg_pool_size = ((num_elem) as u16);
    qdf_spinlock_create((((&raw mut (*(tso_num_seg_pool)).lock)) as *mut qdf_spinlock), ((b"dp_tx_tso_num_seg_pool_init_by_id\0".as_ptr()) as *const u8), (935 as i32));
    return (0 as u32);
}

// source line 940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_init(mut soc: *mut dp_soc, mut num_pool: u8, mut num_elem: u32) -> u32 {
    let mut pool_id: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    {
        pool_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
            status = dp_tx_tso_num_seg_pool_init_by_id(soc, num_elem, ((pool_id) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to initialise TSO num seg pool %d\0".as_ptr()) as *const u8), ((b"dp_tx_tso_num_seg_pool_init\0".as_ptr()) as *const u8), pool_id);
                return status;
            }
        }
    }
    return (0 as u32);
}

// source line 958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_deinit_by_id(mut soc: *mut dp_soc, mut pool_id: u8) {
    let mut tso_num_seg_pool: *mut dp_tx_tso_num_seg_pool_s = (((((((&raw mut (*(soc)).tx_tso_num_seg)) as *mut dp_tx_tso_num_seg_pool_s)).wrapping_offset((pool_id) as isize))) as *mut dp_tx_tso_num_seg_pool_s);
    if ((*(tso_num_seg_pool)).num_seg_pool_size) != 0 {
        qdf_spin_lock_bh((((&raw mut (*(tso_num_seg_pool)).lock)) as *mut qdf_spinlock), ((b"dp_tx_tso_num_seg_pool_deinit_by_id\0".as_ptr()) as *const u8));
        (*(tso_num_seg_pool)).freelist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_num_seg_elem_t);
        (*(tso_num_seg_pool)).num_free = (0 as u16);
        (*(tso_num_seg_pool)).num_seg_pool_size = (0 as u16);
        qdf_spin_unlock_bh((((&raw mut (*(tso_num_seg_pool)).lock)) as *mut qdf_spinlock));
        qdf_spinlock_destroy((((&raw mut (*(tso_num_seg_pool)).lock)) as *mut qdf_spinlock));
    }
}

// source line 974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_tso_num_seg_pool_deinit(mut soc: *mut dp_soc, mut num_pool: u8) {
    let mut pool_id: u32 = 0 as u32;
    {
        pool_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((pool_id) < (((num_pool) as u32)))) { break '__kf_loop_1; }
            dp_tx_tso_num_seg_pool_deinit_by_id(soc, ((pool_id) as u8));
        }
    }
}

