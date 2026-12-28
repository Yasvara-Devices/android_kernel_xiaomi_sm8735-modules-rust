// ===========================================================================
// LAYER 1: Module Core Logic — hal_reo
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_reo.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_reo_init_cmd_ring: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_reo_init_cmd_ring ; .previous");

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_init_cmd_ring(mut hal_soc_hdl: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle) {
    let mut cmd_num: i32 = 0 as i32;
    let mut desc_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut srng_params: hal_srng_params = core::mem::zeroed::<hal_srng_params>();
    let mut desc_size: u32 = 0 as u32;
    let mut num_desc: u32 = 0 as u32;
    let mut soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut tlv_hdr_size: u8 = 0 as u8;
    hal_get_srng_params(hal_soc_hdl, hal_ring_hdl, (((&raw mut (srng_params))) as *mut hal_srng_params));
    desc_addr = (((srng_params).ring_base_vaddr) as *mut u32);
    tlv_hdr_size = hal_get_tlv_hdr_size(hal_soc_hdl);
    { let __old = desc_addr; let __nv = __old.wrapping_offset((((((tlv_hdr_size) as i32)) >> (((2 as i32)) as u32))) as isize); desc_addr = __nv; __nv };
    desc_size = ((hal_srng_get_entrysize(((soc) as *mut core::ffi::c_void), (3 as i32))) >> (((2 as i32)) as u32));
    num_desc = (srng_params).num_entries;
    cmd_num = (1 as i32);
    '__kf_loop_1: while (num_desc) != 0 {
        {
            { let __lp = (((desc_addr).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65535 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = (((desc_addr).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((cmd_num) as u32))); *__lp = __nv; __nv };
        }
        { let __old = desc_addr; let __nv = __old.wrapping_offset((desc_size) as isize); desc_addr = __nv; __nv };
        { let __old = num_desc; let __nv = (__old).wrapping_sub(1); num_desc = __nv; __old };
        { let __old = cmd_num; let __nv = (__old).wrapping_add(1); cmd_num = __nv; __old };
    }
    (*(soc)).reo_res_bitmap = (0 as u8);
}

