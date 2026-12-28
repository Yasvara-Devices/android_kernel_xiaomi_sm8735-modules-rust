// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.c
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
    pub static hal_2_dp_pkt_type_map: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init[4] = (((4 as i32)) as u32);
__init[5] = (((6 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init[7] = (((6 as i32)) as u32);
__init[8] = (((6 as i32)) as u32);
__init } };
}
use __globals::hal_2_dp_pkt_type_map;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___dp_rx_buffers_replenish: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __dp_rx_buffers_replenish ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_pdev_rx_buffers_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_pdev_rx_buffers_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_enable_mon_dest_frag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_enable_mon_dest_frag ; .previous");

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_dump_info_and_assert(mut soc: *mut dp_soc, mut hal_ring: *mut hal_ring_handle, mut ring_desc: *mut hal_ring_desc, mut rx_desc: *mut dp_rx_desc) {
    let mut hal_soc: *mut core::ffi::c_void = (((*(soc)).hal_soc) as *mut core::ffi::c_void);
    hal_srng_dump_ring_desc(((hal_soc) as *mut hal_soc_handle), hal_ring, ring_desc);
    dp_rx_desc_dump(rx_desc);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_sanity(mut soc: *mut dp_soc, mut hal_soc: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle, mut ring_desc: *mut hal_ring_desc, mut rx_desc: *mut dp_rx_desc) -> u32 {
    let mut return_buffer_manager: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_fail: {
        if core::hint::unlikely((!(!(rx_desc).is_null()))) {
            break '__lbl_fail;
        }
        return_buffer_manager = hal_rx_ret_buf_manager_get(hal_soc, ring_desc);
        if core::hint::unlikely((!(((((((return_buffer_manager) as u32)) == ((((*(soc)).wbm_sw0_bm_id).wrapping_add((((1 as i32)) as u32)))))) || (((((return_buffer_manager) as u32)) == ((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))))))))) {
            break '__lbl_fail;
        }
        return (0 as u32);
    } // label: fail
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_cookie)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sanity failed for ring Desc:\0".as_ptr()) as *const u8), ((b"dp_rx_desc_sanity\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    hal_srng_dump_ring_desc(hal_soc, hal_ring_hdl, ring_desc);
    return (((29 as i32)) as u32);
    0 as u32
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_srng_get_num_pending(mut hal_soc: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle, mut num_entries: u32, mut near_full: *mut bool) -> u32 {
    let mut num_pending: u32 = (0 as u32);
    num_pending = hal_srng_dst_num_valid_locked(hal_soc, hal_ring_hdl, (1 as i32));
    if (((num_entries) != 0) && (((num_pending) >= (((num_entries) >> (((1 as i32)) as u32)))))) {
        (*(near_full)) = ((1 as i32)) != 0;
    } else {
        (*(near_full)) = ((0 as i32)) != 0;
    }
    return num_pending;
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_nbuf_sanity_check(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut rx_desc: *mut dp_rx_desc) -> u32 {
    let mut hbi: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    hal_rx_reo_buf_paddr_get((*(soc)).hal_soc, ring_desc, (((&raw mut (hbi))) as *mut hal_buf_info));
    if dp_rx_desc_paddr_sanity_check(rx_desc, (*((((&raw mut (hbi))) as *mut hal_buf_info))).paddr) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mark_first_packet_after_wow_wakeup(mut pdev: *mut dp_pdev, mut rx_tlv: *mut u8, mut nbuf: *mut sk_buff) {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    if (!(((*(pdev)).is_first_wakeup_packet) != 0)) {
        return;
    }
    soc = (*(pdev)).soc;
    if (hal_get_first_wow_wakeup_packet((*(soc)).hal_soc, rx_tlv)) != 0 {
        qdf_nbuf_mark_wakeup_frame(nbuf);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: First packet after WOW Wakeup rcvd\0".as_ptr()) as *const u8), ((b"dp_rx_mark_first_packet_after_wow_wakeup\0".as_ptr()) as *const u8));
    }
}

// source line 267
#[inline(always)]
unsafe extern "C" fn dp_pdev_frag_alloc_and_map(mut dp_soc: *mut dp_soc, mut nbuf_frag_info_t: *mut dp_rx_nbuf_frag_info, mut dp_pdev: *mut dp_pdev, mut rx_desc_pool: *mut rx_desc_pool) -> u32 {
    return (0 as u32);
}

// source line 316
#[inline(always)]
unsafe extern "C" fn dp_rx_refill_ring_record_entry(mut soc: *mut dp_soc, mut ring_num: u8, mut hal_ring_hdl: *mut hal_ring_handle, mut num_req: u32, mut num_refill: u32) {
}

// source line 336
#[inline(always)]
unsafe extern "C" fn dp_pdev_nbuf_alloc_and_map_replenish(mut dp_soc: *mut dp_soc, mut mac_id: u32, mut num_entries_avail: u32, mut nbuf_frag_info_t: *mut dp_rx_nbuf_frag_info, mut dp_pdev: *mut dp_pdev, mut rx_desc_pool: *mut rx_desc_pool) -> u32 {
    let mut ret: u32 = (((16 as i32)) as u32);
    ret = dp_rx_page_pool_nbuf_alloc_and_map(dp_soc, nbuf_frag_info_t, mac_id);
    if (((0 as u32)) == (ret)) {
        return ret;
    }
    ((*(nbuf_frag_info_t)).virt_addr).nbuf = dp_rx_buffer_pool_nbuf_alloc(dp_soc, mac_id, rx_desc_pool, num_entries_avail);
    if (!(!(((*(nbuf_frag_info_t)).virt_addr).nbuf).is_null())) {
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).nbuf_alloc_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf alloc failed %d\0".as_ptr()) as *const u8), ((b"dp_pdev_nbuf_alloc_and_map_replenish\0".as_ptr()) as *const u8), (((*(dp_pdev)).stats).replenish).nbuf_alloc_fail);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    ret = dp_rx_buffer_pool_nbuf_map(dp_soc, rx_desc_pool, nbuf_frag_info_t);
    if core::hint::unlikely((((0 as u32)) != (ret))) {
        dp_rx_buffer_pool_nbuf_free(dp_soc, ((*(nbuf_frag_info_t)).virt_addr).nbuf, ((mac_id) as u8));
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).map_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf map failed %d\0".as_ptr()) as *const u8), ((b"dp_pdev_nbuf_alloc_and_map_replenish\0".as_ptr()) as *const u8), (((*(dp_pdev)).stats).replenish).map_err);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((5 as i32)) as u32);
    }
    (*(nbuf_frag_info_t)).paddr = qdf_nbuf_get_frag_paddr(((*(nbuf_frag_info_t)).virt_addr).nbuf, (0 as u32));
    dp_ipa_handle_rx_buf_smmu_mapping(dp_soc, ((*(nbuf_frag_info_t)).virt_addr).nbuf, (((*(rx_desc_pool)).buf_size) as u32), ((1 as i32)) != 0, ((b"dp_pdev_nbuf_alloc_and_map_replenish\0".as_ptr()) as *const u8), (((380 as i32)) as u32), (((3 as i32)) as u8));
    dp_audio_smmu_map(dp_soc, ((*(nbuf_frag_info_t)).virt_addr).nbuf, (((*(rx_desc_pool)).buf_size) as u64));
    ret = ((dp_check_paddr(dp_soc, (((&raw mut ((*(nbuf_frag_info_t)).virt_addr).nbuf)) as *mut *mut sk_buff), (((&raw mut (*(nbuf_frag_info_t)).paddr)) as *mut u64), rx_desc_pool)) as u32);
    if ((ret) == ((((16 as i32)) as u32))) {
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).x86_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return (((20 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dp_rx_buffers_replenish(mut dp_soc: *mut dp_soc, mut mac_id: u32, mut dp_rxdma_srng: *mut dp_srng, mut rx_desc_pool: *mut rx_desc_pool, mut num_req_buffers: u32, mut desc_list: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t, mut req_only: bool, mut force_replenish: bool, mut func_name: *const u8) -> u32 {
    let mut num_alloc_desc: u32 = 0 as u32;
    let mut num_desc_to_free: u16 = 0 as u16;
    let mut dp_pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut num_entries_avail: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut extra_buffers: u32 = 0 as u32;
    let mut sync_hw_ptr: i32 = 0 as i32;
    let mut nbuf_frag_info: dp_rx_nbuf_frag_info = core::mem::zeroed::<dp_rx_nbuf_frag_info>();
    let mut rxdma_ring_entry: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut next: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut ret: u32 = 0 as u32;
    let mut rxdma_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut desc_list_append: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail_append: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut temp_list: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_free_descs: {
        num_desc_to_free = (0 as u16);
        dp_pdev = dp_get_pdev_for_lmac_id(dp_soc, mac_id);
        sync_hw_ptr = (1 as i32);
        nbuf_frag_info = { let mut __init: dp_rx_nbuf_frag_info = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
        desc_list_append = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
        tail_append = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
        temp_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
        rxdma_srng = (((*(dp_rxdma_srng)).hal_srng) as *mut core::ffi::c_void);
        if core::hint::unlikely((!(!(dp_pdev).is_null()))) {
            qdf_trace_msg((((126 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), ((b"__dp_rx_buffers_replenish\0".as_ptr()) as *const u8), dp_soc, mac_id);
            return (((16 as i32)) as u32);
        }
        if core::hint::unlikely((!(!(rxdma_srng).is_null()))) {
            __qdf_trace_noop((((126 as i32)) as u32), ((b"%pK: rxdma srng not initialized\0".as_ptr()) as *const u8), dp_soc);
            {
                if core::hint::likely(!(dp_pdev).is_null()) {
                    { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).rxdma_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_req_buffers); *__lp = __nv; __nv };
                }
            }
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((69 as i32)) as u32), ((b"%pK: requested %d buffers for replenish\0".as_ptr()) as *const u8), dp_soc, num_req_buffers);
        if dp_rx_buffers_is_skip_replenish(dp_soc, rx_desc_pool, desc_list, tail, (((&raw mut (num_req_buffers))) as *mut u32), mac_id) {
            return (0 as u32);
        }
        hal_srng_access_start((*(dp_soc)).hal_soc, ((rxdma_srng) as *mut hal_ring_handle));
        num_entries_avail = hal_srng_src_num_avail((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle), sync_hw_ptr);
        __qdf_trace_noop((((69 as i32)) as u32), ((b"%pK: no of available entries in rxdma ring: %d\0".as_ptr()) as *const u8), dp_soc, num_entries_avail);
        if (((((!(req_only))) && ((!(!((*(desc_list))).is_null()))))) && ((((((force_replenish) as i32)) != 0) || (((num_entries_avail) > ({ let __a: u32 = (((*(dp_rxdma_srng)).num_entries).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))))) {
            num_req_buffers = num_entries_avail;
            {
                if core::hint::likely(!(dp_pdev).is_null()) {
                    { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).low_thresh_intrs)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        } else {
            if ((num_entries_avail) < (num_req_buffers)) {
                num_desc_to_free = ((((num_req_buffers).wrapping_sub(num_entries_avail))) as u16);
                num_req_buffers = num_entries_avail;
            } else {
                if ((((!((*(desc_list))).is_null()) && ((((((*(dp_rxdma_srng)).num_entries).wrapping_sub(num_entries_avail))) < ((((64 as i32)) as u32)))))) && ((((dp_rx_buffers_is_critical_threshold(rx_desc_pool)) as i32)) != 0)) {
                    extra_buffers = (if ((((num_req_buffers).wrapping_add((((64 as i32)) as u32)))) > (num_entries_avail)) { ((num_entries_avail).wrapping_sub(num_req_buffers)) } else { (((64 as i32)) as u32) });
                    num_alloc_desc = ((dp_rx_get_free_desc_list(dp_soc, mac_id, rx_desc_pool, ((extra_buffers) as u16), (((&raw mut (desc_list_append))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail_append))) as *mut *mut dp_rx_desc_list_elem_t))) as u32);
                    if (num_alloc_desc) != 0 {
                        temp_list = (*(desc_list));
                        (*(desc_list)) = desc_list_append;
                        (*(tail_append)).next = temp_list;
                        { let __old = num_req_buffers; let __nv = __old.wrapping_add(num_alloc_desc); num_req_buffers = __nv; __nv };
                        {
                            if core::hint::likely(!(dp_pdev).is_null()) {
                                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).free_list)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((num_alloc_desc) as i32)); *__lp = __nv; __nv };
                            }
                        }
                    } else {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK:  no free rx_descs in freelist\0".as_ptr()) as *const u8), ((b"__dp_rx_buffers_replenish\0".as_ptr()) as *const u8), dp_soc);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    }
                }
            }
        }
        if core::hint::unlikely((!((num_req_buffers) != 0))) {
            num_desc_to_free = ((num_req_buffers) as u16);
            hal_srng_access_end((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle));
            break '__lbl_free_descs;
        }
        if (!(!((*(desc_list))).is_null())) {
            num_alloc_desc = ((dp_rx_get_free_desc_list(dp_soc, mac_id, rx_desc_pool, ((num_req_buffers) as u16), desc_list, tail)) as u32);
            if (!((num_alloc_desc) != 0)) {
                qdf_trace_msg((((126 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: no free rx_descs in freelist\0".as_ptr()) as *const u8), ((b"__dp_rx_buffers_replenish\0".as_ptr()) as *const u8), dp_soc);
                {
                    if core::hint::likely(!(dp_pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(dp_pdev)).stats).err).desc_alloc_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_req_buffers); *__lp = __nv; __nv };
                    }
                }
                hal_srng_access_end((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle));
                return (((2 as i32)) as u32);
            }
            __qdf_trace_noop((((69 as i32)) as u32), ((b"%pK: %d rx desc allocated\0".as_ptr()) as *const u8), dp_soc, num_alloc_desc);
            num_req_buffers = num_alloc_desc;
        }
        count = (0 as u32);
        dp_rx_buf_smmu_mapping_lock(dp_soc);
        '__kf_loop_1: while ((count) < (num_req_buffers)) {
            if __dp_assert_always_internal((!((dp_rx_desc::__bf_get_in_use((((&raw mut (*((*(desc_list)))).rx_desc)) as *const dp_rx_desc))) != 0))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                (*(desc_list)) = (*((*(desc_list)))).next;
                continue '__kf_loop_1;
            }
            if core::hint::unlikely((*(rx_desc_pool)).rx_mon_dest_frag_enable) {
                ret = dp_pdev_frag_alloc_and_map(dp_soc, (((&raw mut (nbuf_frag_info))) as *mut dp_rx_nbuf_frag_info), dp_pdev, rx_desc_pool);
            } else {
                ret = dp_pdev_nbuf_alloc_and_map_replenish(dp_soc, mac_id, num_entries_avail, (((&raw mut (nbuf_frag_info))) as *mut dp_rx_nbuf_frag_info), dp_pdev, rx_desc_pool);
            }
            if core::hint::unlikely((((0 as u32)) != (ret))) {
                if core::hint::unlikely(((ret) == ((((5 as i32)) as u32)))) {
                    continue '__kf_loop_1;
                }
                break '__kf_loop_1;
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            rxdma_ring_entry = hal_srng_src_get_next((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle));
            {
                if core::hint::unlikely((!(!(rxdma_ring_entry).is_null()))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rxdma_ring_entry\0".as_ptr()) as *mut u8), ((b"__dp_rx_buffers_replenish\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx.c\0".as_ptr()) as *mut u8), (1107 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            next = (*((*(desc_list)))).next;
            if core::hint::unlikely((*(rx_desc_pool)).rx_mon_dest_frag_enable) {
                dp_rx_desc_frag_prep((((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), (((&raw mut (nbuf_frag_info))) as *mut dp_rx_nbuf_frag_info));
            } else {
                dp_rx_desc_prep((((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), (((&raw mut (nbuf_frag_info))) as *mut dp_rx_nbuf_frag_info));
            }
            dp_rx_desc::__bf_set_in_use((((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), (((1 as i32)) as u8));
            dp_rx_desc::__bf_set_in_err_state((((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), (0 as u8));
            dp_rx_desc_update_dbg_info((((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), func_name, (0 as u8));
            __qdf_trace_noop((((69 as i32)) as u32), ((b"rx_netbuf=%pK, paddr=0x%llx, cookie=%d\0".as_ptr()) as *const u8), ((nbuf_frag_info).virt_addr).nbuf, (nbuf_frag_info).paddr, ((*((*(desc_list)))).rx_desc).cookie);
            if core::hint::likely((!((*(rx_desc_pool)).rx_mon_dest_frag_enable))) {
                if core::hint::unlikely((!((((nbuf_frag_info).paddr) == (((*((((((&raw mut (*(((*((*(desc_list)))).rx_desc).nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr))))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"nbuf_frag_info.paddr == (((struct qdf_nbuf_cb *)(((*desc_list)->rx_desc.nbuf)->cb))->paddr.dma_addr)\0".as_ptr()) as *mut u8), ((b"__dp_rx_buffers_replenish\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx.c\0".as_ptr()) as *mut u8), (1130 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            hal_rxdma_buff_addr_info_set((*(dp_soc)).hal_soc, rxdma_ring_entry, (nbuf_frag_info).paddr, ((*((*(desc_list)))).rx_desc).cookie, (*(rx_desc_pool)).owner);
            (*(desc_list)) = next;
        }
        dp_rx_buf_smmu_mapping_unlock(dp_soc);
        dp_rx_refill_ring_record_entry(dp_soc, (*(dp_pdev)).lmac_id, ((rxdma_srng) as *mut hal_ring_handle), num_req_buffers, count);
        hal_srng_access_end((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle));
        dp_rx_schedule_refill_thread(dp_soc);
        __qdf_trace_noop((((69 as i32)) as u32), ((b"replenished buffers %d, rx desc added back to free list %u\0".as_ptr()) as *const u8), count, ((num_desc_to_free) as i32));
        {
            {
                if core::hint::likely(!(dp_pdev).is_null()) {
                    { let __lp = ((&raw mut ((((*(dp_pdev)).stats).replenish).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((count) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(dp_pdev).is_null()) {
                    { let __lp = ((&raw mut ((((*(dp_pdev)).stats).replenish).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((0 as u64)); *__lp = __nv; __nv };
                }
            }
        }
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).free_list)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((((num_req_buffers).wrapping_sub(count))) as i32)); *__lp = __nv; __nv };
            }
        }
        dp_rx_desc_dec_in_use_count(rx_desc_pool, num_req_buffers, count);
    } // label: free_descs
    {
        if core::hint::likely(!(dp_pdev).is_null()) {
            { let __lp = ((&raw mut ((*(dp_pdev)).stats).buf_freelist)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((num_desc_to_free) as u32)); *__lp = __nv; __nv };
        }
    }
    if !((*(desc_list))).is_null() {
        dp_rx_add_desc_list_to_free_list(dp_soc, desc_list, tail, ((mac_id) as u16), rx_desc_pool);
    }
    return (0 as u32);
    0 as u32
}

// source line 1220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_deliver_raw(mut vdev: *mut dp_vdev, mut nbuf_list: *mut sk_buff, mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8, mut rx_pkt_tlvs: *mut u8) {
    let mut deliver_list_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut deliver_list_tail: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                deliver_list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                deliver_list_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                nbuf = nbuf_list;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(nbuf).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                next = qdf_nbuf_next(nbuf);
                if (((*(vdev)).opmode) == ((((7 as i32)) as u32))) {
                    if !(next).is_null() {
                        qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                    }
                    dp_rx_deliver_raw_passthru((*((*(vdev)).pdev)).soc, vdev, txrx_peer, nbuf, rx_pkt_tlvs);
                    if !(next).is_null() {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    return;
                }
                {
                    if (!(!(deliver_list_head).is_null())) {
                        deliver_list_head = nbuf;
                        __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(deliver_list_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                    } else {
                        qdf_nbuf_set_next(deliver_list_tail, nbuf);
                        { let __bp = (((&raw mut ((*((((((&raw mut (*(deliver_list_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
                    }
                    deliver_list_tail = nbuf;
                    qdf_nbuf_set_next(deliver_list_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                }
                {
                    if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                        { let __lp = ((&raw mut ((*((*(vdev)).pdev)).stats).rx_raw_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                {
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).raw).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).raw).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_nbuf
            2 => {
                nbuf = next;
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                (((*(vdev)).osif_rsim_rx_decap).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), (((&raw mut (deliver_list_head))) as *mut *mut sk_buff), (((&raw mut (deliver_list_tail))) as *mut *mut sk_buff));
                (((*(vdev)).osif_rx).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), deliver_list_head);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_da_learn(mut soc: *mut dp_soc, mut rx_tlv_hdr: *mut u8, mut ta_peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff) {
}

// source line 1285
unsafe extern "C" fn dp_classify_critical_pkts(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) {
    if ((*(vdev)).tx_classify_critical_pkt_cb).is_some() {
        (((*(vdev)).tx_classify_critical_pkt_cb).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), nbuf);
    }
}

// source line 1312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_intrabss_mcbc_fwd(mut soc: *mut dp_soc, mut ta_peer: *mut dp_txrx_peer, mut rx_tlv_hdr: *mut u8, mut nbuf: *mut sk_buff, mut tid_stats: *mut cdp_tid_rx_stats, mut link_id: u8) -> bool {
    let mut len: u16 = 0 as u16;
    let mut nbuf_copy: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    if dp_rx_intrabss_eapol_drop_check(soc, ta_peer, rx_tlv_hdr, nbuf) {
        return ((1 as i32)) != 0;
    }
    if (!(dp_rx_check_ndi_mdns_fwding(ta_peer, nbuf, link_id))) {
        return ((0 as i32)) != 0;
    }
    if (dp_txrx_peer::__bf_get_isolation(((ta_peer) as *const dp_txrx_peer))) != 0 {
        return ((0 as i32)) != 0;
    }
    if dp_rx_intrabss_wds_ext_ap_bridge_check(ta_peer, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer), ((1 as i32)) != 0) {
        return ((0 as i32)) != 0;
    }
    nbuf_copy = qdf_nbuf_copy(nbuf);
    if (!(!(nbuf_copy).is_null())) {
        return ((0 as i32)) != 0;
    }
    len = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
    qdf_mem_set((((((&raw mut (*(nbuf_copy)).cb)) as *mut u8)) as *mut core::ffi::c_void), (((48u64)) as u32), (0 as u32));
    dp_classify_critical_pkts(soc, (*(ta_peer)).vdev, nbuf_copy);
    if ((((*(soc)).arch_ops).dp_rx_intrabss_mcast_handler).unwrap_unchecked())(soc, ta_peer, nbuf_copy, tid_stats, link_id) {
        return ((0 as i32)) != 0;
    }
    eh = ((qdf_nbuf_data(nbuf_copy)) as *mut qdf_ether_header_t);
    if (((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) {
        sk_buff::__bf_set_pkt_type(((nbuf_copy) as *mut sk_buff), (((1 as i32)) as u8));
    }
    if (((!((*(soc)).is_tx_pause))) && ((!(!(dp_tx_send(((soc) as *mut cdp_soc_t), (*((*(ta_peer)).vdev)).vdev_id, nbuf_copy)).is_null())))) {
        {
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(tid_stats)).intrabss_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        {
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
        { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        dp_rx_nbuf_free(nbuf_copy);
    }
    return ((0 as i32)) != 0;
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_intrabss_ucast_fwd(mut soc: *mut dp_soc, mut ta_peer: *mut dp_txrx_peer, mut tx_vdev_id: u8, mut rx_tlv_hdr: *mut u8, mut nbuf: *mut sk_buff, mut tid_stats: *mut cdp_tid_rx_stats, mut link_id: u8) -> bool {
    let mut paddr: u64 = ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr;
    let mut len: u16 = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
    if core::hint::unlikely((qdf_nbuf_is_frag(nbuf)) != 0) {
        if ((qdf_nbuf_linearize(nbuf)) == (((12 as i32)).wrapping_neg())) {
            return ((0 as i32)) != 0;
        }
        nbuf = qdf_nbuf_unshare(nbuf);
        if (!(!(nbuf).is_null())) {
            {
                {
                    {
                        if core::hint::likely(!(ta_peer).is_null()) {
                            { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(ta_peer).is_null()) {
                            { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return ((0 as i32)) != 0;
        }
    }
    qdf_mem_set((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut core::ffi::c_void), (((48u64)) as u32), (0 as u32));
    if qdf_is_pp_nbuf(nbuf) {
        ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr = paddr;
    }
    dp_classify_critical_pkts(soc, (*(ta_peer)).vdev, nbuf);
    if (((!((*(soc)).is_tx_pause))) && ((!(!(dp_tx_send(((soc) as *mut cdp_soc_t), tx_vdev_id, nbuf)).is_null())))) {
        {
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
    } else {
        {
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(ta_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
        { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fill_mesh_stats(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut peer: *mut dp_txrx_peer) {
}

// source line 1603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_filter_mesh_packets(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 1737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_process_invalid_peer(mut soc: *mut dp_soc, mut mpdu: *mut sk_buff, mut mac_id: u8) -> u8 {
    let mut curr_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_pkt_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nbuf_len: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut l3_hdr_pad: u32 = 0 as u32;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    '__lbl_free: {
        '__lbl_out: {
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
            peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            rx_tlv_hdr = qdf_nbuf_data(mpdu);
            rx_pkt_hdr = hal_rx_pkt_hdr_get((*(soc)).hal_soc, rx_tlv_hdr);
            wh = ((rx_pkt_hdr) as *mut ieee80211_frame);
            nbuf_len = ((qdf_nbuf_len(mpdu)) as u32);
            if ((((nbuf_len) as u64)) < ((24u64))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((126 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: Invalid nbuf length: %u\0".as_ptr()) as *const u8), ((b"dp_rx_process_invalid_peer\0".as_ptr()) as *const u8), soc, nbuf_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                break '__lbl_free;
            }
            pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
            if (!(!(pdev).is_null())) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((126 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: PDEV not found\0".as_ptr()) as *const u8), ((b"dp_rx_process_invalid_peer\0".as_ptr()) as *const u8), soc);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                break '__lbl_free;
            }
            qdf_spin_lock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_rx_process_invalid_peer\0".as_ptr()) as *const u8));
            {
                vdev = (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first;
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(vdev)).vdev_list_elem).tqe_next; vdev = __v; __v }; }
                    if !(!(vdev).is_null()) { break '__kf_loop_1; }
                    if (((((*(vdev)).opmode) != ((((7 as i32)) as u32)))) && (((qdf_mem_cmp((((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))))) {
                        qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
                        break '__lbl_out;
                    } else {
                        if (((*(vdev)).opmode) == ((((7 as i32)) as u32))) {
                            qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
                            l3_hdr_pad = hal_rx_msdu_end_l3_hdr_padding_get((*(soc)).hal_soc, rx_tlv_hdr);
                            dp_rx_skip_tlvs(soc, mpdu, l3_hdr_pad);
                            if (dp_rx_deliver_raw_passthru(soc, vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer), mpdu, rx_tlv_hdr)) != 0 {
                                break '__lbl_free;
                            } else {
                                return (0 as u8);
                            }
                        }
                    }
                }
            }
            qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
            if (!(!(vdev).is_null())) {
                { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((126 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: VDEV not found\0".as_ptr()) as *const u8), ((b"dp_rx_process_invalid_peer\0".as_ptr()) as *const u8), soc);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                break '__lbl_free;
            }
        } // label: out
        if (!((((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((12 as i32)))) == ((8 as i32))))) {
            { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: only for data frames\0".as_ptr()) as *const u8), ((b"dp_rx_process_invalid_peer\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
            break '__lbl_free;
        }
        if (((*(vdev)).opmode) == ((((1 as i32)) as u32))) {
            peer = dp_peer_find_hash_find(soc, (((&raw mut (*(wh)).i_addr2)) as *mut u8), (0 as i32), (*(vdev)).vdev_id, (((4 as i32)) as u32));
            if !(peer).is_null() {
                dp_peer_unref_delete(peer, (((4 as i32)) as u32));
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).decrypt_err_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid peer frame with correct SA/RA is freed\0".as_ptr()) as *const u8), ((b"dp_rx_process_invalid_peer\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                break '__lbl_free;
            }
        }
        if ((*(((*(soc)).cdp_soc).ol_ops)).rx_invalid_peer).is_some() {
            (((*(((*(soc)).cdp_soc).ol_ops)).rx_invalid_peer).unwrap_unchecked())((*(vdev)).vdev_id, ((wh) as *mut core::ffi::c_void));
        }
    } // label: free
    curr_nbuf = mpdu;
    '__kf_loop_2: while !(curr_nbuf).is_null() {
        next_nbuf = qdf_nbuf_next(curr_nbuf);
        dp_rx_nbuf_free(curr_nbuf);
        curr_nbuf = next_nbuf;
    }
    pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
    if !(pdev).is_null() {
        (*(pdev)).invalid_peer_head_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        (*(pdev)).invalid_peer_tail_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return (0 as u8);
    0 as u8
}

// source line 1838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_process_invalid_peer_wrapper(mut soc: *mut dp_soc, mut mpdu: *mut sk_buff, mut mpdu_done: bool, mut mac_id: u8) {
    dp_rx_process_invalid_peer(soc, mpdu, mac_id);
}

// source line 1858
unsafe extern "C" fn dp_rx_print_offload_info(mut soc: *mut dp_soc, mut msdu: *mut sk_buff, mut ofl_info: *mut hal_offload_info) {
    __qdf_trace_noop((((69 as i32)) as u32), ((b"----------------------RX DESC LRO/GRO----------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"lro_eligible 0x%x\0".as_ptr()) as *const u8), ((__anon_rec_32cab81bb447::__bf_get_lro_eligible((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"pure_ack 0x%x\0".as_ptr()) as *const u8), ((__anon_rec_32cab81bb447::__bf_get_tcp_pure_ack((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"chksum 0x%x\0".as_ptr()) as *const u8), ((__anon_rec_32cab81bb447::__bf_get_tcp_udp_chksum((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"TCP seq num 0x%x\0".as_ptr()) as *const u8), (*(ofl_info)).tcp_seq_num);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"TCP ack num 0x%x\0".as_ptr()) as *const u8), (*(ofl_info)).tcp_ack_num);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"TCP window 0x%x\0".as_ptr()) as *const u8), ((__anon_rec_32cab81bb447::__bf_get_tcp_win((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"TCP protocol 0x%x\0".as_ptr()) as *const u8), ((__anon_rec_32cab81bb447::__bf_get_tcp_proto((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"TCP offset 0x%x\0".as_ptr()) as *const u8), ((__anon_rec_32cab81bb447::__bf_get_tcp_offset((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"toeplitz 0x%x\0".as_ptr()) as *const u8), (((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).flow_id);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"---------------------------------------------------------\0".as_ptr()) as *const u8));
}

// source line 1876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fill_gro_info(mut soc: *mut dp_soc, mut rx_tlv: *mut u8, mut msdu: *mut sk_buff, mut rx_ol_pkt_cnt: *mut u32) {
    let mut offload_info: hal_offload_info = core::mem::zeroed::<hal_offload_info>();
    if (!(wlan_cfg_is_gro_enabled((*(soc)).wlan_cfg_ctx))) {
        return;
    }
    if (hal_rx_tlv_get_offload_info((*(soc)).hal_soc, rx_tlv, (((&raw mut (offload_info))) as *mut hal_offload_info))) != 0 {
        return;
    }
    (*(rx_ol_pkt_cnt)) = (((*(rx_ol_pkt_cnt))).wrapping_add((((1 as i32)) as u32)));
    __anon_rec_32cab81bb447::__bf_set_lro_eligible((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((offload_info).lro_eligible) as u32));
    __anon_rec_32cab81bb447::__bf_set_tcp_pure_ack((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((offload_info).tcp_pure_ack) as u32));
    __anon_rec_32cab81bb447::__bf_set_tcp_udp_chksum((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), ((hal_rx_tlv_get_tcp_chksum((*(soc)).hal_soc, rx_tlv)) as u32));
    __anon_rec_32cab81bb447::__bf_set_tcp_win((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((offload_info).tcp_win) as u32));
    __anon_rec_32cab81bb447::__bf_set_tcp_proto((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((offload_info).tcp_proto) as u32));
    __anon_rec_32cab81bb447::__bf_set_ipv6_proto((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((offload_info).ipv6_proto) as u32));
    __anon_rec_32cab81bb447::__bf_set_tcp_offset((((&raw mut ((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((offload_info).tcp_offset) as u32));
    (((*((((((&raw mut (*(msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).flow_id = (offload_info).flow_id;
    dp_rx_print_offload_info(soc, msdu, (((&raw mut (offload_info))) as *mut hal_offload_info));
}

// source line 1914
#[inline(always)]
unsafe extern "C" fn dp_rx_adjust_nbuf_len(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut mpdu_len: *mut u16, mut l3_pad_len: u32) -> bool {
    let mut last_nbuf: bool = false;
    let mut pkt_hdr_size: u32 = 0 as u32;
    let mut buf_size: u16 = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u16);
    pkt_hdr_size = (((((*(soc)).rx_pkt_tlv_size) as u32)).wrapping_add(l3_pad_len));
    if (((((((*(mpdu_len))) as u32)).wrapping_add(pkt_hdr_size))) > (((buf_size) as u32))) {
        qdf_nbuf_set_pktlen(nbuf, ((buf_size) as u32));
        last_nbuf = ((0 as i32)) != 0;
        { let __lp = (mpdu_len) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((((((buf_size) as u32)).wrapping_sub(pkt_hdr_size))) as u16)); *__lp = __nv; __nv };
    } else {
        qdf_nbuf_set_pktlen(nbuf, (((((*(mpdu_len))) as u32)).wrapping_add(pkt_hdr_size)));
        last_nbuf = ((1 as i32)) != 0;
        (*(mpdu_len)) = (0 as u16);
    }
    return last_nbuf;
}

// source line 1948
#[inline(always)]
unsafe extern "C" fn dp_get_l3_hdr_pad_len(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) -> u32 {
    let mut l3_hdr_pad: u32 = (0 as u32);
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut msdu_metadata: hal_rx_msdu_metadata = core::mem::zeroed::<hal_rx_msdu_metadata>();
    '__kf_loop_1: while !(nbuf).is_null() {
        if (!((qdf_nbuf_is_rx_chfrag_cont(nbuf)) != 0)) {
            rx_tlv_hdr = qdf_nbuf_data(nbuf);
            hal_rx_msdu_metadata_get((*(soc)).hal_soc, rx_tlv_hdr, (((&raw mut (msdu_metadata))) as *mut hal_rx_msdu_metadata));
            l3_hdr_pad = hal_rx_msdu_metadata::__bf_get_l3_hdr_pad((((&raw mut (msdu_metadata))) as *const hal_rx_msdu_metadata));
            break '__kf_loop_1;
        }
        nbuf = (*(nbuf)).next;
    }
    return l3_hdr_pad;
}

// source line 1971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_sg_create(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut skip_tlvs: bool) -> *mut sk_buff {
    let mut parent: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut frag_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut frag_tail: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut frag_list_len: u16 = (0 as u16);
    let mut mpdu_len: u16 = 0 as u16;
    let mut last_nbuf: bool = false;
    let mut l3_hdr_pad_offset: u32 = (0 as u32);
    let mut parent_tlvs: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) != 0)) {
        frag_tail = nbuf;
        '__kf_loop_1: while ((!(frag_tail).is_null()) && ((qdf_nbuf_is_rx_chfrag_cont(frag_tail)) != 0)) {
            frag_tail = (*(frag_tail)).next;
        }
        if !(frag_tail).is_null() {
            (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = (((((((*((((((&raw mut (*(frag_tail)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
        }
    }
    mpdu_len = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
    if (((qdf_nbuf_is_rx_chfrag_start(nbuf)) != 0) && ((qdf_nbuf_is_rx_chfrag_end(nbuf)) != 0)) {
        qdf_nbuf_set_pktlen(nbuf, ((((((mpdu_len) as i32)).wrapping_add((((*(soc)).rx_pkt_tlv_size) as i32)))) as u32));
        qdf_nbuf_pull_head(nbuf, (((*(soc)).rx_pkt_tlv_size) as u64));
        return nbuf;
    }
    l3_hdr_pad_offset = dp_get_l3_hdr_pad_len(soc, nbuf);
    parent = nbuf;
    frag_list = (*(nbuf)).next;
    nbuf = (*(nbuf)).next;
    if (!(skip_tlvs)) {
        parent_tlvs = qdf_nbuf_data(parent);
        hal_rx_msdu_end_l3_hdr_padding_set((*(soc)).hal_soc, parent_tlvs, l3_hdr_pad_offset);
    }
    qdf_nbuf_set_rx_chfrag_start(parent, (((1 as i32)) as u8));
    last_nbuf = dp_rx_adjust_nbuf_len(soc, parent, (((&raw mut (mpdu_len))) as *mut u16), l3_hdr_pad_offset);
    if last_nbuf {
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).msdu_continuation_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        if skip_tlvs {
            qdf_nbuf_pull_head(parent, (((((((*(soc)).rx_pkt_tlv_size) as u32)).wrapping_add(l3_hdr_pad_offset))) as u64));
        }
        return parent;
    }
    '__kf_loop_2: loop {
        '__kf_dw_2: {
            last_nbuf = dp_rx_adjust_nbuf_len(soc, nbuf, (((&raw mut (mpdu_len))) as *mut u16), (0 as u32));
            qdf_nbuf_pull_head(nbuf, (((*(soc)).rx_pkt_tlv_size) as u64));
            { let __old = frag_list_len; let __nv = __old.wrapping_add(((qdf_nbuf_len(nbuf)) as u16)); frag_list_len = __nv; __nv };
            if last_nbuf {
                next = (*(nbuf)).next;
                (*(nbuf)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                break '__kf_loop_2;
            } else {
                if (qdf_nbuf_is_rx_chfrag_end(nbuf)) != 0 {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid packet length\0".as_ptr()) as *const u8), ((b"dp_rx_sg_create\0".as_ptr()) as *const u8));
                    {
                        {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_rx_sg_create\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx.c\0".as_ptr()) as *mut u8), (2077 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                }
            }
            nbuf = (*(nbuf)).next;
        }
        if !((!(last_nbuf))) { break '__kf_loop_2; }
    }
    qdf_nbuf_set_rx_chfrag_start(nbuf, (0 as u8));
    qdf_nbuf_append_ext_list(parent, frag_list, ((frag_list_len) as u64));
    (*(parent)).next = next;
    if skip_tlvs {
        qdf_nbuf_pull_head(parent, (((((((*(soc)).rx_pkt_tlv_size) as u32)).wrapping_add(l3_hdr_pad_offset))) as u64));
    }
    return parent;
}

// source line 2110
#[inline(always)]
unsafe extern "C" fn dp_rx_get_last_msdu_tlv(mut soc: *mut dp_soc, mut parent: *mut sk_buff, mut first_tlv: *mut u8) -> *mut u8 {
    let mut last: *mut sk_buff = qdf_nbuf_get_ext_list(parent);
    '__kf_loop_1: while !(qdf_nbuf_next(last)).is_null() {
        last = qdf_nbuf_next(last);
    }
    return (qdf_nbuf_data(last)).wrapping_offset((((((*(soc)).rx_pkt_tlv_size) as i32)) as isize).wrapping_neg());
}

// source line 2127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_is_sg_supported() -> bool {
    return ((0 as i32)) != 0;
}

// source line 2146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_compute_delay(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) {
    let mut ring_id: u8 = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
    let mut current_ts: i64 = qdf_ktime_to_ms(qdf_ktime_get());
    let mut to_stack: u32 = ((qdf_nbuf_get_timedelta_ms(nbuf)) as u32);
    let mut tid: u8 = qdf_nbuf_get_tid_val(nbuf);
    let mut interframe_delay: u32 = ((((((current_ts) as u64)).wrapping_sub((*(vdev)).prev_rx_deliver_tstamp))) as u32);
    let mut rstats: *mut cdp_tid_rx_stats = (((((((((((&raw mut (((*((*(vdev)).pdev)).stats).tid_stats).tid_rx_stats)) as *mut [cdp_tid_rx_stats; 9])).wrapping_offset((ring_id) as isize))) as *mut cdp_tid_rx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_rx_stats);
    dp_update_delay_stats((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats), rstats, to_stack, tid, (((3 as i32)) as u8), ring_id, ((0 as i32)) != 0);
    dp_update_delay_stats((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats), rstats, interframe_delay, tid, (((4 as i32)) as u8), ring_id, ((0 as i32)) != 0);
    (*(vdev)).prev_rx_deliver_tstamp = ((current_ts) as u64);
}

// source line 2178
#[inline(always)]
unsafe extern "C" fn dp_rx_drop_nbuf_list(mut pdev: *mut dp_pdev, mut buf_list: *mut sk_buff) -> i32 {
    let mut stats: *mut cdp_tid_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_rx_stats);
    let mut tid: u8 = (0 as u8);
    let mut ring_id: u8 = (0 as u8);
    let mut num_dropped: i32 = (0 as i32);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    buf = buf_list;
    '__kf_loop_1: while !(buf).is_null() {
        ring_id = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
        next_buf = qdf_nbuf_queue_next(buf);
        tid = qdf_nbuf_get_tid_val(buf);
        if core::hint::likely(!(pdev).is_null()) {
            stats = (((((((((((&raw mut (((*(pdev)).stats).tid_stats).tid_rx_stats)) as *mut [cdp_tid_rx_stats; 9])).wrapping_offset((ring_id) as isize))) as *mut cdp_tid_rx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_rx_stats);
            { let __lp = ((((((&raw mut (*(stats)).fail_cnt)) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(stats)).delivered_to_stack)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        dp_rx_nbuf_free(buf);
        buf = next_buf;
        { let __old = num_dropped; let __nv = (__old).wrapping_add(1); num_dropped = __nv; __old };
    }
    return num_dropped;
}

// source line 2261
#[inline(always)]
unsafe extern "C" fn dp_set_nbuf_band(mut peer: *mut dp_peer, mut nbuf: *mut sk_buff) {
    let mut link_id: u8 = (0 as u8);
    link_id = dp_rx_get_stats_arr_idx_from_link_id(nbuf, (*(peer)).txrx_peer);
    dp_rx_set_nbuf_band(nbuf, (*(peer)).txrx_peer, link_id);
}

// source line 2275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_flush_rx_cached(mut peer: *mut dp_peer, mut drop: bool) {
    let mut bufqi: *mut dp_peer_cached_bufq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_cached_bufq);
    let mut cache_buf: *mut dp_rx_cached_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_cached_buf);
    let mut data_rx: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>::None);
    let mut num_buff_elem: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) {
        return;
    }
    if (!(!((*(peer)).txrx_peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txrx_peer NULL!! peer mac_addr(%pM)\0".as_ptr()) as *const u8), ((b"dp_rx_flush_rx_cached\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        return;
    }
    if ((qdf_atomic_inc_return((((&raw mut (*((*(peer)).txrx_peer)).flush_in_progress)) as *mut atomic_t))) > ((1 as i32))) {
        qdf_atomic_dec((((&raw mut (*((*(peer)).txrx_peer)).flush_in_progress)) as *mut atomic_t));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(peer)).peer_info_lock)) as *mut qdf_spinlock), ((b"dp_rx_flush_rx_cached\0".as_ptr()) as *const u8));
    if (((((*(peer)).state) >= ((((2 as i32)) as u32)))) && (((*((*(peer)).vdev)).osif_rx).is_some())) {
        data_rx = (*((*(peer)).vdev)).osif_rx;
    } else {
        drop = ((1 as i32)) != 0;
    }
    qdf_spin_unlock_bh((((&raw mut (*(peer)).peer_info_lock)) as *mut qdf_spinlock));
    bufqi = (((&raw mut (*((*(peer)).txrx_peer)).bufq_info)) as *mut dp_peer_cached_bufq);
    qdf_spin_lock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock), ((b"dp_rx_flush_rx_cached\0".as_ptr()) as *const u8));
    qdf_list_remove_front((((&raw mut (*(bufqi)).cached_bufq)) as *mut qdf_list_s), (((((&raw mut (cache_buf))) as *mut *mut dp_rx_cached_buf)) as *mut *mut list_head));
    '__kf_loop_1: while !(cache_buf).is_null() {
        num_buff_elem = ((__anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*((*(cache_buf)).buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32);
        { let __lp = ((&raw mut (*(bufqi)).entries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((num_buff_elem) as u32)); *__lp = __nv; __nv };
        qdf_spin_unlock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock));
        if drop {
            (*(bufqi)).dropped = ((dp_rx_drop_nbuf_list((*((*(peer)).vdev)).pdev, (*(cache_buf)).buf)) as u32);
        } else {
            dp_set_nbuf_band(peer, (*(cache_buf)).buf);
            status = ((data_rx).unwrap_unchecked())((((*((*(peer)).vdev)).osif_vdev) as *mut core::ffi::c_void), (*(cache_buf)).buf);
            if ((status) != ((0 as u32))) {
                (*(bufqi)).dropped = ((dp_rx_drop_nbuf_list((*((*(peer)).vdev)).pdev, (*(cache_buf)).buf)) as u32);
            }
        }
        __qdf_mem_free(((cache_buf) as *mut core::ffi::c_void));
        cache_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_cached_buf);
        qdf_spin_lock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock), ((b"dp_rx_flush_rx_cached\0".as_ptr()) as *const u8));
        qdf_list_remove_front((((&raw mut (*(bufqi)).cached_bufq)) as *mut qdf_list_s), (((((&raw mut (cache_buf))) as *mut *mut dp_rx_cached_buf)) as *mut *mut list_head));
    }
    qdf_spin_unlock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock));
    qdf_atomic_dec((((&raw mut (*((*(peer)).txrx_peer)).flush_in_progress)) as *mut atomic_t));
}

// source line 2349
unsafe extern "C" fn dp_rx_enqueue_rx(mut peer: *mut dp_peer, mut txrx_peer: *mut dp_txrx_peer, mut rx_buf_list: *mut sk_buff) -> u32 {
    let mut cache_buf: *mut dp_rx_cached_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_cached_buf);
    let mut bufqi: *mut dp_peer_cached_bufq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_cached_bufq);
    let mut num_buff_elem: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut ta_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    '__lbl_fail: {
        bufqi = (((&raw mut (*(txrx_peer)).bufq_info)) as *mut dp_peer_cached_bufq);
        ret = (0 as u32);
        soc = (*((*((*(txrx_peer)).vdev)).pdev)).soc;
        ta_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        if !(peer).is_null() {
            if (((0 as u32)) == (dp_peer_get_ref(soc, peer, (((2 as i32)) as u32)))) {
                ta_peer = peer;
            }
        } else {
            ta_peer = dp_peer_get_ref_by_id(soc, (*(txrx_peer)).peer_id, (((2 as i32)) as u32));
        }
        if (!(!(ta_peer).is_null())) {
            (*(bufqi)).dropped = ((dp_rx_drop_nbuf_list((*((*(txrx_peer)).vdev)).pdev, rx_buf_list)) as u32);
            return (((4 as i32)) as u32);
        }
        __qdf_trace_noop_ret((((69 as i32)) as u32), ((b"bufq->curr %d bufq->drops %d\0".as_ptr()) as *const u8), (*(bufqi)).entries, (*(bufqi)).dropped);
        if (!((dp_peer::__bf_get_valid(((ta_peer) as *const dp_peer))) != 0)) {
            (*(bufqi)).dropped = ((dp_rx_drop_nbuf_list((*((*(txrx_peer)).vdev)).pdev, rx_buf_list)) as u32);
            ret = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        qdf_spin_lock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock), ((b"dp_rx_enqueue_rx\0".as_ptr()) as *const u8));
        if (((*(bufqi)).entries) >= ((*(bufqi)).thresh)) {
            (*(bufqi)).dropped = ((dp_rx_drop_nbuf_list((*((*(txrx_peer)).vdev)).pdev, rx_buf_list)) as u32);
            qdf_spin_unlock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock));
            ret = (((1 as i32)) as u32);
            break '__lbl_fail;
        }
        qdf_spin_unlock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock));
        num_buff_elem = ((__anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(rx_buf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32);
        cache_buf = ((qdf_mem_malloc_atomic_fl((24u64), ((b"dp_rx_enqueue_rx\0".as_ptr()) as *const u8), (((2401 as i32)) as u32))) as *mut dp_rx_cached_buf);
        if (!(!(cache_buf).is_null())) {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to allocate buf to cache rx frames\0".as_ptr()) as *const u8));
            (*(bufqi)).dropped = ((dp_rx_drop_nbuf_list((*((*(txrx_peer)).vdev)).pdev, rx_buf_list)) as u32);
            ret = (((2 as i32)) as u32);
            break '__lbl_fail;
        }
        (*(cache_buf)).buf = rx_buf_list;
        qdf_spin_lock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock), ((b"dp_rx_enqueue_rx\0".as_ptr()) as *const u8));
        qdf_list_insert_back((((&raw mut (*(bufqi)).cached_bufq)) as *mut qdf_list_s), (((&raw mut (*(cache_buf)).node)) as *mut list_head));
        { let __lp = ((&raw mut (*(bufqi)).entries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((num_buff_elem) as u32)); *__lp = __nv; __nv };
        qdf_spin_unlock_bh((((&raw mut (*(bufqi)).bufq_lock)) as *mut qdf_spinlock));
    } // label: fail
    dp_peer_unref_delete(ta_peer, (((2 as i32)) as u32));
    return ret;
    0 as u32
}

// source line 2425
#[inline(always)]
unsafe extern "C" fn dp_rx_is_peer_cache_bufq_supported() -> bool {
    return ((1 as i32)) != 0;
}

// source line 2487
unsafe extern "C" fn dp_rx_check_delivery_to_stack(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut txrx_peer: *mut dp_txrx_peer, mut nbuf_head: *mut sk_buff) {
    let mut num_nbuf: i32 = (0 as i32);
    let mut ret_val: u32 = (((16 as i32)) as u32);
    if ((*(vdev)).osif_fisa_rx).is_some() {
        ret_val = (((*(vdev)).osif_fisa_rx).unwrap_unchecked())(((soc) as *mut core::ffi::c_void), ((vdev) as *mut core::ffi::c_void), nbuf_head);
    } else {
        if ((*(vdev)).osif_rx).is_some() {
            ret_val = (((*(vdev)).osif_rx).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), nbuf_head);
        }
    }
    if (!((((0 as u32)) == (ret_val)))) {
        num_nbuf = dp_rx_drop_nbuf_list((*(vdev)).pdev, nbuf_head);
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).rejected)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((num_nbuf) as u32)); *__lp = __nv; __nv };
            }
        }
        if !(txrx_peer).is_null() {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((&raw mut ((*(txrx_peer)).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((num_nbuf) as u64)); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 2523
#[inline(always)]
unsafe extern "C" fn dp_rx_validate_rx_callbacks(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut txrx_peer: *mut dp_txrx_peer, mut nbuf_head: *mut sk_buff) -> u32 {
    let mut num_nbuf: i32 = 0 as i32;
    if core::hint::unlikely((((!(!(vdev).is_null()))) || ((((*(vdev)).delete).pending) != 0))) {
        num_nbuf = dp_rx_drop_nbuf_list((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev), nbuf_head);
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_vdev)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((num_nbuf) as u32)); *__lp = __nv; __nv };
            }
        }
        return (((16 as i32)) as u32);
    }
    if core::hint::unlikely((!(((*(vdev)).osif_rx).is_some()))) {
        if ((!(txrx_peer).is_null()) && ((((dp_rx_is_peer_cache_bufq_supported()) as i32)) != 0)) {
            dp_rx_enqueue_rx((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer), txrx_peer, nbuf_head);
        } else {
            num_nbuf = dp_rx_drop_nbuf_list((*(vdev)).pdev, nbuf_head);
            if !(txrx_peer).is_null() {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((&raw mut ((*(txrx_peer)).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((num_nbuf) as u64)); *__lp = __nv; __nv };
                }
            }
        }
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2600
#[inline(always)]
unsafe extern "C" fn dp_rx_raw_pkt_mld_addr_conv(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut txrx_peer: *mut dp_txrx_peer, mut nbuf_head: *mut sk_buff) {
}

// source line 2607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_deliver_to_stack(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut txrx_peer: *mut dp_txrx_peer, mut nbuf_head: *mut sk_buff, mut nbuf_tail: *mut sk_buff) -> u32 {
    if ((dp_rx_validate_rx_callbacks(soc, vdev, txrx_peer, nbuf_head)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((core::hint::unlikely((((*(vdev)).rx_decap_type) == ((0 as u32))))) || ((((*(vdev)).rx_decap_type) == ((((1 as i32)) as u32))))) {
        dp_rx_raw_pkt_mld_addr_conv(soc, vdev, txrx_peer, nbuf_head);
        (((*(vdev)).osif_rsim_rx_decap).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), (((&raw mut (nbuf_head))) as *mut *mut sk_buff), (((&raw mut (nbuf_tail))) as *mut *mut sk_buff));
    }
    dp_rx_check_delivery_to_stack(soc, vdev, txrx_peer, nbuf_head);
    return (0 as u32);
}

// source line 2694
unsafe extern "C" fn dp_rx_rates_stats_update(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut txrx_peer: *mut dp_txrx_peer, mut sgi: u32, mut mcs: u32, mut nss: u32, mut bw: u32, mut pkt_type: u32, mut link_id: u8) {
    let mut rix: u32 = 0 as u32;
    let mut ratecode: u16 = 0 as u16;
    let mut avg_rx_rate: u32 = 0 as u32;
    let mut ratekbps: u32 = 0 as u32;
    let mut punc_mode: u32 = (0 as u32);
    if ((((((*(soc)).high_throughput) as i32)) != 0) || ((((dp_rx_data_is_specific((*(soc)).hal_soc, rx_tlv_hdr, nbuf)) as i32)) != 0)) {
        return;
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).rx_rate = mcs;
            }
        }
    }
    if core::hint::unlikely(((pkt_type) == ((((1 as i32)) as u32)))) {
        nss = (((1 as i32)) as u32);
    }
    ratekbps = dp_getrateindex(sgi, ((mcs) as u16), ((((nss).wrapping_sub((((1 as i32)) as u32)))) as u8), ((pkt_type) as u8), ((bw) as u8), ((punc_mode) as u8), (((&raw mut (rix))) as *mut u32), (((&raw mut (ratecode))) as *mut u16));
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).last_rx_rate = ratekbps;
            }
        }
    }
    avg_rx_rate = ((dp_ath_rate_lpf(((((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).avg_rx_rate) as u64), ((ratekbps) as i32))) as u32);
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).avg_rx_rate = avg_rx_rate;
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                dp_peer_extd_rx_stats::__bf_set_nss_info((((&raw mut (((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx)) as *mut dp_peer_extd_rx_stats), nss);
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                dp_peer_extd_rx_stats::__bf_set_mcs_info((((&raw mut (((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx)) as *mut dp_peer_extd_rx_stats), mcs);
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                dp_peer_extd_rx_stats::__bf_set_bw_info((((&raw mut (((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx)) as *mut dp_peer_extd_rx_stats), bw);
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                dp_peer_extd_rx_stats::__bf_set_gi_info((((&raw mut (((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx)) as *mut dp_peer_extd_rx_stats), sgi);
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                dp_peer_extd_rx_stats::__bf_set_preamble_info((((&raw mut (((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx)) as *mut dp_peer_extd_rx_stats), pkt_type);
            }
        }
    }
}

// source line 2764
#[inline(always)]
unsafe extern "C" fn dp_rx_msdu_extd_stats_update(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut mpdu_tlv_hdr: *mut u8, mut stats_tlv_hdr: *mut u8, mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8) {
    let mut is_ampdu: bool = false;
    let mut sgi: u32 = 0 as u32;
    let mut mcs: u32 = 0 as u32;
    let mut tid: u32 = 0 as u32;
    let mut nss: u32 = 0 as u32;
    let mut bw: u32 = 0 as u32;
    let mut reception_type: u32 = 0 as u32;
    let mut pkt_type: u32 = 0 as u32;
    let mut dst_mcs_idx: u8 = 0 as u8;
    is_ampdu = hal_rx_mpdu_info_ampdu_flag_get((*(soc)).hal_soc, mpdu_tlv_hdr);
    {
        {
            if (((((is_ampdu) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if (((!(is_ampdu))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    sgi = hal_rx_tlv_sgi_get((*(soc)).hal_soc, stats_tlv_hdr);
    mcs = hal_rx_tlv_rate_mcs_get((*(soc)).hal_soc, stats_tlv_hdr);
    tid = ((qdf_nbuf_get_tid_val(nbuf)) as u32);
    bw = hal_rx_tlv_bw_get((*(soc)).hal_soc, stats_tlv_hdr);
    reception_type = hal_rx_msdu_start_reception_type_get((*(soc)).hal_soc, stats_tlv_hdr);
    nss = hal_rx_msdu_start_nss_get((*(soc)).hal_soc, stats_tlv_hdr);
    pkt_type = hal_rx_tlv_get_pkt_type((*(soc)).hal_soc, stats_tlv_hdr);
    pkt_type = (if ((pkt_type) >= ((((9 as i32)) as u32))) { (((6 as i32)) as u32) } else { (*((((&raw const (hal_2_dp_pkt_type_map))) as *const u32)).wrapping_offset((pkt_type) as isize)) });
    if ((((pkt_type) == ((((2 as i32)) as u32)))) && (((nss) == ((((2 as i32)) as u32))))) {
        { let __old = mcs; let __nv = __old.wrapping_add((((8 as i32)) as u32)); mcs = __nv; __nv };
    }
    {
        {
            if ((((((mcs) < ((((17 as i32)) as u32)))) && ((((__anon_rec_32cab81bb447::__bf_get_flag_chfrag_start((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) != 0))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((mcs) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if ((((((mcs) >= ((((17 as i32)) as u32)))) && ((((__anon_rec_32cab81bb447::__bf_get_flag_chfrag_start((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) != 0))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset(((16 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).bw)) as *mut u32)).wrapping_offset((bw) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    if ((((nss) > ((0 as u32)))) && ((((((((((((2 as i32)) as u32)) == (pkt_type))) || ((((((3 as i32)) as u32)) == (pkt_type))))) || ((((((4 as i32)) as u32)) == (pkt_type))))) || ((((((5 as i32)) as u32)) == (pkt_type)))))) {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).nss)) as *mut u32)).wrapping_offset((((nss).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).sgi_count)) as *mut u32)).wrapping_offset((sgi) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if (((hal_rx_tlv_mic_err_get((*(soc)).hal_soc, stats_tlv_hdr)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if (((hal_rx_tlv_decrypt_err_get((*(soc)).hal_soc, stats_tlv_hdr)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).decrypt_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((if ((((tid) == ((0 as u32)))) || (((tid) == ((((3 as i32)) as u32))))) { (0 as i32) } else { (if ((((tid) == ((((1 as i32)) as u32)))) || (((tid) == ((((2 as i32)) as u32))))) { (1 as i32) } else { (if ((((tid) == ((((4 as i32)) as u32)))) || (((tid) == ((((5 as i32)) as u32))))) { (2 as i32) } else { (3 as i32) }) }) })) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).reception_type)) as *mut u32)).wrapping_offset((reception_type) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    dst_mcs_idx = dp_get_mcs_array_index_by_pkt_type_mcs(pkt_type, mcs);
    if (((17 as i32)) != (((dst_mcs_idx) as i32))) {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pkt_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((dst_mcs_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    dp_rx_rates_stats_update(soc, nbuf, stats_tlv_hdr, txrx_peer, sgi, mcs, nss, bw, pkt_type, link_id);
}

// source line 2859
#[inline(always)]
unsafe extern "C" fn dp_peer_update_rx_pkt_per_lmac(mut txrx_peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff, mut link_id: u8) {
    let mut lmac_id: u8 = qdf_nbuf_get_lmac_id(nbuf);
    if core::hint::unlikely(((((lmac_id) as i32)) >= ((2 as i32)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid lmac_id: %u vdev_id: %u\0".as_ptr()) as *const u8), ((b"dp_peer_update_rx_pkt_per_lmac\0".as_ptr()) as *const u8), ((lmac_id) as i32), ((__anon_rec_32cab81bb447::__bf_get_vdev_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        if core::hint::likely(!(txrx_peer).is_null()) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_id: %u\0".as_ptr()) as *const u8), ((b"dp_peer_update_rx_pkt_per_lmac\0".as_ptr()) as *const u8), (((*(txrx_peer)).peer_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        return;
    }
    {
        {
            {
                if (((((dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((lmac_id) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if (((((dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((lmac_id) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) as u64)); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 2887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_msdu_stats_update(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut txrx_peer: *mut dp_txrx_peer, mut ring_id: u8, mut tid_stats: *mut cdp_tid_rx_stats, mut link_id: u8) {
    let mut is_not_amsdu: bool = false;
    let mut vdev: *mut dp_vdev = (*(txrx_peer)).vdev;
    let mut enh_flag: u8 = 0 as u8;
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut msdu_len: u16 = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
    let mut stats_tlv_hdr: *mut u8 = rx_tlv_hdr;
    is_not_amsdu = (((qdf_nbuf_is_rx_chfrag_start(nbuf)) & (qdf_nbuf_is_rx_chfrag_end(nbuf)))) != 0;
    {
        {
            {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((ring_id) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((ring_id) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((msdu_len) as u64)); *__lp = __nv; __nv };
                }
            }
        }
    }
    {
        {
            if (((((is_not_amsdu) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if (((!(is_not_amsdu))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if (((qdf_nbuf_is_rx_retry_flag(nbuf)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    dp_peer_update_rx_pkt_per_lmac(txrx_peer, nbuf, link_id);
    { let __lp = ((&raw mut (*(tid_stats)).msdu_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    enh_flag = dp_pdev::__bf_get_enhanced_stats_en((((*(vdev)).pdev) as *const dp_pdev));
    if core::hint::unlikely((((qdf_nbuf_is_da_mcbc(nbuf)) != 0) && ((((*(vdev)).rx_decap_type) == ((((2 as i32)) as u32)))))) {
        eh = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
        {
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).multicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).multicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((msdu_len) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(tid_stats)).mcast_msdu_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) {
            {
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((msdu_len) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            { let __lp = ((&raw mut (*(tid_stats)).bcast_msdu_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        {
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).unicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).unicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((msdu_len) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
    ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).last_rx_ts = qdf_system_ticks();
    if core::hint::unlikely(!(qdf_nbuf_get_ext_list(nbuf)).is_null()) {
        let mut last_tlv: *mut u8 = dp_rx_get_last_msdu_tlv(soc, nbuf, rx_tlv_hdr);
        stats_tlv_hdr = hal_rx_msdu_stats_tlv_resolve((*(soc)).hal_soc, rx_tlv_hdr, last_tlv);
    }
    dp_rx_msdu_extd_stats_update(soc, nbuf, rx_tlv_hdr, stats_tlv_hdr, txrx_peer, link_id);
}

// source line 2953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wds_rx_policy_check(mut rx_tlv_hdr: *mut u8, mut vdev: *mut dp_vdev, mut txrx_peer: *mut dp_txrx_peer) -> i32 {
    return (1 as i32);
}

// source line 2998
unsafe extern "C" fn dp_rx_is_udp_allowed_over_roam_peer(mut vdev: *mut dp_vdev, mut rx_tlv_hdr: *mut u8, mut nbuf: *mut sk_buff) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3015
#[inline(always)]
unsafe extern "C" fn dp_rx_nbuf_band_set(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) {
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut link_id: u8 = 0 as u8;
    mac_addr = (((qdf_nbuf_data(nbuf)).wrapping_offset(((6 as i32)) as isize)) as *mut qdf_mac_addr);
    peer = dp_mld_peer_find_hash_find(soc, (((&raw mut (*(mac_addr)).bytes)) as *mut u8), (0 as i32), (((255 as i32)) as u8), (((2 as i32)) as u32));
    if core::hint::likely(!(peer).is_null()) {
        txrx_peer = dp_get_txrx_peer(peer);
        if core::hint::likely(!(txrx_peer).is_null()) {
            link_id = ((__anon_rec_0514e34a0cc9::__bf_get_logical_link_id((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m)) as *const __anon_rec_0514e34a0cc9))) as u8);
            qdf_nbuf_rx_set_band(nbuf, (*((((&raw mut (*(txrx_peer)).ll_band)) as *mut u8)).wrapping_offset((link_id) as isize)));
        }
        dp_peer_unref_delete(peer, (((2 as i32)) as u32));
    }
}

// source line 3044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_deliver_to_stack_no_peer(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) {
    let mut peer_id: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut l2_hdr_offset: u32 = 0 as u32;
    let mut msdu_len: u16 = 0 as u16;
    let mut pkt_len: u32 = 0 as u32;
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frame_mask: u32 = 0 as u32;
    let mut is_special_frame: bool = false;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    '__lbl_deliver_fail: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        l2_hdr_offset = (0 as u32);
        msdu_len = (0 as u16);
        pkt_len = (0 as u32);
        frame_mask = (((127 as i32)) as u32);
        is_special_frame = ((0 as i32)) != 0;
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        peer_id = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).peer_id;
        if ((((peer_id) as u32)) > ((*(soc)).max_peer_id)) {
            break '__lbl_deliver_fail;
        }
        vdev_id = ((__anon_rec_32cab81bb447::__bf_get_vdev_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((2 as i32)) as u32));
        if (((!(!(vdev).is_null()))) || ((((*(vdev)).delete).pending) != 0)) {
            break '__lbl_deliver_fail;
        }
        if core::hint::unlikely((qdf_nbuf_is_frag(nbuf)) != 0) {
            break '__lbl_deliver_fail;
        }
        rx_tlv_hdr = qdf_nbuf_data(nbuf);
        l2_hdr_offset = hal_rx_msdu_end_l3_hdr_padding_get((*(soc)).hal_soc, rx_tlv_hdr);
        msdu_len = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
        pkt_len = ((((((msdu_len) as u32)).wrapping_add(l2_hdr_offset))).wrapping_add((((*(soc)).rx_pkt_tlv_size) as u32)));
        __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
        qdf_nbuf_set_pktlen(nbuf, pkt_len);
        qdf_nbuf_pull_head(nbuf, (((((((*(soc)).rx_pkt_tlv_size) as u32)).wrapping_add(l2_hdr_offset))) as u64));
        is_special_frame = dp_rx_is_special_frame(nbuf, frame_mask);
        if core::hint::likely(((*(vdev)).osif_rx).is_some()) {
            if (((((is_special_frame) as i32)) != 0) || ((((dp_rx_is_udp_allowed_over_roam_peer(vdev, rx_tlv_hdr, nbuf)) as i32)) != 0)) {
                dp_rx_nbuf_band_set(soc, nbuf);
                qdf_nbuf_set_exc_frame(nbuf, (((1 as i32)) as u8));
                if (((0 as u32)) != ((((*(vdev)).osif_rx).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), nbuf))) {
                    break '__lbl_deliver_fail;
                }
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).pkt_delivered_no_peer)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                dp_vdev_unref_delete(soc, vdev, (((2 as i32)) as u32));
                return;
            }
        } else {
            if is_special_frame {
                peer = dp_peer_get_tgt_peer_by_id(soc, peer_id, (((2 as i32)) as u32));
                if (!(!(peer).is_null())) {
                    if (!(qdf_nbuf_is_ipv4_eapol_pkt(nbuf))) {
                        break '__lbl_deliver_fail;
                    }
                    peer = dp_peer_get_tgt_peer_by_vdev(soc, vdev, (((2 as i32)) as u32));
                    if (!(!(peer).is_null())) {
                        break '__lbl_deliver_fail;
                    }
                }
                if (((((((*(peer)).peer_type) == ((((2 as i32)) as u32)))) && (!((*(peer)).txrx_peer).is_null()))) && ((((dp_rx_is_peer_cache_bufq_supported()) as i32)) != 0)) {
                    qdf_nbuf_set_exc_frame(nbuf, (((1 as i32)) as u8));
                    if (((0 as u32)) == (dp_rx_enqueue_rx(peer, (*(peer)).txrx_peer, nbuf))) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).pkt_delivered_no_peer)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                    } else {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_peer).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    dp_vdev_unref_delete(soc, vdev, (((2 as i32)) as u32));
                    dp_peer_unref_delete(peer, (((2 as i32)) as u32));
                    return;
                }
                dp_peer_unref_delete(peer, (((2 as i32)) as u32));
            }
        }
    } // label: deliver_fail
    {
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_peer).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_peer).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) as u64)); *__lp = __nv; __nv };
            }
        }
    }
    dp_rx_nbuf_free(nbuf);
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((2 as i32)) as u32));
    }
}

// source line 3165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fisa_config(mut cdp_soc: *mut cdp_soc_t, mut pdev_id: u8, mut config_id: u32, mut cfg: *mut cdp_fisa_config) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut status: u32 = 0 as u32;
    pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL for pdev_id %u\0".as_ptr()) as *const u8), ((b"dp_fisa_config\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    match ((config_id) as i128) {
        0 => '__kf_sw_1: {
            status = dp_htt_rx_fisa_config(pdev, (*(cfg)).fisa_config);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = dp_htt_rx_flow_fse_operation(pdev, (*(cfg)).fse_op_cmd);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = dp_htt_rx_flow_fst_setup(pdev, (*(cfg)).fse_setup_info);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
        },
    }
    return status;
}

// source line 3196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_skip_tlvs(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut l3_padding: u32) {
    __anon_rec_0514e34a0cc9::__bf_set_l3_hdr_pad((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m)) as *mut __anon_rec_0514e34a0cc9), l3_padding);
    qdf_nbuf_pull_head(nbuf, ((((l3_padding).wrapping_add((((*(soc)).rx_pkt_tlv_size) as u32)))) as u64));
}

// source line 3211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_is_raw_frame_dropped(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) -> bool {
    if (qdf_nbuf_is_raw_frame(nbuf)) != 0 {
        if ((!(vdev).is_null()) && ((((*(vdev)).opmode) == ((((7 as i32)) as u32))))) {
            return ((0 as i32)) != 0;
        }
        dp_rx_nbuf_free(nbuf);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_update_stats(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) {
    {
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).ingress).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).ingress).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) as u64)); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 3254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_vdev_detach(mut vdev: *mut dp_vdev) -> u32 {
    let mut ret: u32 = 0 as u32;
    if ((*(vdev)).osif_rx_flush).is_some() {
        ret = (((*(vdev)).osif_rx_flush).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), (*(vdev)).vdev_id);
        if (!((((0 as u32)) == (ret)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to flush rx pkts for vdev %d\0".as_ptr()) as *const u8), ((b"dp_rx_vdev_detach\0".as_ptr()) as *const u8), (((*(vdev)).vdev_id) as i32));
            return ret;
        }
    }
    return (0 as u32);
}

// source line 3287
#[inline(always)]
unsafe extern "C" fn dp_rx_nbuf_alloc_for_frag_info(mut dp_soc: *mut dp_soc, mut nbuf_frag_info_t: *mut dp_rx_nbuf_frag_info, mut rx_desc_pool: *mut rx_desc_pool, mut dp_buf_page_frag_alloc_enable: bool) {
    ((*(nbuf_frag_info_t)).virt_addr).nbuf = qdf_nbuf_alloc_fl((*(dp_soc)).osdev, (((*(rx_desc_pool)).buf_size) as u64), (0 as i32), (((*(rx_desc_pool)).buf_alignment) as i32), (0 as i32), ((b"dp_rx_nbuf_alloc_for_frag_info\0".as_ptr()) as *const u8), (((3295 as i32)) as u32));
}

// source line 3320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_nbuf_alloc_and_map(mut dp_soc: *mut dp_soc, mut nbuf_frag_info_t: *mut dp_rx_nbuf_frag_info, mut dp_pdev: *mut dp_pdev, mut rx_desc_pool: *mut rx_desc_pool, mut dp_buf_page_frag_alloc_enable: bool, mut mac_id: u32) -> u32 {
    let mut ret: u32 = (((16 as i32)) as u32);
    ret = dp_rx_page_pool_nbuf_alloc_and_map(dp_soc, nbuf_frag_info_t, mac_id);
    if (((0 as u32)) == (ret)) {
        return ret;
    }
    dp_rx_nbuf_alloc_for_frag_info(dp_soc, nbuf_frag_info_t, rx_desc_pool, dp_buf_page_frag_alloc_enable);
    if (!(!(((*(nbuf_frag_info_t)).virt_addr).nbuf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf alloc failed\0".as_ptr()) as *const u8), ((b"dp_pdev_nbuf_alloc_and_map\0".as_ptr()) as *const u8));
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).nbuf_alloc_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return ret;
    }
    ret = qdf_nbuf_map_nbytes_single((*(dp_soc)).osdev, ((*(nbuf_frag_info_t)).virt_addr).nbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
    if core::hint::unlikely((((0 as u32)) != (ret))) {
        qdf_nbuf_free(((*(nbuf_frag_info_t)).virt_addr).nbuf);
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf map failed\0".as_ptr()) as *const u8), ((b"dp_pdev_nbuf_alloc_and_map\0".as_ptr()) as *const u8));
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).map_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return ret;
    }
    (*(nbuf_frag_info_t)).paddr = qdf_nbuf_get_frag_paddr(((*(nbuf_frag_info_t)).virt_addr).nbuf, (0 as u32));
    ret = ((dp_check_paddr(dp_soc, (((&raw mut ((*(nbuf_frag_info_t)).virt_addr).nbuf)) as *mut *mut sk_buff), (((&raw mut (*(nbuf_frag_info_t)).paddr)) as *mut u64), rx_desc_pool)) as u32);
    if ((ret) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf check x86 failed\0".as_ptr()) as *const u8), ((b"dp_pdev_nbuf_alloc_and_map\0".as_ptr()) as *const u8));
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).x86_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return ret;
    }
    return (0 as u32);
}

// source line 3372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_rx_buffers_attach(mut dp_soc: *mut dp_soc, mut mac_id: u32, mut dp_rxdma_srng: *mut dp_srng, mut rx_desc_pool: *mut rx_desc_pool, mut num_req_buffers: u32) -> u32 {
    let mut dp_pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(dp_soc, mac_id);
    let mut rxdma_srng: *mut hal_ring_handle = (*(dp_rxdma_srng)).hal_srng;
    let mut next: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut rxdma_ring_entry: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut paddr: u64 = 0 as u64;
    let mut nf_info: *mut dp_rx_nbuf_frag_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_nbuf_frag_info);
    let mut nr_descs: u32 = 0 as u32;
    let mut nr_nbuf: u32 = (0 as u32);
    let mut nr_nbuf_total: u32 = (0 as u32);
    let mut buffer_index: u32 = 0 as u32;
    let mut nbuf_ptrs_per_page: u32 = 0 as u32;
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    let mut page_idx: i32 = 0 as i32;
    let mut total_pages: i32 = 0 as i32;
    let mut desc_list: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut sync_hw_ptr: i32 = (1 as i32);
    let mut num_entries_avail: u32 = 0 as u32;
    let mut dp_buf_page_frag_alloc_enable: bool = false;
    if core::hint::unlikely((!(!(dp_pdev).is_null()))) {
        qdf_trace_msg((((126 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8), dp_soc, mac_id);
        return (((16 as i32)) as u32);
    }
    dp_buf_page_frag_alloc_enable = wlan_cfg_is_dp_buf_page_frag_alloc_enable((*(dp_soc)).wlan_cfg_ctx);
    if core::hint::unlikely((!(!(rxdma_srng).is_null()))) {
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).rxdma_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_req_buffers); *__lp = __nv; __nv };
            }
        }
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"requested %u RX buffers for driver attach\0".as_ptr()) as *const u8), num_req_buffers);
    hal_srng_access_start((*(dp_soc)).hal_soc, rxdma_srng);
    num_entries_avail = hal_srng_src_num_avail((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), rxdma_srng, sync_hw_ptr);
    hal_srng_access_end((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), rxdma_srng);
    if (!((num_entries_avail) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Num of available entries is zero, nothing to do\0".as_ptr()) as *const u8), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    if ((num_entries_avail) < (num_req_buffers)) {
        num_req_buffers = num_entries_avail;
    }
    nr_descs = ((dp_rx_get_free_desc_list(dp_soc, mac_id, rx_desc_pool, ((num_req_buffers) as u16), (((&raw mut (desc_list))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t))) as u32);
    if (!((nr_descs) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no free rx_descs in freelist\0".as_ptr()) as *const u8), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8));
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).err).desc_alloc_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_req_buffers); *__lp = __nv; __nv };
            }
        }
        return (((2 as i32)) as u32);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"got %u RX descs for driver attach\0".as_ptr()) as *const u8), nr_descs);
    total_pages = (({ let __a: u64 = ((((nr_descs) as u64)).wrapping_mul((16u64))); let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    if ({ let __a: u64 = ((((nr_descs) as u64)).wrapping_mul((16u64))); let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        { let __old = total_pages; let __nv = (__old).wrapping_add(1); total_pages = __nv; __old };
    }
    nf_info = ((__qdf_mem_malloc((((4096 as i32)) as u64), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8), (((3449 as i32)) as u32))) as *mut dp_rx_nbuf_frag_info);
    if (!(!(nf_info).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate nbuf array\0".as_ptr()) as *const u8), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8));
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).rxdma_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_req_buffers); *__lp = __nv; __nv };
            }
        }
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    nbuf_ptrs_per_page = (((256 as u64)) as u32);
    {
        page_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
            if !(((page_idx) < (total_pages))) { break '__kf_loop_1; }
            qdf_mem_zero(((nf_info) as *mut core::ffi::c_void), (((4096 as i32)) as u32));
            {
                nr_nbuf = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = nr_nbuf; let __nv = (__old).wrapping_add(1); nr_nbuf = __nv; __old }; }
                    if !(((nr_nbuf) < (nbuf_ptrs_per_page))) { break '__kf_loop_2; }
                    if ((nr_nbuf_total) >= (nr_descs)) {
                        break '__kf_loop_2;
                    }
                    if core::hint::unlikely((*(rx_desc_pool)).rx_mon_dest_frag_enable) {
                        ret = dp_pdev_frag_alloc_and_map(dp_soc, ((((nf_info).wrapping_offset((nr_nbuf) as isize))) as *mut dp_rx_nbuf_frag_info), dp_pdev, rx_desc_pool);
                    } else {
                        ret = dp_pdev_nbuf_alloc_and_map(dp_soc, ((((nf_info).wrapping_offset((nr_nbuf) as isize))) as *mut dp_rx_nbuf_frag_info), dp_pdev, rx_desc_pool, dp_buf_page_frag_alloc_enable, mac_id);
                    }
                    if (((0 as u32)) != (ret)) {
                        break '__kf_loop_2;
                    }
                    { let __old = nr_nbuf_total; let __nv = (__old).wrapping_add(1); nr_nbuf_total = __nv; __old };
                }
            }
            hal_srng_access_start((*(dp_soc)).hal_soc, rxdma_srng);
            {
                buffer_index = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = buffer_index; let __nv = (__old).wrapping_add(1); buffer_index = __nv; __old }; }
                    if !(((buffer_index) < (nr_nbuf))) { break '__kf_loop_3; }
                    rxdma_ring_entry = hal_srng_src_get_next((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), rxdma_srng);
                    {
                        if core::hint::unlikely((!(!(rxdma_ring_entry).is_null()))) {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rxdma_ring_entry\0".as_ptr()) as *mut u8), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx.c\0".as_ptr()) as *mut u8), (3493 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                    next = (*(desc_list)).next;
                    paddr = ((*(nf_info).wrapping_offset((buffer_index) as isize))).paddr;
                    nbuf = (((*(nf_info).wrapping_offset((buffer_index) as isize))).virt_addr).nbuf;
                    if core::hint::unlikely((*(rx_desc_pool)).rx_mon_dest_frag_enable) {
                        dp_rx_desc_frag_prep((((&raw mut (*(desc_list)).rx_desc)) as *mut dp_rx_desc), ((((nf_info).wrapping_offset((buffer_index) as isize))) as *mut dp_rx_nbuf_frag_info));
                    } else {
                        dp_rx_desc_prep((((&raw mut (*(desc_list)).rx_desc)) as *mut dp_rx_desc), ((((nf_info).wrapping_offset((buffer_index) as isize))) as *mut dp_rx_nbuf_frag_info));
                    }
                    dp_rx_desc::__bf_set_in_use((((&raw mut (*(desc_list)).rx_desc)) as *mut dp_rx_desc), (((1 as i32)) as u8));
                    dp_rx_desc_alloc_dbg_info((((&raw mut (*(desc_list)).rx_desc)) as *mut dp_rx_desc));
                    dp_rx_desc_update_dbg_info((((&raw mut (*(desc_list)).rx_desc)) as *mut dp_rx_desc), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8), (0 as u8));
                    hal_rxdma_buff_addr_info_set((*(dp_soc)).hal_soc, rxdma_ring_entry, paddr, ((*(desc_list)).rx_desc).cookie, (*(rx_desc_pool)).owner);
                    dp_ipa_handle_rx_buf_smmu_mapping(dp_soc, nbuf, (((*(rx_desc_pool)).buf_size) as u32), ((1 as i32)) != 0, ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8), (((3518 as i32)) as u32), (((4 as i32)) as u8));
                    desc_list = next;
                }
            }
            dp_rx_refill_ring_record_entry(dp_soc, (*(dp_pdev)).lmac_id, rxdma_srng, nr_nbuf, nr_nbuf);
            hal_srng_access_end((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), rxdma_srng);
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: filled %u RX buffers for driver attach\0".as_ptr()) as *const u8), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8), nr_nbuf_total);
    __qdf_mem_free(((nf_info) as *mut core::ffi::c_void));
    if (!((nr_nbuf_total) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No nbuf's allocated\0".as_ptr()) as *const u8), ((b"dp_pdev_rx_buffers_attach\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((1 as i32)) as u32);
    }
    {
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut ((((*(dp_pdev)).stats).replenish).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((nr_nbuf) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(dp_pdev).is_null()) {
                { let __lp = ((&raw mut ((((*(dp_pdev)).stats).replenish).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((0 as u64)); *__lp = __nv; __nv };
            }
        }
    }
    return (0 as u32);
}

// source line 3559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_enable_mon_dest_frag(mut rx_desc_pool: *mut rx_desc_pool, mut is_mon_dest_desc: bool) {
    (*(rx_desc_pool)).rx_mon_dest_frag_enable = ((0 as i32)) != 0;
    if is_mon_dest_desc {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"Feature DP_RX_MON_MEM_FRAG for mon_dest is disabled\0".as_ptr()) as *const u8));
    }
}

// source line 3571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_desc_pool_alloc(mut pdev: *mut dp_pdev) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rxdma_entries: u32 = 0 as u32;
    let mut rx_sw_desc_num: u32 = 0 as u32;
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut status: u32 = (0 as u32);
    let mut mac_for_pdev: i32 = (((*(pdev)).lmac_id) as i32);
    if (wlan_cfg_get_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx)) != 0 {
        qdf_trace_msg((((126 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: nss-wifi<4> skip Rx refil %d\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_desc_pool_alloc\0".as_ptr()) as *const u8), soc, mac_for_pdev);
        return status;
    }
    dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))) as *mut dp_srng);
    rxdma_entries = (*(dp_rxdma_srng)).num_entries;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_for_pdev) as isize))) as *mut rx_desc_pool);
    rx_sw_desc_num = ((wlan_cfg_get_dp_soc_rx_sw_desc_num((*(soc)).wlan_cfg_ctx)) as u32);
    (*(rx_desc_pool)).desc_type = (((7 as i32)) as u32);
    status = dp_rx_desc_pool_alloc(soc, rx_sw_desc_num, rx_desc_pool);
    if ((status) != ((0 as u32))) {
        return status;
    }
    return status;
}

// source line 3604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_desc_pool_free(mut pdev: *mut dp_pdev) {
    let mut mac_for_pdev: i32 = (((*(pdev)).lmac_id) as i32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_for_pdev) as isize))) as *mut rx_desc_pool);
    dp_rx_desc_pool_free(soc, rx_desc_pool);
}

// source line 3615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_desc_pool_init(mut pdev: *mut dp_pdev) -> u32 {
    let mut mac_for_pdev: i32 = (((*(pdev)).lmac_id) as i32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rxdma_entries: u32 = 0 as u32;
    let mut rx_sw_desc_num: u32 = 0 as u32;
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    let mut buf_size: u16 = 0 as u16;
    let mut ret: u32 = 0 as u32;
    buf_size = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u16);
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_for_pdev) as isize))) as *mut rx_desc_pool);
    if (wlan_cfg_get_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx)) != 0 {
        dp_rx_enable_mon_dest_frag(rx_desc_pool, ((0 as i32)) != 0);
        qdf_trace_msg((((126 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: nss-wifi<4> skip Rx refil %d\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_desc_pool_init\0".as_ptr()) as *const u8), soc, mac_for_pdev);
        return (0 as u32);
    }
    if ((dp_rx_desc_pool_is_allocated(rx_desc_pool)) == ((((2 as i32)) as u32))) {
        return (((2 as i32)) as u32);
    }
    dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))) as *mut dp_srng);
    rxdma_entries = (*(dp_rxdma_srng)).num_entries;
    (*(soc)).process_rx_status = ((1 as i32)) != 0;
    rx_sw_desc_num = ((wlan_cfg_get_dp_soc_rx_sw_desc_num((*(soc)).wlan_cfg_ctx)) as u32);
    (*(rx_desc_pool)).owner = dp_rx_get_rx_bm_id(soc);
    (*(rx_desc_pool)).buf_size = buf_size;
    (*(rx_desc_pool)).buf_alignment = (0 as u8);
    if ((target_type) == ((((36 as i32)) as u32))) {
        (*(rx_desc_pool)).buf_size = (((1664 as i32)) as u16);
        (*(rx_desc_pool)).buf_alignment = (((128 as i32)) as u8);
        dp_rx_enable_mon_dest_frag(rx_desc_pool, ((1 as i32)) != 0);
    } else {
        dp_rx_enable_mon_dest_frag(rx_desc_pool, ((0 as i32)) != 0);
    }
    dp_rx_desc_pool_init(soc, ((mac_for_pdev) as u32), rx_sw_desc_num, rx_desc_pool);
    ret = dp_rx_page_pool_alloc(soc, ((mac_for_pdev) as u32), rx_sw_desc_num);
    if (!((((0 as u32)) == (ret)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Failed to alloc RX buffer page pools, use conventional method\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_desc_pool_init\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 3675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_desc_pool_deinit(mut pdev: *mut dp_pdev) {
    let mut mac_for_pdev: i32 = (((*(pdev)).lmac_id) as i32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_for_pdev) as isize))) as *mut rx_desc_pool);
    dp_rx_page_pool_free(soc, ((mac_for_pdev) as u32));
    dp_rx_desc_pool_deinit(soc, rx_desc_pool, ((mac_for_pdev) as u32));
}

// source line 3688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_buffers_alloc(mut pdev: *mut dp_pdev) -> u32 {
    let mut mac_for_pdev: i32 = (((*(pdev)).lmac_id) as i32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rxdma_entries: u32 = 0 as u32;
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    let mut num_rx_buffers: u32 = 0 as u32;
    dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))) as *mut dp_srng);
    rxdma_entries = dp_get_num_entries(pdev, (*(dp_rxdma_srng)).num_entries, (((1 as i32)) as u32));
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_for_pdev) as isize))) as *mut rx_desc_pool);
    dp_rx_buffer_pool_init(soc, ((mac_for_pdev) as u8));
    num_rx_buffers = dp_rx_get_num_buffers_required(rx_desc_pool, rxdma_entries);
    if ((target_type) == ((((36 as i32)) as u32))) {
        return dp_pdev_rx_buffers_attach(soc, ((mac_for_pdev) as u32), dp_rxdma_srng, rx_desc_pool, num_rx_buffers);
    } else {
        return dp_pdev_rx_buffers_attach_simple(soc, ((mac_for_pdev) as u32), dp_rxdma_srng, rx_desc_pool, num_rx_buffers);
    }
    0 as u32
}

// source line 3725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_buffers_free(mut pdev: *mut dp_pdev) {
    let mut mac_for_pdev: i32 = (((*(pdev)).lmac_id) as i32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_for_pdev) as isize))) as *mut rx_desc_pool);
    if ((target_type) == ((((36 as i32)) as u32))) {
        dp_rx_desc_frag_free(soc, rx_desc_pool);
    } else {
        dp_rx_desc_nbuf_free(soc, rx_desc_pool, ((0 as i32)) != 0);
    }
    dp_rx_buffer_pool_deinit(soc, ((mac_for_pdev) as u8));
}

// source line 3743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_deliver_special_frame(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff, mut frame_mask: u32, mut rx_tlv_hdr: *mut u8) -> bool {
    let mut l2_hdr_offset: u32 = (0 as u32);
    let mut msdu_len: u16 = (0 as u16);
    let mut skip_len: u32 = 0 as u32;
    l2_hdr_offset = hal_rx_msdu_end_l3_hdr_padding_get((*(soc)).hal_soc, rx_tlv_hdr);
    if core::hint::unlikely((qdf_nbuf_is_frag(nbuf)) != 0) {
        skip_len = l2_hdr_offset;
    } else {
        msdu_len = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
        skip_len = ((l2_hdr_offset).wrapping_add((((*(soc)).rx_pkt_tlv_size) as u32)));
        qdf_nbuf_set_pktlen(nbuf, ((((msdu_len) as u32)).wrapping_add(skip_len)));
    }
    __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
    dp_rx_set_hdr_pad(nbuf, l2_hdr_offset);
    qdf_nbuf_pull_head(nbuf, ((skip_len) as u64));
    if !((*(txrx_peer)).vdev).is_null() {
        dp_rx_send_pktlog(soc, (*((*(txrx_peer)).vdev)).pdev, nbuf, (((1 as i32)) as u32));
    }
    if dp_rx_is_special_frame(nbuf, frame_mask) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: special frame, mpdu sn 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_deliver_special_frame\0".as_ptr()) as *const u8), ((hal_rx_get_rx_sequence((*(soc)).hal_soc, rx_tlv_hdr)) as i32));
        qdf_nbuf_set_exc_frame(nbuf, (((1 as i32)) as u8));
        dp_rx_deliver_to_stack(soc, (*(txrx_peer)).vdev, txrx_peer, nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_multipass_process(mut txrx_peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff, mut tid: u8) -> bool {
    let mut vethhdrp: *mut vlan_ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vlan_ethhdr);
    if core::hint::unlikely((!(((*(txrx_peer)).vlan_id) != 0))) {
        return ((1 as i32)) != 0;
    }
    vethhdrp = ((qdf_nbuf_data(nbuf)) as *mut vlan_ethhdr);
    if ((core::hint::unlikely((((((*(vethhdrp)).h_vlan_proto) as i32)) != ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32))))) || (core::hint::unlikely((((((*(vethhdrp)).h_vlan_TCI) as i32)) != ((0 as i32)))))) {
        return ((0 as i32)) != 0;
    }
    (*(vethhdrp)).h_vlan_TCI = ((((__fswab16(((((((((((tid) as i32)) & ((7 as i32)))) << (((13 as i32)) as u32))) | ((((((*(txrx_peer)).vlan_id) as i32)) & ((4095 as i32)))))) as u16))) as i32)) as u16);
    if (((((*(vethhdrp)).h_vlan_encapsulated_proto) as i32)) == ((((((((((36488 as i32)) as u16)) as i32)) as u16)) as i32))) {
        dp_tx_remove_vlan_tag((*(txrx_peer)).vdev, nbuf);
    }
    return ((1 as i32)) != 0;
}

// source line 3825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_handle_buf_pool_audio_smmu_mapping(mut soc: *mut dp_soc, mut pdev_id: u8, mut create: bool) -> u32 {
    let mut rx_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut num_desc: u32 = 0 as u32;
    let mut page_id: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut num_desc_per_page: u16 = 0 as u16;
    let mut rx_desc_elem: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if create {
        qdf_atomic_set((((&raw mut (*(soc)).direct_link_active)) as *mut atomic_t), (1 as i32));
    } else {
        qdf_atomic_set((((&raw mut (*(soc)).direct_link_active)) as *mut atomic_t), (0 as i32));
    }
    if (*((*(soc)).wlan_cfg_ctx)).is_audio_shared_iommu_group {
        return (0 as u32);
    }
    rx_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((pdev_id) as isize))) as *mut rx_desc_pool);
    dp_rx_set_reo_ctx_mapping_lock_required(soc, ((1 as i32)) != 0);
    dp_rx_buf_smmu_mapping_lock(soc);
    num_desc = (*(rx_pool)).pool_size;
    num_desc_per_page = ((*(rx_pool)).desc_pages).num_element_per_page;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_desc))) { break '__kf_loop_1; }
            page_id = { let __a: u32 = i; let __b: u32 = ((num_desc_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            offset = { let __a: u32 = i; let __b: u32 = ((num_desc_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            if core::hint::unlikely((!(!(((*(rx_pool)).desc_pages).cacheable_pages).is_null()))) {
                break '__kf_loop_1;
            }
            rx_desc_elem = dp_rx_desc_find(((page_id) as u16), ((offset) as u16), rx_pool);
            rx_desc = (((&raw mut (*(rx_desc_elem)).rx_desc)) as *mut dp_rx_desc);
            if (((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0))) || ((((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            nbuf = (*(rx_desc)).nbuf;
            if core::hint::unlikely(((((create) as i32)) == (((qdf_nbuf_get_rx_audio_smmu_map(nbuf)) as i32)))) {
                if create {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).audio_smmu_map_dup)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                } else {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).audio_smmu_unmap_dup)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                }
                continue '__kf_loop_1;
            }
            qdf_nbuf_set_rx_audio_smmu_map(nbuf, ((create) as u8));
            if create {
                __dp_audio_smmu_map(soc, nbuf, (((*(rx_pool)).buf_size) as u64));
            } else {
                __dp_audio_smmu_unmap(soc, nbuf, (((*(rx_pool)).buf_size) as u64));
            }
        }
    }
    dp_rx_buf_smmu_mapping_unlock(soc);
    dp_rx_set_reo_ctx_mapping_lock_required(soc, ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 3894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_calculate_per_ring_pkt_avg(mut cdp_soc: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut rx_ring_stats: *mut dp_rx_pkt_cnt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pkt_cnt_stats);
    let mut tstamp: u64 = qdf_get_log_timestamp();
    let mut time: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    let mut rx_pkt_cnt: u64 = 0 as u64;
    let mut delta: u64 = 0 as u64;
    let mut pkts_per_sec: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut cpu: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            rx_pkt_cnt = (0 as u64);
            {
                cpu = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
                    if !(((((cpu) as u32)) < (num_possible_cpus()))) { break '__kf_loop_2; }
                    { let __old = rx_pkt_cnt; let __nv = __old.wrapping_add((*((((((((&raw mut (((*(soc)).stats).rx).ring_packets)) as *mut [u64; 8])).wrapping_offset((cpu) as isize))) as *mut u64)).wrapping_offset((i) as isize))); rx_pkt_cnt = __nv; __nv };
                }
            }
            rx_ring_stats = (((((((&raw mut (((*(soc)).stats).rx).rx_pkt_cnt)) as *mut dp_rx_pkt_cnt_stats)).wrapping_offset((i) as isize))) as *mut dp_rx_pkt_cnt_stats);
            (*(rx_ring_stats)).pkt_cnt = rx_pkt_cnt;
            if (!(((*(rx_ring_stats)).pkt_cnt_prev) != 0)) {
                (*(rx_ring_stats)).pkt_cnt_prev = (*(rx_ring_stats)).pkt_cnt;
                (*(rx_ring_stats)).last_avg_cal_ts = tstamp;
            } else {
                delta = (((*(rx_ring_stats)).pkt_cnt).wrapping_sub((*(rx_ring_stats)).pkt_cnt_prev));
                (*(rx_ring_stats)).pkt_cnt_prev = (*(rx_ring_stats)).pkt_cnt;
                time = ((tstamp).wrapping_sub((*(rx_ring_stats)).last_avg_cal_ts));
                usecs = qdf_log_timestamp_to_usecs(time);
                pkts_per_sec = { let __a: u64 = ((delta).wrapping_mul((((1000000 as i32)) as u64))); let __b: u64 = usecs; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if (!(((*(rx_ring_stats)).avg_pkt_cnt) != 0)) {
                    (*(rx_ring_stats)).avg_pkt_cnt = pkts_per_sec;
                } else {
                    (*(rx_ring_stats)).avg_pkt_cnt = (({ let __a: u64 = (((*(rx_ring_stats)).avg_pkt_cnt).wrapping_mul((((25 as i32)) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add({ let __a: u64 = ((pkts_per_sec).wrapping_mul((((75 as i32)) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
                }
                (*(rx_ring_stats)).last_avg_cal_ts = tstamp;
            }
        }
    }
}

// source line 3947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_get_per_ring_pkt_avg(mut cdp_soc: *mut cdp_soc_t, mut avg_pkt_cnt: *mut u32, mut total_avg_pkts: *mut u32) {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut rx_ring_stats: *mut dp_rx_pkt_cnt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_pkt_cnt_stats);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            rx_ring_stats = (((((((&raw mut (((*(soc)).stats).rx).rx_pkt_cnt)) as *mut dp_rx_pkt_cnt_stats)).wrapping_offset((i) as isize))) as *mut dp_rx_pkt_cnt_stats);
            (*(avg_pkt_cnt).wrapping_offset((i) as isize)) = (((*(rx_ring_stats)).avg_pkt_cnt) as u32);
            { let __lp = (total_avg_pkts) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(rx_ring_stats)).avg_pkt_cnt) as u32)); *__lp = __nv; __nv };
        }
    }
}

// source line 3964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_set_req_buff_descs(mut cdp_soc: *mut cdp_soc_t, mut req_rx_buff_descs: u64, mut pdev_id: u32) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((pdev_id) as isize))) as *mut rx_desc_pool);
    if (!(!(rx_desc_pool).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx descriptor pool not initialized\0".as_ptr()) as *const u8), ((b"dp_rx_set_req_buff_descs\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(rx_desc_pool)).desc_type) != ((((7 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx descriptor pool is not of buffer type\0".as_ptr()) as *const u8), ((b"dp_rx_set_req_buff_descs\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_atomic_set((((&raw mut (*(rx_desc_pool)).required_count)) as *mut atomic_t), ((req_rx_buff_descs) as i32));
    dp_rx_page_pool_resize(soc, pdev_id, req_rx_buff_descs);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Req RX buffer descriptors set to %llu\0".as_ptr()) as *const u8), ((b"dp_rx_set_req_buff_descs\0".as_ptr()) as *const u8), req_rx_buff_descs);
    return (0 as u32);
}

// source line 3990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_get_num_buff_descs_info(mut cdp_soc: *mut cdp_soc_t, mut req_rx_buff_descs: *mut u64, mut in_use_rx_buff_descs: *mut u64, mut pdev_id: u32) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((pdev_id) as isize))) as *mut rx_desc_pool);
    if (!(!(rx_desc_pool).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx descriptor pool not initialized pool_id:%u\0".as_ptr()) as *const u8), ((b"dp_rx_get_num_buff_descs_info\0".as_ptr()) as *const u8), pdev_id);
        return (((4 as i32)) as u32);
    }
    if (((*(rx_desc_pool)).desc_type) != ((((7 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx descriptor pool is not of buffer type\0".as_ptr()) as *const u8), ((b"dp_rx_get_num_buff_descs_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(req_rx_buff_descs)) = ((qdf_atomic_read((((&raw mut (*(rx_desc_pool)).required_count)) as *mut atomic_t))) as u64);
    (*(in_use_rx_buff_descs)) = ((qdf_atomic_read((((&raw mut (*(rx_desc_pool)).in_use_count)) as *mut atomic_t))) as u64);
    return (0 as u32);
}

// source line 4014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_buffers_replenish_on_demand(mut cdp_soc: *mut cdp_soc_t, mut num_buffers: u32, mut pdev_id: u32) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut head: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut num_alloc_desc: u32 = 0 as u32;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((pdev_id) as isize))) as *mut rx_desc_pool);
    if (!(!(rx_desc_pool).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx descriptor pool not initialized pool_id:%u\0".as_ptr()) as *const u8), ((b"dp_rx_buffers_replenish_on_demand\0".as_ptr()) as *const u8), pdev_id);
        return (((4 as i32)) as u32);
    }
    num_alloc_desc = ((dp_rx_get_free_desc_list(soc, pdev_id, rx_desc_pool, ((num_buffers) as u16), (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t))) as u32);
    if (!((num_alloc_desc) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate DP rx descriptors\0".as_ptr()) as *const u8), ((b"dp_rx_buffers_replenish_on_demand\0".as_ptr()) as *const u8));
        return num_alloc_desc;
    }
    dp_rx_buffers_replenish_simple(soc, pdev_id, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((pdev_id) as isize))) as *mut dp_srng), rx_desc_pool, num_alloc_desc, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t));
    return num_alloc_desc;
}

