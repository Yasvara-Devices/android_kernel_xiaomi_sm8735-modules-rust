// ===========================================================================
// LAYER 1: Module Core Logic — hal_be_reo
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_reo.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_reo_qdesc_setup_be: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_reo_qdesc_setup_be ; .previous");

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_reo_reg_base_offset_be() -> u32 {
    return (((10715136 as i32)) as u32);
}

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_qdesc_setup_be(mut hal_soc_hdl: *mut hal_soc_handle, mut tid: i32, mut ba_window_size: u32, mut start_seq: u32, mut hw_qdesc_vaddr: *mut core::ffi::c_void, mut hw_qdesc_paddr: u64, mut pn_type: i32, mut vdev_stats_id: u8) {
    let mut reo_queue_desc: *mut u32 = ((hw_qdesc_vaddr) as *mut u32);
    let mut reo_queue_ext_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut reg_val: u32 = 0 as u32;
    let mut pn_enable: u32 = 0 as u32;
    let mut pn_size: u32 = (0 as u32);
    qdf_mem_zero(hw_qdesc_vaddr, (((128u64)) as u32));
    hal_uniform_desc_hdr_setup(reo_queue_desc, (((4 as i32)) as u32), (((8 as i32)) as u32));
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4026531840 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((-574689536i128) as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65535 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((tid) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((6 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    reg_val = (((if ((((tid) == ((0 as i32)))) || (((tid) == ((3 as i32))))) { (0 as i32) } else { (if ((((tid) == ((1 as i32)))) || (((tid) == ((2 as i32))))) { (1 as i32) } else { (if ((((tid) == ((4 as i32)))) || (((tid) == ((5 as i32))))) { (2 as i32) } else { (3 as i32) }) }) })) as u32);
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((96 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((reg_val) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    if ((ba_window_size) < ((((1 as i32)) as u32))) {
        ba_window_size = (((1 as i32)) as u32);
    }
    ba_window_size = hal_update_non_ba_win_size(tid, ba_window_size);
    if ((ba_window_size) == ((((1 as i32)) as u32))) {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2095104 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ba_window_size).wrapping_sub((((1 as i32)) as u32)))) << (((11 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    match ((pn_type) as i128) {
        1 => '__kf_sw_1: {
            pn_enable = (((1 as i32)) as u32);
            pn_size = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            pn_enable = (((1 as i32)) as u32);
            pn_size = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            pn_enable = (0 as u32);
            break '__kf_sw_1;
        },
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2097152 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((pn_enable) << (((21 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    if ((pn_type) == ((2 as i32))) {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4194304 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4194304 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        if ((pn_type) == ((3 as i32))) {
            { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8388608 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8388608 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((100663296 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((pn_size) << (((25 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((134217728 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((start_seq) <= ((((4095 as i32)) as u32))) {
        { let __lp = (((reo_queue_desc).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8190 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((start_seq) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((reo_queue_desc).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_desc).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
    hal_update_stats_counter_index(reo_queue_desc, vdev_stats_id);
    if ((tid) == ((16 as i32))) {
        return;
    }
    reo_queue_ext_desc = (((((reo_queue_desc) as *mut rx_reo_queue)).wrapping_offset(((1 as i32)) as isize)) as *mut u32);
    qdf_mem_zero(((reo_queue_ext_desc) as *mut core::ffi::c_void), (((384 as u64)) as u32));
    hal_uniform_desc_hdr_setup(reo_queue_ext_desc, (((4 as i32)) as u32), (((10 as i32)) as u32));
    {
        { let __lp = (((reo_queue_ext_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4026531840 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_ext_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((-1379995904i128) as i32)) as u32))); *__lp = __nv; __nv };
    }
    reo_queue_ext_desc = (((((reo_queue_ext_desc) as *mut rx_reo_queue_ext)).wrapping_offset(((1 as i32)) as isize)) as *mut u32);
    hal_uniform_desc_hdr_setup(reo_queue_ext_desc, (((4 as i32)) as u32), (((10 as i32)) as u32));
    {
        { let __lp = (((reo_queue_ext_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4026531840 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_ext_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((-1111560448i128) as i32)) as u32))); *__lp = __nv; __nv };
    }
    reo_queue_ext_desc = (((((reo_queue_ext_desc) as *mut rx_reo_queue_ext)).wrapping_offset(((1 as i32)) as isize)) as *mut u32);
    hal_uniform_desc_hdr_setup(reo_queue_ext_desc, (((4 as i32)) as u32), (((10 as i32)) as u32));
    {
        { let __lp = (((reo_queue_ext_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4026531840 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((reo_queue_ext_desc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((-843124992i128) as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 192
unsafe extern "C" fn hal_reo_cmd_set_descr_addr_be(mut reo_desc: *mut u32, mut r#type: u32, mut paddr_lo: u32, mut paddr_hi: u8) {
    let mut reo_get_queue_stats: *mut reo_get_queue_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_get_queue_stats);
    let mut reo_flush_queue: *mut reo_flush_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_flush_queue);
    let mut reo_flush_cache: *mut reo_flush_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_flush_cache);
    let mut reo_update_rx_reo_queue: *mut reo_update_rx_reo_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_update_rx_reo_queue);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            reo_get_queue_stats = ((reo_desc) as *mut reo_get_queue_stats);
            reo_get_queue_stats::__bf_set_rx_reo_queue_desc_addr_31_0(((reo_get_queue_stats) as *mut reo_get_queue_stats), paddr_lo);
            reo_get_queue_stats::__bf_set_rx_reo_queue_desc_addr_39_32(((reo_get_queue_stats) as *mut reo_get_queue_stats), ((paddr_hi) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            reo_flush_queue = ((reo_desc) as *mut reo_flush_queue);
            reo_flush_queue::__bf_set_flush_desc_addr_31_0(((reo_flush_queue) as *mut reo_flush_queue), paddr_lo);
            reo_flush_queue::__bf_set_flush_desc_addr_39_32(((reo_flush_queue) as *mut reo_flush_queue), ((paddr_hi) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            reo_flush_cache = ((reo_desc) as *mut reo_flush_cache);
            reo_flush_cache::__bf_set_flush_addr_31_0(((reo_flush_cache) as *mut reo_flush_cache), paddr_lo);
            reo_flush_cache::__bf_set_flush_addr_39_32(((reo_flush_cache) as *mut reo_flush_cache), ((paddr_hi) as u32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            reo_update_rx_reo_queue = ((reo_desc) as *mut reo_update_rx_reo_queue);
            reo_update_rx_reo_queue::__bf_set_rx_reo_queue_desc_addr_31_0(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), paddr_lo);
            reo_update_rx_reo_queue::__bf_set_rx_reo_queue_desc_addr_39_32(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), ((paddr_hi) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid REO command type\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_set_descr_addr_be\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
}

// source line 233
unsafe extern "C" fn hal_reo_cmd_queue_stats_be(mut hal_ring_hdl: *mut hal_ring_handle, mut hal_soc_hdl: *mut hal_soc_handle, mut cmd: *mut hal_reo_cmd_params) -> i32 {
    let mut reo_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut val: u32 = 0 as u32;
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut reo_get_queue_stats: *mut reo_get_queue_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_get_queue_stats);
    hal_srng_access_start(hal_soc_hdl, hal_ring_hdl);
    reo_desc = ((hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl)) as *mut u32);
    if (!(!(reo_desc).is_null())) {
        hal_srng_access_end_reap(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Out of cmd ring entries\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_queue_stats_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    {
        tlv_32_hdr::__bf_set_tlv_tag(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((281 as i32)) as u32));
        tlv_32_hdr::__bf_set_tlv_len(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((36u64)) as u32));
    }
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    qdf_mem_zero((((reo_desc).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((32 as u64)) as u32));
    reo_get_queue_stats = ((reo_desc) as *mut reo_get_queue_stats);
    uniform_reo_cmd_header::__bf_set_reo_status_required((((&raw mut (*(reo_get_queue_stats)).cmd_header)) as *mut uniform_reo_cmd_header), ((((*(cmd)).std).need_status) as u32));
    hal_reo_cmd_set_descr_addr_be(reo_desc, (0 as u32), ((*(cmd)).std).addr_lo, ((*(cmd)).std).addr_hi);
    reo_get_queue_stats::__bf_set_clear_stats(((reo_get_queue_stats) as *mut reo_get_queue_stats), (((((*(cmd)).u).stats_params).clear) as u32));
    hal_srng_rtpm_access_end(hal_soc_hdl, hal_ring_hdl, (((1 as i32)) as u32));
    val = (*(reo_desc).wrapping_offset(((0 as i32)) as isize));
    return ((((val) & ((((65535 as i32)) as u32)))) as i32);
}

// source line 280
unsafe extern "C" fn hal_reo_cmd_flush_queue_be(mut hal_ring_hdl: *mut hal_ring_handle, mut hal_soc_hdl: *mut hal_soc_handle, mut cmd: *mut hal_reo_cmd_params) -> i32 {
    let mut reo_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut val: u32 = 0 as u32;
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut reo_flush_queue: *mut reo_flush_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_flush_queue);
    hal_srng_access_start(hal_soc_hdl, hal_ring_hdl);
    reo_desc = ((hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl)) as *mut u32);
    if (!(!(reo_desc).is_null())) {
        hal_srng_access_end_reap(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Out of cmd ring entries\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_flush_queue_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    {
        tlv_32_hdr::__bf_set_tlv_tag(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((282 as i32)) as u32));
        tlv_32_hdr::__bf_set_tlv_len(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((36u64)) as u32));
    }
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    qdf_mem_zero((((reo_desc).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((32 as u64)) as u32));
    reo_flush_queue = ((reo_desc) as *mut reo_flush_queue);
    uniform_reo_cmd_header::__bf_set_reo_status_required((((&raw mut (*(reo_flush_queue)).cmd_header)) as *mut uniform_reo_cmd_header), ((((*(cmd)).std).need_status) as u32));
    hal_reo_cmd_set_descr_addr_be(reo_desc, (((1 as i32)) as u32), ((*(cmd)).std).addr_lo, ((*(cmd)).std).addr_hi);
    reo_flush_queue::__bf_set_block_desc_addr_usage_after_flush(((reo_flush_queue) as *mut reo_flush_queue), (((((*(cmd)).u).fl_queue_params).block_use_after_flush) as u32));
    if (((*(cmd)).u).fl_queue_params).block_use_after_flush {
        reo_flush_queue::__bf_set_block_resource_index(((reo_flush_queue) as *mut reo_flush_queue), (((((*(cmd)).u).fl_queue_params).index) as u32));
    }
    hal_srng_rtpm_access_end(hal_soc_hdl, hal_ring_hdl, (((1 as i32)) as u32));
    val = (*(reo_desc).wrapping_offset(((0 as i32)) as isize));
    return ((((val) & ((((65535 as i32)) as u32)))) as i32);
}

// source line 330
unsafe extern "C" fn hal_reo_cmd_flush_cache_be(mut hal_ring_hdl: *mut hal_ring_handle, mut hal_soc_hdl: *mut hal_soc_handle, mut cmd: *mut hal_reo_cmd_params) -> i32 {
    let mut reo_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut val: u32 = 0 as u32;
    let mut cp: *mut hal_reo_cmd_flush_cache_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_reo_cmd_flush_cache_params);
    let mut index: u8 = (0 as u8);
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut reo_flush_cache: *mut reo_flush_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_flush_cache);
    cp = (((&raw mut ((*(cmd)).u).fl_cache_params)) as *mut hal_reo_cmd_flush_cache_params);
    hal_srng_access_start(hal_soc_hdl, hal_ring_hdl);
    if (*(cp)).block_use_after_flush {
        index = hal_find_zero_bit((*(hal_soc)).reo_res_bitmap);
        if ((((index) as i32)) > ((3 as i32))) {
            hal_srng_access_end_reap(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: No blocking resource available!\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_flush_cache_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((16 as i32)).wrapping_neg();
        }
        (*(hal_soc)).index = index;
    }
    reo_desc = ((hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl)) as *mut u32);
    if (!(!(reo_desc).is_null())) {
        hal_srng_access_end_reap(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        hal_srng_dump(hal_ring_handle_to_hal_srng(hal_ring_hdl));
        return ((16 as i32)).wrapping_neg();
    }
    {
        tlv_32_hdr::__bf_set_tlv_tag(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((283 as i32)) as u32));
        tlv_32_hdr::__bf_set_tlv_len(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((36u64)) as u32));
    }
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    qdf_mem_zero((((reo_desc).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((32 as u64)) as u32));
    reo_flush_cache = ((reo_desc) as *mut reo_flush_cache);
    uniform_reo_cmd_header::__bf_set_reo_status_required((((&raw mut (*(reo_flush_cache)).cmd_header)) as *mut uniform_reo_cmd_header), ((((*(cmd)).std).need_status) as u32));
    hal_reo_cmd_set_descr_addr_be(reo_desc, (((2 as i32)) as u32), ((*(cmd)).std).addr_lo, ((*(cmd)).std).addr_hi);
    reo_flush_cache::__bf_set_forward_all_mpdus_in_queue(((reo_flush_cache) as *mut reo_flush_cache), (((*(cp)).fwd_mpdus_in_queue) as u32));
    (*(cp)).rel_block_index = ((0 as i32)) != 0;
    reo_flush_cache::__bf_set_release_cache_block_index(((reo_flush_cache) as *mut reo_flush_cache), (((*(cp)).rel_block_index) as u32));
    if (*(cp)).block_use_after_flush {
        reo_flush_cache::__bf_set_cache_block_resource_index(((reo_flush_cache) as *mut reo_flush_cache), ((index) as u32));
    }
    reo_flush_cache::__bf_set_flush_without_invalidate(((reo_flush_cache) as *mut reo_flush_cache), (((*(cp)).flush_no_inval) as u32));
    reo_flush_cache::__bf_set_flush_queue_1k_desc(((reo_flush_cache) as *mut reo_flush_cache), (((*(cp)).flush_q_1k_desc) as u32));
    reo_flush_cache::__bf_set_block_cache_usage_after_flush(((reo_flush_cache) as *mut reo_flush_cache), (((*(cp)).block_use_after_flush) as u32));
    reo_flush_cache::__bf_set_flush_entire_cache(((reo_flush_cache) as *mut reo_flush_cache), (((*(cp)).flush_entire_cache) as u32));
    hal_srng_rtpm_access_end(hal_soc_hdl, hal_ring_hdl, (((1 as i32)) as u32));
    val = (*(reo_desc).wrapping_offset(((0 as i32)) as isize));
    return ((((val) & ((((65535 as i32)) as u32)))) as i32);
}

// source line 408
unsafe extern "C" fn hal_reo_cmd_unblock_cache_be(mut hal_ring_hdl: *mut hal_ring_handle, mut hal_soc_hdl: *mut hal_soc_handle, mut cmd: *mut hal_reo_cmd_params) -> i32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut reo_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut val: u32 = 0 as u32;
    let mut index: u8 = (0 as u8);
    let mut reo_unblock_cache: *mut reo_unblock_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_unblock_cache);
    hal_srng_access_start(hal_soc_hdl, hal_ring_hdl);
    if (((((*(cmd)).u).unblk_cache_params).r#type) == ((0 as u32))) {
        index = hal_find_one_bit((*(hal_soc)).reo_res_bitmap);
        if ((((index) as i32)) > ((3 as i32))) {
            hal_srng_access_end(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No blocking resource to unblock!\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_unblock_cache_be\0".as_ptr()) as *const u8));
            return ((16 as i32)).wrapping_neg();
        }
    }
    reo_desc = ((hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl)) as *mut u32);
    if (!(!(reo_desc).is_null())) {
        hal_srng_access_end_reap(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Out of cmd ring entries\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_unblock_cache_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    {
        tlv_32_hdr::__bf_set_tlv_tag(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((284 as i32)) as u32));
        tlv_32_hdr::__bf_set_tlv_len(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((36u64)) as u32));
    }
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    qdf_mem_zero((((reo_desc).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((32 as u64)) as u32));
    reo_unblock_cache = ((reo_desc) as *mut reo_unblock_cache);
    uniform_reo_cmd_header::__bf_set_reo_status_required((((&raw mut (*(reo_unblock_cache)).cmd_header)) as *mut uniform_reo_cmd_header), ((((*(cmd)).std).need_status) as u32));
    reo_unblock_cache::__bf_set_unblock_type(((reo_unblock_cache) as *mut reo_unblock_cache), (((*(cmd)).u).unblk_cache_params).r#type);
    if (((((*(cmd)).u).unblk_cache_params).r#type) == ((0 as u32))) {
        reo_unblock_cache::__bf_set_cache_block_resource_index(((reo_unblock_cache) as *mut reo_unblock_cache), (((((*(cmd)).u).unblk_cache_params).index) as u32));
    }
    hal_srng_access_end(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
    val = (*(reo_desc).wrapping_offset(((0 as i32)) as isize));
    return ((((val) & ((((65535 as i32)) as u32)))) as i32);
}

// source line 464
unsafe extern "C" fn hal_reo_cmd_flush_timeout_list_be(mut hal_ring_hdl: *mut hal_ring_handle, mut hal_soc_hdl: *mut hal_soc_handle, mut cmd: *mut hal_reo_cmd_params) -> i32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut reo_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut val: u32 = 0 as u32;
    let mut reo_flush_timeout_list: *mut reo_flush_timeout_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_flush_timeout_list);
    hal_srng_access_start(hal_soc_hdl, hal_ring_hdl);
    reo_desc = ((hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl)) as *mut u32);
    if (!(!(reo_desc).is_null())) {
        hal_srng_access_end_reap(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Out of cmd ring entries\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_flush_timeout_list_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    {
        tlv_32_hdr::__bf_set_tlv_tag(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((305 as i32)) as u32));
        tlv_32_hdr::__bf_set_tlv_len(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((36u64)) as u32));
    }
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    qdf_mem_zero((((reo_desc).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((32 as u64)) as u32));
    reo_flush_timeout_list = ((reo_desc) as *mut reo_flush_timeout_list);
    uniform_reo_cmd_header::__bf_set_reo_status_required((((&raw mut (*(reo_flush_timeout_list)).cmd_header)) as *mut uniform_reo_cmd_header), ((((*(cmd)).std).need_status) as u32));
    reo_flush_timeout_list::__bf_set_ac_timout_list(((reo_flush_timeout_list) as *mut reo_flush_timeout_list), (((((*(cmd)).u).fl_tim_list_params).ac_list) as u32));
    reo_flush_timeout_list::__bf_set_minimum_release_desc_count(((reo_flush_timeout_list) as *mut reo_flush_timeout_list), (((((*(cmd)).u).fl_tim_list_params).min_rel_desc) as u32));
    reo_flush_timeout_list::__bf_set_minimum_forward_buf_count(((reo_flush_timeout_list) as *mut reo_flush_timeout_list), (((((*(cmd)).u).fl_tim_list_params).min_fwd_buf) as u32));
    hal_srng_access_end(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
    val = (*(reo_desc).wrapping_offset(((0 as i32)) as isize));
    return ((((val) & ((((65535 as i32)) as u32)))) as i32);
}

// source line 509
unsafe extern "C" fn hal_reo_cmd_update_rx_queue_be(mut hal_ring_hdl: *mut hal_ring_handle, mut hal_soc_hdl: *mut hal_soc_handle, mut cmd: *mut hal_reo_cmd_params) -> i32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut reo_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut val: u32 = 0 as u32;
    let mut p: *mut hal_reo_cmd_update_queue_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_reo_cmd_update_queue_params);
    let mut reo_update_rx_reo_queue: *mut reo_update_rx_reo_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_update_rx_reo_queue);
    p = (((&raw mut ((*(cmd)).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params);
    hal_srng_access_start(hal_soc_hdl, hal_ring_hdl);
    reo_desc = ((hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl)) as *mut u32);
    if (!(!(reo_desc).is_null())) {
        hal_srng_access_end_reap(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Out of cmd ring entries\0".as_ptr()) as *const u8), ((b"hal_reo_cmd_update_rx_queue_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    {
        tlv_32_hdr::__bf_set_tlv_tag(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((339 as i32)) as u32));
        tlv_32_hdr::__bf_set_tlv_len(((((reo_desc) as *mut tlv_32_hdr)) as *mut tlv_32_hdr), (((36u64)) as u32));
    }
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    qdf_mem_zero((((reo_desc).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((32 as u64)) as u32));
    reo_update_rx_reo_queue = ((reo_desc) as *mut reo_update_rx_reo_queue);
    uniform_reo_cmd_header::__bf_set_reo_status_required((((&raw mut (*(reo_update_rx_reo_queue)).cmd_header)) as *mut uniform_reo_cmd_header), ((((*(cmd)).std).need_status) as u32));
    hal_reo_cmd_set_descr_addr_be(reo_desc, (((5 as i32)) as u32), ((*(cmd)).std).addr_lo, ((*(cmd)).std).addr_hi);
    reo_update_rx_reo_queue::__bf_set_update_receive_queue_number(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_rx_queue_num(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_vld(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_vld(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_associated_link_descriptor_counter(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_assoc_link_desc(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_disable_duplicate_detection(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_disable_dup_detect(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_soft_reorder_enable(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_soft_reorder_enab(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_ac(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_ac(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_bar(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_bar(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_rty(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_rty(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_chk_2k_mode(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_chk_2k_mode(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_oor_mode(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_oor_mode(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_ba_window_size(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_ba_window_size(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_pn_check_needed(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_pn_check_needed(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_pn_shall_be_even(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_pn_even(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_pn_shall_be_uneven(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_pn_uneven(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_pn_handling_enable(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_pn_hand_enab(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_pn_size(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_pn_size(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_ignore_ampdu_flag(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_ignore_ampdu(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_svld(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_svld(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_ssn(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_ssn(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_seq_2k_error_detected_flag(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_seq_2k_err_detect(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_pn_valid(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_pn_valid(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_update_pn(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_update_pn(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_receive_queue_number(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_rx_queue_num(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_vld(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_vld(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_associated_link_descriptor_counter(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_assoc_link_desc(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_disable_duplicate_detection(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_disable_dup_detect(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_soft_reorder_enable(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_soft_reorder_enab(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_ac(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_ac(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_bar(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_bar(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_chk_2k_mode(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_chk_2k_mode(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_rty(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_rty(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_oor_mode(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_oor_mode(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_check_needed(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_check_needed(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_shall_be_even(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_even(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_shall_be_uneven(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_uneven(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_handling_enable(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_hand_enab(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_ignore_ampdu_flag(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_ignore_ampdu(((p) as *const hal_reo_cmd_update_queue_params)));
    if ((((hal_reo_cmd_update_queue_params::__bf_get_ba_window_size(((p) as *const hal_reo_cmd_update_queue_params))) as i32)) < ((1 as i32))) {
        hal_reo_cmd_update_queue_params::__bf_set_ba_window_size(((p) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    }
    if ((((hal_reo_cmd_update_queue_params::__bf_get_ba_window_size(((p) as *const hal_reo_cmd_update_queue_params))) as i32)) == ((1 as i32))) {
        { let __bp = ((p) as *mut hal_reo_cmd_update_queue_params); let __old = hal_reo_cmd_update_queue_params::__bf_get_ba_window_size(__bp as *const hal_reo_cmd_update_queue_params); let __nv = (__old).wrapping_add(1); hal_reo_cmd_update_queue_params::__bf_set_ba_window_size(__bp, __nv); __old };
    }
    reo_update_rx_reo_queue::__bf_set_ba_window_size(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), ((((((hal_reo_cmd_update_queue_params::__bf_get_ba_window_size(((p) as *const hal_reo_cmd_update_queue_params))) as i32)).wrapping_sub((1 as i32)))) as u32));
    reo_update_rx_reo_queue::__bf_set_pn_size(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_size(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_svld(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_svld(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_ssn(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_ssn(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_seq_2k_error_detected_flag(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_seq_2k_err_detect(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_error_detected_flag(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_err_detect(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_31_0(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_31_0(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_63_32(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_63_32(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_95_64(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_95_64(((p) as *const hal_reo_cmd_update_queue_params)));
    reo_update_rx_reo_queue::__bf_set_pn_127_96(((reo_update_rx_reo_queue) as *mut reo_update_rx_reo_queue), hal_reo_cmd_update_queue_params::__bf_get_pn_127_96(((p) as *const hal_reo_cmd_update_queue_params)));
    hal_srng_rtpm_access_end(hal_soc_hdl, hal_ring_hdl, (((1 as i32)) as u32));
    val = (*(reo_desc).wrapping_offset(((0 as i32)) as isize));
    return ((((val) & ((((65535 as i32)) as u32)))) as i32);
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_send_cmd_be(mut hal_soc_hdl: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle, mut cmd: u32, mut params: *mut core::ffi::c_void) -> i32 {
    let mut cmd_params: *mut hal_reo_cmd_params = ((params) as *mut hal_reo_cmd_params);
    let mut num: i32 = (0 as i32);
    match ((cmd) as i128) {
        0 => '__kf_sw_1: {
            num = hal_reo_cmd_queue_stats_be(hal_ring_hdl, hal_soc_hdl, cmd_params);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            num = hal_reo_cmd_flush_queue_be(hal_ring_hdl, hal_soc_hdl, cmd_params);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            num = hal_reo_cmd_flush_cache_be(hal_ring_hdl, hal_soc_hdl, cmd_params);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            num = hal_reo_cmd_unblock_cache_be(hal_ring_hdl, hal_soc_hdl, cmd_params);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            num = hal_reo_cmd_flush_timeout_list_be(hal_ring_hdl, hal_soc_hdl, cmd_params);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            num = hal_reo_cmd_update_rx_queue_be(hal_ring_hdl, hal_soc_hdl, cmd_params);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid REO command type: %d\0".as_ptr()) as *const u8), ((b"hal_reo_send_cmd_be\0".as_ptr()) as *const u8), cmd);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return num;
}

// source line 671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_queue_stats_status_be(mut ring_desc: *mut hal_ring_desc, mut st_handle: *mut core::ffi::c_void, mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut st: *mut hal_reo_queue_status = ((st_handle) as *mut hal_reo_queue_status);
    let mut reo_desc: *mut u32 = ((ring_desc) as *mut u32);
    let mut val: u32 = 0 as u32;
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    hal_reo_status_get_header(ring_desc, (285 as i32), (((((&raw mut (*(st)).header)) as *mut hal_reo_status_header)) as *mut core::ffi::c_void), hal_soc);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).ssn = ((((val) & ((((4095 as i32)) as u32)))) as u16);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).curr_idx = ((((((val) & ((((4190208 as i32)) as u32)))) >> (((12 as i32)) as u32))) as u8);
    val = (*(reo_desc).wrapping_offset(((4 as i32)) as isize));
    (*(st)).pn_31_0 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((5 as i32)) as isize));
    (*(st)).pn_63_32 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((6 as i32)) as isize));
    (*(st)).pn_95_64 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((7 as i32)) as isize));
    (*(st)).pn_127_96 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((8 as i32)) as isize));
    (*(st)).last_rx_enq_tstamp = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((9 as i32)) as isize));
    (*(st)).last_rx_deq_tstamp = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((10 as i32)) as isize));
    (*(st)).rx_bitmap_31_0 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((11 as i32)) as isize));
    (*(st)).rx_bitmap_63_32 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((12 as i32)) as isize));
    (*(st)).rx_bitmap_95_64 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((13 as i32)) as isize));
    (*(st)).rx_bitmap_127_96 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((14 as i32)) as isize));
    (*(st)).rx_bitmap_159_128 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((15 as i32)) as isize));
    (*(st)).rx_bitmap_191_160 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((16 as i32)) as isize));
    (*(st)).rx_bitmap_223_192 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((17 as i32)) as isize));
    (*(st)).rx_bitmap_255_224 = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((19 as i32)) as isize));
    (*(st)).curr_mpdu_cnt = ((((val) & ((((127 as i32)) as u32)))) as u8);
    val = (*(reo_desc).wrapping_offset(((19 as i32)) as isize));
    (*(st)).curr_msdu_cnt = ((((((val) & ((4294967168 as u32)))) >> (((7 as i32)) as u32))) as u8);
    val = (*(reo_desc).wrapping_offset(((20 as i32)) as isize));
    (*(st)).fwd_timeout_cnt = ((((((val) & ((((1008 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    val = (*(reo_desc).wrapping_offset(((20 as i32)) as isize));
    (*(st)).fwd_bar_cnt = ((((((val) & ((((64512 as i32)) as u32)))) >> (((10 as i32)) as u32))) as u8);
    val = (*(reo_desc).wrapping_offset(((20 as i32)) as isize));
    (*(st)).dup_cnt = ((((((val) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
    val = (*(reo_desc).wrapping_offset(((21 as i32)) as isize));
    (*(st)).frms_in_order_cnt = ((val) & ((((16777215 as i32)) as u32)));
    val = (*(reo_desc).wrapping_offset(((21 as i32)) as isize));
    (*(st)).bar_rcvd_cnt = ((((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
    val = (*(reo_desc).wrapping_offset(((22 as i32)) as isize));
    (*(st)).mpdu_frms_cnt = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((23 as i32)) as isize));
    (*(st)).msdu_frms_cnt = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((24 as i32)) as isize));
    (*(st)).total_cnt = ((val) & ((4294967295 as u32)));
    val = (*(reo_desc).wrapping_offset(((25 as i32)) as isize));
    (*(st)).late_recv_mpdu_cnt = ((((val) & ((((4095 as i32)) as u32)))) as u16);
    val = (*(reo_desc).wrapping_offset(((20 as i32)) as isize));
    (*(st)).win_jump_2k = ((((val) & ((((15 as i32)) as u32)))) as u8);
    val = (*(reo_desc).wrapping_offset(((25 as i32)) as isize));
    (*(st)).hole_cnt = ((((((val) & ((((268431360 as i32)) as u32)))) >> (((12 as i32)) as u32))) as u16);
}

// source line 870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_flush_queue_status_be(mut ring_desc: *mut hal_ring_desc, mut st_handle: *mut core::ffi::c_void, mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut st: *mut hal_reo_flush_queue_status = ((st_handle) as *mut hal_reo_flush_queue_status);
    let mut reo_desc: *mut u32 = ((ring_desc) as *mut u32);
    let mut val: u32 = 0 as u32;
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    hal_reo_status_get_header(ring_desc, (286 as i32), (((((&raw mut (*(st)).header)) as *mut hal_reo_status_header)) as *mut core::ffi::c_void), hal_soc);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).error = (((val) & ((((1 as i32)) as u32)))) != 0;
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_flush_cache_status_be(mut ring_desc: *mut hal_ring_desc, mut st_handle: *mut core::ffi::c_void, mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut st: *mut hal_reo_flush_cache_status = ((st_handle) as *mut hal_reo_flush_cache_status);
    let mut reo_desc: *mut u32 = ((ring_desc) as *mut u32);
    let mut val: u32 = 0 as u32;
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    hal_reo_status_get_header(ring_desc, (287 as i32), (((((&raw mut (*(st)).header)) as *mut hal_reo_status_header)) as *mut core::ffi::c_void), hal_soc);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).error = (((val) & ((((1 as i32)) as u32)))) != 0;
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).block_error = ((((((val) & ((((6 as i32)) as u32)))) >> (((1 as i32)) as u32))) as u8);
    if (!(((*(st)).block_error) != 0)) {
        __qdf_set_bit((((*(hal_soc)).index) as u32), (((((&raw mut (*(hal_soc)).reo_res_bitmap)) as *mut u8)) as *mut u64));
    }
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).cache_flush_status = (((((val) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) != 0;
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).cache_flush_status_desc_type = ((((((val) & ((((3584 as i32)) as u32)))) >> (((9 as i32)) as u32))) as u8);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).cache_flush_cnt = ((((((val) & ((((66846720 as i32)) as u32)))) >> (((18 as i32)) as u32))) as u8);
}

// source line 959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_unblock_cache_status_be(mut ring_desc: *mut hal_ring_desc, mut hal_soc_hdl: *mut hal_soc_handle, mut st_handle: *mut core::ffi::c_void) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut st: *mut hal_reo_unblk_cache_status = ((st_handle) as *mut hal_reo_unblk_cache_status);
    let mut reo_desc: *mut u32 = ((ring_desc) as *mut u32);
    let mut val: u32 = 0 as u32;
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    hal_reo_status_get_header(ring_desc, (288 as i32), (((((&raw mut (*(st)).header)) as *mut hal_reo_status_header)) as *mut core::ffi::c_void), hal_soc);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).error = (((val) & ((((1 as i32)) as u32)))) != 0;
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).unblock_type = ((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32));
    if (((!((*(st)).error))) && ((((*(st)).unblock_type) == ((0 as u32))))) {
        __qdf_clear_bit((((*(hal_soc)).index) as u32), (((((&raw mut (*(hal_soc)).reo_res_bitmap)) as *mut u8)) as *mut u64));
    }
}

// source line 998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_flush_timeout_list_status_be(mut ring_desc: *mut hal_ring_desc, mut st_handle: *mut core::ffi::c_void, mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut st: *mut hal_reo_flush_timeout_list_status = ((st_handle) as *mut hal_reo_flush_timeout_list_status);
    let mut reo_desc: *mut u32 = ((ring_desc) as *mut u32);
    let mut val: u32 = 0 as u32;
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    hal_reo_status_get_header(ring_desc, (306 as i32), (((((&raw mut (*(st)).header)) as *mut hal_reo_status_header)) as *mut core::ffi::c_void), hal_soc);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).error = (((val) & ((((1 as i32)) as u32)))) != 0;
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).list_empty = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    val = (*(reo_desc).wrapping_offset(((4 as i32)) as isize));
    (*(st)).rel_desc_cnt = ((((val) & ((((65535 as i32)) as u32)))) as u16);
    val = (*(reo_desc).wrapping_offset(((4 as i32)) as isize));
    (*(st)).fwd_buf_cnt = ((((((val) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
}

// source line 1047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_desc_thres_reached_status_be(mut ring_desc: *mut hal_ring_desc, mut st_handle: *mut core::ffi::c_void, mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut st: *mut hal_reo_desc_thres_reached_status = ((st_handle) as *mut hal_reo_desc_thres_reached_status);
    let mut reo_desc: *mut u32 = ((ring_desc) as *mut u32);
    let mut val: u32 = 0 as u32;
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    hal_reo_status_get_header(ring_desc, (307 as i32), (((((&raw mut (*(st)).header)) as *mut hal_reo_status_header)) as *mut core::ffi::c_void), hal_soc);
    val = (*(reo_desc).wrapping_offset(((3 as i32)) as isize));
    (*(st)).thres_index = ((val) & ((((3 as i32)) as u32)));
    val = (*(reo_desc).wrapping_offset(((4 as i32)) as isize));
    (*(st)).link_desc_counter0 = ((val) & ((((16777215 as i32)) as u32)));
    val = (*(reo_desc).wrapping_offset(((5 as i32)) as isize));
    (*(st)).link_desc_counter1 = ((val) & ((((16777215 as i32)) as u32)));
    val = (*(reo_desc).wrapping_offset(((6 as i32)) as isize));
    (*(st)).link_desc_counter2 = ((val) & ((((16777215 as i32)) as u32)));
    val = (*(reo_desc).wrapping_offset(((7 as i32)) as isize));
    (*(st)).link_desc_counter_sum = ((val) & ((((67108863 as i32)) as u32)));
}

// source line 1112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_rx_update_queue_status_be(mut ring_desc: *mut hal_ring_desc, mut st_handle: *mut core::ffi::c_void, mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut st: *mut hal_reo_update_rx_queue_status = ((st_handle) as *mut hal_reo_update_rx_queue_status);
    let mut reo_desc: *mut u32 = ((ring_desc) as *mut u32);
    { let __old = reo_desc; let __nv = __old.wrapping_offset(((1 as u64)) as isize); reo_desc = __nv; __nv };
    hal_reo_status_get_header(ring_desc, (172 as i32), (((((&raw mut (*(st)).header)) as *mut hal_reo_status_header)) as *mut core::ffi::c_void), hal_soc);
}

// source line 1133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_tlv_hdr_size_be() -> u8 {
    return (((4u64)) as u8);
}

