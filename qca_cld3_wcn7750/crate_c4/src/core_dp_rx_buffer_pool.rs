// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_buffer_pool
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_buffer_pool.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffer_pool_refill(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut mac_id: u8) -> bool {
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    let mut bufpool: *mut rx_buff_pool = (((((((&raw mut (*(soc)).rx_buff_pool)) as *mut rx_buff_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_buff_pool);
    let mut next_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut first_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut refill_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut consumed: bool = ((0 as i32)) != 0;
    if (((!((*(bufpool)).is_initialized))) || ((!(!(pdev).is_null())))) {
        return consumed;
    }
    if (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable {
        return consumed;
    }
    first_nbuf = nbuf;
    '__kf_loop_1: while !(nbuf).is_null() {
        next_nbuf = qdf_nbuf_next(nbuf);
        if core::hint::likely(((qdf_nbuf_queue_head_qlen((((&raw mut (*(bufpool)).emerg_nbuf_q)) as *mut sk_buff_head))) >= ((((128 as i32)) as u32)))) {
            break '__kf_loop_1;
        }
        refill_nbuf = qdf_nbuf_alloc_fl((*(soc)).osdev, (((*(rx_desc_pool)).buf_size) as u64), (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32), (0 as i32), ((b"dp_rx_buffer_pool_refill\0".as_ptr()) as *const u8), (((64 as i32)) as u32));
        if (!(!(refill_nbuf).is_null())) {
            {
                if core::hint::likely(!(pdev).is_null()) {
                    { let __lp = ((&raw mut (((*(pdev)).stats).rx_buffer_pool).num_bufs_consumed)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            consumed = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        {
            if core::hint::likely(!(pdev).is_null()) {
                { let __lp = ((&raw mut (((*(pdev)).stats).rx_buffer_pool).num_bufs_alloc_success)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        qdf_nbuf_queue_head_enqueue_tail((((&raw mut (*(bufpool)).emerg_nbuf_q)) as *mut sk_buff_head), refill_nbuf);
        nbuf = next_nbuf;
    }
    nbuf = first_nbuf;
    if consumed {
        '__kf_loop_2: while !(nbuf).is_null() {
            next_nbuf = qdf_nbuf_next(nbuf);
            dp_rx_buffer_pool_nbuf_free(soc, nbuf, mac_id);
            nbuf = next_nbuf;
        }
    }
    return consumed;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffer_pool_nbuf_free(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut mac_id: u8) {
    let mut dp_pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut buff_pool: *mut rx_buff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_buff_pool);
    if (!((wlan_cfg_per_pdev_lmac_ring((*(soc)).wlan_cfg_ctx)) != 0)) {
        mac_id = (*(dp_pdev)).lmac_id;
    }
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    buff_pool = (((((((&raw mut (*(soc)).rx_buff_pool)) as *mut rx_buff_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_buff_pool);
    if ((core::hint::likely(((qdf_nbuf_queue_head_qlen((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head))) >= ((((128 as i32)) as u32))))) || ((!((*(buff_pool)).is_initialized)))) {
        qdf_nbuf_free(nbuf);
        return;
    }
    qdf_nbuf_reset(nbuf, (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32));
    qdf_nbuf_queue_head_enqueue_tail((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head), nbuf);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_refill_buff_pool_enqueue(mut soc: *mut dp_soc) {
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut buff_pool: *mut rx_refill_buff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_refill_buff_pool);
    let mut dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_refill: u16 = 0 as u16;
    let mut total_num_refill: u16 = 0 as u16;
    let mut total_count: u16 = (0 as u16);
    let mut head: u16 = 0 as u16;
    let mut tail: u16 = 0 as u16;
    if (!(!(soc).is_null())) {
        return;
    }
    dev = (*(soc)).osdev;
    buff_pool = (((&raw mut (*(soc)).rx_refill_buff_pool)) as *mut rx_refill_buff_pool);
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((0 as i32)) as isize))) as *mut rx_desc_pool);
    if (!((*(buff_pool)).is_initialized)) {
        return;
    }
    head = (*(buff_pool)).head;
    tail = (*(buff_pool)).tail;
    if ((((tail) as i32)) > (((head) as i32))) {
        total_num_refill = ((((((((tail) as i32)).wrapping_sub(((head) as i32)))).wrapping_sub((1 as i32)))) as u16);
    } else {
        total_num_refill = (((((((((((*(buff_pool)).max_bufq_len) as i32)).wrapping_sub(((head) as i32)))).wrapping_add(((tail) as i32)))).wrapping_sub((1 as i32)))) as u16);
    }
    '__kf_loop_1: while (total_num_refill) != 0 {
        if ((((total_num_refill) as i32)) > ((64 as i32))) {
            num_refill = (((64 as i32)) as u16);
        } else {
            num_refill = total_num_refill;
        }
        count = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_refill) as i32)))) { break '__kf_loop_2; }
                nbuf = qdf_nbuf_alloc_fl(dev, (((*(rx_desc_pool)).buf_size) as u64), (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32), (0 as i32), ((b"dp_rx_refill_buff_pool_enqueue\0".as_ptr()) as *const u8), (((160 as i32)) as u32));
                if core::hint::unlikely((!(!(nbuf).is_null()))) {
                    continue '__kf_loop_2;
                }
                ret = qdf_nbuf_map_nbytes_single(dev, nbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
                if core::hint::unlikely((((0 as u32)) != (ret))) {
                    qdf_nbuf_free(nbuf);
                    continue '__kf_loop_2;
                }
                (*((*(buff_pool)).buf_elem).wrapping_offset(({ let __old = head; let __nv = (__old).wrapping_add(1); head = __nv; __old }) as isize)) = nbuf;
                { let __old = head; let __nv = (__old & ((((((((*(buff_pool)).max_bufq_len) as i32)).wrapping_sub((1 as i32)))) as u16))); head = __nv; __nv };
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (count) != 0 {
            (*(buff_pool)).head = head;
            { let __old = total_num_refill; let __nv = __old.wrapping_sub(((count) as u16)); total_num_refill = __nv; __nv };
            { let __old = total_count; let __nv = __old.wrapping_add(((count) as u16)); total_count = __nv; __nv };
        }
    }
    {
        if core::hint::likely(!((*(buff_pool)).dp_pdev).is_null()) {
            { let __lp = ((&raw mut (((*((*(buff_pool)).dp_pdev)).stats).rx_refill_buff_pool).num_bufs_refilled)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((total_count) as u64)); *__lp = __nv; __nv };
        }
    }
}

// source line 196
#[inline(always)]
unsafe extern "C" fn dp_rx_refill_buff_pool_dequeue_nbuf(mut soc: *mut dp_soc) -> *mut sk_buff {
    let mut buff_pool: *mut rx_refill_buff_pool = (((&raw mut (*(soc)).rx_refill_buff_pool)) as *mut rx_refill_buff_pool);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut head: u16 = 0 as u16;
    let mut tail: u16 = 0 as u16;
    head = (*(buff_pool)).head;
    tail = (*(buff_pool)).tail;
    if ((((head) as i32)) == (((tail) as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    nbuf = (*((*(buff_pool)).buf_elem).wrapping_offset(({ let __old = tail; let __nv = (__old).wrapping_add(1); tail = __nv; __old }) as isize));
    { let __old = tail; let __nv = (__old & ((((((((*(buff_pool)).max_bufq_len) as i32)).wrapping_sub((1 as i32)))) as u16))); tail = __nv; __nv };
    (*(buff_pool)).tail = tail;
    return nbuf;
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffer_pool_nbuf_alloc(mut soc: *mut dp_soc, mut mac_id: u32, mut rx_desc_pool: *mut rx_desc_pool, mut num_available_buffers: u32) -> *mut sk_buff {
    let mut dp_pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
    let mut buff_pool: *mut rx_buff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_buff_pool);
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut nbuf: *mut sk_buff = dp_rx_refill_buff_pool_dequeue_nbuf(soc);
    if core::hint::likely(!(nbuf).is_null()) {
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).rx_refill_buff_pool).num_bufs_allocated)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        return nbuf;
    }
    if (!((wlan_cfg_per_pdev_lmac_ring((*(soc)).wlan_cfg_ctx)) != 0)) {
        mac_id = (((*(dp_pdev)).lmac_id) as u32);
    }
    buff_pool = (((((((&raw mut (*(soc)).rx_buff_pool)) as *mut rx_buff_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_buff_pool);
    dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
    nbuf = qdf_nbuf_alloc_fl((*(soc)).osdev, (((*(rx_desc_pool)).buf_size) as u64), (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32), (0 as i32), ((b"dp_rx_buffer_pool_nbuf_alloc\0".as_ptr()) as *const u8), (((241 as i32)) as u32));
    if (!((*(buff_pool)).is_initialized)) {
        return nbuf;
    }
    if core::hint::likely(!(nbuf).is_null()) {
        (*(buff_pool)).nbuf_fail_cnt = (0 as u32);
        return nbuf;
    }
    { let __lp = ((&raw mut (*(buff_pool)).nbuf_fail_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(buff_pool)).nbuf_fail_cnt) >= ((((5 as i32)) as u32)))) || (((num_available_buffers) < ({ let __a: u32 = (*(dp_rxdma_srng)).num_entries; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
        nbuf = qdf_nbuf_queue_head_dequeue((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head));
        if !(nbuf).is_null() {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).rx_buffer_pool).num_pool_bufs_replenish)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
    }
    return nbuf;
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffer_pool_nbuf_map(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut nbuf_frag_info_t: *mut dp_rx_nbuf_frag_info) -> u32 {
    let mut ret: u32 = (0 as u32);
    if (!((((*((((((&raw mut (*(((*(nbuf_frag_info_t)).virt_addr).nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr) != 0)) {
        ret = qdf_nbuf_map_nbytes_single((*(soc)).osdev, ((*(nbuf_frag_info_t)).virt_addr).nbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
    }
    return ret;
}

// source line 281
unsafe extern "C" fn dp_rx_refill_buff_pool_init(mut soc: *mut dp_soc, mut mac_id: u8) {
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buff_pool: *mut rx_refill_buff_pool = (((&raw mut (*(soc)).rx_refill_buff_pool)) as *mut rx_refill_buff_pool);
    let mut ret: u32 = 0 as u32;
    let mut head: u16 = (0 as u16);
    let mut i: i32 = 0 as i32;
    if (!(wlan_cfg_is_rx_refill_buffer_pool_enabled((*(soc)).wlan_cfg_ctx))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX refill buffer pool support is disabled\0".as_ptr()) as *const u8), ((b"dp_rx_refill_buff_pool_init\0".as_ptr()) as *const u8));
        (*(buff_pool)).is_initialized = ((0 as i32)) != 0;
        return;
    }
    (*(buff_pool)).max_bufq_len = ((wlan_cfg_get_rx_refill_buf_pool_size((*(soc)).wlan_cfg_ctx)) as u16);
    (*(buff_pool)).buf_elem = ((__qdf_mem_malloc((((((*(buff_pool)).max_bufq_len) as u64)).wrapping_mul((8u64))), ((b"dp_rx_refill_buff_pool_init\0".as_ptr()) as *const u8), (((300 as i32)) as u32))) as *mut *mut sk_buff);
    if (!(!((*(buff_pool)).buf_elem).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for RX refill buf element\0".as_ptr()) as *const u8), ((b"dp_rx_refill_buff_pool_init\0".as_ptr()) as *const u8));
        (*(buff_pool)).is_initialized = ((0 as i32)) != 0;
        return;
    }
    (*(buff_pool)).dp_pdev = dp_get_pdev_for_lmac_id(soc, (0 as u32));
    (*(buff_pool)).tail = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((((*(buff_pool)).max_bufq_len) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_1; }
            nbuf = qdf_nbuf_alloc_fl((*(soc)).osdev, (((*(rx_desc_pool)).buf_size) as u64), (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32), (0 as i32), ((b"dp_rx_refill_buff_pool_init\0".as_ptr()) as *const u8), (((313 as i32)) as u32));
            if (!(!(nbuf).is_null())) {
                continue '__kf_loop_1;
            }
            ret = qdf_nbuf_map_nbytes_single((*(soc)).osdev, nbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
            if core::hint::unlikely((((0 as u32)) != (ret))) {
                qdf_nbuf_free(nbuf);
                continue '__kf_loop_1;
            }
            (*((*(buff_pool)).buf_elem).wrapping_offset((head) as isize)) = nbuf;
            { let __old = head; let __nv = (__old).wrapping_add(1); head = __nv; __old };
        }
    }
    (*(buff_pool)).head = head;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RX refill buffer pool required allocation: %u actual allocation: %u\0".as_ptr()) as *const u8), ((b"dp_rx_refill_buff_pool_init\0".as_ptr()) as *const u8), (((*(buff_pool)).max_bufq_len) as i32), (((*(buff_pool)).head) as i32));
    (*(buff_pool)).is_initialized = ((1 as i32)) != 0;
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffer_pool_init(mut soc: *mut dp_soc, mut mac_id: u8) {
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    let mut buff_pool: *mut rx_buff_pool = (((((((&raw mut (*(soc)).rx_buff_pool)) as *mut rx_buff_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_buff_pool);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut i: i32 = 0 as i32;
    dp_rx_refill_buff_pool_init(soc, mac_id);
    if (!(wlan_cfg_is_rx_buffer_pool_enabled((*(soc)).wlan_cfg_ctx))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RX buffer pool support is disabled\0".as_ptr()) as *const u8), ((b"dp_rx_buffer_pool_init\0".as_ptr()) as *const u8));
        (*(buff_pool)).is_initialized = ((0 as i32)) != 0;
        return;
    }
    if (*(buff_pool)).is_initialized {
        return;
    }
    qdf_nbuf_queue_head_init((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
            nbuf = qdf_nbuf_alloc_fl((*(soc)).osdev, (((*(rx_desc_pool)).buf_size) as u64), (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32), (0 as i32), ((b"dp_rx_buffer_pool_init\0".as_ptr()) as *const u8), (((361 as i32)) as u32));
            if (!(!(nbuf).is_null())) {
                continue '__kf_loop_1;
            }
            qdf_nbuf_queue_head_enqueue_tail((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head), nbuf);
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RX buffer pool required allocation: %u actual allocation: %u\0".as_ptr()) as *const u8), ((b"dp_rx_buffer_pool_init\0".as_ptr()) as *const u8), (128 as i32), qdf_nbuf_queue_head_qlen((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head)));
    (*(buff_pool)).is_initialized = ((1 as i32)) != 0;
}

// source line 375
unsafe extern "C" fn dp_rx_refill_buff_pool_deinit(mut soc: *mut dp_soc, mut mac_id: u8) {
    let mut buff_pool: *mut rx_refill_buff_pool = (((&raw mut (*(soc)).rx_refill_buff_pool)) as *mut rx_refill_buff_pool);
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut count: u32 = (0 as u32);
    if (!((*(buff_pool)).is_initialized)) {
        return;
    }
    '__kf_loop_1: while !({ let __v: *mut sk_buff = dp_rx_refill_buff_pool_dequeue_nbuf(soc); nbuf = __v; __v }).is_null() {
        qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, nbuf, (0 as u32), (((*(rx_desc_pool)).buf_size) as i32));
        qdf_nbuf_free(nbuf);
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx refill buffers freed during deinit %u head: %u, tail: %u\0".as_ptr()) as *const u8), ((b"dp_rx_refill_buff_pool_deinit\0".as_ptr()) as *const u8), count, (((*(buff_pool)).head) as i32), (((*(buff_pool)).tail) as i32));
    __qdf_mem_free((((*(buff_pool)).buf_elem) as *mut core::ffi::c_void));
    (*(buff_pool)).is_initialized = ((0 as i32)) != 0;
}

// source line 400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffer_pool_deinit(mut soc: *mut dp_soc, mut mac_id: u8) {
    let mut buff_pool: *mut rx_buff_pool = (((((((&raw mut (*(soc)).rx_buff_pool)) as *mut rx_buff_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_buff_pool);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    dp_rx_refill_buff_pool_deinit(soc, mac_id);
    if (!((*(buff_pool)).is_initialized)) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: buffers in the RX buffer pool during deinit: %u\0".as_ptr()) as *const u8), ((b"dp_rx_buffer_pool_deinit\0".as_ptr()) as *const u8), qdf_nbuf_queue_head_qlen((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head)));
    '__kf_loop_1: while !({ let __v: *mut sk_buff = qdf_nbuf_queue_head_dequeue((((&raw mut (*(buff_pool)).emerg_nbuf_q)) as *mut sk_buff_head)); nbuf = __v; __v }).is_null() {
        qdf_nbuf_free(nbuf);
    }
    (*(buff_pool)).is_initialized = ((0 as i32)) != 0;
}

// source line 439
unsafe extern "C" fn dp_rx_get_base_pp(mut rx_pp: *mut dp_rx_page_pool) -> *mut dp_rx_pp_params {
    let mut pp_params: *mut dp_rx_pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset(((0 as i32)) as isize))) as *mut dp_rx_pp_params);
    if ((!((*(pp_params)).pp).is_null()) && ((!(qdf_page_pool_empty((*(pp_params)).pp))))) {
        return pp_params;
    }
    pp_params = (((&raw mut (*(rx_pp)).aux_pool)) as *mut dp_rx_pp_params);
    if ((!((*(pp_params)).pp).is_null()) && ((!(qdf_page_pool_empty((*(pp_params)).pp))))) {
        return pp_params;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
}

// source line 456
unsafe extern "C" fn dp_rx_page_pool_check_pages_availability(mut pp: *mut page_pool, mut pool_size: u32, mut page_size: u64) -> u32 {
    let mut pages_list: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut ret: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_out_put_page: {
        ret = (0 as u32);
        if (!(!(pp).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PP params passed\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_check_pages_availability\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        pages_list = ((__qdf_mem_malloc(((((pool_size) as u64)).wrapping_mul((8u64))), ((b"dp_rx_page_pool_check_pages_availability\0".as_ptr()) as *const u8), (((477 as i32)) as u32))) as *mut *mut page);
        if (!(!(pages_list).is_null())) {
            return (((2 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (pool_size))) { break '__kf_loop_1; }
                (*(pages_list).wrapping_offset((i) as isize)) = qdf_page_pool_alloc_frag(pp, (((&raw mut (offset))) as *mut u32), page_size);
                if (!(!((*(pages_list).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: page alloc failed for idx:%u\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_check_pages_availability\0".as_ptr()) as *const u8), i);
                    ret = (((16 as i32)) as u32);
                    break '__lbl_out_put_page;
                }
            }
        }
    } // label: out_put_page
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (pool_size))) { break '__kf_loop_2; }
            if (!(!((*(pages_list).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            qdf_page_pool_put_page(pp, (*(pages_list).wrapping_offset((i) as isize)), ((0 as i32)) != 0);
        }
    }
    __qdf_mem_free(((pages_list) as *mut core::ffi::c_void));
    return ret;
    0 as u32
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_page_pool_nbuf_alloc_and_map(mut soc: *mut dp_soc, mut nbuf_frag_info: *mut dp_rx_nbuf_frag_info, mut mac_id: u32) -> u32 {
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rx_pp: *mut dp_rx_page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_page_pool);
    let mut pp_params: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut offset: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_out_fail: {
        '__lbl_nbuf_alloc: {
            rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
            rx_pp = (((((((&raw mut (*(soc)).rx_pp)) as *mut dp_rx_page_pool)).wrapping_offset((mac_id) as isize))) as *mut dp_rx_page_pool);
            if (((!(wlan_cfg_get_dp_rx_buffer_recycle((*(soc)).wlan_cfg_ctx)))) || ((!((*(rx_pp)).page_pool_init)))) {
                { let __lp = ((&raw mut (*(rx_pp)).alloc_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return (((16 as i32)) as u32);
            }
            if (qdf_atomic_read((((&raw mut (*(rx_pp)).update_in_progress)) as *mut atomic_t))) != 0 {
                pp_params = dp_rx_get_base_pp(rx_pp);
                if (!(!(pp_params).is_null())) {
                    { let __lp = ((&raw mut (*(rx_pp)).alloc_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    return (((16 as i32)) as u32);
                }
                qdf_spin_lock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_nbuf_alloc_and_map\0".as_ptr()) as *const u8));
                break '__lbl_nbuf_alloc;
            }
            qdf_spin_lock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_nbuf_alloc_and_map\0".as_ptr()) as *const u8));
            pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset(((*(rx_pp)).active_pp_idx) as isize))) as *mut dp_rx_pp_params);
            if ((!((*(pp_params)).pp).is_null()) && ((!(qdf_page_pool_empty((*(pp_params)).pp))))) {
                break '__lbl_nbuf_alloc;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset((i) as isize))) as *mut dp_rx_pp_params);
                    if (((!(!((*(pp_params)).pp).is_null()))) || ((((qdf_page_pool_empty((*(pp_params)).pp)) as i32)) != 0)) {
                        continue '__kf_loop_1;
                    }
                    (*(rx_pp)).active_pp_idx = ((i) as u8);
                    break '__lbl_nbuf_alloc;
                }
            }
            pp_params = (((&raw mut (*(rx_pp)).aux_pool)) as *mut dp_rx_pp_params);
            if (((!(!((*(pp_params)).pp).is_null()))) || ((((qdf_page_pool_empty((*(pp_params)).pp)) as i32)) != 0)) {
                ret = (((16 as i32)) as u32);
                break '__lbl_out_fail;
            }
        } // label: nbuf_alloc
        nbuf = qdf_nbuf_page_pool_alloc_fl((*(soc)).osdev, (((*(rx_desc_pool)).buf_size) as u64), (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32), (*(pp_params)).pp, (((&raw mut (offset))) as *mut u32), ((b"dp_rx_page_pool_nbuf_alloc_and_map\0".as_ptr()) as *const u8), (((563 as i32)) as u32));
        if (!(!(nbuf).is_null())) {
            ret = (((16 as i32)) as u32);
            break '__lbl_out_fail;
        }
        page = qdf_virt_to_head_page((((*(nbuf)).data) as *mut core::ffi::c_void));
        (*(nbuf_frag_info)).paddr = { let __lp = ((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr)) as *mut u64; let __v: u64 = ((((qdf_page_pool_get_dma_addr(page)).wrapping_add(((offset) as u64)))).wrapping_add(((qdf_nbuf_headroom(nbuf)) as u64))); *__lp = __v; __v };
        ((*(nbuf_frag_info)).virt_addr).nbuf = nbuf;
        ret = qdf_nbuf_track_map_single((*(soc)).osdev, nbuf, (((2 as i32)) as u32));
        if (!((((0 as u32)) == (ret)))) {
            qdf_nbuf_free(nbuf);
            break '__lbl_out_fail;
        }
        dp_ipa_handle_rx_buf_smmu_mapping(soc, nbuf, (((*(rx_desc_pool)).buf_size) as u32), ((1 as i32)) != 0, ((b"dp_rx_page_pool_nbuf_alloc_and_map\0".as_ptr()) as *const u8), (((584 as i32)) as u32), (((3 as i32)) as u8));
        dp_audio_smmu_map(soc, nbuf, (((*(rx_desc_pool)).buf_size) as u64));
        qdf_spin_unlock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
        { let __lp = ((&raw mut (*(rx_pp)).alloc_success)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as u32);
    } // label: out_fail
    { let __lp = ((&raw mut (*(rx_pp)).alloc_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
    return ret;
    0 as u32
}

// source line 601
unsafe extern "C" fn dp_rx_pp_prealloc_get(mut soc: *mut dp_soc, mut pp_size: *mut u64, mut page_size: *mut u64, mut pool_size: u32) -> *mut page_pool {
    let mut pool_t: *mut dp_page_pool_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_page_pool_t);
    if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_get_page_pool).is_some())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    }
    pool_t = (((*(((*(soc)).cdp_soc).ol_ops)).dp_get_page_pool).unwrap_unchecked())((0 as u32), pool_size);
    if ((((((!(pool_t).is_null()) && (!((*(pool_t)).pp).is_null()))) && ((((*(pool_t)).pp_size) == ((*(pp_size))))))) && ((((*(pool_t)).page_size) == ((*(page_size)))))) {
        return (*(pool_t)).pp;
    }
    if ((((!(pool_t).is_null()) && (!((*(pool_t)).pp).is_null()))) && (((*(((*(soc)).cdp_soc).ol_ops)).dp_put_page_pool).is_some())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: return: pool size mismatch req_size %lu got_size %lu\0".as_ptr()) as *const u8), ((b"dp_rx_pp_prealloc_get\0".as_ptr()) as *const u8), (*(pp_size)), (*(pool_t)).pp_size);
        (((*(((*(soc)).cdp_soc).ol_ops)).dp_put_page_pool).unwrap_unchecked())((*(pool_t)).pp, (0 as u32));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
}

// source line 630
unsafe extern "C" fn dp_rx_pp_destroy(mut soc: *mut dp_soc, mut pp_params: *mut dp_rx_pp_params) {
    if ((((!((*(pp_params)).pp).is_null()) && (((((*(pp_params)).prealloc) as i32)) != 0))) && (((*(((*(soc)).cdp_soc).ol_ops)).dp_put_page_pool).is_some())) {
        (((*(((*(soc)).cdp_soc).ol_ops)).dp_put_page_pool).unwrap_unchecked())((*(pp_params)).pp, (0 as u32));
        (*(pp_params)).prealloc = (0 as u8);
        return;
    }
    qdf_page_pool_destroy((*(pp_params)).pp);
    return;
}

// source line 644
unsafe extern "C" fn dp_rx_page_pool_inactive_timer(mut arg: *mut core::ffi::c_void) {
    let mut rx_pp: *mut dp_rx_page_pool = ((arg) as *mut dp_rx_page_pool);
    let mut soc: *mut dp_soc = (*(rx_pp)).soc;
    let mut curr: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut next: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    if (!((*(rx_pp)).page_pool_init)) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_inactive_timer\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut dp_rx_pp_params = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; curr = __v; __v }; { let __v: *mut dp_rx_pp_params = { {
}
(((((((((*(curr)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut dp_rx_pp_params = next; curr = __v; __v }; { let __v: *mut dp_rx_pp_params = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!((*(curr)).pp).is_null())) {
                continue '__kf_loop_1;
            }
            if (!(qdf_page_pool_full_bh((*(curr)).pp))) {
                continue '__kf_loop_1;
            }
            dp_rx_pp_destroy(soc, curr);
            qdf_list_remove_node((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s), (((&raw mut (*(curr)).node)) as *mut list_head));
            __qdf_mem_free(((curr) as *mut core::ffi::c_void));
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
    if ((((((*(rx_pp)).page_pool_init) as i32)) != 0) && ((!(qdf_list_empty((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s)))))) {
        qdf_timer_mod((((&raw mut (*(rx_pp)).pool_inactivity_timer)) as *mut __qdf_timer_t), (10000 as i32));
    }
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_page_pool_deinit(mut soc: *mut dp_soc, mut pool_id: u32) {
    let mut rx_pp: *mut dp_rx_page_pool = (((((((&raw mut (*(soc)).rx_pp)) as *mut dp_rx_page_pool)).wrapping_offset((pool_id) as isize))) as *mut dp_rx_page_pool);
    let mut pp_params: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut curr: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut next: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut i: i32 = 0 as i32;
    if (!((*(rx_pp)).page_pool_init)) {
        return;
    }
    (*(rx_pp)).active_pp_idx = (0 as u8);
    (*(rx_pp)).page_pool_init = ((0 as i32)) != 0;
    qdf_timer_free((((&raw mut (*(rx_pp)).pool_inactivity_timer)) as *mut __qdf_timer_t));
    qdf_spin_lock((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_deinit\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset((i) as isize))) as *mut dp_rx_pp_params);
            if (!(!((*(pp_params)).pp).is_null())) {
                continue '__kf_loop_1;
            }
            (*(pp_params)).pool_size = (0 as u64);
            (*(pp_params)).pp_size = (0 as u64);
        }
    }
    ((*(rx_pp)).aux_pool).pool_size = (0 as u64);
    ((*(rx_pp)).aux_pool).pp_size = (0 as u64);
    {
        { { let __v: *mut dp_rx_pp_params = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; curr = __v; __v }; { let __v: *mut dp_rx_pp_params = { {
}
(((((((((*(curr)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; next = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut dp_rx_pp_params = next; curr = __v; __v }; { let __v: *mut dp_rx_pp_params = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(!((*(curr)).pp).is_null())) {
                continue '__kf_loop_2;
            }
            dp_rx_pp_destroy(soc, curr);
            qdf_list_remove_node((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s), (((&raw mut (*(curr)).node)) as *mut list_head));
            __qdf_mem_free(((curr) as *mut core::ffi::c_void));
        }
    }
    qdf_spin_unlock((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
}

// source line 713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_page_pool_init(mut soc: *mut dp_soc, mut pool_id: u32) -> u32 {
    let mut rx_pp: *mut dp_rx_page_pool = (((((((&raw mut (*(soc)).rx_pp)) as *mut dp_rx_page_pool)).wrapping_offset((pool_id) as isize))) as *mut dp_rx_page_pool);
    if (!(wlan_cfg_get_dp_rx_buffer_recycle((*(soc)).wlan_cfg_ctx))) {
        return (0 as u32);
    }
    qdf_atomic_init((((&raw mut (*(rx_pp)).update_in_progress)) as *mut atomic_t));
    (*(rx_pp)).active_pp_idx = (0 as u8);
    qdf_timer_init((((*(soc)).osdev) as *mut core::ffi::c_void), (((&raw mut (*(rx_pp)).pool_inactivity_timer)) as *mut __qdf_timer_t), Some(dp_rx_page_pool_inactive_timer), ((rx_pp) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    qdf_list_create((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s), (0 as u32));
    (*(rx_pp)).page_pool_init = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_page_pool_free(mut soc: *mut dp_soc, mut pool_id: u32) {
    let mut rx_pp: *mut dp_rx_page_pool = (((((((&raw mut (*(soc)).rx_pp)) as *mut dp_rx_page_pool)).wrapping_offset((pool_id) as isize))) as *mut dp_rx_page_pool);
    let mut pp_params: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut i: i32 = 0 as i32;
    if (!(wlan_cfg_get_dp_rx_buffer_recycle((*(soc)).wlan_cfg_ctx))) {
        return;
    }
    dp_rx_page_pool_deinit(soc, pool_id);
    qdf_spin_lock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_free\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset((i) as isize))) as *mut dp_rx_pp_params);
            if (!(!((*(pp_params)).pp).is_null())) {
                continue '__kf_loop_1;
            }
            dp_rx_pp_destroy(soc, pp_params);
            (*(pp_params)).pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
        }
    }
    if !(((*(rx_pp)).aux_pool).pp).is_null() {
        dp_rx_pp_destroy(soc, (((&raw mut (*(rx_pp)).aux_pool)) as *mut dp_rx_pp_params));
        ((*(rx_pp)).aux_pool).pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    }
    qdf_spin_unlock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
}

// source line 765
unsafe extern "C" fn __dp_rx_page_pool_create(mut soc: *mut dp_soc, mut pool_size: u32, mut buf_size: u64, mut page_size: *mut u64, mut pp_size: *mut u64, mut prealloc: *mut u8) -> *mut page_pool {
    let mut pp: *mut page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    let mut bufs_per_page: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                (*(prealloc)) = (0 as u8);
                (*(page_size)) = (32768 as u64);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc_page_pool
            1 => {
                bufs_per_page = { let __a: u64 = (*(page_size)); let __b: u64 = buf_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(pp_size)) = { let __a: u64 = ((pool_size) as u64); let __b: u64 = bufs_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if ({ let __a: u64 = ((pool_size) as u64); let __b: u64 = bufs_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                    (*(pp_size)) = (((*(pp_size))).wrapping_add((((1 as i32)) as u64)));
                }
                pp = dp_rx_pp_prealloc_get(soc, pp_size, page_size, pool_size);
                if !(pp).is_null() {
                    (*(prealloc)) = (((1 as i32)) as u8);
                    return pp;
                }
                pp = qdf_page_pool_create((*(soc)).osdev, (*(pp_size)), (*(page_size)), (((2 as i32)) as u32));
                if (!(!(pp).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create page pool\0".as_ptr()) as *const u8), ((b"__dp_rx_page_pool_create\0".as_ptr()) as *const u8));
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
                }
                status = dp_rx_page_pool_check_pages_availability(pp, (((*(pp_size))) as u32), (*(page_size)));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: page pool resources not available for page_size:%zu\0".as_ptr()) as *const u8), ((b"__dp_rx_page_pool_create\0".as_ptr()) as *const u8), (*(page_size)));
                    qdf_page_pool_destroy(pp);
                    pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
                    if (((*(page_size))) == ((32768 as u64))) {
                        (*(page_size)) = (16384 as u64);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        if (((((*(page_size))) == ((16384 as u64)))) && (true)) {
                            (*(page_size)) = (4096 as u64);
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                return pp;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool)
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_page_pool_alloc(mut soc: *mut dp_soc, mut pool_id: u32, mut pool_size: u32) -> u32 {
    let mut rx_pp: *mut dp_rx_page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_page_pool);
    let mut pp_params: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut req_rx_buffers: u64 = 0 as u64;
    let mut in_use_rx_buffers: u64 = 0 as u64;
    let mut page_size: u64 = 0 as u64;
    let mut pp: *mut page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    let mut buf_size: u64 = 0 as u64;
    let mut rem_size: u64 = 0 as u64;
    let mut pp_size: u64 = 0 as u64;
    let mut prealloc: u8 = 0 as u8;
    let mut pp_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_out_pp_fail: {
        rx_pp = (((((((&raw mut (*(soc)).rx_pp)) as *mut dp_rx_page_pool)).wrapping_offset((pool_id) as isize))) as *mut dp_rx_page_pool);
        req_rx_buffers = (0 as u64);
        in_use_rx_buffers = (0 as u64);
        prealloc = (0 as u8);
        if (!(wlan_cfg_get_dp_rx_buffer_recycle((*(soc)).wlan_cfg_ctx))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX buffer recycle disabled from INI\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_alloc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        dp_rx_get_num_buff_descs_info(((soc) as *mut cdp_soc_t), (((&raw mut (req_rx_buffers))) as *mut u64), (((&raw mut (in_use_rx_buffers))) as *mut u64), pool_id);
        if (!(((*(rx_pp)).base_pool_size) != 0)) {
            if (req_rx_buffers) != 0 {
                (*(rx_pp)).base_pool_size = req_rx_buffers;
                pool_size = ((req_rx_buffers) as u32);
            } else {
                (*(rx_pp)).base_pool_size = (((4096 as i32)) as u64);
            }
        }
        if ((((pool_size) as u64)) > ((*(rx_pp)).base_pool_size)) {
            pp_count = (({ let __a: u64 = ((pool_size) as u64); let __b: u64 = (*(rx_pp)).base_pool_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
            rem_size = { let __a: u64 = ((pool_size) as u64); let __b: u64 = (*(rx_pp)).base_pool_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            if (rem_size) != 0 {
                { let __old = pp_count; let __nv = (__old).wrapping_add(1); pp_count = __nv; __old };
            }
        } else {
            pp_count = (1 as i32);
            rem_size = ((pool_size) as u64);
        }
        if ((pp_count) > ((4 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate page pools, invalid pool count %d\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_alloc\0".as_ptr()) as *const u8), pp_count);
            return (((16 as i32)) as u32);
        }
        qdf_spinlock_create((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_alloc\0".as_ptr()) as *const u8), (871 as i32));
        (*(rx_pp)).page_pool_init = ((0 as i32)) != 0;
        (*(rx_pp)).soc = soc;
        buf_size = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u64);
        { let __old = buf_size; let __nv = __old.wrapping_add((320 as u64)); buf_size = __nv; __nv };
        buf_size = ((((buf_size).wrapping_add((63 as u64)))) & ((!((63 as u64)))));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (pp_count))) { break '__kf_loop_1; }
                pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset((i) as isize))) as *mut dp_rx_pp_params);
                pool_size = (((4096 as i32)) as u32);
                if ((((i) == (((pp_count).wrapping_sub((1 as i32)))))) && ((rem_size) != 0)) {
                    pool_size = ((rem_size) as u32);
                }
                pp = __dp_rx_page_pool_create(soc, pool_size, buf_size, (((&raw mut (page_size))) as *mut u64), (((&raw mut (pp_size))) as *mut u64), (((&raw mut (prealloc))) as *mut u8));
                if (!(!(pp).is_null())) {
                    break '__lbl_out_pp_fail;
                }
                (*(pp_params)).pp = pp;
                (*(pp_params)).pool_size = ((pool_size) as u64);
                (*(pp_params)).pp_size = pp_size;
                (*(pp_params)).prealloc = prealloc;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Page pool idx %d pool_size %d pp_size %zu\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_alloc\0".as_ptr()) as *const u8), i, pool_size, pp_size);
            }
        }
        ((*(rx_pp)).aux_pool).pool_size = (((2048 as i32)) as u64);
        prealloc = (0 as u8);
        ((*(rx_pp)).aux_pool).pp = __dp_rx_page_pool_create(soc, ((((*(rx_pp)).aux_pool).pool_size) as u32), buf_size, (((&raw mut (page_size))) as *mut u64), (((&raw mut (pp_size))) as *mut u64), (((&raw mut (prealloc))) as *mut u8));
        if (!(!(((*(rx_pp)).aux_pool).pp).is_null())) {
            break '__lbl_out_pp_fail;
        }
        ((*(rx_pp)).aux_pool).pp_size = pp_size;
        ((*(rx_pp)).aux_pool).prealloc = prealloc;
        (*(rx_pp)).curr_pool_size = ((pool_size) as u64);
        if (((0 as u32)) != (dp_rx_page_pool_init(soc, pool_id))) {
            break '__lbl_out_pp_fail;
        }
        return (0 as u32);
    } // label: out_pp_fail
    dp_rx_page_pool_free(soc, pool_id);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 928
unsafe extern "C" fn dp_rx_page_pool_reattach(mut rx_pp: *mut dp_rx_page_pool, mut pp_params: *mut dp_rx_pp_params, mut pool_size: u64) -> bool {
    let mut curr: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut next: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut attach: bool = ((0 as i32)) != 0;
    qdf_spin_lock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_reattach\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut dp_rx_pp_params = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; curr = __v; __v }; { let __v: *mut dp_rx_pp_params = { {
}
(((((((((*(curr)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut dp_rx_pp_params = next; curr = __v; __v }; { let __v: *mut dp_rx_pp_params = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_rx_pp_params) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!((*(curr)).pp).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*(curr)).pool_size) != (pool_size)) {
                continue '__kf_loop_1;
            }
            qdf_list_remove_node((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s), (((&raw mut (*(curr)).node)) as *mut list_head));
            qdf_mem_copy(((pp_params) as *mut core::ffi::c_void), ((curr) as *const core::ffi::c_void), (((48u64)) as u32));
            __qdf_mem_free(((curr) as *mut core::ffi::c_void));
            attach = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
    return attach;
}

// source line 954
unsafe extern "C" fn dp_rx_page_pool_upsize(mut soc: *mut dp_soc, mut rx_pp: *mut dp_rx_page_pool, mut new_size: u64) -> u32 {
    let mut pp_params: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut pp: *mut page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    let mut rem_size: u64 = 0 as u64;
    let mut pp_count: u64 = 0 as u64;
    let mut buf_size: u64 = 0 as u64;
    let mut pp_size: u64 = 0 as u64;
    let mut upscale_cnt: u16 = 0 as u16;
    let mut pool_size: u32 = 0 as u32;
    let mut prealloc: u8 = 0 as u8;
    let mut page_size: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    '__lbl_out_pp_fail: {
        upscale_cnt = (((1 as i32)) as u16);
        prealloc = (0 as u8);
        pp_count = { let __a: u64 = new_size; let __b: u64 = (*(rx_pp)).base_pool_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        rem_size = { let __a: u64 = new_size; let __b: u64 = (*(rx_pp)).base_pool_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if (rem_size) != 0 {
            { let __old = pp_count; let __nv = (__old).wrapping_add(1); pp_count = __nv; __old };
        }
        if ((pp_count) > ((((4 as i32)) as u64))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate page pools, invalid pool count %zu\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_upsize\0".as_ptr()) as *const u8), pp_count);
            return (((16 as i32)) as u32);
        }
        buf_size = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u64);
        { let __old = buf_size; let __nv = __old.wrapping_add((320 as u64)); buf_size = __nv; __nv };
        buf_size = ((((buf_size).wrapping_add((63 as u64)))) & ((!((63 as u64)))));
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (pp_count))) { break '__kf_loop_1; }
                pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset((i) as isize))) as *mut dp_rx_pp_params);
                if !((*(pp_params)).pp).is_null() {
                    continue '__kf_loop_1;
                }
                pool_size = (((*(rx_pp)).base_pool_size) as u32);
                if ((((((i) as u64)) == (((pp_count).wrapping_sub((((1 as i32)) as u64)))))) && ((rem_size) != 0)) {
                    pool_size = ((rem_size) as u32);
                }
                if dp_rx_page_pool_reattach(rx_pp, pp_params, ((pool_size) as u64)) {
                    { let __old = upscale_cnt; let __nv = (__old).wrapping_add(1); upscale_cnt = __nv; __old };
                    continue '__kf_loop_1;
                }
                pp = __dp_rx_page_pool_create(soc, pool_size, buf_size, (((&raw mut (page_size))) as *mut u64), (((&raw mut (pp_size))) as *mut u64), (((&raw mut (prealloc))) as *mut u8));
                if (!(!(pp).is_null())) {
                    break '__lbl_out_pp_fail;
                }
                (*(pp_params)).pp = pp;
                (*(pp_params)).pool_size = ((pool_size) as u64);
                (*(pp_params)).pp_size = pp_size;
                (*(pp_params)).prealloc = prealloc;
                { let __old = upscale_cnt; let __nv = (__old).wrapping_add(1); upscale_cnt = __nv; __old };
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Page pool idx %d pool_size %d pp_size %zu\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_upsize\0".as_ptr()) as *const u8), i, pool_size, pp_size);
            }
        }
        if ((((upscale_cnt) as u64)) != (pp_count)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to upscale RX buffers using page pool\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_upsize\0".as_ptr()) as *const u8));
            break '__lbl_out_pp_fail;
        }
        return (0 as u32);
    } // label: out_pp_fail
    '__kf_loop_2: while ((i) > ((1 as i32))) {
        pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv }) as isize))) as *mut dp_rx_pp_params);
        if (!(!((*(pp_params)).pp).is_null())) {
            continue '__kf_loop_2;
        }
        dp_rx_pp_destroy(soc, pp_params);
        (*(pp_params)).pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    }
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_page_pool_resize(mut soc: *mut dp_soc, mut pool_id: u32, mut new_size: u64) -> u32 {
    let mut rx_pp: *mut dp_rx_page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_page_pool);
    let mut pp_params: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut inactive_pp: *mut dp_rx_pp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pp_params);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_resize_done: {
        rx_pp = (((((((&raw mut (*(soc)).rx_pp)) as *mut dp_rx_page_pool)).wrapping_offset((pool_id) as isize))) as *mut dp_rx_page_pool);
        status = (0 as u32);
        if (!(wlan_cfg_get_dp_rx_buffer_recycle((*(soc)).wlan_cfg_ctx))) {
            return (((16 as i32)) as u32);
        }
        if (((*(rx_pp)).curr_pool_size) == (new_size)) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: No change in pool size, continue with existing pools\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_resize\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if (((!(((*(rx_pp)).curr_pool_size) != 0))) || ((!((new_size) != 0)))) {
            return (((16 as i32)) as u32);
        }
        qdf_atomic_set((((&raw mut (*(rx_pp)).update_in_progress)) as *mut atomic_t), (1 as i32));
        if ((new_size) > ((*(rx_pp)).curr_pool_size)) {
            status = dp_rx_page_pool_upsize(soc, rx_pp, new_size);
            break '__lbl_resize_done;
        }
        qdf_spin_lock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock), ((b"dp_rx_page_pool_resize\0".as_ptr()) as *const u8));
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                pp_params = (((((((&raw mut (*(rx_pp)).main_pool)) as *mut dp_rx_pp_params)).wrapping_offset((i) as isize))) as *mut dp_rx_pp_params);
                if (!(!((*(pp_params)).pp).is_null())) {
                    continue '__kf_loop_1;
                }
                if qdf_page_pool_full_bh((*(pp_params)).pp) {
                    dp_rx_pp_destroy(soc, pp_params);
                    qdf_mem_set(((pp_params) as *mut core::ffi::c_void), (((48u64)) as u32), (0 as u32));
                    continue '__kf_loop_1;
                }
                inactive_pp = ((__qdf_mem_malloc((48u64), ((b"dp_rx_page_pool_resize\0".as_ptr()) as *const u8), (((1088 as i32)) as u32))) as *mut dp_rx_pp_params);
                if (!(!(inactive_pp).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Failed to alloc inactive pp node for %pK\0".as_ptr()) as *const u8), ((b"dp_rx_page_pool_resize\0".as_ptr()) as *const u8), pp_params);
                    dp_rx_pp_destroy(soc, pp_params);
                    qdf_mem_set(((pp_params) as *mut core::ffi::c_void), (((48u64)) as u32), (0 as u32));
                    continue '__kf_loop_1;
                }
                qdf_mem_copy(((inactive_pp) as *mut core::ffi::c_void), ((pp_params) as *const core::ffi::c_void), (((48u64)) as u32));
                qdf_mem_set(((pp_params) as *mut core::ffi::c_void), (((48u64)) as u32), (0 as u32));
                qdf_list_insert_back((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s), (((&raw mut (*(inactive_pp)).node)) as *mut list_head));
            }
        }
        if (!(qdf_list_empty((((&raw mut (*(rx_pp)).inactive_list)) as *mut qdf_list_s)))) {
            qdf_timer_mod((((&raw mut (*(rx_pp)).pool_inactivity_timer)) as *mut __qdf_timer_t), (10000 as i32));
        }
        (*(rx_pp)).active_pp_idx = (0 as u8);
        qdf_spin_unlock_bh((((&raw mut (*(rx_pp)).pp_lock)) as *mut qdf_spinlock));
    } // label: resize_done
    if (((0 as u32)) == (status)) {
        (*(rx_pp)).curr_pool_size = new_size;
    }
    qdf_atomic_set((((&raw mut (*(rx_pp)).update_in_progress)) as *mut atomic_t), (0 as i32));
    return status;
    0 as u32
}

