// ===========================================================================
// LAYER 1: Module Core Logic — hal_be_generic_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_generic_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t13_hal_read32_mb"]
    fn hal_read32_mb(hal_soc: *mut hal_soc, offset: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t13_hal_write32_mb"]
    fn hal_write32_mb(hal_soc: *mut hal_soc, offset: u32, value: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut reo_dest_ring_remap: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[3] = (((4 as i32)) as u32);
__init[4] = (((7 as i32)) as u32);
__init[5] = (((8 as i32)) as u32);
__init[6] = (((9 as i32)) as u32);
__init[7] = (((10 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wbm_idle_link_bm_map: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((12 as i32)) as u8);
__init } };
}
pub use __globals::reo_dest_ring_remap;
pub use __globals::wbm_idle_link_bm_map;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_cookie_conversion_reg_cfg_be: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_cookie_conversion_reg_cfg_be ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_reo_ix_remap_value_get_be: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_reo_ix_remap_value_get_be ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_reo_ring_remap_value_get_be: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_reo_ring_remap_value_get_be ; .previous");

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_setup_reo_swap(mut soc: *mut hal_soc) {
}

// source line 83
unsafe extern "C" fn hal_tx_init_data_ring_be(mut hal_soc_hdl: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle) {
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_setup_generic_be(mut soc: *mut hal_soc, mut reoparams: *mut core::ffi::c_void, mut qref_reset: i32) {
    let mut reg_val: u32 = 0 as u32;
    let mut reo_params: *mut hal_reo_params = ((reoparams) as *mut hal_reo_params);
    reg_val = hal_read32_mb(soc, (((10715136 as i32)) as u32));
    hal_reo_config(soc, reg_val, reo_params);
    hal_setup_reo_swap(soc);
    hal_write32_mb(soc, (((10717996 as i32)) as u32), (((100000 as i32)) as u32));
    hal_write32_mb(soc, (((10718000 as i32)) as u32), (((100000 as i32)) as u32));
    hal_write32_mb(soc, (((10718004 as i32)) as u32), (((100000 as i32)) as u32));
    hal_write32_mb(soc, (((10718008 as i32)) as u32), (((40000 as i32)) as u32));
    if (*(reo_params)).rx_hash_enabled {
        hal_write32_mb(soc, (((10715148 as i32)) as u32), (*(reo_params)).remap1);
        __qdf_trace_noop((((70 as i32)) as u32), ((b"HWIO_REO_R0_DESTINATION_RING_CTRL_IX_2_ADDR 0x%x\0".as_ptr()) as *const u8), hal_read32_mb(soc, (((10715148 as i32)) as u32)));
        hal_write32_mb(soc, (((10715152 as i32)) as u32), (*(reo_params)).remap2);
        __qdf_trace_noop((((70 as i32)) as u32), ((b"HWIO_REO_R0_DESTINATION_RING_CTRL_IX_3_ADDR 0x%x\0".as_ptr()) as *const u8), hal_read32_mb(soc, (((10715152 as i32)) as u32)));
    }
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_set_link_desc_addr_be(mut desc: *mut core::ffi::c_void, mut cookie: u32, mut link_desc_paddr: u64, mut bm_id: u8) {
    let mut buf_addr: *mut u32 = ((desc) as *mut u32);
    {
        { let __lp = (((buf_addr).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294967295 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((buf_addr).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((link_desc_paddr) & ((((4294967295 as u32)) as u64)))) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((buf_addr).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((255 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((buf_addr).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((link_desc_paddr) >> (((32 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((buf_addr).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((buf_addr).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((bm_id) as i32)) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((buf_addr).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294963200 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((buf_addr).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((cookie) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
    }
}

// source line 184
unsafe extern "C" fn hal_get_rx_max_ba_window_be(mut tid: i32) -> u16 {
    return (((256 as i32)) as u16);
}

// source line 189
unsafe extern "C" fn hal_get_reo_qdesc_size_be(mut ba_window_size: u32, mut tid: i32) -> u32 {
    if ((tid) != ((16 as i32))) {
        ba_window_size = ((hal_get_rx_max_ba_window_be(tid)) as u32);
    }
    if ((ba_window_size) <= ((((1 as i32)) as u32))) {
        if ((tid) != ((16 as i32))) {
            return (((256 as u64)) as u32);
        } else {
            return (((128u64)) as u32);
        }
    }
    if ((ba_window_size) <= ((((105 as i32)) as u32))) {
        return (((256 as u64)) as u32);
    }
    if ((ba_window_size) <= ((((210 as i32)) as u32))) {
        return (((384 as u64)) as u32);
    }
    return (((512 as u64)) as u32);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_msdu_ext_desc_info_get_ptr_be(mut msdu_details_ptr: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    return (((((((msdu_details_ptr) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut rx_msdu_ext_desc_info)) as *mut core::ffi::c_void);
}

// source line 265
#[inline(always)]
unsafe extern "C" fn hal_wbm2sw_release_source_get(mut hal_desc: *mut core::ffi::c_void, mut dir: u32) -> u32 {
    return (((*((((hal_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((7 as i32)) as u32)));
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_tx_comp_get_buffer_source_generic_be(mut hal_desc: *mut core::ffi::c_void) -> u32 {
    return hal_wbm2sw_release_source_get(hal_desc, (((1 as i32)) as u32));
}

// source line 285
unsafe extern "C" fn hal_tx_comp_get_release_reason_generic_be(mut hal_desc: *mut core::ffi::c_void) -> u8 {
    let mut comp_desc: u32 = (*((((((hal_desc) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32)));
    return ((((((comp_desc) & ((((122880 as i32)) as u32)))) >> (((13 as i32)) as u32))) as u8);
}

// source line 303
unsafe extern "C" fn hal_get_wbm_internal_error_generic_be(mut hal_desc: *mut core::ffi::c_void) -> u8 {
    let mut comp_desc: u32 = (*((((((hal_desc) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32)));
    return ((((((comp_desc) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) as u8);
}

// source line 323
unsafe extern "C" fn hal_rx_wbm_err_src_get_be(mut ring_desc: *mut hal_ring_desc) -> u32 {
    return hal_wbm2sw_release_source_get(((ring_desc) as *mut core::ffi::c_void), (0 as u32));
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_ret_buf_manager_get_be(mut ring_desc: *mut hal_ring_desc) -> u8 {
    return (((((((*((((ring_desc) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_wbm_err_info_get_generic_be(mut wbm_desc: *mut core::ffi::c_void, mut wbm_er_info1: *mut core::ffi::c_void) {
    let mut wbm_er_info: *mut hal_wbm_err_desc_info = ((wbm_er_info1) as *mut hal_wbm_err_desc_info);
    hal_wbm_err_desc_info::__bf_set_wbm_err_src(((wbm_er_info) as *mut hal_wbm_err_desc_info), hal_rx_wbm_err_src_get_be(((wbm_desc) as *mut hal_ring_desc)));
    hal_wbm_err_desc_info::__bf_set_reo_psh_rsn(((wbm_er_info) as *mut hal_wbm_err_desc_info), (((((*((((wbm_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((50331648 as i32)) as u32)))) >> (((24 as i32)) as u32)));
    hal_wbm_err_desc_info::__bf_set_reo_err_code(((wbm_er_info) as *mut hal_wbm_err_desc_info), (((((*((((wbm_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((2080374784 as i32)) as u32)))) >> (((26 as i32)) as u32)));
    hal_wbm_err_desc_info::__bf_set_rxdma_psh_rsn(((wbm_er_info) as *mut hal_wbm_err_desc_info), (((((*((((wbm_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((393216 as i32)) as u32)))) >> (((17 as i32)) as u32)));
    hal_wbm_err_desc_info::__bf_set_rxdma_err_code(((wbm_er_info) as *mut hal_wbm_err_desc_info), (((((*((((wbm_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((16252928 as i32)) as u32)))) >> (((19 as i32)) as u32)));
}

// source line 373
unsafe extern "C" fn hal_rx_reo_buf_paddr_get_be(mut rx_desc: *mut hal_ring_desc, mut buf_info: *mut hal_buf_info) {
    let mut reo_ring: *mut reo_destination_ring = ((rx_desc) as *mut reo_destination_ring);
    (*(buf_info)).paddr = (((((((*(((((((&raw mut (*(reo_ring)).buf_or_link_desc_addr_info)) as *mut buffer_addr_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294967295 as u32)))) as u64)) | ((((((((*(((((((&raw mut (*(reo_ring)).buf_or_link_desc_addr_info)) as *mut buffer_addr_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u64)) << (((32 as i32)) as u32))));
    (*(buf_info)).sw_cookie = (((((*(((((((&raw mut (*(reo_ring)).buf_or_link_desc_addr_info)) as *mut buffer_addr_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((4294963200 as u32)))) >> (((12 as i32)) as u32));
}

// source line 385
unsafe extern "C" fn hal_rx_msdu_link_desc_set_be(mut hal_soc_hdl: *mut hal_soc_handle, mut src_srng_desc: *mut core::ffi::c_void, mut buf_addr_info: *mut hal_buff_addrinfo, mut bm_action: u8) {
    let mut wbm_rel_srng: *mut wbm_release_ring = ((src_srng_desc) as *mut wbm_release_ring);
    let mut addr_31_0: u32 = 0 as u32;
    let mut addr_39_32: u8 = 0 as u8;
    (*(wbm_rel_srng)).released_buff_or_desc_addr_info = (*(((buf_addr_info) as *mut buffer_addr_info)));
    addr_31_0 = buffer_addr_info::__bf_get_buffer_addr_31_0((((&raw mut (*(wbm_rel_srng)).released_buff_or_desc_addr_info)) as *const buffer_addr_info));
    addr_39_32 = ((buffer_addr_info::__bf_get_buffer_addr_39_32((((&raw mut (*(wbm_rel_srng)).released_buff_or_desc_addr_info)) as *const buffer_addr_info))) as u8);
    {
        { let __lp = (((((src_srng_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((((src_srng_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((src_srng_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((56 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((((src_srng_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((bm_action) as i32)) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((src_srng_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((448 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (((((src_srng_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if core::hint::unlikely((((!((addr_31_0) != 0))) && ((!((addr_39_32) != 0))))) {
        hal_dump_wbm_rel_desc(src_srng_desc);
        {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"hal_rx_msdu_link_desc_set_be\0".as_ptr()) as *const u8), ((b"cmn/hal/wifi3.0/be/hal_be_generic_api.c\0".as_ptr()) as *mut u8), (426 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
    }
}

// source line 439
unsafe extern "C" fn hal_rx_buf_cookie_rbm_get_be(mut buf_addr_info_hdl: *mut u32, mut buf_info_hdl: *mut hal_buf_info) {
    let mut buf_info: *mut hal_buf_info = buf_info_hdl;
    let mut buf_addr_info: *mut buffer_addr_info = ((buf_addr_info_hdl) as *mut buffer_addr_info);
    (*(buf_info)).sw_cookie = (((((*((((buf_addr_info) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((4294963200 as u32)))) >> (((12 as i32)) as u32));
    (*(buf_info)).rbm = hal_rx_ret_buf_manager_get_be(((buf_addr_info) as *mut hal_ring_desc));
}

// source line 462
#[inline(always)]
unsafe extern "C" fn hal_rx_en_mcast_fp_data_filter_generic_be() -> bool {
    return ((1 as i32)) != 0;
}

// source line 477
#[inline(always)]
unsafe extern "C" fn hal_rxdma_buff_addr_info_set_be(mut rxdma_entry: *mut core::ffi::c_void, mut paddr: u64, mut cookie: u32, mut manager: u8) {
    let mut paddr_lo: u32 = ((((paddr) & ((((4294967295 as u32)) as u64)))) as u32);
    let mut paddr_hi: u32 = ((((((paddr) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
    (*((((rxdma_entry) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) = ((paddr_lo) & ((4294967295 as u32)));
    (*((((rxdma_entry) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) = ((paddr_hi) & ((((255 as i32)) as u32)));
    { let __lp = ((((rxdma_entry) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294963200 as u32))))); *__lp = __nv; __nv };
    { let __lp = ((((rxdma_entry) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((cookie) << (((12 as i32)) as u32))) & ((4294963200 as u32))))); *__lp = __nv; __nv };
    { let __lp = ((((rxdma_entry) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((rxdma_entry) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((manager) as i32)) << (((8 as i32)) as u32))) & ((3840 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 496
unsafe extern "C" fn hal_rx_get_reo_error_code_be(mut rx_desc: *mut hal_ring_desc) -> u32 {
    let mut reo_desc: *mut reo_destination_ring = ((rx_desc) as *mut reo_destination_ring);
    return (((((*((((reo_desc) as *mut u32)).wrapping_offset(((7 as i32)) as isize)))) & ((((248 as i32)) as u32)))) >> (((3 as i32)) as u32));
}

// source line 512
unsafe extern "C" fn hal_gen_reo_remap_val_generic_be(mut remap_reg: u32, mut ix0_map: *mut u8) -> u32 {
    let mut ix_val: u32 = (0 as u32);
    match ((remap_reg) as i128) {
        0 => '__kf_sw_1: {
            ix_val = (((((((((((((((((((*(ix0_map).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(ix0_map).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((12 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((20 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ix_val = (((((((((((((((((((*(ix0_map).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(ix0_map).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((12 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((20 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) | ((((((*(ix0_map).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ix_val;
}

// source line 545
unsafe extern "C" fn hal_rx_err_status_get_be(mut rx_desc: *mut hal_ring_desc) -> u8 {
    return (((((((*((((rx_desc) as *mut u32)).wrapping_offset(((7 as i32)) as isize)))) & ((((6 as i32)) as u32)))) >> (((1 as i32)) as u32))) as u8);
}

// source line 550
unsafe extern "C" fn hal_reo_status_update_be(mut hal_soc_hdl: *mut hal_soc_handle, mut reo_desc: *mut hal_ring_desc, mut st_handle: *mut core::ffi::c_void, mut tlv: u32, mut num_ref: *mut i32) -> u32 {
    let mut reo_status_ref: *mut hal_reo_status = ((st_handle) as *mut hal_reo_status);
    match ((tlv) as i128) {
        285 => '__kf_sw_1: {
            hal_reo_queue_stats_status_be(reo_desc, (((((&raw mut (*(reo_status_ref)).queue_status)) as *mut hal_reo_queue_status)) as *mut core::ffi::c_void), hal_soc_hdl);
            (*(num_ref)) = (((((*(reo_status_ref)).queue_status).header).cmd_num) as i32);
            break '__kf_sw_1;
        },
        286 => '__kf_sw_1: {
            hal_reo_flush_queue_status_be(reo_desc, (((((&raw mut (*(reo_status_ref)).fl_queue_status)) as *mut hal_reo_flush_queue_status)) as *mut core::ffi::c_void), hal_soc_hdl);
            (*(num_ref)) = (((((*(reo_status_ref)).fl_queue_status).header).cmd_num) as i32);
            break '__kf_sw_1;
        },
        287 => '__kf_sw_1: {
            hal_reo_flush_cache_status_be(reo_desc, (((((&raw mut (*(reo_status_ref)).fl_cache_status)) as *mut hal_reo_flush_cache_status)) as *mut core::ffi::c_void), hal_soc_hdl);
            (*(num_ref)) = (((((*(reo_status_ref)).fl_cache_status).header).cmd_num) as i32);
            break '__kf_sw_1;
        },
        288 => '__kf_sw_1: {
            hal_reo_unblock_cache_status_be(reo_desc, hal_soc_hdl, (((((&raw mut (*(reo_status_ref)).unblk_cache_status)) as *mut hal_reo_unblk_cache_status)) as *mut core::ffi::c_void));
            (*(num_ref)) = (((((*(reo_status_ref)).unblk_cache_status).header).cmd_num) as i32);
            break '__kf_sw_1;
        },
        306 => '__kf_sw_1: {
            hal_reo_flush_timeout_list_status_be(reo_desc, (((((&raw mut (*(reo_status_ref)).fl_timeout_status)) as *mut hal_reo_flush_timeout_list_status)) as *mut core::ffi::c_void), hal_soc_hdl);
            (*(num_ref)) = (((((*(reo_status_ref)).fl_timeout_status).header).cmd_num) as i32);
            break '__kf_sw_1;
        },
        307 => '__kf_sw_1: {
            hal_reo_desc_thres_reached_status_be(reo_desc, (((((&raw mut (*(reo_status_ref)).thres_status)) as *mut hal_reo_desc_thres_reached_status)) as *mut core::ffi::c_void), hal_soc_hdl);
            (*(num_ref)) = (((((*(reo_status_ref)).thres_status).header).cmd_num) as i32);
            break '__kf_sw_1;
        },
        172 => '__kf_sw_1: {
            hal_reo_rx_update_queue_status_be(reo_desc, (((((&raw mut (*(reo_status_ref)).rx_queue_status)) as *mut hal_reo_update_rx_queue_status)) as *mut core::ffi::c_void), hal_soc_hdl);
            (*(num_ref)) = (((((*(reo_status_ref)).rx_queue_status).header).cmd_num) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((134 as i32)) as u32), (((3 as i32)) as u32), ((b"hal_soc %pK: no handler for TLV:%d\0".as_ptr()) as *const u8), hal_soc_hdl, tlv);
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 615
unsafe extern "C" fn hal_rx_reo_buf_type_get_be(mut rx_desc: *mut hal_ring_desc) -> u8 {
    return (((((*((((rx_desc) as *mut u32)).wrapping_offset(((7 as i32)) as isize)))) & ((((1 as i32)) as u32)))) as u8);
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_cookie_conversion_reg_cfg_be(mut hal_soc_hdl: *mut hal_soc_handle, mut cc_cfg: *mut hal_hw_cc_config) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    (((*((*(hal_soc)).ops)).hal_cookie_conversion_reg_cfg_be).unwrap_unchecked())(hal_soc_hdl, cc_cfg);
}

// source line 633
#[inline(always)]
unsafe extern "C" fn hal_msdu_desc_info_set_be(mut hal_soc_hdl: *mut hal_soc_handle, mut msdu_desc: *mut core::ffi::c_void, mut dst_ind: u32, mut nbuf_len: u32) {
    let mut msdu_desc_info: *mut rx_msdu_desc_info = ((msdu_desc) as *mut rx_msdu_desc_info);
    let mut msdu_ext_desc_info: *mut rx_msdu_ext_desc_info = (((msdu_desc_info).wrapping_offset(((1 as i32)) as isize)) as *mut rx_msdu_ext_desc_info);
    { let __lp = ((((((msdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((msdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((msdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((msdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((nbuf_len) << (((3 as i32)) as u32))) & ((((131064 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = ((((((msdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((262144 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((msdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((524288 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((msdu_ext_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | (((dst_ind) & ((((31 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 659
#[inline(always)]
unsafe extern "C" fn hal_mpdu_desc_info_set_be(mut hal_soc_hdl: *mut hal_soc_handle, mut ent_desc: *mut core::ffi::c_void, mut mpdu_desc: *mut core::ffi::c_void, mut seq_no: u32) {
    let mut mpdu_desc_info: *mut rx_mpdu_desc_info = ((mpdu_desc) as *mut rx_mpdu_desc_info);
    let mut desc: *mut u8 = ((ent_desc) as *mut u8);
    { let __lp = ((((desc).wrapping_offset(((24 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((seq_no) << (((19 as i32)) as u32))) & ((((2146959360 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = ((((((mpdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((mpdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((mpdu_desc_info) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
}

// source line 689
#[inline(always)]
unsafe extern "C" fn hal_rx_msdu_reo_dst_ind_get_be(mut hal_soc_hdl: *mut hal_soc_handle, mut msdu_link_desc: *mut core::ffi::c_void) -> u32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut msdu_details: *mut rx_msdu_details = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_msdu_details);
    let mut msdu_desc_info: *mut rx_msdu_desc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_msdu_desc_info);
    let mut msdu_link: *mut rx_msdu_link = ((msdu_link_desc) as *mut rx_msdu_link);
    let mut dst_ind: u32 = 0 as u32;
    msdu_details = ((hal_rx_link_desc_msdu0_ptr(((msdu_link) as *mut core::ffi::c_void), hal_soc)) as *mut rx_msdu_details);
    msdu_desc_info = ((hal_rx_msdu_ext_desc_info_get_ptr(((((((msdu_details).wrapping_offset(((0 as i32)) as isize))) as *mut rx_msdu_details)) as *mut core::ffi::c_void), hal_soc)) as *mut rx_msdu_desc_info);
    dst_ind = (((*((((msdu_desc_info) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((31 as i32)) as u32)));
    return dst_ind;
}

// source line 708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_ix_remap_value_get_be(mut hal_soc_hdl: *mut hal_soc_handle, mut rx_ring_mask: u8) -> u32 {
    let mut num_rings: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut ring_remap_arr: [u32; 8] = { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut reo_remap_val: u32 = (0 as u32);
    let mut ring_idx: u32 = (0 as u32);
    let mut ix_map: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    '__kf_loop_1: while ((i) < ((((8 as i32)) as u32))) {
        if (((((rx_ring_mask) as i32)) & ((((1 as i32)) << ((i) as u32))))) != 0 {
            (*((((&raw mut (ring_remap_arr))) as *mut u32)).wrapping_offset((num_rings) as isize)) = (*((((&raw mut (reo_dest_ring_remap))) as *mut u32)).wrapping_offset((i) as isize));
            { let __old = num_rings; let __nv = (__old).wrapping_add(1); num_rings = __nv; __old };
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_2; }
            if (rx_ring_mask) != 0 {
                (*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset((i) as isize)) = (((*((((&raw mut (ring_remap_arr))) as *mut u32)).wrapping_offset((ring_idx) as isize))) as u8);
                ring_idx = { let __a: u32 = ((ring_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = num_rings; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            } else {
                (*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset((i) as isize)) = (((5 as i32)) as u8);
            }
        }
    }
    reo_remap_val = (((((((((((((((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))))) | ((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((12 as i32)) as u32))))) | ((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((20 as i32)) as u32))))) | ((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) | ((((((*((((&raw mut (ix_map))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) as u32);
    return reo_remap_val;
}

// source line 751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_ring_remap_value_get_be(mut rx_ring_id: u8) -> u8 {
    if ((((rx_ring_id) as i32)) >= ((8 as i32))) {
        return (((5 as i32)) as u8);
    }
    return (((*((((&raw mut (reo_dest_ring_remap))) as *mut u32)).wrapping_offset((rx_ring_id) as isize))) as u8);
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_idle_link_bm_id_be(mut chip_id: u8) -> u8 {
    if ((((chip_id) as i32)) >= ((4 as i32))) {
        return (0 as u8);
    }
    return (*((((&raw mut (wbm_idle_link_bm_map))) as *mut u8)).wrapping_offset((chip_id) as isize));
}

// source line 772
#[inline(always)]
unsafe extern "C" fn hal_rx_wbm_rel_buf_paddr_get_be(mut rx_desc: *mut hal_ring_desc, mut buf_info: *mut hal_buf_info) {
    if (hal_rx_wbm_get_cookie_convert_done(((rx_desc) as *mut core::ffi::c_void))) != 0 {
        (*(buf_info)).paddr = ((((((core::ptr::read_volatile(((((rx_desc) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) as *const u32)) & ((4294967295 as u32)))) as u64)) | (((((((core::ptr::read_volatile(((((rx_desc) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) as *const u32)) & ((((255 as i32)) as u32)))) as u64)) << (((32 as i32)) as u32))));
    } else {
        (*(buf_info)).paddr = (((((((*(((((((&raw mut (*(((rx_desc) as *mut wbm_release_ring_rx))).released_buff_or_desc_addr_info)) as *mut buffer_addr_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294967295 as u32)))) as u64)) | ((((((((*(((((((&raw mut (*(((rx_desc) as *mut wbm_release_ring_rx))).released_buff_or_desc_addr_info)) as *mut buffer_addr_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u64)) << (((32 as i32)) as u32))));
    }
}

// source line 927
#[inline(always)]
unsafe extern "C" fn hal_rx_get_phy_ppdu_id_size_be() -> u8 {
    return (((8u64)) as u8);
}

// source line 945
#[inline(always)]
unsafe extern "C" fn hal_rx_msdu_stats_tlv_resolve_be(mut first_msdu_tlv: *mut u8, mut last_msdu_tlv: *mut u8) -> *mut u8 {
    return last_msdu_tlv;
}

// source line 951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_hw_txrx_default_ops_attach_be(mut hal_soc: *mut hal_soc) {
    (*((*(hal_soc)).ops)).hal_get_reo_qdesc_size = Some(hal_get_reo_qdesc_size_be);
    (*((*(hal_soc)).ops)).hal_get_rx_max_ba_window = Some(hal_get_rx_max_ba_window_be);
    (*((*(hal_soc)).ops)).hal_set_link_desc_addr = Some(hal_set_link_desc_addr_be);
    (*((*(hal_soc)).ops)).hal_tx_init_data_ring = Some(hal_tx_init_data_ring_be);
    (*((*(hal_soc)).ops)).hal_get_reo_reg_base_offset = Some(hal_get_reo_reg_base_offset_be);
    (*((*(hal_soc)).ops)).hal_reo_setup = Some(hal_reo_setup_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_reo_buf_paddr_get = Some(hal_rx_reo_buf_paddr_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_link_desc_set = Some(hal_rx_msdu_link_desc_set_be);
    (*((*(hal_soc)).ops)).hal_rx_buf_cookie_rbm_get = Some(hal_rx_buf_cookie_rbm_get_be);
    (*((*(hal_soc)).ops)).hal_rx_ret_buf_manager_get = Some(hal_rx_ret_buf_manager_get_be);
    (*((*(hal_soc)).ops)).hal_rxdma_buff_addr_info_set = Some(hal_rxdma_buff_addr_info_set_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_flags_get = Some(hal_rx_msdu_flags_get_be);
    (*((*(hal_soc)).ops)).hal_rx_get_reo_error_code = Some(hal_rx_get_reo_error_code_be);
    (*((*(hal_soc)).ops)).hal_gen_reo_remap_val = Some(hal_gen_reo_remap_val_generic_be);
    (*((*(hal_soc)).ops)).hal_tx_comp_get_buffer_source = Some(hal_tx_comp_get_buffer_source_generic_be);
    (*((*(hal_soc)).ops)).hal_tx_comp_get_release_reason = Some(hal_tx_comp_get_release_reason_generic_be);
    (*((*(hal_soc)).ops)).hal_get_wbm_internal_error = Some(hal_get_wbm_internal_error_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_desc_info_get = Some(hal_rx_mpdu_desc_info_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_stats_tlv_resolve = Some(hal_rx_msdu_stats_tlv_resolve_be);
    (*((*(hal_soc)).ops)).hal_rx_err_status_get = Some(hal_rx_err_status_get_be);
    (*((*(hal_soc)).ops)).hal_rx_reo_buf_type_get = Some(hal_rx_reo_buf_type_get_be);
    (*((*(hal_soc)).ops)).hal_rx_wbm_err_src_get = Some(hal_rx_wbm_err_src_get_be);
    (*((*(hal_soc)).ops)).hal_rx_wbm_rel_buf_paddr_get = Some(hal_rx_wbm_rel_buf_paddr_get_be);
    (*((*(hal_soc)).ops)).hal_reo_send_cmd = Some(hal_reo_send_cmd_be);
    (*((*(hal_soc)).ops)).hal_reo_qdesc_setup = Some(hal_reo_qdesc_setup_be);
    (*((*(hal_soc)).ops)).hal_reo_status_update = Some(hal_reo_status_update_be);
    (*((*(hal_soc)).ops)).hal_get_tlv_hdr_size = Some(hal_get_tlv_hdr_size_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_reo_dst_ind_get = Some(hal_rx_msdu_reo_dst_ind_get_be);
    (*((*(hal_soc)).ops)).hal_get_idle_link_bm_id = Some(hal_get_idle_link_bm_id_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_ext_desc_info_get_ptr = Some(hal_rx_msdu_ext_desc_info_get_ptr_be);
    (*((*(hal_soc)).ops)).hal_msdu_desc_info_set = Some(hal_msdu_desc_info_set_be);
    (*((*(hal_soc)).ops)).hal_mpdu_desc_info_set = Some(hal_mpdu_desc_info_set_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_get_pn_num = Some(hal_rx_tlv_get_pn_num_be);
    (*((*(hal_soc)).ops)).hal_set_reo_ent_desc_reo_dest_ind = Some(hal_set_reo_ent_desc_reo_dest_ind_be);
    (*((*(hal_soc)).ops)).hal_get_reo_ent_desc_qdesc_addr = Some(hal_get_reo_ent_desc_qdesc_addr_be);
    (*((*(hal_soc)).ops)).hal_rx_en_mcast_fp_data_filter = Some(hal_rx_en_mcast_fp_data_filter_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_get_phy_ppdu_id_size = Some(hal_rx_get_phy_ppdu_id_size_be);
    (*((*(hal_soc)).ops)).hal_rx_phy_legacy_get_rssi = Some(hal_rx_phy_legacy_get_rssi_be);
    (*((*(hal_soc)).ops)).hal_rx_parse_eht_sig_hdr = Some(hal_rx_parse_eht_sig_hdr_be);
    (*((*(hal_soc)).ops)).hal_rx_ru_info_details = Some(hal_rx_ru_info_details_be);
    (*((*(hal_soc)).ops)).hal_rx_proc_phyrx_all_sigb_tlv = Some(hal_rx_proc_phyrx_all_sigb_tlv_be);
}

