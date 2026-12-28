// ===========================================================================
// LAYER 1: Module Core Logic — ipahal_fltrt
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipahal/ipahal_fltrt.c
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
    pub static ipa3_0_ofst_meq32: [i32; 2] = unsafe { { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (5 as i32);
__init[1] = (6 as i32);
__init } };
    pub static ipa3_0_ofst_meq128: [i32; 2] = unsafe { { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (3 as i32);
__init[1] = (4 as i32);
__init } };
    pub static ipa3_0_ihl_ofst_rng16: [i32; 2] = unsafe { { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (10 as i32);
__init[1] = (11 as i32);
__init } };
    pub static ipa3_0_ihl_ofst_meq32: [i32; 2] = unsafe { { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (7 as i32);
__init[1] = (8 as i32);
__init } };
    pub static mut ipahal_fltrt_objs: [ipahal_fltrt_obj; 26] = unsafe { { let mut __init: [ipahal_fltrt_obj; 26] = core::mem::zeroed();
__init[10].support_hash = ((1 as i32)) != 0;
__init[10].tbl_width = (((8 as i32)) as u32);
__init[10].sysaddr_alignment = (((127 as i32)) as u32);
__init[10].lcladdr_alignment = (((7 as i32)) as u32);
__init[10].blk_sz_alignment = (((127 as i32)) as u32);
__init[10].rule_start_alignment = (((7 as i32)) as u32);
__init[10].tbl_hdr_width = (((8 as i32)) as u32);
__init[10].tbl_addr_mask = (((127 as i32)) as u32);
__init[10].rule_max_prio = (0 as i32);
__init[10].rule_min_prio = (1023 as i32);
__init[10].low_rule_id = (((1 as i32)) as u32);
__init[10].rule_id_bit_len = (((10 as i32)) as u32);
__init[10].rule_buf_size = (((256 as i32)) as u32);
__init[10].write_val_to_hdr = Some(ipa_write_64);
__init[10].create_flt_bitmap = Some(ipa_fltrt_create_flt_bitmap);
__init[10].create_tbl_addr = Some(ipa_fltrt_create_tbl_addr);
__init[10].parse_tbl_addr = Some(ipa_fltrt_parse_tbl_addr);
__init[10].rt_generate_hw_rule = Some(ipa_rt_gen_hw_rule);
__init[10].flt_generate_hw_rule = Some(ipa_flt_gen_hw_rule);
__init[10].flt_generate_eq = Some(ipa_flt_generate_eq);
__init[10].rt_parse_hw_rule = Some(ipa_rt_parse_hw_rule);
__init[10].flt_parse_hw_rule = Some(ipa_flt_parse_hw_rule);
__init[10].eq_bitfield[0] = (0 as u8);
__init[10].eq_bitfield[1] = (((1 as i32)) as u8);
__init[10].eq_bitfield[2] = (((2 as i32)) as u8);
__init[10].eq_bitfield[3] = (((3 as i32)) as u8);
__init[10].eq_bitfield[4] = (((4 as i32)) as u8);
__init[10].eq_bitfield[5] = (((5 as i32)) as u8);
__init[10].eq_bitfield[6] = (((6 as i32)) as u8);
__init[10].eq_bitfield[7] = (((7 as i32)) as u8);
__init[10].eq_bitfield[8] = (((8 as i32)) as u8);
__init[10].eq_bitfield[9] = (((9 as i32)) as u8);
__init[10].eq_bitfield[10] = (((10 as i32)) as u8);
__init[10].eq_bitfield[11] = (((11 as i32)) as u8);
__init[10].eq_bitfield[12] = (((12 as i32)) as u8);
__init[10].eq_bitfield[13] = (((13 as i32)) as u8);
__init[10].eq_bitfield[14] = (((14 as i32)) as u8);
__init[10].eq_bitfield[15] = (((15 as i32)) as u8);
__init[10].eq_bitfield[16] = (((255 as i32)) as u8);
__init[10].prefetech_buf_size = (((256 as i32)) as u32);
__init[14].support_hash = ((1 as i32)) != 0;
__init[14].tbl_width = (((8 as i32)) as u32);
__init[14].sysaddr_alignment = (((127 as i32)) as u32);
__init[14].lcladdr_alignment = (((7 as i32)) as u32);
__init[14].blk_sz_alignment = (((127 as i32)) as u32);
__init[14].rule_start_alignment = (((7 as i32)) as u32);
__init[14].tbl_hdr_width = (((8 as i32)) as u32);
__init[14].tbl_addr_mask = (((127 as i32)) as u32);
__init[14].rule_max_prio = (0 as i32);
__init[14].rule_min_prio = (1023 as i32);
__init[14].low_rule_id = (((1 as i32)) as u32);
__init[14].rule_id_bit_len = (((10 as i32)) as u32);
__init[14].rule_buf_size = (((256 as i32)) as u32);
__init[14].write_val_to_hdr = Some(ipa_write_64);
__init[14].create_flt_bitmap = Some(ipa_fltrt_create_flt_bitmap);
__init[14].create_tbl_addr = Some(ipa_fltrt_create_tbl_addr);
__init[14].parse_tbl_addr = Some(ipa_fltrt_parse_tbl_addr);
__init[14].rt_generate_hw_rule = Some(ipa_rt_gen_hw_rule);
__init[14].flt_generate_hw_rule = Some(ipa_flt_gen_hw_rule_ipav4);
__init[14].flt_generate_eq = Some(ipa_flt_generate_eq);
__init[14].rt_parse_hw_rule = Some(ipa_rt_parse_hw_rule);
__init[14].flt_parse_hw_rule = Some(ipa_flt_parse_hw_rule_ipav4);
__init[14].eq_bitfield[0] = (0 as u8);
__init[14].eq_bitfield[1] = (((1 as i32)) as u8);
__init[14].eq_bitfield[2] = (((2 as i32)) as u8);
__init[14].eq_bitfield[3] = (((3 as i32)) as u8);
__init[14].eq_bitfield[4] = (((4 as i32)) as u8);
__init[14].eq_bitfield[5] = (((5 as i32)) as u8);
__init[14].eq_bitfield[6] = (((6 as i32)) as u8);
__init[14].eq_bitfield[7] = (((7 as i32)) as u8);
__init[14].eq_bitfield[8] = (((8 as i32)) as u8);
__init[14].eq_bitfield[9] = (((9 as i32)) as u8);
__init[14].eq_bitfield[10] = (((10 as i32)) as u8);
__init[14].eq_bitfield[11] = (((11 as i32)) as u8);
__init[14].eq_bitfield[12] = (((12 as i32)) as u8);
__init[14].eq_bitfield[13] = (((13 as i32)) as u8);
__init[14].eq_bitfield[14] = (((14 as i32)) as u8);
__init[14].eq_bitfield[15] = (((15 as i32)) as u8);
__init[14].eq_bitfield[16] = (((255 as i32)) as u8);
__init[14].prefetech_buf_size = (((256 as i32)) as u32);
__init[16].support_hash = ((0 as i32)) != 0;
__init[16].tbl_width = (((8 as i32)) as u32);
__init[16].sysaddr_alignment = (((127 as i32)) as u32);
__init[16].lcladdr_alignment = (((7 as i32)) as u32);
__init[16].blk_sz_alignment = (((127 as i32)) as u32);
__init[16].rule_start_alignment = (((7 as i32)) as u32);
__init[16].tbl_hdr_width = (((8 as i32)) as u32);
__init[16].tbl_addr_mask = (((127 as i32)) as u32);
__init[16].rule_max_prio = (0 as i32);
__init[16].rule_min_prio = (1023 as i32);
__init[16].low_rule_id = (((1 as i32)) as u32);
__init[16].rule_id_bit_len = (((10 as i32)) as u32);
__init[16].rule_buf_size = (((256 as i32)) as u32);
__init[16].write_val_to_hdr = Some(ipa_write_64);
__init[16].create_flt_bitmap = Some(ipa_fltrt_create_flt_bitmap);
__init[16].create_tbl_addr = Some(ipa_fltrt_create_tbl_addr);
__init[16].parse_tbl_addr = Some(ipa_fltrt_parse_tbl_addr);
__init[16].rt_generate_hw_rule = Some(ipa_rt_gen_hw_rule);
__init[16].flt_generate_hw_rule = Some(ipa_flt_gen_hw_rule_ipav4);
__init[16].flt_generate_eq = Some(ipa_flt_generate_eq);
__init[16].rt_parse_hw_rule = Some(ipa_rt_parse_hw_rule);
__init[16].flt_parse_hw_rule = Some(ipa_flt_parse_hw_rule_ipav4);
__init[16].eq_bitfield[0] = (0 as u8);
__init[16].eq_bitfield[1] = (((1 as i32)) as u8);
__init[16].eq_bitfield[2] = (((2 as i32)) as u8);
__init[16].eq_bitfield[3] = (((3 as i32)) as u8);
__init[16].eq_bitfield[4] = (((4 as i32)) as u8);
__init[16].eq_bitfield[5] = (((5 as i32)) as u8);
__init[16].eq_bitfield[6] = (((6 as i32)) as u8);
__init[16].eq_bitfield[7] = (((7 as i32)) as u8);
__init[16].eq_bitfield[8] = (((8 as i32)) as u8);
__init[16].eq_bitfield[9] = (((9 as i32)) as u8);
__init[16].eq_bitfield[10] = (((10 as i32)) as u8);
__init[16].eq_bitfield[11] = (((11 as i32)) as u8);
__init[16].eq_bitfield[12] = (((12 as i32)) as u8);
__init[16].eq_bitfield[13] = (((13 as i32)) as u8);
__init[16].eq_bitfield[14] = (((14 as i32)) as u8);
__init[16].eq_bitfield[15] = (((15 as i32)) as u8);
__init[16].eq_bitfield[16] = (((255 as i32)) as u8);
__init[16].prefetech_buf_size = (((256 as i32)) as u32);
__init[17].support_hash = ((1 as i32)) != 0;
__init[17].tbl_width = (((8 as i32)) as u32);
__init[17].sysaddr_alignment = (((127 as i32)) as u32);
__init[17].lcladdr_alignment = (((7 as i32)) as u32);
__init[17].blk_sz_alignment = (((127 as i32)) as u32);
__init[17].rule_start_alignment = (((7 as i32)) as u32);
__init[17].tbl_hdr_width = (((8 as i32)) as u32);
__init[17].tbl_addr_mask = (((127 as i32)) as u32);
__init[17].rule_max_prio = (0 as i32);
__init[17].rule_min_prio = (1023 as i32);
__init[17].low_rule_id = (((1 as i32)) as u32);
__init[17].rule_id_bit_len = (((10 as i32)) as u32);
__init[17].rule_buf_size = (((256 as i32)) as u32);
__init[17].write_val_to_hdr = Some(ipa_write_64);
__init[17].create_flt_bitmap = Some(ipa_fltrt_create_flt_bitmap);
__init[17].create_tbl_addr = Some(ipa_fltrt_create_tbl_addr);
__init[17].parse_tbl_addr = Some(ipa_fltrt_parse_tbl_addr);
__init[17].rt_generate_hw_rule = Some(ipa_rt_gen_hw_rule_ipav4_5);
__init[17].flt_generate_hw_rule = Some(ipa_flt_gen_hw_rule_ipav4_5);
__init[17].flt_generate_eq = Some(ipa_flt_generate_eq);
__init[17].rt_parse_hw_rule = Some(ipa_rt_parse_hw_rule_ipav4_5);
__init[17].flt_parse_hw_rule = Some(ipa_flt_parse_hw_rule_ipav4_5);
__init[17].eq_bitfield[0] = (((255 as i32)) as u8);
__init[17].eq_bitfield[1] = (((1 as i32)) as u8);
__init[17].eq_bitfield[2] = (((2 as i32)) as u8);
__init[17].eq_bitfield[3] = (((3 as i32)) as u8);
__init[17].eq_bitfield[4] = (((4 as i32)) as u8);
__init[17].eq_bitfield[5] = (((5 as i32)) as u8);
__init[17].eq_bitfield[6] = (((6 as i32)) as u8);
__init[17].eq_bitfield[7] = (((7 as i32)) as u8);
__init[17].eq_bitfield[8] = (((8 as i32)) as u8);
__init[17].eq_bitfield[9] = (((9 as i32)) as u8);
__init[17].eq_bitfield[10] = (((10 as i32)) as u8);
__init[17].eq_bitfield[11] = (((11 as i32)) as u8);
__init[17].eq_bitfield[12] = (((12 as i32)) as u8);
__init[17].eq_bitfield[13] = (((13 as i32)) as u8);
__init[17].eq_bitfield[14] = (((14 as i32)) as u8);
__init[17].eq_bitfield[15] = (((15 as i32)) as u8);
__init[17].eq_bitfield[16] = (0 as u8);
__init[17].prefetech_buf_size = (((256 as i32)) as u32);
__init[21].support_hash = ((1 as i32)) != 0;
__init[21].tbl_width = (((8 as i32)) as u32);
__init[21].sysaddr_alignment = (((127 as i32)) as u32);
__init[21].lcladdr_alignment = (((7 as i32)) as u32);
__init[21].blk_sz_alignment = (((127 as i32)) as u32);
__init[21].rule_start_alignment = (((7 as i32)) as u32);
__init[21].tbl_hdr_width = (((8 as i32)) as u32);
__init[21].tbl_addr_mask = (((127 as i32)) as u32);
__init[21].rule_max_prio = (0 as i32);
__init[21].rule_min_prio = (255 as i32);
__init[21].low_rule_id = (((1 as i32)) as u32);
__init[21].rule_id_bit_len = (((10 as i32)) as u32);
__init[21].rule_buf_size = (((256 as i32)) as u32);
__init[21].write_val_to_hdr = Some(ipa_write_64);
__init[21].create_flt_bitmap = Some(ipa_fltrt_create_flt_bitmap_v5_0);
__init[21].create_tbl_addr = Some(ipa_fltrt_create_tbl_addr);
__init[21].parse_tbl_addr = Some(ipa_fltrt_parse_tbl_addr);
__init[21].rt_generate_hw_rule = Some(ipa_rt_gen_hw_rule_ipav5_0);
__init[21].flt_generate_hw_rule = Some(ipa_flt_gen_hw_rule_ipav5_0);
__init[21].flt_generate_eq = Some(ipa_flt_generate_eq);
__init[21].rt_parse_hw_rule = Some(ipa_rt_parse_hw_rule_ipav5_0);
__init[21].flt_parse_hw_rule = Some(ipa_flt_parse_hw_rule_ipav5_0);
__init[21].eq_bitfield[0] = (((255 as i32)) as u8);
__init[21].eq_bitfield[1] = (((1 as i32)) as u8);
__init[21].eq_bitfield[2] = (((2 as i32)) as u8);
__init[21].eq_bitfield[3] = (((3 as i32)) as u8);
__init[21].eq_bitfield[4] = (((4 as i32)) as u8);
__init[21].eq_bitfield[5] = (((5 as i32)) as u8);
__init[21].eq_bitfield[6] = (((6 as i32)) as u8);
__init[21].eq_bitfield[7] = (((7 as i32)) as u8);
__init[21].eq_bitfield[8] = (((8 as i32)) as u8);
__init[21].eq_bitfield[9] = (((9 as i32)) as u8);
__init[21].eq_bitfield[10] = (((10 as i32)) as u8);
__init[21].eq_bitfield[11] = (((11 as i32)) as u8);
__init[21].eq_bitfield[12] = (((12 as i32)) as u8);
__init[21].eq_bitfield[13] = (((13 as i32)) as u8);
__init[21].eq_bitfield[14] = (((14 as i32)) as u8);
__init[21].eq_bitfield[15] = (((15 as i32)) as u8);
__init[21].eq_bitfield[16] = (0 as u8);
__init[21].prefetech_buf_size = (((256 as i32)) as u32);
__init[24].support_hash = ((1 as i32)) != 0;
__init[24].tbl_width = (((8 as i32)) as u32);
__init[24].sysaddr_alignment = (((127 as i32)) as u32);
__init[24].lcladdr_alignment = (((7 as i32)) as u32);
__init[24].blk_sz_alignment = (((127 as i32)) as u32);
__init[24].rule_start_alignment = (((7 as i32)) as u32);
__init[24].tbl_hdr_width = (((8 as i32)) as u32);
__init[24].tbl_addr_mask = (((127 as i32)) as u32);
__init[24].rule_max_prio = (0 as i32);
__init[24].rule_min_prio = (255 as i32);
__init[24].low_rule_id = (((1 as i32)) as u32);
__init[24].rule_id_bit_len = (((10 as i32)) as u32);
__init[24].rule_buf_size = (((256 as i32)) as u32);
__init[24].write_val_to_hdr = Some(ipa_write_64);
__init[24].create_flt_bitmap = Some(ipa_fltrt_create_flt_bitmap_v5_0);
__init[24].create_tbl_addr = Some(ipa_fltrt_create_tbl_addr);
__init[24].parse_tbl_addr = Some(ipa_fltrt_parse_tbl_addr);
__init[24].rt_generate_hw_rule = Some(ipa_rt_gen_hw_rule_ipav5_5);
__init[24].flt_generate_hw_rule = Some(ipa_flt_gen_hw_rule_ipav5_5);
__init[24].flt_generate_eq = Some(ipa_flt_generate_eq);
__init[24].rt_parse_hw_rule = Some(ipa_rt_parse_hw_rule_ipav5_5);
__init[24].flt_parse_hw_rule = Some(ipa_flt_parse_hw_rule_ipav5_5);
__init[24].eq_bitfield[0] = (((255 as i32)) as u8);
__init[24].eq_bitfield[1] = (((1 as i32)) as u8);
__init[24].eq_bitfield[2] = (((2 as i32)) as u8);
__init[24].eq_bitfield[3] = (((3 as i32)) as u8);
__init[24].eq_bitfield[4] = (((4 as i32)) as u8);
__init[24].eq_bitfield[5] = (((5 as i32)) as u8);
__init[24].eq_bitfield[6] = (((6 as i32)) as u8);
__init[24].eq_bitfield[7] = (((7 as i32)) as u8);
__init[24].eq_bitfield[8] = (((8 as i32)) as u8);
__init[24].eq_bitfield[9] = (((9 as i32)) as u8);
__init[24].eq_bitfield[10] = (((10 as i32)) as u8);
__init[24].eq_bitfield[11] = (((11 as i32)) as u8);
__init[24].eq_bitfield[12] = (((12 as i32)) as u8);
__init[24].eq_bitfield[13] = (((13 as i32)) as u8);
__init[24].eq_bitfield[14] = (((14 as i32)) as u8);
__init[24].eq_bitfield[15] = (((15 as i32)) as u8);
__init[24].eq_bitfield[16] = (0 as u8);
__init[24].prefetech_buf_size = (((256 as i32)) as u32);
__init } };
}
use __globals::ipa3_0_ofst_meq32;
use __globals::ipa3_0_ofst_meq128;
use __globals::ipa3_0_ihl_ofst_rng16;
use __globals::ipa3_0_ihl_ofst_meq32;
use __globals::ipahal_fltrt_objs;

// source line 25
unsafe extern "C" fn ipa_fltrt_create_flt_bitmap(mut ep_bitmap: u64) -> u64 {
    return ((((ep_bitmap) << (((1 as i32)) as u32))) & ((((!((1 as i32)))) as u64)));
}

// source line 31
unsafe extern "C" fn ipa_fltrt_create_flt_bitmap_v5_0(mut ep_bitmap: u64) -> u64 {
    return ep_bitmap;
}

// source line 37
unsafe extern "C" fn ipa_fltrt_create_tbl_addr(mut is_sys: bool, mut addr: u64) -> u64 {
    if is_sys {
        if (((addr) & ((((127 as i32)) as u64)))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d sys addr is not aligned accordingly addr=0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_create_tbl_addr\0".as_ptr()) as *const u8), (43 as i32), (((&raw mut (addr))) as *mut u64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d sys addr is not aligned accordingly addr=0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_create_tbl_addr\0".as_ptr()) as *const u8), (43 as i32), (((&raw mut (addr))) as *mut u64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sys addr is not aligned accordingly addr=0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_create_tbl_addr\0".as_ptr()) as *const u8), (43 as i32), (((&raw mut (addr))) as *mut u64));
                    }
                }
            }
            ipa_assert();
            return (0 as u64);
        }
    } else {
        if (((addr) & ((((7 as i32)) as u64)))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d addr/ofst isn't lcl addr aligned %llu\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_create_tbl_addr\0".as_ptr()) as *const u8), (50 as i32), addr) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d addr/ofst isn't lcl addr aligned %llu\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_create_tbl_addr\0".as_ptr()) as *const u8), (50 as i32), addr);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d addr/ofst isn't lcl addr aligned %llu\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_create_tbl_addr\0".as_ptr()) as *const u8), (50 as i32), addr);
                    }
                }
            }
            ipa_assert();
            return (0 as u64);
        }
        { let __old = addr; let __nv = { let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; addr = __nv; __nv };
        { let __old = addr; let __nv = __old.wrapping_mul((((128 as i32)) as u64)); addr = __nv; __nv };
        { let __old = addr; let __nv = __old.wrapping_add((((1 as i32)) as u64)); addr = __nv; __nv };
    }
    return addr;
}

// source line 68
unsafe extern "C" fn ipa_fltrt_parse_tbl_addr(mut hwaddr: u64, mut addr: *mut u64, mut is_sys: *mut bool) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Parsing hwaddr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_tbl_addr\0".as_ptr()) as *const u8), (70 as i32), hwaddr);
            }
        }
    }
    (*(is_sys)) = (!((((hwaddr) & ((((1 as i32)) as u64)))) != 0));
    { let __old = hwaddr; let __nv = (__old & ((18446744073709551614 as u64))); hwaddr = __nv; __nv };
    if (((hwaddr) & ((((127 as i32)) as u64)))) != 0 {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d sys addr is not aligned accordingly addr=0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_tbl_addr\0".as_ptr()) as *const u8), (77 as i32), (((&raw mut (hwaddr))) as *mut u64)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d sys addr is not aligned accordingly addr=0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_tbl_addr\0".as_ptr()) as *const u8), (77 as i32), (((&raw mut (hwaddr))) as *mut u64));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sys addr is not aligned accordingly addr=0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_tbl_addr\0".as_ptr()) as *const u8), (77 as i32), (((&raw mut (hwaddr))) as *mut u64));
                }
            }
        }
        ipa_assert();
        return;
    }
    if (!((*(is_sys)))) {
        { let __old = hwaddr; let __nv = { let __b: u64 = (((128 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; hwaddr = __nv; __nv };
        { let __old = hwaddr; let __nv = __old.wrapping_mul((((8 as i32)) as u64)); hwaddr = __nv; __nv };
    }
    (*(addr)) = hwaddr;
}

// source line 154
unsafe extern "C" fn ipa_fltrt_rule_generation_err_check(mut ipt: u32, mut attrib: *const ipa_rule_attrib) -> i32 {
    if ((ipt) == ((0 as u32))) {
        if ((((((((((*(attrib)).attrib_mask) as u64)) & ((8192 as u64)))) != 0) || (((((((*(attrib)).attrib_mask) as u64)) & ((2048 as u64)))) != 0))) || (((((((*(attrib)).attrib_mask) as u64)) & ((4096 as u64)))) != 0)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d v6 attrib's specified for v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (161 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d v6 attrib's specified for v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (161 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d v6 attrib's specified for v4 rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (161 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        if ((ipt) == ((((1 as i32)) as u32))) {
            if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) || (((((((*(attrib)).attrib_mask) as u64)) & ((2 as u64)))) != 0)) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d v4 attrib's specified for v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (167 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d v4 attrib's specified for v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (167 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d v4 attrib's specified for v6 rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (167 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        } else {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (171 as i32), ipt) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (171 as i32), ipt);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_rule_generation_err_check\0".as_ptr()) as *const u8), (171 as i32), ipt);
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 178
unsafe extern "C" fn ipa_rt_gen_hw_rule(mut params: *mut ipahal_rt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa3_0_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_0_rt_rule_hw_hdr);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa3_0_rt_rule_hw_hdr);
    {
        if core::hint::unlikely(((((*(params)).dst_pipe_idx) & ((!((31 as i32)))))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_7839a1f5ece3::__bf_set_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((*(params)).dst_pipe_idx) as u64));
    match (((*(params)).hdr_type) as i128) {
        2 => '__kf_sw_1: {
            __anon_rec_7839a1f5ece3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_7839a1f5ece3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((1 as i32)) as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((31 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_7839a1f5ece3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((((*(params)).hdr_ofst) >> (((5 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_7839a1f5ece3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_7839a1f5ece3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (0 as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((3 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_7839a1f5ece3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((((*(params)).hdr_ofst) >> (((2 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            __anon_rec_7839a1f5ece3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_7839a1f5ece3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (0 as u64));
            __anon_rec_7839a1f5ece3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (0 as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (209 as i32), (*(params)).hdr_type) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (209 as i32), (*(params)).hdr_type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (209 as i32), (*(params)).hdr_type);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if core::hint::unlikely(((((*(params)).priority) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_7839a1f5ece3::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((*(params)).priority) as u64));
    __anon_rec_7839a1f5ece3::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    {
        if core::hint::unlikely(((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    {
        if core::hint::unlikely((((*(params)).id) == ((((1023 as i32)) as u32)))) {
            ipa_assert();
        }
    }
    __anon_rec_7839a1f5ece3::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), (((*(params)).id) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if (ipa_fltrt_generate_hw_rule_bdy((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16))) != 0 {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (225 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (225 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (225 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    __anon_rec_7839a1f5ece3::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7839a1f5ece3), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (230 as i32), ((en_rule) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (237 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (237 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule\0".as_ptr()) as *const u8), (237 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 244
unsafe extern "C" fn ipa_rt_gen_hw_rule_ipav4_5(mut params: *mut ipahal_rt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa4_5_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa4_5_rt_rule_hw_hdr);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa4_5_rt_rule_hw_hdr);
    {
        if core::hint::unlikely(((((*(params)).dst_pipe_idx) & ((!((31 as i32)))))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_7c050dd95c33::__bf_set_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((*(params)).dst_pipe_idx) as u64));
    match (((*(params)).hdr_type) as i128) {
        2 => '__kf_sw_1: {
            __anon_rec_7c050dd95c33::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_7c050dd95c33::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((1 as i32)) as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((31 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_7c050dd95c33::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((((*(params)).hdr_ofst) >> (((5 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_7c050dd95c33::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_7c050dd95c33::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (0 as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((3 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_7c050dd95c33::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((((*(params)).hdr_ofst) >> (((2 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            __anon_rec_7c050dd95c33::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_7c050dd95c33::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (0 as u64));
            __anon_rec_7c050dd95c33::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (0 as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (275 as i32), (*(params)).hdr_type) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (275 as i32), (*(params)).hdr_type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (275 as i32), (*(params)).hdr_type);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if core::hint::unlikely(((((*(params)).priority) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_7c050dd95c33::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((*(params)).priority) as u64));
    __anon_rec_7c050dd95c33::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    {
        if core::hint::unlikely(((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    {
        if core::hint::unlikely((((*(params)).id) == ((((1023 as i32)) as u32)))) {
            ipa_assert();
        }
    }
    __anon_rec_7c050dd95c33::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((*(params)).id) as u64));
    __anon_rec_7c050dd95c33::__bf_set_stats_cnt_idx_lsb((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((((((*(params)).cnt_idx) as i32)) & ((63 as i32)))) as u64));
    __anon_rec_7c050dd95c33::__bf_set_stats_cnt_idx_msb((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), (((((((((*(params)).cnt_idx) as i32)) & ((192 as i32)))) >> (((6 as i32)) as u32))) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if (ipa_fltrt_generate_hw_rule_bdy((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16))) != 0 {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (293 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (293 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (293 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    __anon_rec_7c050dd95c33::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7c050dd95c33), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (298 as i32), ((en_rule) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (305 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (305 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (305 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 312
unsafe extern "C" fn ipa_rt_gen_hw_rule_ipav5_0(mut params: *mut ipahal_rt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa5_0_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_0_rt_rule_hw_hdr);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa5_0_rt_rule_hw_hdr);
    {
        if core::hint::unlikely(((((*(params)).dst_pipe_idx) & ((!((255 as i32)))))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_fba260ce6de3::__bf_set_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((*(params)).dst_pipe_idx) as u64));
    match (((*(params)).hdr_type) as i128) {
        2 => '__kf_sw_1: {
            __anon_rec_fba260ce6de3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_fba260ce6de3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((1 as i32)) as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((31 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_fba260ce6de3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((((*(params)).hdr_ofst) >> (((5 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_fba260ce6de3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_fba260ce6de3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (0 as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((3 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_fba260ce6de3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((((*(params)).hdr_ofst) >> (((2 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            __anon_rec_fba260ce6de3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_fba260ce6de3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (0 as u64));
            __anon_rec_fba260ce6de3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (0 as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (343 as i32), (*(params)).hdr_type) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (343 as i32), (*(params)).hdr_type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (343 as i32), (*(params)).hdr_type);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if core::hint::unlikely(((((*(params)).priority) & ((((!((255 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_fba260ce6de3::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((*(params)).priority) as u64));
    __anon_rec_fba260ce6de3::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    {
        if core::hint::unlikely(((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    {
        if core::hint::unlikely((((*(params)).id) == ((((1023 as i32)) as u32)))) {
            ipa_assert();
        }
    }
    __anon_rec_fba260ce6de3::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((*(params)).id) as u64));
    __anon_rec_fba260ce6de3::__bf_set_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((*(params)).cnt_idx) as u64));
    __anon_rec_fba260ce6de3::__bf_set_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), (((if ((((*((*(params)).rule)).close_aggr_irq_mod) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if (ipa_fltrt_generate_hw_rule_bdy((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16))) != 0 {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (362 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (362 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (362 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    __anon_rec_fba260ce6de3::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_fba260ce6de3), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (367 as i32), ((en_rule) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (374 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (374 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (374 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 381
unsafe extern "C" fn ipa_rt_gen_hw_rule_ipav5_5(mut params: *mut ipahal_rt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa5_5_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_rt_rule_hw_hdr);
    let mut ext_hdr: *mut ipa5_5_rt_rule_hw_hdr_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_rt_rule_hw_hdr_ext);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa5_5_rt_rule_hw_hdr);
    {
        if core::hint::unlikely(((((*(params)).dst_pipe_idx) & ((!((255 as i32)))))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_c5f6353d34e3::__bf_set_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((*(params)).dst_pipe_idx) as u64));
    match (((*(params)).hdr_type) as i128) {
        2 => '__kf_sw_1: {
            __anon_rec_c5f6353d34e3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_c5f6353d34e3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((1 as i32)) as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((31 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_c5f6353d34e3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((((*(params)).hdr_ofst) >> (((5 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_c5f6353d34e3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_c5f6353d34e3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (0 as u64));
            {
                if core::hint::unlikely(((((*(params)).hdr_ofst) & ((((3 as i32)) as u32)))) != 0) {
                    ipa_assert();
                }
            }
            __anon_rec_c5f6353d34e3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((((*(params)).hdr_ofst) >> (((2 as i32)) as u32))) as u64));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            __anon_rec_c5f6353d34e3::__bf_set_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((!((*(params)).hdr_lcl))) as u64));
            __anon_rec_c5f6353d34e3::__bf_set_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (0 as u64));
            __anon_rec_c5f6353d34e3::__bf_set_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (0 as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (413 as i32), (*(params)).hdr_type) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (413 as i32), (*(params)).hdr_type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid HDR type %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (413 as i32), (*(params)).hdr_type);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if core::hint::unlikely(((((*(params)).priority) & ((((!((255 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_c5f6353d34e3::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((*(params)).priority) as u64));
    __anon_rec_c5f6353d34e3::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    {
        if core::hint::unlikely(((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    {
        if core::hint::unlikely((((*(params)).id) == ((((1023 as i32)) as u32)))) {
            ipa_assert();
        }
    }
    __anon_rec_c5f6353d34e3::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((*(params)).id) as u64));
    __anon_rec_c5f6353d34e3::__bf_set_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((*(params)).cnt_idx) as u64));
    __anon_rec_c5f6353d34e3::__bf_set_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((if ((((*((*(params)).rule)).close_aggr_irq_mod) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if ((((((((*((*(params)).rule)).ttl_update) as i32)) != 0) || (((((*((*(params)).rule)).qos_class) as i32)) != 0))) || (((((*((*(params)).rule)).skip_ingress) as i32)) != 0)) {
        ext_hdr = ((buf) as *mut ipa5_5_rt_rule_hw_hdr_ext);
        __anon_rec_c5f6353d34e3::__bf_set_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (((1 as i32)) as u64));
        __anon_rec_38093b99335b::__bf_set_ttl((((&raw mut ((*(ext_hdr)).u).hdr)) as *mut __anon_rec_38093b99335b), (((if ((((*((*(params)).rule)).ttl_update) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
        __anon_rec_38093b99335b::__bf_set_qos_class((((&raw mut ((*(ext_hdr)).u).hdr)) as *mut __anon_rec_38093b99335b), (((*((*(params)).rule)).qos_class) as u16));
        __anon_rec_38093b99335b::__bf_set_skip_ingress((((&raw mut ((*(ext_hdr)).u).hdr)) as *mut __anon_rec_38093b99335b), (((if ((((*((*(params)).rule)).skip_ingress) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
        { let __old = buf; let __nv = __old.wrapping_offset(((2u64)) as isize); buf = __nv; __nv };
    } else {
        __anon_rec_c5f6353d34e3::__bf_set_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), (0 as u64));
    }
    if (ipa_fltrt_generate_hw_rule_bdy_5_5((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16), (__anon_rec_c5f6353d34e3::__bf_get_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) != 0)) != 0 {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (444 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (444 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (444 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    __anon_rec_c5f6353d34e3::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c5f6353d34e3), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (449 as i32), ((en_rule) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (456 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (456 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_rt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (456 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 463
unsafe extern "C" fn ipa_flt_gen_hw_rule(mut params: *mut ipahal_flt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa3_0_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_0_flt_rule_hw_hdr);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa3_0_flt_rule_hw_hdr);
    match (((*((*(params)).rule)).action) as i128) {
        0 => '__kf_sw_1: {
            __anon_rec_01d2386999ab::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (0 as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_01d2386999ab::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (((1 as i32)) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            __anon_rec_01d2386999ab::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            __anon_rec_01d2386999ab::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (((3 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (487 as i32), (*((*(params)).rule)).action) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (487 as i32), (*((*(params)).rule)).action);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (487 as i32), (*((*(params)).rule)).action);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if core::hint::unlikely(((((*(params)).rt_tbl_idx) & ((((!((31 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_01d2386999ab::__bf_set_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (((*(params)).rt_tbl_idx) as u64));
    __anon_rec_01d2386999ab::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    __anon_rec_01d2386999ab::__bf_set_rsvd1((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (0 as u64));
    __anon_rec_01d2386999ab::__bf_set_rsvd2((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (0 as u64));
    __anon_rec_01d2386999ab::__bf_set_rsvd3((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (0 as u64));
    {
        if core::hint::unlikely(((((*(params)).priority) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_01d2386999ab::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (((*(params)).priority) as u64));
    {
        if core::hint::unlikely(((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    {
        if core::hint::unlikely((((*(params)).id) == ((((1023 as i32)) as u32)))) {
            ipa_assert();
        }
    }
    __anon_rec_01d2386999ab::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), (((*(params)).id) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if ((*((*(params)).rule)).eq_attrib_type) != 0 {
        if (ipa_fltrt_generate_hw_rule_bdy_from_eq((((&raw const (*((*(params)).rule)).eq_attrib)) as *const ipa_ipfltri_rule_eq), (((&raw mut (buf))) as *mut *mut u8))) != 0 {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (509 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (509 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (509 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        en_rule = ((*((*(params)).rule)).eq_attrib).rule_eq_bitmap;
    } else {
        if (ipa_fltrt_generate_hw_rule_bdy((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16))) != 0 {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (516 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (516 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (516 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    __anon_rec_01d2386999ab::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_01d2386999ab), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule=0x%x, action=%d, rt_idx=%d, retain_hdr=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (526 as i32), ((en_rule) as i32), ((__anon_rec_01d2386999ab::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32), ((__anon_rec_01d2386999ab::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32), ((__anon_rec_01d2386999ab::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d priority=%d, rule_id=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (529 as i32), ((__anon_rec_01d2386999ab::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32), ((__anon_rec_01d2386999ab::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (537 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (537 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule\0".as_ptr()) as *const u8), (537 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 544
unsafe extern "C" fn ipa_flt_gen_hw_rule_ipav4(mut params: *mut ipahal_flt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa4_0_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa4_0_flt_rule_hw_hdr);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa4_0_flt_rule_hw_hdr);
    match (((*((*(params)).rule)).action) as i128) {
        0 => '__kf_sw_1: {
            __anon_rec_d4e5cb68da93::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (0 as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_d4e5cb68da93::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((1 as i32)) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            __anon_rec_d4e5cb68da93::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            __anon_rec_d4e5cb68da93::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((3 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (568 as i32), (*((*(params)).rule)).action) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (568 as i32), (*((*(params)).rule)).action);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (568 as i32), (*((*(params)).rule)).action);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if core::hint::unlikely(((((*(params)).rt_tbl_idx) & ((((!((31 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_d4e5cb68da93::__bf_set_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((*(params)).rt_tbl_idx) as u64));
    __anon_rec_d4e5cb68da93::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    {
        if core::hint::unlikely(((((((*((*(params)).rule)).pdn_idx) as i32)) & ((!((15 as i32)))))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_d4e5cb68da93::__bf_set_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((*((*(params)).rule)).pdn_idx) as u64));
    __anon_rec_d4e5cb68da93::__bf_set_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((*((*(params)).rule)).set_metadata) as u64));
    __anon_rec_d4e5cb68da93::__bf_set_rsvd2((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (0 as u64));
    __anon_rec_d4e5cb68da93::__bf_set_rsvd3((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (0 as u64));
    {
        if core::hint::unlikely(((((*(params)).priority) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_d4e5cb68da93::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((*(params)).priority) as u64));
    {
        if core::hint::unlikely(((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    {
        if core::hint::unlikely((((*(params)).id) == ((((1023 as i32)) as u32)))) {
            ipa_assert();
        }
    }
    __anon_rec_d4e5cb68da93::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), (((*(params)).id) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if ((*((*(params)).rule)).eq_attrib_type) != 0 {
        if (ipa_fltrt_generate_hw_rule_bdy_from_eq((((&raw const (*((*(params)).rule)).eq_attrib)) as *const ipa_ipfltri_rule_eq), (((&raw mut (buf))) as *mut *mut u8))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (594 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (594 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (594 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        en_rule = ((*((*(params)).rule)).eq_attrib).rule_eq_bitmap;
    } else {
        if (ipa_fltrt_generate_hw_rule_bdy((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (601 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (601 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (601 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    __anon_rec_d4e5cb68da93::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_d4e5cb68da93), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule=0x%x, action=%d, rt_idx=%d, retain_hdr=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (611 as i32), ((en_rule) as i32), ((__anon_rec_d4e5cb68da93::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32), ((__anon_rec_d4e5cb68da93::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32), ((__anon_rec_d4e5cb68da93::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d priority=%d, rule_id=%d, pdn=%d, set_metadata=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (616 as i32), ((__anon_rec_d4e5cb68da93::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32), ((__anon_rec_d4e5cb68da93::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32), ((__anon_rec_d4e5cb68da93::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32), ((__anon_rec_d4e5cb68da93::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (624 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (624 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4\0".as_ptr()) as *const u8), (624 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 631
unsafe extern "C" fn ipa_flt_gen_hw_rule_ipav4_5(mut params: *mut ipahal_flt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa4_5_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa4_5_flt_rule_hw_hdr);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa4_5_flt_rule_hw_hdr);
    match (((*((*(params)).rule)).action) as i128) {
        0 => '__kf_sw_1: {
            __anon_rec_afbf719796a3::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (0 as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_afbf719796a3::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((1 as i32)) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            __anon_rec_afbf719796a3::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            __anon_rec_afbf719796a3::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((3 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (656 as i32), (*((*(params)).rule)).action) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (656 as i32), (*((*(params)).rule)).action);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (656 as i32), (*((*(params)).rule)).action);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if core::hint::unlikely(((((*(params)).rt_tbl_idx) & ((((!((31 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_afbf719796a3::__bf_set_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((*(params)).rt_tbl_idx) as u64));
    __anon_rec_afbf719796a3::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    {
        if core::hint::unlikely(((((((*((*(params)).rule)).pdn_idx) as i32)) & ((!((15 as i32)))))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_afbf719796a3::__bf_set_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((*((*(params)).rule)).pdn_idx) as u64));
    __anon_rec_afbf719796a3::__bf_set_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((*((*(params)).rule)).set_metadata) as u64));
    __anon_rec_afbf719796a3::__bf_set_rsvd2((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (0 as u64));
    {
        if core::hint::unlikely(((((*(params)).priority) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    __anon_rec_afbf719796a3::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((*(params)).priority) as u64));
    {
        if core::hint::unlikely(((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) {
            ipa_assert();
        }
    }
    {
        if core::hint::unlikely((((*(params)).id) == ((((1023 as i32)) as u32)))) {
            ipa_assert();
        }
    }
    __anon_rec_afbf719796a3::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((*(params)).id) as u64));
    __anon_rec_afbf719796a3::__bf_set_stats_cnt_idx_lsb((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((((((*(params)).cnt_idx) as i32)) & ((63 as i32)))) as u64));
    __anon_rec_afbf719796a3::__bf_set_stats_cnt_idx_msb((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), (((((((((*(params)).cnt_idx) as i32)) & ((192 as i32)))) >> (((6 as i32)) as u32))) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if ((*((*(params)).rule)).eq_attrib_type) != 0 {
        if (ipa_fltrt_generate_hw_rule_bdy_from_eq((((&raw const (*((*(params)).rule)).eq_attrib)) as *const ipa_ipfltri_rule_eq), (((&raw mut (buf))) as *mut *mut u8))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (683 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (683 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (683 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        en_rule = ((*((*(params)).rule)).eq_attrib).rule_eq_bitmap;
    } else {
        if (ipa_fltrt_generate_hw_rule_bdy((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (690 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (690 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (690 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    __anon_rec_afbf719796a3::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_afbf719796a3), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule=0x%x, action=%d, rt_idx=%d, retain_hdr=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (700 as i32), ((en_rule) as i32), ((__anon_rec_afbf719796a3::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32), ((__anon_rec_afbf719796a3::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32), ((__anon_rec_afbf719796a3::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d priority=%d, rule_id=%d, pdn=%d, set_metadata=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (705 as i32), ((__anon_rec_afbf719796a3::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32), ((__anon_rec_afbf719796a3::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32), ((__anon_rec_afbf719796a3::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32), ((__anon_rec_afbf719796a3::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (713 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (713 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (713 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 720
unsafe extern "C" fn ipa_flt_gen_hw_rule_ipav5_0(mut params: *mut ipahal_flt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa5_0_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_0_flt_rule_hw_hdr);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa5_0_flt_rule_hw_hdr);
    match (((*((*(params)).rule)).action) as i128) {
        0 => '__kf_sw_1: {
            __anon_rec_7ccb3d3f6d63::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (0 as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_7ccb3d3f6d63::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((1 as i32)) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            __anon_rec_7ccb3d3f6d63::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            __anon_rec_7ccb3d3f6d63::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((3 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (745 as i32), (*((*(params)).rule)).action) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (745 as i32), (*((*(params)).rule)).action);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (745 as i32), (*((*(params)).rule)).action);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if ((((*(params)).rt_tbl_idx) & ((((!((255 as i32)))) as u32)))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid RT table idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (752 as i32), (*(params)).rt_tbl_idx) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid RT table idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (752 as i32), (*(params)).rt_tbl_idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid RT table idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (752 as i32), (*(params)).rt_tbl_idx);
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_7ccb3d3f6d63::__bf_set_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((*(params)).rt_tbl_idx) as u64));
    __anon_rec_7ccb3d3f6d63::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    if ((((((*((*(params)).rule)).pdn_idx) as i32)) & ((!((15 as i32)))))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid PDN idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (760 as i32), (((*((*(params)).rule)).pdn_idx) as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid PDN idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (760 as i32), (((*((*(params)).rule)).pdn_idx) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid PDN idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (760 as i32), (((*((*(params)).rule)).pdn_idx) as i32));
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_7ccb3d3f6d63::__bf_set_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((*((*(params)).rule)).pdn_idx) as u64));
    __anon_rec_7ccb3d3f6d63::__bf_set_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((if ((((*((*(params)).rule)).set_metadata) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    __anon_rec_7ccb3d3f6d63::__bf_set_rsvd1((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (0 as u64));
    __anon_rec_7ccb3d3f6d63::__bf_set_rsvd2((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (0 as u64));
    if ((((*(params)).priority) & ((((!((255 as i32)))) as u32)))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid priority 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (770 as i32), (*(params)).priority) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid priority 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (770 as i32), (*(params)).priority);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid priority 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (770 as i32), (*(params)).priority);
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_7ccb3d3f6d63::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((*(params)).priority) as u64));
    if ((((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) || ((((*(params)).id) == ((((1023 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid id 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (777 as i32), (*(params)).id) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid id 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (777 as i32), (*(params)).id);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid id 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (777 as i32), (*(params)).id);
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_7ccb3d3f6d63::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((*(params)).id) as u64));
    __anon_rec_7ccb3d3f6d63::__bf_set_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((*(params)).cnt_idx) as u64));
    __anon_rec_7ccb3d3f6d63::__bf_set_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), (((if ((((*((*(params)).rule)).close_aggr_irq_mod) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if ((*((*(params)).rule)).eq_attrib_type) != 0 {
        if (ipa_fltrt_generate_hw_rule_bdy_from_eq((((&raw const (*((*(params)).rule)).eq_attrib)) as *const ipa_ipfltri_rule_eq), (((&raw mut (buf))) as *mut *mut u8))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (791 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (791 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (791 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        en_rule = ((*((*(params)).rule)).eq_attrib).rule_eq_bitmap;
    } else {
        if (ipa_fltrt_generate_hw_rule_bdy((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (798 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (798 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (798 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    __anon_rec_7ccb3d3f6d63::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_7ccb3d3f6d63), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule=0x%x, action=%d, rt_idx=%d, retain_hdr=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (808 as i32), ((en_rule) as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d priority=%d, rule_id=%d, pdn=%d, set_metadata=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (813 as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (821 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (821 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (821 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 828
unsafe extern "C" fn ipa_flt_gen_hw_rule_ipav5_5(mut params: *mut ipahal_flt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut rule_hdr: *mut ipa5_5_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_flt_rule_hw_hdr);
    let mut ext_hdr: *mut ipa5_5_flt_rule_hw_hdr_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_flt_rule_hw_hdr_ext);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut en_rule: u16 = (0 as u16);
    start = buf;
    rule_hdr = ((buf) as *mut ipa5_5_flt_rule_hw_hdr);
    match (((*((*(params)).rule)).action) as i128) {
        0 => '__kf_sw_1: {
            __anon_rec_c18e85a9fc5f::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (0 as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_c18e85a9fc5f::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((1 as i32)) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            __anon_rec_c18e85a9fc5f::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            __anon_rec_c18e85a9fc5f::__bf_set_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((3 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (854 as i32), (*((*(params)).rule)).action) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (854 as i32), (*((*(params)).rule)).action);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (854 as i32), (*((*(params)).rule)).action);
                    }
                }
            }
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if ((((*(params)).rt_tbl_idx) & ((((!((255 as i32)))) as u32)))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid RT table idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (861 as i32), (*(params)).rt_tbl_idx) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid RT table idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (861 as i32), (*(params)).rt_tbl_idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid RT table idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (861 as i32), (*(params)).rt_tbl_idx);
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_c18e85a9fc5f::__bf_set_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((*(params)).rt_tbl_idx) as u64));
    __anon_rec_c18e85a9fc5f::__bf_set_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((if ((((*((*(params)).rule)).retain_hdr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    if ((((((*((*(params)).rule)).pdn_idx) as i32)) & ((!((15 as i32)))))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid PDN idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (869 as i32), (((*((*(params)).rule)).pdn_idx) as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid PDN idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (869 as i32), (((*((*(params)).rule)).pdn_idx) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid PDN idx 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (869 as i32), (((*((*(params)).rule)).pdn_idx) as i32));
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_c18e85a9fc5f::__bf_set_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((*((*(params)).rule)).pdn_idx) as u64));
    __anon_rec_c18e85a9fc5f::__bf_set_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((if ((((*((*(params)).rule)).set_metadata) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    __anon_rec_c18e85a9fc5f::__bf_set_rsvd((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (0 as u64));
    if ((((*(params)).priority) & ((((!((255 as i32)))) as u32)))) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid priority 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (878 as i32), (*(params)).priority) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid priority 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (878 as i32), (*(params)).priority);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid priority 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (878 as i32), (*(params)).priority);
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_c18e85a9fc5f::__bf_set_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((*(params)).priority) as u64));
    if ((((((*(params)).id) & ((((!((1023 as i32)))) as u32)))) != 0) || ((((*(params)).id) == ((((1023 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Invalid id 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (885 as i32), (*(params)).id) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid id 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (885 as i32), (*(params)).id);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid id 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (885 as i32), (*(params)).id);
                }
            }
        }
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    __anon_rec_c18e85a9fc5f::__bf_set_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((*(params)).id) as u64));
    __anon_rec_c18e85a9fc5f::__bf_set_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((*(params)).cnt_idx) as u64));
    __anon_rec_c18e85a9fc5f::__bf_set_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((if ((((*((*(params)).rule)).close_aggr_irq_mod) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    if ((((((*((*(params)).rule)).ttl_update) as i32)) != 0) || (((((*((*(params)).rule)).qos_class) as i32)) != 0)) {
        ext_hdr = ((buf) as *mut ipa5_5_flt_rule_hw_hdr_ext);
        __anon_rec_c18e85a9fc5f::__bf_set_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (((1 as i32)) as u64));
        __anon_rec_c87a7f811223::__bf_set_ttl((((&raw mut ((*(ext_hdr)).u).hdr)) as *mut __anon_rec_c87a7f811223), (((if ((((*((*(params)).rule)).ttl_update) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
        __anon_rec_c87a7f811223::__bf_set_qos_class((((&raw mut ((*(ext_hdr)).u).hdr)) as *mut __anon_rec_c87a7f811223), (((*((*(params)).rule)).qos_class) as u16));
        { let __old = buf; let __nv = __old.wrapping_offset(((2u64)) as isize); buf = __nv; __nv };
    } else {
        __anon_rec_c18e85a9fc5f::__bf_set_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), (0 as u64));
    }
    if ((*((*(params)).rule)).eq_attrib_type) != 0 {
        if (ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5((((&raw const (*((*(params)).rule)).eq_attrib)) as *const ipa_ipfltri_rule_eq), (((&raw mut (buf))) as *mut *mut u8), (__anon_rec_c18e85a9fc5f::__bf_get_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) != 0)) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (909 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (909 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule from eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (909 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        en_rule = ((*((*(params)).rule)).eq_attrib).rule_eq_bitmap;
    } else {
        if (ipa_fltrt_generate_hw_rule_bdy_5_5((*(params)).ipt, (((&raw const (*((*(params)).rule)).attrib)) as *const ipa_rule_attrib), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (en_rule))) as *mut u16), (__anon_rec_c18e85a9fc5f::__bf_get_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) != 0)) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (916 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (916 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to generate hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (916 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    __anon_rec_c18e85a9fc5f::__bf_set_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *mut __anon_rec_c18e85a9fc5f), ((en_rule) as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d en_rule=0x%x, action=%d, rt_idx=%d, retain_hdr=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (926 as i32), ((en_rule) as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d priority=%d, rule_id=%d, pdn=%d, set_metadata=%d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (931 as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32));
            }
        }
    }
    ipa_write_64(((*(rule_hdr)).u).word, ((rule_hdr) as *mut u8));
    if (((*(hw_len))) == ((0 as u32))) {
        (*(hw_len)) = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        if (((((*(hw_len))) as i64)) != (((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (939 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (939 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hw_len differs b/w passed=0x%x calc=%td\n\0".as_ptr()) as *const u8), ((b"ipa_flt_gen_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (939 as i32), (*(hw_len)), ((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1293
unsafe extern "C" fn ipa_flt_generate_eq(mut ipt: u32, mut attrib: *const ipa_rule_attrib, mut eq_atrb: *mut ipa_ipfltri_rule_eq) -> i32 {
    if (ipa_fltrt_rule_generation_err_check(ipt, attrib)) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if ((ipt) == ((0 as u32))) {
        if (ipa_flt_generate_eq_ip4(ipt, attrib, eq_atrb)) != 0 {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d failed to build ipv4 flt eq rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1302 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to build ipv4 flt eq rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1302 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to build ipv4 flt eq rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1302 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        if ((ipt) == ((((1 as i32)) as u32))) {
            if (ipa_flt_generate_eq_ip6(ipt, attrib, eq_atrb)) != 0 {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d failed to build ipv6 flt eq rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1307 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to build ipv6 flt eq rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1307 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to build ipv6 flt eq rule\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1307 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        } else {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1311 as i32), ipt) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1311 as i32), ipt);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq\0".as_ptr()) as *const u8), (1311 as i32), ipt);
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    if (((((*(attrib)).attrib_mask) == ((0 as u32)))) && ((((*(attrib)).ext_attrib_mask) == ((0 as u32))))) {
        (*(eq_atrb)).rule_eq_bitmap = (0 as u16);
        { let __lp = ((&raw mut (*(eq_atrb)).rule_eq_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).mask = (0 as u32);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).value = (0 as u32);
    }
    return (0 as i32);
}

// source line 1331
unsafe extern "C" fn ipa_fltrt_generate_mac_addr_hw_rule(mut extra: *mut *mut u8, mut rest: *mut *mut u8, mut hdr_mac_addr_offset: u8, mut mac_addr_mask: *mut u8, mut mac_addr: *mut u8) {
    let mut i: i32 = 0 as i32;
    (*(extra)) = ipa_write_8(hdr_mac_addr_offset, (*(extra)));
    (*(rest)) = ipa_write_64((0 as u64), (*(rest)));
    (*(rest)) = ipa_write_64((0 as u64), (*(rest)));
    (*(rest)) = ipa_write_16((0 as u16), (*(rest)));
    {
        i = (5 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            (*(rest)) = ipa_write_8((*(mac_addr_mask).wrapping_offset((i) as isize)), (*(rest)));
        }
    }
    (*(rest)) = ipa_write_16((0 as u16), (*(rest)));
    {
        i = (5 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            (*(rest)) = ipa_write_8((*(mac_addr).wrapping_offset((i) as isize)), (*(rest)));
        }
    }
}

// source line 1353
#[inline(always)]
unsafe extern "C" fn ipa_fltrt_get_mac_data(mut attrib: *const ipa_rule_attrib, mut attrib_mask: u32, mut offset: *mut u8, mut mac_addr: *mut *const u8, mut mac_addr_mask: *mut *const u8) {
    if (((((attrib_mask) as u64)) & ((262144 as u64)))) != 0 {
        (*(offset)) = ((((14 as i32)).wrapping_neg()) as u8);
        (*(mac_addr)) = (((&raw const (*(attrib)).dst_mac_addr)) as *const u8);
        (*(mac_addr_mask)) = (((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8);
        return;
    }
    if (((((attrib_mask) as u64)) & ((131072 as u64)))) != 0 {
        (*(offset)) = ((((8 as i32)).wrapping_neg()) as u8);
        (*(mac_addr)) = (((&raw const (*(attrib)).src_mac_addr)) as *const u8);
        (*(mac_addr_mask)) = (((&raw const (*(attrib)).src_mac_addr_mask)) as *const u8);
        return;
    }
    if (((((attrib_mask) as u64)) & ((1048576 as u64)))) != 0 {
        (*(offset)) = ((((22 as i32)).wrapping_neg()) as u8);
        (*(mac_addr)) = (((&raw const (*(attrib)).dst_mac_addr)) as *const u8);
        (*(mac_addr_mask)) = (((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8);
        return;
    }
    if (((((attrib_mask) as u64)) & ((524288 as u64)))) != 0 {
        (*(offset)) = ((((16 as i32)).wrapping_neg()) as u8);
        (*(mac_addr)) = (((&raw const (*(attrib)).src_mac_addr)) as *const u8);
        (*(mac_addr_mask)) = (((&raw const (*(attrib)).src_mac_addr_mask)) as *const u8);
        return;
    }
    if (((((attrib_mask) as u64)) & ((1073741824 as u64)))) != 0 {
        (*(offset)) = ((((18 as i32)).wrapping_neg()) as u8);
        (*(mac_addr)) = (((&raw const (*(attrib)).dst_mac_addr)) as *const u8);
        (*(mac_addr_mask)) = (((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8);
        return;
    }
    if (((((attrib_mask) as u64)) & ((536870912 as u64)))) != 0 {
        (*(offset)) = ((((10 as i32)).wrapping_neg()) as u8);
        (*(mac_addr)) = (((&raw const (*(attrib)).src_mac_addr)) as *const u8);
        (*(mac_addr_mask)) = (((&raw const (*(attrib)).src_mac_addr_mask)) as *const u8);
        return;
    }
}

// source line 1400
unsafe extern "C" fn ipa_fltrt_generate_mac_hw_rule_bdy(mut en_rule: *mut u16, mut attrib: *const ipa_rule_attrib, mut ofst_meq128: *mut u8, mut extra: *mut *mut u8, mut rest: *mut *mut u8) -> i32 {
    let mut offset: u8 = (0 as u8);
    let mut mac_addr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut mac_addr_mask: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: i32 = 0 as i32;
    let mut attrib_mask: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (hweight_long((1612578816 as u64))))) { break '__kf_loop_1; }
            match ((i) as i128) {
                0 => '__kf_sw_2: {
                    attrib_mask = (((262144 as u64)) as u32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    attrib_mask = (((131072 as u64)) as u32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    attrib_mask = (((1048576 as u64)) as u32);
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    attrib_mask = (((524288 as u64)) as u32);
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    attrib_mask = (((1073741824 as u64)) as u32);
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    attrib_mask = (((536870912 as u64)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return ((1 as i32)).wrapping_neg();
                },
            }
            { let __old = attrib_mask; let __nv = (__old & ((*(attrib)).attrib_mask)); attrib_mask = __nv; __nv };
            if (!((attrib_mask) != 0)) {
                continue '__kf_loop_1;
            }
            if (((2 as u64)) <= ((((*(ofst_meq128))) as u64))) {
                {
                    { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_mac_hw_rule_bdy\0".as_ptr()) as *const u8), (1439 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_mac_hw_rule_bdy\0".as_ptr()) as *const u8), (1439 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_mac_hw_rule_bdy\0".as_ptr()) as *const u8), (1439 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset(((*(ofst_meq128))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            ipa_fltrt_get_mac_data(attrib, attrib_mask, (((&raw mut (offset))) as *mut u8), (((&raw mut (mac_addr))) as *mut *const u8), (((&raw mut (mac_addr_mask))) as *mut *const u8));
            ipa_fltrt_generate_mac_addr_hw_rule(extra, rest, offset, ((mac_addr_mask) as *mut u8), ((mac_addr) as *mut u8));
            { let __lp = (ofst_meq128) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    return (0 as i32);
}

// source line 1459
#[inline(always)]
unsafe extern "C" fn ipa_fltrt_generate_vlan_hw_rule_bdy(mut en_rule: *mut u16, mut attrib: *const ipa_rule_attrib, mut ofst_meq32: *mut u8, mut extra: *mut *mut u8, mut rest: *mut *mut u8) -> i32 {
    if ((((((*(attrib)).attrib_mask) as u64)) & ((268435456 as u64)))) != 0 {
        let mut vlan_tag: u32 = 0 as u32;
        if (((2 as u64)) <= ((((*(ofst_meq32))) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_vlan_hw_rule_bdy\0".as_ptr()) as *const u8), (1467 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_vlan_hw_rule_bdy\0".as_ptr()) as *const u8), (1467 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_vlan_hw_rule_bdy\0".as_ptr()) as *const u8), (1467 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset(((*(ofst_meq32))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(extra)) = ipa_write_8(((((6 as i32)).wrapping_neg()) as u8), (*(extra)));
        vlan_tag = ((((((-2130706432i128) as i32)) | ((((((*(attrib)).vlan_id) as i32)) & ((4095 as i32)))))) as u32);
        (*(rest)) = ipa_write_32((4294905855 as u32), (*(rest)));
        (*(rest)) = ipa_write_32(vlan_tag, (*(rest)));
        { let __lp = (ofst_meq32) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return (0 as i32);
}

// source line 1484
unsafe extern "C" fn ipa_fltrt_generate_hw_rule_bdy_ip4(mut en_rule: *mut u16, mut attrib: *const ipa_rule_attrib, mut extra_wrds: *mut *mut u8, mut rest_wrds: *mut *mut u8) -> i32 {
    let mut extra: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ofst_meq32: u8 = 0 as u8;
    let mut ihl_ofst_rng16: u8 = 0 as u8;
    let mut ihl_ofst_meq32: u8 = 0 as u8;
    let mut ofst_meq128: u8 = 0 as u8;
    let mut rc: i32 = 0 as i32;
    let mut tos_done: bool = false;
    '__lbl_done: {
        '__lbl_err: {
            extra = (*(extra_wrds));
            rest = (*(rest_wrds));
            ofst_meq32 = (0 as u8);
            ihl_ofst_rng16 = (0 as u8);
            ihl_ofst_meq32 = (0 as u8);
            ofst_meq128 = (0 as u8);
            rc = (0 as i32);
            tos_done = ((0 as i32)) != 0;
            if ((((((*(attrib)).attrib_mask) as u64)) & ((134217728 as u64)))) != 0 {
                if (!((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1499 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1499 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1499 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
            }
            if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
                if (!((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((255 as i32))))) {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d tos eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1508 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d tos eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1508 as i32));
                            }
                        }
                    }
                } else {
                    { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    extra = ipa_write_8((((*(attrib)).u).v4).tos, extra);
                    tos_done = ((1 as i32)) != 0;
                }
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((2 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((*(attrib)).u).v4).protocol, extra);
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((1612578816 as u64)))) != 0 {
                if (ipa_fltrt_generate_mac_hw_rule_bdy(en_rule, attrib, (((&raw mut (ofst_meq128))) as *mut u8), (((&raw mut (extra))) as *mut *mut u8), (((&raw mut (rest))) as *mut *mut u8))) != 0 {
                    break '__lbl_err;
                }
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((65536 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1529 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1529 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1529 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_32((((((((*(attrib)).tos_mask) as i32)) << (((16 as i32)) as u32))) as u32), rest);
                rest = ipa_write_32((((((((*(attrib)).tos_value) as i32)) << (((16 as i32)) as u32))) as u32), rest);
                { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((4 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1543 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1543 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1543 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((12 as i32)) as u8), extra);
                rest = ipa_write_32((((*(attrib)).u).v4).src_addr_mask, rest);
                rest = ipa_write_32((((*(attrib)).u).v4).src_addr, rest);
                { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((8 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1557 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1557 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1557 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((16 as i32)) as u8), extra);
                rest = ipa_write_32((((*(attrib)).u).v4).dst_addr_mask, rest);
                rest = ipa_write_32((((*(attrib)).u).v4).dst_addr, rest);
                { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((2097152 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1571 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1571 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1571 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8(((((2 as i32)).wrapping_neg()) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16(((((__fswab16((*(attrib)).ether_type)) as i32)) as u16), rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16(((((__fswab16((*(attrib)).ether_type)) as i32)) as u16), rest);
                { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            }
            if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1587 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1587 as i32));
                            }
                        }
                    }
                } else {
                    { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    extra = ipa_write_8((0 as u8), extra);
                    rest = ipa_write_32((((16711680 as i32)) as u32), rest);
                    rest = ipa_write_32((((((((((*(attrib)).u).v4).tos) as i32)) << (((16 as i32)) as u32))) as u32), rest);
                    { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
                    tos_done = ((1 as i32)) != 0;
                }
            }
            if (ipa_fltrt_generate_vlan_hw_rule_bdy(en_rule, attrib, (((&raw mut (ofst_meq32))) as *mut u8), (((&raw mut (extra))) as *mut *mut u8), (((&raw mut (rest))) as *mut *mut u8))) != 0 {
                break '__lbl_err;
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((64 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1610 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1610 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1610 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_32((((255 as i32)) as u32), rest);
                rest = ipa_write_32((((*(attrib)).r#type) as u32), rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((128 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1625 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1625 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1625 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((1 as i32)) as u8), extra);
                rest = ipa_write_32((((255 as i32)) as u32), rest);
                rest = ipa_write_32((((*(attrib)).code) as u32), rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((256 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1640 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1640 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1640 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_32((4294967295 as u32), rest);
                rest = ipa_write_32((*(attrib)).spi, rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((4194304 as u64)))) != 0 {
                if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1656 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1656 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1656 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((8 as i32)) as u8), extra);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                extra = ipa_write_8((((12 as i32)) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((2147483648 as u64)))) != 0 {
                if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1688 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1688 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1688 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((24 as i32)) as u8), extra);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                extra = ipa_write_8((((28 as i32)) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
            }
            if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((2 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1718 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1718 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1718 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((76 as i32)) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16((*(attrib)).ether_type, rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16((*(attrib)).ether_type, rest);
                { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((8388608 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1735 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1735 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1735 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((12 as i32)) as u8), extra);
                rest = ipa_write_32((((131072 as i32)) as u32), rest);
                rest = ipa_write_32((((131072 as i32)) as u32), rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1750 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1750 as i32));
                            }
                        }
                    }
                } else {
                    { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    extra = ipa_write_8((((128 as i32)) as u8), extra);
                    rest = ipa_write_32((((16711680 as i32)) as u32), rest);
                    rest = ipa_write_32((((((((((*(attrib)).u).v4).tos) as i32)) << (((16 as i32)) as u32))) as u32), rest);
                    { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
                    tos_done = ((1 as i32)) != 0;
                }
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((16384 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                rest = ipa_write_32((*(attrib)).meta_data_mask, rest);
                rest = ipa_write_32((*(attrib)).meta_data, rest);
            }
            if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((4 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1776 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1776 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1776 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((130 as i32)) as u8), extra);
                rest = ipa_write_16((*(attrib)).payload_length, rest);
                rest = ipa_write_16((0 as u16), rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((16 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1791 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1791 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1791 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                if (((((*(attrib)).src_port_hi) as i32)) < ((((*(attrib)).src_port_lo) as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1795 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1795 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1795 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_16((*(attrib)).src_port_hi, rest);
                rest = ipa_write_16((*(attrib)).src_port_lo, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((32 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1810 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1810 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1810 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                if (((((*(attrib)).dst_port_hi) as i32)) < ((((*(attrib)).dst_port_lo) as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1814 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1814 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1814 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((2 as i32)) as u8), extra);
                rest = ipa_write_16((*(attrib)).dst_port_hi, rest);
                rest = ipa_write_16((*(attrib)).dst_port_lo, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((512 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1829 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1829 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1829 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_16((*(attrib)).src_port, rest);
                rest = ipa_write_16((*(attrib)).src_port, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((1024 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1844 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1844 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1844 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((2 as i32)) as u8), extra);
                rest = ipa_write_16((*(attrib)).dst_port, rest);
                rest = ipa_write_16((*(attrib)).dst_port, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((32768 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            }
            if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
                {
                    { {
}
_printk(((b"\x013ipahal %s:%d could not find equation for tos\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1860 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d could not find equation for tos\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1860 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d could not find equation for tos\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip4\0".as_ptr()) as *const u8), (1860 as i32));
                        }
                    }
                }
                break '__lbl_err;
            }
            break '__lbl_done;
        } // label: err
        rc = ((1 as i32)).wrapping_neg();
    } // label: done
    (*(extra_wrds)) = extra;
    (*(rest_wrds)) = rest;
    return rc;
    0 as i32
}

// source line 1874
unsafe extern "C" fn ipa_fltrt_generate_hw_rule_bdy_ip6(mut en_rule: *mut u16, mut attrib: *const ipa_rule_attrib, mut extra_wrds: *mut *mut u8, mut rest_wrds: *mut *mut u8) -> i32 {
    let mut extra: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ofst_meq32: u8 = 0 as u8;
    let mut ihl_ofst_rng16: u8 = 0 as u8;
    let mut ihl_ofst_meq32: u8 = 0 as u8;
    let mut ofst_meq128: u8 = 0 as u8;
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        '__lbl_err: {
            extra = (*(extra_wrds));
            rest = (*(rest_wrds));
            ofst_meq32 = (0 as u8);
            ihl_ofst_rng16 = (0 as u8);
            ihl_ofst_meq32 = (0 as u8);
            ofst_meq128 = (0 as u8);
            rc = (0 as i32);
            if ((((((*(attrib)).attrib_mask) as u64)) & ((134217728 as u64)))) != 0 {
                if (!((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1889 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1889 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1889 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((8192 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((*(attrib)).u).v6).next_hdr, extra);
            }
            if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((16 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((134 as i32)) as u8), extra);
                rest = ipa_write_32((4278190080 as u32), rest);
                rest = ipa_write_32((((((((((*(attrib)).u).v6).next_hdr) as i32)) << (((24 as i32)) as u32))) as u32), rest);
                extra = ipa_write_8((((*(attrib)).u).v6).next_hdr, extra);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((2048 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((*(attrib)).u).v6).tc, extra);
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((4 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq128) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1919 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1919 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1919 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset((ofst_meq128) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((8 as i32)) as u8), extra);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize)), rest);
                { let __old = ofst_meq128; let __nv = (__old).wrapping_add(1); ofst_meq128 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((8 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq128) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1939 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1939 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1939 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset((ofst_meq128) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((24 as i32)) as u8), extra);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_32((*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize)), rest);
                { let __old = ofst_meq128; let __nv = (__old).wrapping_add(1); ofst_meq128 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((65536 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq128) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1959 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1959 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1959 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset((ofst_meq128) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_64((0 as u64), rest);
                rest = ipa_write_64((0 as u64), rest);
                rest = ipa_write_32((0 as u32), rest);
                rest = ipa_write_32((((((((*(attrib)).tos_mask) as i32)) << (((20 as i32)) as u32))) as u32), rest);
                rest = ipa_write_32((0 as u32), rest);
                rest = ipa_write_32((((((((*(attrib)).tos_value) as i32)) << (((20 as i32)) as u32))) as u32), rest);
                { let __old = ofst_meq128; let __nv = (__old).wrapping_add(1); ofst_meq128 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((1612578816 as u64)))) != 0 {
                if (ipa_fltrt_generate_mac_hw_rule_bdy(en_rule, attrib, (((&raw mut (ofst_meq128))) as *mut u8), (((&raw mut (extra))) as *mut *mut u8), (((&raw mut (rest))) as *mut *mut u8))) != 0 {
                    break '__lbl_err;
                }
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((2097152 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1983 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1983 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (1983 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8(((((2 as i32)).wrapping_neg()) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16(((((__fswab16((*(attrib)).ether_type)) as i32)) as u16), rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16(((((__fswab16((*(attrib)).ether_type)) as i32)) as u16), rest);
                { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            }
            if (ipa_fltrt_generate_vlan_hw_rule_bdy(en_rule, attrib, (((&raw mut (ofst_meq32))) as *mut u8), (((&raw mut (extra))) as *mut *mut u8), (((&raw mut (rest))) as *mut *mut u8))) != 0 {
                break '__lbl_err;
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((64 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2004 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2004 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2004 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_32((((255 as i32)) as u32), rest);
                rest = ipa_write_32((((*(attrib)).r#type) as u32), rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((128 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2019 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2019 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2019 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((1 as i32)) as u8), extra);
                rest = ipa_write_32((((255 as i32)) as u32), rest);
                rest = ipa_write_32((((*(attrib)).code) as u32), rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((256 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2034 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2034 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2034 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_32((4294967295 as u32), rest);
                rest = ipa_write_32((*(attrib)).spi, rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((4194304 as u64)))) != 0 {
                if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2050 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2050 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2050 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((8 as i32)) as u8), extra);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                extra = ipa_write_8((((12 as i32)) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((2147483648 as u64)))) != 0 {
                if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2082 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2082 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2082 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((24 as i32)) as u8), extra);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((3 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((2 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((1 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((0 as i32)) as isize)), rest);
                extra = ipa_write_8((((28 as i32)) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((5 as i32)) as isize)), rest);
                rest = ipa_write_8((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((4 as i32)) as isize)), rest);
                { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
            }
            if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((2 as u64)))) != 0 {
                if (((2 as u64)) <= (((ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2112 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2112 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2112 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((76 as i32)) as u8), extra);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16((*(attrib)).ether_type, rest);
                rest = ipa_write_16((0 as u16), rest);
                rest = ipa_write_16((*(attrib)).ether_type, rest);
                { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((1 as u64)))) != 0 {
                if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2130 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2130 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2130 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
                    extra = ipa_write_8((((46 as i32)) as u8), extra);
                    rest = ipa_write_32((((16711680 as i32)) as u32), rest);
                    rest = ipa_write_32((((393216 as i32)) as u32), rest);
                } else {
                    extra = ipa_write_8((((42 as i32)) as u8), extra);
                    rest = ipa_write_32((((65280 as i32)) as u32), rest);
                    rest = ipa_write_32((((1536 as i32)) as u32), rest);
                }
                if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
                    extra = ipa_write_8((((70 as i32)) as u8), extra);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                } else {
                    extra = ipa_write_8((((90 as i32)) as u8), extra);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                }
                { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
            }
            if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((8 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2165 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2165 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2165 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
                    extra = ipa_write_8((((46 as i32)) as u8), extra);
                    rest = ipa_write_32((((16711680 as i32)) as u32), rest);
                    rest = ipa_write_32((((((((*(attrib)).l2tp_udp_next_hdr) as i32)) << (((16 as i32)) as u32))) as u32), rest);
                } else {
                    extra = ipa_write_8((((42 as i32)) as u8), extra);
                    rest = ipa_write_32((((65280 as i32)) as u32), rest);
                    rest = ipa_write_32((((((((*(attrib)).l2tp_udp_next_hdr) as i32)) << (((8 as i32)) as u32))) as u32), rest);
                }
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((8388608 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2199 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2199 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2199 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((12 as i32)) as u8), extra);
                rest = ipa_write_32((((131072 as i32)) as u32), rest);
                rest = ipa_write_32((((131072 as i32)) as u32), rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((16777216 as u64)))) != 0 {
                if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2215 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2215 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2215 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
                    extra = ipa_write_8((((30 as i32)) as u8), extra);
                    rest = ipa_write_32((((16711680 as i32)) as u32), rest);
                    rest = ipa_write_32((((393216 as i32)) as u32), rest);
                } else {
                    extra = ipa_write_8((((26 as i32)) as u8), extra);
                    rest = ipa_write_32((((65280 as i32)) as u32), rest);
                    rest = ipa_write_32((((1536 as i32)) as u32), rest);
                }
                if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
                    extra = ipa_write_8((((54 as i32)) as u8), extra);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                } else {
                    extra = ipa_write_8((((74 as i32)) as u8), extra);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                    rest = ipa_write_32((((131072 as i32)) as u32), rest);
                }
                { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((33554432 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2250 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2250 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2250 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((22 as i32)) as u8), extra);
                rest = ipa_write_32((4026531840 as u32), rest);
                if (((((*(attrib)).r#type) as i32)) == ((64 as i32))) {
                    rest = ipa_write_32((((1073741824 as i32)) as u32), rest);
                } else {
                    rest = ipa_write_32((((1610612736 as i32)) as u32), rest);
                }
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((67108864 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2268 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2268 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2268 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((38 as i32)) as u8), extra);
                rest = ipa_write_32((((*(attrib)).u).v4).dst_addr_mask, rest);
                rest = ipa_write_32((((*(attrib)).u).v4).dst_addr, rest);
                { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((16384 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                rest = ipa_write_32((*(attrib)).meta_data_mask, rest);
                rest = ipa_write_32((*(attrib)).meta_data, rest);
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((512 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2289 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2289 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2289 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_16((*(attrib)).src_port, rest);
                rest = ipa_write_16((*(attrib)).src_port, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((1024 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2304 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2304 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2304 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((2 as i32)) as u8), extra);
                rest = ipa_write_16((*(attrib)).dst_port, rest);
                rest = ipa_write_16((*(attrib)).dst_port, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((16 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2319 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2319 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2319 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                if (((((*(attrib)).src_port_hi) as i32)) < ((((*(attrib)).src_port_lo) as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2323 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2323 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2323 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((0 as u8), extra);
                rest = ipa_write_16((*(attrib)).src_port_hi, rest);
                rest = ipa_write_16((*(attrib)).src_port_lo, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((32 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2338 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2338 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2338 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                if (((((*(attrib)).dst_port_hi) as i32)) < ((((*(attrib)).dst_port_lo) as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2342 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2342 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2342 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                extra = ipa_write_8((((2 as i32)) as u8), extra);
                rest = ipa_write_16((*(attrib)).dst_port_hi, rest);
                rest = ipa_write_16((*(attrib)).dst_port_lo, rest);
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((16777216 as u64)))) != 0 {
                if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2357 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2357 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_ip6\0".as_ptr()) as *const u8), (2357 as i32));
                            }
                        }
                    }
                    break '__lbl_err;
                }
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
                    extra = ipa_write_8((((21 as i32)) as u8), extra);
                    rest = ipa_write_16((((69 as i32)) as u16), rest);
                    rest = ipa_write_16((((69 as i32)) as u16), rest);
                } else {
                    extra = ipa_write_8((((20 as i32)) as u8), extra);
                    rest = ipa_write_16((*(attrib)).ether_type, rest);
                    rest = ipa_write_16((*(attrib)).ether_type, rest);
                }
                { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((4096 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((14 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                rest = ipa_write_32((((((*(attrib)).u).v6).flow_label) & ((((1048575 as i32)) as u32))), rest);
            }
            if ((((((*(attrib)).attrib_mask) as u64)) & ((32768 as u64)))) != 0 {
                { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            }
            break '__lbl_done;
        } // label: err
        rc = ((1 as i32)).wrapping_neg();
    } // label: done
    (*(extra_wrds)) = extra;
    (*(rest_wrds)) = rest;
    return rc;
    0 as i32
}

// source line 2394
unsafe extern "C" fn ipa_fltrt_copy_mem(mut src: *mut u8, mut dst: *mut u8, mut cnt: i32) -> *mut u8 {
    '__kf_loop_1: while ({ let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __old }) != 0 {
        (*({ let __old = dst; let __nv = (__old).wrapping_offset(1); dst = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
    }
    return dst;
}

// source line 2413
unsafe extern "C" fn ipa_fltrt_generate_hw_rule_bdy(mut ipt: u32, mut attrib: *const ipa_rule_attrib, mut buf: *mut *mut u8, mut en_rule: *mut u16) -> i32 {
    let mut sz: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut extra_wrd_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest_wrd_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extra_wrd_start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest_wrd_start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extra_wrd_i: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest_wrd_i: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_extra_alloc: {
        '__lbl_fail_rest_alloc: {
            '__lbl_fail_err_check: {
                rc = (0 as i32);
                sz = (23 as i32);
                extra_wrd_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!(extra_wrd_buf).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_extra_alloc;
                }
                sz = (263 as i32);
                rest_wrd_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                if (!(!(rest_wrd_buf).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_rest_alloc;
                }
                extra_wrd_start = (extra_wrd_buf).wrapping_offset(((7 as i32)) as isize);
                extra_wrd_start = ((((((extra_wrd_start) as i64)) & ((((!((7 as i32)))) as i64)))) as *mut u8);
                rest_wrd_start = (rest_wrd_buf).wrapping_offset(((7 as i32)) as isize);
                rest_wrd_start = ((((((rest_wrd_start) as i64)) & ((((!((7 as i32)))) as i64)))) as *mut u8);
                extra_wrd_i = extra_wrd_start;
                rest_wrd_i = rest_wrd_start;
                rc = ipa_fltrt_rule_generation_err_check(ipt, attrib);
                if (rc) != 0 {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d rule generation err check failed\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2452 as i32)) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d rule generation err check failed\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2452 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d rule generation err check failed\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2452 as i32));
                            }
                        }
                    }
                    break '__lbl_fail_err_check;
                }
                if ((ipt) == ((0 as u32))) {
                    if (ipa_fltrt_generate_hw_rule_bdy_ip4(en_rule, attrib, (((&raw mut (extra_wrd_i))) as *mut *mut u8), (((&raw mut (rest_wrd_i))) as *mut *mut u8))) != 0 {
                        {
                            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d failed to build ipv4 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2459 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to build ipv4 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2459 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to build ipv4 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2459 as i32));
                                }
                            }
                        }
                        rc = ((1 as i32)).wrapping_neg();
                        break '__lbl_fail_err_check;
                    }
                } else {
                    if ((ipt) == ((((1 as i32)) as u32))) {
                        if (ipa_fltrt_generate_hw_rule_bdy_ip6(en_rule, attrib, (((&raw mut (extra_wrd_i))) as *mut *mut u8), (((&raw mut (rest_wrd_i))) as *mut *mut u8))) != 0 {
                            {
                                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d failed to build ipv6 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2467 as i32)) };
}
 };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to build ipv6 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2467 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to build ipv6 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2467 as i32));
                                    }
                                }
                            }
                            rc = ((1 as i32)).wrapping_neg();
                            break '__lbl_fail_err_check;
                        }
                    } else {
                        {
                            { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2472 as i32), ipt) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2472 as i32), ipt);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2472 as i32), ipt);
                                }
                            }
                        }
                        break '__lbl_fail_err_check;
                    }
                }
                if (((*(attrib)).attrib_mask) == ((0 as u32))) {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d building default rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2481 as i32));
                            }
                        }
                    }
                    { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset(((0 as i32)) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    extra_wrd_i = ipa_write_8((0 as u8), extra_wrd_i);
                    rest_wrd_i = ipa_write_32((0 as u32), rest_wrd_i);
                    rest_wrd_i = ipa_write_32((0 as u32), rest_wrd_i);
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra_word_1 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2488 as i32), (*(((extra_wrd_start) as *mut u64))));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra_word_2 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2490 as i32), (*((((extra_wrd_start).wrapping_offset(((8 as i32)) as isize)) as *mut u64))));
                        }
                    }
                }
                extra_wrd_i = ipa_pad_to_64(extra_wrd_i);
                sz = ((((((((extra_wrd_i) as usize as isize).wrapping_sub((extra_wrd_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra words params sz %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2494 as i32), sz);
                        }
                    }
                }
                (*(buf)) = ipa_fltrt_copy_mem(extra_wrd_start, (*(buf)), sz);
                rest_wrd_i = ipa_pad_to_64(rest_wrd_i);
                sz = ((((((((rest_wrd_i) as usize as isize).wrapping_sub((rest_wrd_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d non extra words params sz %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy\0".as_ptr()) as *const u8), (2499 as i32), sz);
                        }
                    }
                }
                (*(buf)) = ipa_fltrt_copy_mem(rest_wrd_start, (*(buf)), sz);
            } // label: fail_err_check
            kfree(((rest_wrd_buf) as *const core::ffi::c_void));
        } // label: fail_rest_alloc
        kfree(((extra_wrd_buf) as *const core::ffi::c_void));
    } // label: fail_extra_alloc
    return rc;
    0 as i32
}

// source line 2521
unsafe extern "C" fn ipa_fltrt_generate_hw_rule_bdy_5_5(mut ipt: u32, mut attrib: *const ipa_rule_attrib, mut buf: *mut *mut u8, mut en_rule: *mut u16, mut ext_hdr: bool) -> i32 {
    let mut sz: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut extra_wrd_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest_wrd_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extra_wrd_start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest_wrd_start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extra_wrd_i: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest_wrd_i: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_extra_alloc: {
        '__lbl_fail_rest_alloc: {
            '__lbl_fail_err_check: {
                rc = (0 as i32);
                sz = (23 as i32);
                extra_wrd_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!(extra_wrd_buf).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_extra_alloc;
                }
                sz = (263 as i32);
                rest_wrd_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                if (!(!(rest_wrd_buf).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_rest_alloc;
                }
                extra_wrd_start = (extra_wrd_buf).wrapping_offset(((7 as i32)) as isize);
                extra_wrd_start = ((((((extra_wrd_start) as i64)) & ((((!((7 as i32)))) as i64)))) as *mut u8);
                rest_wrd_start = (rest_wrd_buf).wrapping_offset(((7 as i32)) as isize);
                rest_wrd_start = ((((((rest_wrd_start) as i64)) & ((((!((7 as i32)))) as i64)))) as *mut u8);
                extra_wrd_i = extra_wrd_start;
                rest_wrd_i = rest_wrd_start;
                rc = ipa_fltrt_rule_generation_err_check(ipt, attrib);
                if (rc) != 0 {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d rule generation err check failed\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2560 as i32)) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d rule generation err check failed\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2560 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d rule generation err check failed\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2560 as i32));
                            }
                        }
                    }
                    break '__lbl_fail_err_check;
                }
                if ((ipt) == ((0 as u32))) {
                    if (ipa_fltrt_generate_hw_rule_bdy_ip4(en_rule, attrib, (((&raw mut (extra_wrd_i))) as *mut *mut u8), (((&raw mut (rest_wrd_i))) as *mut *mut u8))) != 0 {
                        {
                            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d failed to build ipv4 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2567 as i32)) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to build ipv4 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2567 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to build ipv4 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2567 as i32));
                                }
                            }
                        }
                        rc = ((1 as i32)).wrapping_neg();
                        break '__lbl_fail_err_check;
                    }
                } else {
                    if ((ipt) == ((((1 as i32)) as u32))) {
                        if (ipa_fltrt_generate_hw_rule_bdy_ip6(en_rule, attrib, (((&raw mut (extra_wrd_i))) as *mut *mut u8), (((&raw mut (rest_wrd_i))) as *mut *mut u8))) != 0 {
                            {
                                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d failed to build ipv6 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2575 as i32)) };
}
 };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to build ipv6 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2575 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to build ipv6 hw rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2575 as i32));
                                    }
                                }
                            }
                            rc = ((1 as i32)).wrapping_neg();
                            break '__lbl_fail_err_check;
                        }
                    } else {
                        {
                            { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2580 as i32), ipt) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2580 as i32), ipt);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2580 as i32), ipt);
                                }
                            }
                        }
                        break '__lbl_fail_err_check;
                    }
                }
                if (((*(attrib)).attrib_mask) == ((0 as u32))) {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d building default rule\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2589 as i32));
                            }
                        }
                    }
                    { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset(((0 as i32)) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    extra_wrd_i = ipa_write_8((0 as u8), extra_wrd_i);
                    rest_wrd_i = ipa_write_32((0 as u32), rest_wrd_i);
                    rest_wrd_i = ipa_write_32((0 as u32), rest_wrd_i);
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra_word_1 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2596 as i32), (*(((extra_wrd_start) as *mut u64))));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra_word_2 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2598 as i32), (*((((extra_wrd_start).wrapping_offset(((8 as i32)) as isize)) as *mut u64))));
                        }
                    }
                }
                if ext_hdr {
                    sz = ((((((((extra_wrd_i) as usize as isize).wrapping_sub((extra_wrd_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra words params sz %d, buf: 0x%s, \n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2602 as i32), sz, (*(buf)));
                            }
                        }
                    }
                    (*(buf)) = ipa_fltrt_copy_mem(extra_wrd_start, (*(buf)), sz);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d After extra copy *buf 0x%s\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2604 as i32), (*(buf)));
                            }
                        }
                    }
                    (*(buf)) = ipa_pad_to_64((*(buf)));
                } else {
                    extra_wrd_i = ipa_pad_to_64(extra_wrd_i);
                    sz = ((((((((extra_wrd_i) as usize as isize).wrapping_sub((extra_wrd_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra words params sz %d, buf: 0x%s, \n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2609 as i32), sz, (*(buf)));
                            }
                        }
                    }
                    (*(buf)) = ipa_fltrt_copy_mem(extra_wrd_start, (*(buf)), sz);
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Updated *buf 0x%s\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2612 as i32), (*(buf)));
                        }
                    }
                }
                rest_wrd_i = ipa_pad_to_64(rest_wrd_i);
                sz = ((((((((rest_wrd_i) as usize as isize).wrapping_sub((rest_wrd_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d non extra words params sz %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2616 as i32), sz);
                        }
                    }
                }
                (*(buf)) = ipa_fltrt_copy_mem(rest_wrd_start, (*(buf)), sz);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d After rest copy *buf 0x%s\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_5_5\0".as_ptr()) as *const u8), (2618 as i32), (*(buf)));
                        }
                    }
                }
            } // label: fail_err_check
            kfree(((rest_wrd_buf) as *const core::ffi::c_void));
        } // label: fail_rest_alloc
        kfree(((extra_wrd_buf) as *const core::ffi::c_void));
    } // label: fail_extra_alloc
    return rc;
    0 as i32
}

// source line 2635
unsafe extern "C" fn ipa_fltrt_calc_extra_wrd_bytes(mut attrib: *const ipa_ipfltri_rule_eq) -> i32 {
    let mut num: i32 = (0 as i32);
    if ((*(attrib)).tos_eq_present) != 0 {
        { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
    }
    if ((*(attrib)).protocol_eq_present) != 0 {
        { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
    }
    if ((*(attrib)).tc_eq_present) != 0 {
        { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
    }
    { let __old = num; let __nv = __old.wrapping_add((((*(attrib)).num_offset_meq_128) as i32)); num = __nv; __nv };
    { let __old = num; let __nv = __old.wrapping_add((((*(attrib)).num_offset_meq_32) as i32)); num = __nv; __nv };
    { let __old = num; let __nv = __old.wrapping_add((((*(attrib)).num_ihl_offset_meq_32) as i32)); num = __nv; __nv };
    { let __old = num; let __nv = __old.wrapping_add((((*(attrib)).num_ihl_offset_range_16) as i32)); num = __nv; __nv };
    if ((*(attrib)).ihl_offset_eq_32_present) != 0 {
        { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
    }
    if ((*(attrib)).ihl_offset_eq_16_present) != 0 {
        { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d extra bytes number %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_calc_extra_wrd_bytes\0".as_ptr()) as *const u8), (2661 as i32), num);
            }
        }
    }
    return num;
}

// source line 2666
unsafe extern "C" fn ipa_fltrt_generate_hw_rule_bdy_from_eq(mut attrib: *const ipa_ipfltri_rule_eq, mut buf: *mut *mut u8) -> i32 {
    let mut num_offset_meq_32: u8 = (*(attrib)).num_offset_meq_32;
    let mut num_ihl_offset_range_16: u8 = (*(attrib)).num_ihl_offset_range_16;
    let mut num_ihl_offset_meq_32: u8 = (*(attrib)).num_ihl_offset_meq_32;
    let mut num_offset_meq_128: u8 = (*(attrib)).num_offset_meq_128;
    let mut i: i32 = 0 as i32;
    let mut extra_bytes: i32 = 0 as i32;
    let mut extra: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    extra_bytes = ipa_fltrt_calc_extra_wrd_bytes(attrib);
    if ((extra_bytes) > ((13 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq\0".as_ptr()) as *const u8), (2683 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq\0".as_ptr()) as *const u8), (2683 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq\0".as_ptr()) as *const u8), (2683 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    } else {
        if ((extra_bytes) > ((8 as i32))) {
            extra = (*(buf));
            rest = ((*(buf))).wrapping_offset(((16 as i32)) as isize);
        } else {
            if ((extra_bytes) > ((0 as i32))) {
                extra = (*(buf));
                rest = ((*(buf))).wrapping_offset(((8 as i32)) as isize);
            } else {
                extra = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                rest = (*(buf));
            }
        }
    }
    if ((*(attrib)).tos_eq_present) != 0 {
        if (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32))) {
            extra = ipa_write_8((0 as u8), extra);
        } else {
            if (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((255 as i32))) {
                extra = ipa_write_8((*(attrib)).tos_eq, extra);
            } else {
                {
                    { {
}
_printk(((b"\x013ipahal %s:%d no support for pure_ack and tos eqs\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq\0".as_ptr()) as *const u8), (2711 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no support for pure_ack and tos eqs\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq\0".as_ptr()) as *const u8), (2711 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no support for pure_ack and tos eqs\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq\0".as_ptr()) as *const u8), (2711 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        }
    }
    if ((*(attrib)).protocol_eq_present) != 0 {
        extra = ipa_write_8((*(attrib)).protocol_eq, extra);
    }
    if ((*(attrib)).tc_eq_present) != 0 {
        extra = ipa_write_8((*(attrib)).tc_eq, extra);
    }
    if (num_offset_meq_128) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_4; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        { let __old = num_offset_meq_128; let __nv = (__old).wrapping_sub(1); num_offset_meq_128 = __nv; __old };
    }
    if (num_offset_meq_128) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_5; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_6; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_7; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_8; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        { let __old = num_offset_meq_128; let __nv = (__old).wrapping_sub(1); num_offset_meq_128 = __nv; __old };
    }
    if (num_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).value, rest);
        { let __old = num_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_offset_meq_32 = __nv; __old };
    }
    if (num_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).value, rest);
        { let __old = num_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_offset_meq_32 = __nv; __old };
    }
    if (num_ihl_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).value, rest);
        { let __old = num_ihl_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_ihl_offset_meq_32 = __nv; __old };
    }
    if (num_ihl_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).value, rest);
        { let __old = num_ihl_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_ihl_offset_meq_32 = __nv; __old };
    }
    if ((*(attrib)).metadata_meq32_present) != 0 {
        rest = ipa_write_32(((*(attrib)).metadata_meq32).mask, rest);
        rest = ipa_write_32(((*(attrib)).metadata_meq32).value, rest);
    }
    if (num_ihl_offset_range_16) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).range_high, rest);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).range_low, rest);
        { let __old = num_ihl_offset_range_16; let __nv = (__old).wrapping_sub(1); num_ihl_offset_range_16 = __nv; __old };
    }
    if (num_ihl_offset_range_16) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).range_high, rest);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).range_low, rest);
        { let __old = num_ihl_offset_range_16; let __nv = (__old).wrapping_sub(1); num_ihl_offset_range_16 = __nv; __old };
    }
    if ((*(attrib)).ihl_offset_eq_32_present) != 0 {
        extra = ipa_write_8(((((*(attrib)).ihl_offset_eq_32).offset) as u8), extra);
        rest = ipa_write_32(((*(attrib)).ihl_offset_eq_32).value, rest);
    }
    if ((*(attrib)).ihl_offset_eq_16_present) != 0 {
        extra = ipa_write_8(((((*(attrib)).ihl_offset_eq_16).offset) as u8), extra);
        rest = ipa_write_16(((*(attrib)).ihl_offset_eq_16).value, rest);
        rest = ipa_write_16((0 as u16), rest);
    }
    if ((*(attrib)).fl_eq_present) != 0 {
        rest = ipa_write_32((((*(attrib)).fl_eq) & ((((1048575 as i32)) as u32))), rest);
    }
    if !(extra).is_null() {
        extra = ipa_pad_to_64(extra);
    }
    rest = ipa_pad_to_64(rest);
    (*(buf)) = rest;
    return (0 as i32);
}

// source line 2837
unsafe extern "C" fn ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5(mut attrib: *const ipa_ipfltri_rule_eq, mut buf: *mut *mut u8, mut ext_hdr: bool) -> i32 {
    let mut num_offset_meq_32: u8 = (*(attrib)).num_offset_meq_32;
    let mut num_ihl_offset_range_16: u8 = (*(attrib)).num_ihl_offset_range_16;
    let mut num_ihl_offset_meq_32: u8 = (*(attrib)).num_ihl_offset_meq_32;
    let mut num_offset_meq_128: u8 = (*(attrib)).num_offset_meq_128;
    let mut i: i32 = 0 as i32;
    let mut extra_bytes: i32 = 0 as i32;
    let mut extra: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    extra_bytes = ipa_fltrt_calc_extra_wrd_bytes(attrib);
    if ((extra_bytes) > ((13 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5\0".as_ptr()) as *const u8), (2854 as i32)) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5\0".as_ptr()) as *const u8), (2854 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5\0".as_ptr()) as *const u8), (2854 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    } else {
        if ((extra_bytes) > ((8 as i32))) {
            extra = (*(buf));
            rest = (((*(buf))).wrapping_offset(((16 as i32)) as isize)).wrapping_offset(((((((ext_hdr) as i32)).wrapping_mul((2 as i32)))) as isize).wrapping_neg());
        } else {
            if ((extra_bytes) > ((0 as i32))) {
                extra = (*(buf));
                if (((((ext_hdr) as i32)) != 0) && (((extra_bytes) > ((6 as i32))))) {
                    rest = (((*(buf))).wrapping_offset(((16 as i32)) as isize)).wrapping_offset(((((((ext_hdr) as i32)).wrapping_mul((2 as i32)))) as isize).wrapping_neg());
                } else {
                    rest = (((*(buf))).wrapping_offset(((8 as i32)) as isize)).wrapping_offset(((((((ext_hdr) as i32)).wrapping_mul((2 as i32)))) as isize).wrapping_neg());
                }
            } else {
                extra = (if (((ext_hdr) as i32)) != 0 { (*(buf)) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) });
                rest = (((*(buf))).wrapping_offset(((((((ext_hdr) as i32)).wrapping_mul((2 as i32)))) as isize).wrapping_neg())).wrapping_offset((((((ext_hdr) as i32)).wrapping_mul((8 as i32)))) as isize);
            }
        }
    }
    if ((*(attrib)).tos_eq_present) != 0 {
        if (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32))) {
            extra = ipa_write_8((0 as u8), extra);
        } else {
            if (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((255 as i32))) {
                extra = ipa_write_8((*(attrib)).tos_eq, extra);
            } else {
                {
                    { {
}
_printk(((b"\x013ipahal %s:%d no support for pure_ack and tos eqs\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5\0".as_ptr()) as *const u8), (2886 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no support for pure_ack and tos eqs\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5\0".as_ptr()) as *const u8), (2886 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no support for pure_ack and tos eqs\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_generate_hw_rule_bdy_from_eq_5_5\0".as_ptr()) as *const u8), (2886 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        }
    }
    if ((*(attrib)).protocol_eq_present) != 0 {
        extra = ipa_write_8((*(attrib)).protocol_eq, extra);
    }
    if ((*(attrib)).tc_eq_present) != 0 {
        extra = ipa_write_8((*(attrib)).tc_eq, extra);
    }
    if (num_offset_meq_128) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_4; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        { let __old = num_offset_meq_128; let __nv = (__old).wrapping_sub(1); num_offset_meq_128 = __nv; __old };
    }
    if (num_offset_meq_128) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_5; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_6; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_7; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_8; }
                rest = ipa_write_8((*((((&raw const ((*((((&raw const (*(attrib)).offset_meq_128)) as *const ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).value)) as *const u8)).wrapping_offset((i) as isize)), rest);
            }
        }
        { let __old = num_offset_meq_128; let __nv = (__old).wrapping_sub(1); num_offset_meq_128 = __nv; __old };
    }
    if (num_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).value, rest);
        { let __old = num_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_offset_meq_32 = __nv; __old };
    }
    if (num_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).value, rest);
        { let __old = num_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_offset_meq_32 = __nv; __old };
    }
    if (num_ihl_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).value, rest);
        { let __old = num_ihl_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_ihl_offset_meq_32 = __nv; __old };
    }
    if (num_ihl_offset_meq_32) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).mask, rest);
        rest = ipa_write_32(((*((((&raw const (*(attrib)).ihl_offset_meq_32)) as *const ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).value, rest);
        { let __old = num_ihl_offset_meq_32; let __nv = (__old).wrapping_sub(1); num_ihl_offset_meq_32 = __nv; __old };
    }
    if ((*(attrib)).metadata_meq32_present) != 0 {
        rest = ipa_write_32(((*(attrib)).metadata_meq32).mask, rest);
        rest = ipa_write_32(((*(attrib)).metadata_meq32).value, rest);
    }
    if (num_ihl_offset_range_16) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).range_high, rest);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).range_low, rest);
        { let __old = num_ihl_offset_range_16; let __nv = (__old).wrapping_sub(1); num_ihl_offset_range_16 = __nv; __old };
    }
    if (num_ihl_offset_range_16) != 0 {
        extra = ipa_write_8(((((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).offset) as u8), extra);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).range_high, rest);
        rest = ipa_write_16(((*((((&raw const (*(attrib)).ihl_offset_range_16)) as *const ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).range_low, rest);
        { let __old = num_ihl_offset_range_16; let __nv = (__old).wrapping_sub(1); num_ihl_offset_range_16 = __nv; __old };
    }
    if ((*(attrib)).ihl_offset_eq_32_present) != 0 {
        extra = ipa_write_8(((((*(attrib)).ihl_offset_eq_32).offset) as u8), extra);
        rest = ipa_write_32(((*(attrib)).ihl_offset_eq_32).value, rest);
    }
    if ((*(attrib)).ihl_offset_eq_16_present) != 0 {
        extra = ipa_write_8(((((*(attrib)).ihl_offset_eq_16).offset) as u8), extra);
        rest = ipa_write_16(((*(attrib)).ihl_offset_eq_16).value, rest);
        rest = ipa_write_16((0 as u16), rest);
    }
    if ((*(attrib)).fl_eq_present) != 0 {
        rest = ipa_write_32((((*(attrib)).fl_eq) & ((((1048575 as i32)) as u32))), rest);
    }
    if !(extra).is_null() {
        extra = ipa_pad_to_64(extra);
    }
    rest = ipa_pad_to_64(rest);
    (*(buf)) = rest;
    return (0 as i32);
}

// source line 3013
unsafe extern "C" fn ipa_flt_generate_mac_addr_eq(mut eq_atrb: *mut ipa_ipfltri_rule_eq, mut hdr_mac_addr_offset: u8, mut mac_addr_mask: *mut u8, mut mac_addr: *mut u8, mut ofst_meq128: u8) {
    let mut i: i32 = 0 as i32;
    ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).offset = ((hdr_mac_addr_offset) as i8);
    memset((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((8 as i32)) as u64));
    memset((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((8 as i32)) as u64));
    memset(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut core::ffi::c_void), (0 as i32), (((2 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((5 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((((15 as i32)).wrapping_sub(i))) as isize)) = (*(mac_addr_mask).wrapping_offset((i) as isize));
        }
    }
    memset(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut core::ffi::c_void), (0 as i32), (((2 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((5 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((((15 as i32)).wrapping_sub(i))) as isize)) = (*(mac_addr).wrapping_offset((i) as isize));
        }
    }
}

// source line 3037
unsafe extern "C" fn ipa_flt_generate_mac_eq(mut attrib: *const ipa_rule_attrib, mut en_rule: *mut u16, mut ofst_meq128: *mut u8, mut eq_atrb: *mut ipa_ipfltri_rule_eq) -> i32 {
    let mut offset: u8 = (0 as u8);
    let mut mac_addr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut mac_addr_mask: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: i32 = 0 as i32;
    let mut attrib_mask: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (hweight_long((1612578816 as u64))))) { break '__kf_loop_1; }
            match ((i) as i128) {
                0 => '__kf_sw_2: {
                    attrib_mask = (((262144 as u64)) as u32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    attrib_mask = (((131072 as u64)) as u32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    attrib_mask = (((1048576 as u64)) as u32);
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    attrib_mask = (((524288 as u64)) as u32);
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    attrib_mask = (((1073741824 as u64)) as u32);
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    attrib_mask = (((536870912 as u64)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return ((1 as i32)).wrapping_neg();
                },
            }
            { let __old = attrib_mask; let __nv = (__old & ((*(attrib)).attrib_mask)); attrib_mask = __nv; __nv };
            if (!((attrib_mask) != 0)) {
                continue '__kf_loop_1;
            }
            if (((2 as u64)) <= ((((*(ofst_meq128))) as u64))) {
                {
                    { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_mac_eq\0".as_ptr()) as *const u8), (3076 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_mac_eq\0".as_ptr()) as *const u8), (3076 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_mac_eq\0".as_ptr()) as *const u8), (3076 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset(((*(ofst_meq128))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            ipa_fltrt_get_mac_data(attrib, attrib_mask, (((&raw mut (offset))) as *mut u8), (((&raw mut (mac_addr))) as *mut *const u8), (((&raw mut (mac_addr_mask))) as *mut *const u8));
            ipa_flt_generate_mac_addr_eq(eq_atrb, offset, ((mac_addr_mask) as *mut u8), ((mac_addr) as *mut u8), (*(ofst_meq128)));
            { let __lp = (ofst_meq128) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    return (0 as i32);
}

// source line 3096
#[inline(always)]
unsafe extern "C" fn ipa_flt_generat_vlan_eq(mut attrib: *const ipa_rule_attrib, mut en_rule: *mut u16, mut ofst_meq32: *mut u8, mut eq_atrb: *mut ipa_ipfltri_rule_eq) -> i32 {
    if ((((((*(attrib)).attrib_mask) as u64)) & ((268435456 as u64)))) != 0 {
        let mut vlan_tag: u32 = 0 as u32;
        if (((2 as u64)) <= ((((*(ofst_meq32))) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generat_vlan_eq\0".as_ptr()) as *const u8), (3104 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generat_vlan_eq\0".as_ptr()) as *const u8), (3104 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generat_vlan_eq\0".as_ptr()) as *const u8), (3104 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset(((*(ofst_meq32))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((*(ofst_meq32))) as isize))).offset = ((((6 as i32)).wrapping_neg()) as i8);
        vlan_tag = ((((((-2130706432i128) as i32)) | ((((((*(attrib)).vlan_id) as i32)) & ((4095 as i32)))))) as u32);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((*(ofst_meq32))) as isize))).mask = (4294905855 as u32);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((*(ofst_meq32))) as isize))).value = vlan_tag;
        { let __lp = (ofst_meq32) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return (0 as i32);
}

// source line 3121
unsafe extern "C" fn ipa_flt_generate_eq_ip4(mut ip: u32, mut attrib: *const ipa_rule_attrib, mut eq_atrb: *mut ipa_ipfltri_rule_eq) -> i32 {
    let mut ofst_meq32: u8 = (0 as u8);
    let mut ihl_ofst_rng16: u8 = (0 as u8);
    let mut ihl_ofst_meq32: u8 = (0 as u8);
    let mut ofst_meq128: u8 = (0 as u8);
    let mut eq_bitmap: u16 = (0 as u16);
    let mut en_rule: *mut u16 = (((&raw mut (eq_bitmap))) as *mut u16);
    let mut tos_done: bool = ((0 as i32)) != 0;
    if ((((((*(attrib)).attrib_mask) as u64)) & ((134217728 as u64)))) != 0 {
        if (!((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3135 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3135 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3135 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).tos_eq_present = (((1 as i32)) as u8);
        (*(eq_atrb)).tos_eq = (0 as u8);
    }
    if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
        if (!((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((255 as i32))))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d tos eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3150 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d tos eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3150 as i32));
                    }
                }
            }
        } else {
            { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            (*(eq_atrb)).tos_eq_present = (((1 as i32)) as u8);
            (*(eq_atrb)).tos_eq = (((*(attrib)).u).v4).tos;
        }
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((2 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).protocol_eq_present = (((1 as i32)) as u8);
        (*(eq_atrb)).protocol_eq = (((*(attrib)).u).v4).protocol;
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((1612578816 as u64)))) != 0 {
        if (ipa_flt_generate_mac_eq(attrib, en_rule, (((&raw mut (ofst_meq128))) as *mut u8), eq_atrb)) != 0 {
            return ((1 as i32)).wrapping_neg();
        }
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((4194304 as u64)))) != 0 {
        if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3174 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3174 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3174 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((8 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))).offset = (((12 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))).mask = (((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))).value = (((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8388608 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3207 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3207 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3207 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((12 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((131072 as i32)) as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((131072 as i32)) as u32);
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((65536 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3221 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3221 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3221 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).mask = (((((((*(attrib)).tos_mask) as i32)) << (((16 as i32)) as u32))) as u32);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).value = (((((((*(attrib)).tos_value) as i32)) << (((16 as i32)) as u32))) as u32);
        { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((4 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3236 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3236 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3236 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).offset = (((12 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).mask = (((*(attrib)).u).v4).src_addr_mask;
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).value = (((*(attrib)).u).v4).src_addr;
        { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3251 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3251 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3251 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).offset = (((16 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).mask = (((*(attrib)).u).v4).dst_addr_mask;
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).value = (((*(attrib)).u).v4).dst_addr;
        { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((2097152 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3266 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3266 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3266 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).offset = ((((2 as i32)).wrapping_neg()) as i8);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).mask = ((((((__fswab16((*(attrib)).ether_type)) as i32)) as u16)) as u32);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).value = ((((((__fswab16((*(attrib)).ether_type)) as i32)) as u16)) as u32);
        { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
    }
    if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
        if (((2 as u64)) <= (((ofst_meq32) as u64))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3281 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3281 as i32));
                    }
                }
            }
        } else {
            { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).offset = (0 as i8);
            ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).mask = (((16711680 as i32)) as u32);
            ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).value = (((((((((*(attrib)).u).v4).tos) as i32)) << (((16 as i32)) as u32))) as u32);
            { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
            tos_done = ((1 as i32)) != 0;
        }
    }
    if (ipa_flt_generat_vlan_eq(attrib, en_rule, (((&raw mut (ofst_meq32))) as *mut u8), eq_atrb)) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((64 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3305 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3305 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3305 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((255 as i32)) as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((*(attrib)).r#type) as u32);
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((128 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3320 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3320 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3320 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((1 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((255 as i32)) as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((*(attrib)).code) as u32);
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((256 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3335 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3335 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3335 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (4294967295 as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (*(attrib)).spi;
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3351 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3351 as i32));
                    }
                }
            }
        } else {
            { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((128 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((16711680 as i32)) as u32);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((((((((*(attrib)).u).v4).tos) as i32)) << (((16 as i32)) as u32))) as u32);
            { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
            tos_done = ((1 as i32)) != 0;
        }
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16384 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).metadata_meq32_present = (((1 as i32)) as u8);
        ((*(eq_atrb)).metadata_meq32).offset = (0 as i8);
        ((*(eq_atrb)).metadata_meq32).mask = (*(attrib)).meta_data_mask;
        ((*(eq_atrb)).metadata_meq32).value = (*(attrib)).meta_data;
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3383 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3383 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3383 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((((*(attrib)).src_port_hi) as i32)) < ((((*(attrib)).src_port_lo) as i32))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3387 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3387 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3387 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).src_port_lo;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).src_port_hi;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((32 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3403 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3403 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3403 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((((*(attrib)).dst_port_hi) as i32)) < ((((*(attrib)).dst_port_lo) as i32))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3407 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3407 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3407 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((2 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).dst_port_lo;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).dst_port_hi;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((512 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3423 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3423 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3423 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).src_port;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).src_port;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((1024 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3439 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3439 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3439 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((2 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).dst_port;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).dst_port;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((32768 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).ipv4_frag_eq_present = (((1 as i32)) as u8);
    }
    if ((((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0) && ((!(tos_done)))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d could not find equation for tos\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3458 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d could not find equation for tos\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3458 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d could not find equation for tos\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip4\0".as_ptr()) as *const u8), (3458 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*(eq_atrb)).rule_eq_bitmap = (*(en_rule));
    (*(eq_atrb)).num_offset_meq_32 = ofst_meq32;
    (*(eq_atrb)).num_ihl_offset_range_16 = ihl_ofst_rng16;
    (*(eq_atrb)).num_ihl_offset_meq_32 = ihl_ofst_meq32;
    (*(eq_atrb)).num_offset_meq_128 = ofst_meq128;
    return (0 as i32);
}

// source line 3471
unsafe extern "C" fn ipa_flt_generate_eq_ip6(mut ip: u32, mut attrib: *const ipa_rule_attrib, mut eq_atrb: *mut ipa_ipfltri_rule_eq) -> i32 {
    let mut ofst_meq32: u8 = (0 as u8);
    let mut ihl_ofst_rng16: u8 = (0 as u8);
    let mut ihl_ofst_meq32: u8 = (0 as u8);
    let mut ofst_meq128: u8 = (0 as u8);
    let mut eq_bitmap: u16 = (0 as u16);
    let mut en_rule: *mut u16 = (((&raw mut (eq_bitmap))) as *mut u16);
    if ((((((*(attrib)).attrib_mask) as u64)) & ((134217728 as u64)))) != 0 {
        if (!((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3484 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3484 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d is_pure_ack eq not supported\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3484 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).tos_eq_present = (((1 as i32)) as u8);
        (*(eq_atrb)).tos_eq = (0 as u8);
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8192 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).protocol_eq_present = (((1 as i32)) as u8);
        (*(eq_atrb)).protocol_eq = (((*(attrib)).u).v6).next_hdr;
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((2048 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).tc_eq_present = (((1 as i32)) as u8);
        (*(eq_atrb)).tc_eq = (((*(attrib)).u).v6).tc;
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((4 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq128) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3513 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3513 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3513 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset((ofst_meq128) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).offset = (((8 as i32)) as i8);
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((2 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr_mask)) as *const u32)).wrapping_offset(((3 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((1 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((2 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).src_addr)) as *const u32)).wrapping_offset(((3 as i32)) as isize));
        { let __old = ofst_meq128; let __nv = (__old).wrapping_add(1); ofst_meq128 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq128) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3541 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3541 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3541 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset((ofst_meq128) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).offset = (((24 as i32)) as i8);
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((2 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr_mask)) as *const u32)).wrapping_offset(((3 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((1 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((2 as i32)) as isize));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32))) = (*((((&raw const (((*(attrib)).u).v6).dst_addr)) as *const u32)).wrapping_offset(((3 as i32)) as isize));
        { let __old = ofst_meq128; let __nv = (__old).wrapping_add(1); ofst_meq128 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((65536 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq128) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3569 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3569 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq128 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3569 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq128))) as *const i32)).wrapping_offset((ofst_meq128) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).offset = (0 as i8);
        memset((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((12 as i32)) as u64));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).mask)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32))) = (((((((*(attrib)).tos_mask) as i32)) << (((20 as i32)) as u32))) as u32);
        memset((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((12 as i32)) as u64));
        (*(((((((&raw mut ((*((((&raw mut (*(eq_atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((ofst_meq128) as isize))).value)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32))) = (((((((*(attrib)).tos_value) as i32)) << (((20 as i32)) as u32))) as u32);
        { let __old = ofst_meq128; let __nv = (__old).wrapping_add(1); ofst_meq128 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((1612578816 as u64)))) != 0 {
        if (ipa_flt_generate_mac_eq(attrib, en_rule, (((&raw mut (ofst_meq128))) as *mut u8), eq_atrb)) != 0 {
            return ((1 as i32)).wrapping_neg();
        }
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((4194304 as u64)))) != 0 {
        if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3594 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3594 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3594 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((8 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))))) | ((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))).offset = (((12 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))).mask = (((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr_mask)) as *const u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))).value = (((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)) | ((((((((((*((((&raw const (*(attrib)).dst_mac_addr)) as *const u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))));
        { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8388608 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3627 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3627 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3627 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((12 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((131072 as i32)) as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((131072 as i32)) as u32);
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16777216 as u64)))) != 0 {
        if (((((2 as u64)) <= (((ihl_ofst_meq32) as u64)))) || ((((2 as u64)) <= (((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as u64))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3643 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3643 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3643 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((((((ihl_ofst_meq32) as i32)).wrapping_add((1 as i32)))) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((30 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((16711680 as i32)) as u32);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((393216 as i32)) as u32);
        } else {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((26 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((65280 as i32)) as u32);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((1536 as i32)) as u32);
        }
        if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((54 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((131072 as i32)) as u32);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((131072 as i32)) as u32);
        } else {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((74 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((131072 as i32)) as u32);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((131072 as i32)) as u32);
        }
        { let __old = ihl_ofst_meq32; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ihl_ofst_meq32 = __nv; __nv };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((33554432 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3686 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3686 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3686 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((22 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (4026531840 as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((((*(attrib)).r#type) as u32)) << (((24 as i32)) as u32));
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((67108864 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3703 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3703 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3703 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((38 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((*(attrib)).u).v4).dst_addr_mask;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((*(attrib)).u).v4).dst_addr;
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((2097152 as u64)))) != 0 {
        if (((2 as u64)) <= (((ofst_meq32) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3719 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3719 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3719 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ofst_meq32))) as *const i32)).wrapping_offset((ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).offset = ((((2 as i32)).wrapping_neg()) as i8);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).mask = ((((((__fswab16((*(attrib)).ether_type)) as i32)) as u16)) as u32);
        ((*((((&raw mut (*(eq_atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ofst_meq32) as isize))).value = ((((((__fswab16((*(attrib)).ether_type)) as i32)) as u16)) as u32);
        { let __old = ofst_meq32; let __nv = (__old).wrapping_add(1); ofst_meq32 = __nv; __old };
    }
    if (ipa_flt_generat_vlan_eq(attrib, en_rule, (((&raw mut (ofst_meq32))) as *mut u8), eq_atrb)) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((64 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3738 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3738 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3738 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((255 as i32)) as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((*(attrib)).r#type) as u32);
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((128 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3753 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3753 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3753 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (((1 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (((255 as i32)) as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (((*(attrib)).code) as u32);
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((256 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_meq32) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3768 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3768 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_meq32 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3768 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_meq32))) as *const i32)).wrapping_offset((ihl_ofst_meq32) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).mask = (4294967295 as u32);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((ihl_ofst_meq32) as isize))).value = (*(attrib)).spi;
        { let __old = ihl_ofst_meq32; let __nv = (__old).wrapping_add(1); ihl_ofst_meq32 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16384 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).metadata_meq32_present = (((1 as i32)) as u8);
        ((*(eq_atrb)).metadata_meq32).offset = (0 as i8);
        ((*(eq_atrb)).metadata_meq32).mask = (*(attrib)).meta_data_mask;
        ((*(eq_atrb)).metadata_meq32).value = (*(attrib)).meta_data;
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((512 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3793 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3793 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3793 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).src_port;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).src_port;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((1024 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3809 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3809 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3809 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((2 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).dst_port;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).dst_port;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3825 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3825 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3825 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((((*(attrib)).src_port_hi) as i32)) < ((((*(attrib)).src_port_lo) as i32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3829 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3829 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad src port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3829 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (0 as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).src_port_lo;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).src_port_hi;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((32 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3845 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3845 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3845 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((((*(attrib)).dst_port_hi) as i32)) < ((((*(attrib)).dst_port_lo) as i32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3849 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3849 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d bad dst port range param\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3849 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((2 as i32)) as i8);
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).dst_port_lo;
        ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).dst_port_hi;
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16777216 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3865 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3865 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3865 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((21 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (((69 as i32)) as u16);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (((69 as i32)) as u16);
        } else {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((20 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).ether_type;
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).ether_type;
        }
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16777216 as u64)))) != 0 {
        if (((2 as u64)) <= (((ihl_ofst_rng16) as u64))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3891 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3891 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ran out of ihl_rng16 eq\n\0".as_ptr()) as *const u8), ((b"ipa_flt_generate_eq_ip6\0".as_ptr()) as *const u8), (3891 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((*((((&raw const (ipa3_0_ihl_ofst_rng16))) as *const i32)).wrapping_offset((ihl_ofst_rng16) as isize))) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        if (((((*(attrib)).ether_type) as i32)) == ((2048 as i32))) {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((21 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (((69 as i32)) as u16);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (((69 as i32)) as u16);
        } else {
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).offset = (((20 as i32)) as i8);
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_low = (*(attrib)).ether_type;
            ((*((((&raw mut (*(eq_atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((ihl_ofst_rng16) as isize))).range_high = (*(attrib)).ether_type;
        }
        { let __old = ihl_ofst_rng16; let __nv = (__old).wrapping_add(1); ihl_ofst_rng16 = __nv; __old };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((4096 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((14 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).fl_eq_present = (((1 as i32)) as u8);
        (*(eq_atrb)).fl_eq = (((*(attrib)).u).v6).flow_label;
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((32768 as u64)))) != 0 {
        { let __lp = (en_rule) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        (*(eq_atrb)).ipv4_frag_eq_present = (((1 as i32)) as u8);
    }
    (*(eq_atrb)).rule_eq_bitmap = (*(en_rule));
    (*(eq_atrb)).num_offset_meq_32 = ofst_meq32;
    (*(eq_atrb)).num_ihl_offset_range_16 = ihl_ofst_rng16;
    (*(eq_atrb)).num_ihl_offset_meq_32 = ihl_ofst_meq32;
    (*(eq_atrb)).num_offset_meq_128 = ofst_meq128;
    return (0 as i32);
}

// source line 3935
unsafe extern "C" fn ipa_fltrt_parse_hw_rule_eq(mut addr: *mut u8, mut hdr_sz: u32, mut atrb: *mut ipa_ipfltri_rule_eq, mut rule_size: *mut u32) -> i32 {
    let mut eq_bitmap: u16 = 0 as u16;
    let mut extra_bytes: i32 = 0 as i32;
    let mut extra: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut dummy_extra_wrd: u8 = 0 as u8;
    if (((((!(!(addr).is_null()))) || ((!(!(atrb).is_null()))))) || ((!(!(rule_size).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input error: addr=%pK atrb=%pK rule_size=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (3947 as i32), addr, atrb, rule_size) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error: addr=%pK atrb=%pK rule_size=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (3947 as i32), addr, atrb, rule_size);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error: addr=%pK atrb=%pK rule_size=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (3947 as i32), addr, atrb, rule_size);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    eq_bitmap = (*(atrb)).rule_eq_bitmap;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d eq_bitmap=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (3953 as i32), ((eq_bitmap) as i32));
            }
        }
    }
    if (((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32)))) && ((((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) as u32))))) != 0)) {
        (*(atrb)).tos_eq_present = (((1 as i32)) as u8);
    }
    if (((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((255 as i32)))) && ((((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))))) != 0)) {
        (*(atrb)).tos_eq_present = (((1 as i32)) as u8);
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))))) != 0 {
        (*(atrb)).protocol_eq_present = (((1 as i32)) as u8);
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))))) != 0 {
        (*(atrb)).tc_eq_present = (((1 as i32)) as u8);
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_offset_meq_128)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_offset_meq_128)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_offset_meq_32)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_offset_meq_32)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_ihl_offset_meq_32)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_ihl_offset_meq_32)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32)) as u32))))) != 0 {
        (*(atrb)).metadata_meq32_present = (((1 as i32)) as u8);
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_ihl_offset_range_16)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as i32)) as u32))))) != 0 {
        { let __lp = ((&raw mut (*(atrb)).num_ihl_offset_range_16)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as i32)) as u32))))) != 0 {
        (*(atrb)).ihl_offset_eq_32_present = (((1 as i32)) as u8);
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) as i32)) as u32))))) != 0 {
        (*(atrb)).ihl_offset_eq_16_present = (((1 as i32)) as u8);
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((14 as i32)) as isize))) as i32)) as u32))))) != 0 {
        (*(atrb)).fl_eq_present = (((1 as i32)) as u8);
    }
    if (((((eq_bitmap) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as i32)) as u32))))) != 0 {
        (*(atrb)).ipv4_frag_eq_present = (((1 as i32)) as u8);
    }
    extra_bytes = ipa_fltrt_calc_extra_wrd_bytes(((atrb) as *const ipa_ipfltri_rule_eq));
    if ((extra_bytes) > ((13 as i32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (4004 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (4004 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d too much extra bytes\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (4004 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    } else {
        if ((extra_bytes) > ((8 as i32))) {
            extra = (addr).wrapping_offset((hdr_sz) as isize);
            rest = (extra).wrapping_offset(((16 as i32)) as isize);
        } else {
            if ((extra_bytes) > ((0 as i32))) {
                extra = (addr).wrapping_offset((hdr_sz) as isize);
                rest = (extra).wrapping_offset(((8 as i32)) as isize);
            } else {
                dummy_extra_wrd = (0 as u8);
                extra = (((&raw mut (dummy_extra_wrd))) as *mut u8);
                rest = (addr).wrapping_offset((hdr_sz) as isize);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d addr=0x%pK extra=0x%pK rest=0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (4021 as i32), addr, extra, rest);
            }
        }
    }
    if (((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((255 as i32)))) && (((((*(atrb)).tos_eq_present) as i32)) != 0)) {
        (*(atrb)).tos_eq = (*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }));
    }
    if (((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) != ((255 as i32)))) && (((((*(atrb)).tos_eq_present) as i32)) != 0)) {
        (*(atrb)).tos_eq = (0 as u8);
        { let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old };
    }
    if ((*(atrb)).protocol_eq_present) != 0 {
        (*(atrb)).protocol_eq = (*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }));
    }
    if ((*(atrb)).tc_eq_present) != 0 {
        (*(atrb)).tc_eq = (*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }));
    }
    if (((((*(atrb)).num_offset_meq_128) as i32)) > ((0 as i32))) {
        ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_4; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
    }
    if (((((*(atrb)).num_offset_meq_128) as i32)) > ((1 as i32))) {
        ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_5; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_6; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_7; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
        {
            i = (8 as i32);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_8; }
                (*((((&raw mut ((*((((&raw mut (*(atrb)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u8)).wrapping_offset((i) as isize)) = (*({ let __old = rest; let __nv = (__old).wrapping_offset(1); rest = __nv; __old }));
            }
        }
    }
    if (((((*(atrb)).num_offset_meq_32) as i32)) > ((0 as i32))) {
        ((*((((&raw mut (*(atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*((((&raw mut (*(atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).mask = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
        ((*((((&raw mut (*(atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).value = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    if (((((*(atrb)).num_offset_meq_32) as i32)) > ((1 as i32))) {
        ((*((((&raw mut (*(atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*((((&raw mut (*(atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).mask = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
        ((*((((&raw mut (*(atrb)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).value = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    if (((((*(atrb)).num_ihl_offset_meq_32) as i32)) > ((0 as i32))) {
        ((*((((&raw mut (*(atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*((((&raw mut (*(atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).mask = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
        ((*((((&raw mut (*(atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((0 as i32)) as isize))).value = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    if (((((*(atrb)).num_ihl_offset_meq_32) as i32)) > ((1 as i32))) {
        ((*((((&raw mut (*(atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*((((&raw mut (*(atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).mask = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
        ((*((((&raw mut (*(atrb)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset(((1 as i32)) as isize))).value = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    if ((*(atrb)).metadata_meq32_present) != 0 {
        ((*(atrb)).metadata_meq32).mask = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
        ((*(atrb)).metadata_meq32).value = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    if (((((*(atrb)).num_ihl_offset_range_16) as i32)) > ((0 as i32))) {
        ((*((((&raw mut (*(atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*((((&raw mut (*(atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).range_high = (*(((rest) as *mut u16)));
        { let __old = rest; let __nv = __old.wrapping_offset(((2 as i32)) as isize); rest = __nv; __nv };
        ((*((((&raw mut (*(atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset(((0 as i32)) as isize))).range_low = (*(((rest) as *mut u16)));
        { let __old = rest; let __nv = __old.wrapping_offset(((2 as i32)) as isize); rest = __nv; __nv };
    }
    if (((((*(atrb)).num_ihl_offset_range_16) as i32)) > ((1 as i32))) {
        ((*((((&raw mut (*(atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*((((&raw mut (*(atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).range_high = (*(((rest) as *mut u16)));
        { let __old = rest; let __nv = __old.wrapping_offset(((2 as i32)) as isize); rest = __nv; __nv };
        ((*((((&raw mut (*(atrb)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset(((1 as i32)) as isize))).range_low = (*(((rest) as *mut u16)));
        { let __old = rest; let __nv = __old.wrapping_offset(((2 as i32)) as isize); rest = __nv; __nv };
    }
    if ((*(atrb)).ihl_offset_eq_32_present) != 0 {
        ((*(atrb)).ihl_offset_eq_32).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*(atrb)).ihl_offset_eq_32).value = (*(((rest) as *mut u32)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    if ((*(atrb)).ihl_offset_eq_16_present) != 0 {
        ((*(atrb)).ihl_offset_eq_16).offset = (((*({ let __old = extra; let __nv = (__old).wrapping_offset(1); extra = __nv; __old }))) as i8);
        ((*(atrb)).ihl_offset_eq_16).value = (*(((rest) as *mut u16)));
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    if ((*(atrb)).fl_eq_present) != 0 {
        (*(atrb)).fl_eq = (*(((rest) as *mut u32)));
        { let __lp = ((&raw mut (*(atrb)).fl_eq)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((1048575 as i32)) as u32))); *__lp = __nv; __nv };
        { let __old = rest; let __nv = __old.wrapping_offset(((4 as i32)) as isize); rest = __nv; __nv };
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d before rule alignment rest=0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (4127 as i32), rest);
            }
        }
    }
    rest = ((((((((rest) as u64)).wrapping_add((((7 as i32)) as u64)))) & ((((!((7 as i32)))) as u64)))) as *mut u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d after rule alignment  rest=0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (4130 as i32), rest);
            }
        }
    }
    (*(rule_size)) = ((((((((rest) as usize as isize).wrapping_sub((addr) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d rule_size=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_parse_hw_rule_eq\0".as_ptr()) as *const u8), (4133 as i32), (*(rule_size)));
            }
        }
    }
    return (0 as i32);
}

// source line 4138
unsafe extern "C" fn ipa_rt_parse_hw_rule(mut addr: *mut u8, mut rule: *mut ipahal_rt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa3_0_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_0_rt_rule_hw_hdr);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule\0".as_ptr()) as *const u8), (4143 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa3_0_rt_rule_hw_hdr);
    atrb = (((&raw mut (*(rule)).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d read hdr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule\0".as_ptr()) as *const u8), (4148 as i32), ((*(rule_hdr)).u).word);
            }
        }
    }
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    (*(rule)).dst_pipe_idx = ((__anon_rec_7839a1f5ece3::__bf_get_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) as i32);
    if (__anon_rec_7839a1f5ece3::__bf_get_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) != 0 {
        (*(rule)).hdr_type = (((2 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_7839a1f5ece3::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) as i32)) << (((5 as i32)) as u32))) as u32);
    } else {
        (*(rule)).hdr_type = (((1 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_7839a1f5ece3::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) as i32)) << (((2 as i32)) as u32))) as u32);
    }
    (*(rule)).hdr_lcl = (!((__anon_rec_7839a1f5ece3::__bf_get_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) != 0));
    (*(rule)).priority = ((__anon_rec_7839a1f5ece3::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) as u32);
    (*(rule)).retain_hdr = (__anon_rec_7839a1f5ece3::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) != 0;
    (*(rule)).id = ((__anon_rec_7839a1f5ece3::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) as u32);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_7839a1f5ece3::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7839a1f5ece3))) as u16);
    return ipa_fltrt_parse_hw_rule_eq(addr, (((8u64)) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4175
unsafe extern "C" fn ipa_rt_parse_hw_rule_ipav4_5(mut addr: *mut u8, mut rule: *mut ipahal_rt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa4_5_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa4_5_rt_rule_hw_hdr);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (4181 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa4_5_rt_rule_hw_hdr);
    atrb = (((&raw mut (*(rule)).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d read hdr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (4186 as i32), ((*(rule_hdr)).u).word);
            }
        }
    }
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    (*(rule)).dst_pipe_idx = ((__anon_rec_7c050dd95c33::__bf_get_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as i32);
    if (__anon_rec_7c050dd95c33::__bf_get_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) != 0 {
        (*(rule)).hdr_type = (((2 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_7c050dd95c33::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as i32)) << (((5 as i32)) as u32))) as u32);
    } else {
        (*(rule)).hdr_type = (((1 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_7c050dd95c33::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as i32)) << (((2 as i32)) as u32))) as u32);
    }
    (*(rule)).hdr_lcl = (!((__anon_rec_7c050dd95c33::__bf_get_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) != 0));
    (*(rule)).priority = ((__anon_rec_7c050dd95c33::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as u32);
    (*(rule)).retain_hdr = (__anon_rec_7c050dd95c33::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) != 0;
    (*(rule)).cnt_idx = ((((((__anon_rec_7c050dd95c33::__bf_get_stats_cnt_idx_lsb((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as i32)) | (((((__anon_rec_7c050dd95c33::__bf_get_stats_cnt_idx_msb((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as i32)) << (((6 as i32)) as u32))))) as u8);
    (*(rule)).id = ((__anon_rec_7c050dd95c33::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as u32);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_7c050dd95c33::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7c050dd95c33))) as u16);
    return ipa_fltrt_parse_hw_rule_eq(addr, (((8u64)) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4215
unsafe extern "C" fn ipa_rt_parse_hw_rule_ipav5_0(mut addr: *mut u8, mut rule: *mut ipahal_rt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa5_0_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_0_rt_rule_hw_hdr);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (4221 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa5_0_rt_rule_hw_hdr);
    atrb = (((&raw mut (*(rule)).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d read hdr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (4226 as i32), ((*(rule_hdr)).u).word);
            }
        }
    }
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    (*(rule)).dst_pipe_idx = ((__anon_rec_fba260ce6de3::__bf_get_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as i32);
    if (__anon_rec_fba260ce6de3::__bf_get_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) != 0 {
        (*(rule)).hdr_type = (((2 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_fba260ce6de3::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as i32)) << (((5 as i32)) as u32))) as u32);
    } else {
        (*(rule)).hdr_type = (((1 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_fba260ce6de3::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as i32)) << (((2 as i32)) as u32))) as u32);
    }
    (*(rule)).hdr_lcl = (!((__anon_rec_fba260ce6de3::__bf_get_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) != 0));
    (*(rule)).priority = ((__anon_rec_fba260ce6de3::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as u32);
    (*(rule)).retain_hdr = (__anon_rec_fba260ce6de3::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) != 0;
    (*(rule)).cnt_idx = ((__anon_rec_fba260ce6de3::__bf_get_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as u8);
    (*(rule)).id = ((__anon_rec_fba260ce6de3::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as u32);
    (*(rule)).close_aggr_irq_mod = ((__anon_rec_fba260ce6de3::__bf_get_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as u8);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_fba260ce6de3::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_fba260ce6de3))) as u16);
    return ipa_fltrt_parse_hw_rule_eq(addr, (((8u64)) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4255
unsafe extern "C" fn ipa_rt_parse_hw_rule_ipav5_5(mut addr: *mut u8, mut rule: *mut ipahal_rt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa5_5_rt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_rt_rule_hw_hdr);
    let mut ext_hdr: *mut ipa5_5_rt_rule_hw_hdr_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_rt_rule_hw_hdr_ext);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    let mut ext_hdr_sz: u32 = (0 as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (4263 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa5_5_rt_rule_hw_hdr);
    atrb = (((&raw mut (*(rule)).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d read hdr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_rt_parse_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (4268 as i32), ((*(rule_hdr)).u).word);
            }
        }
    }
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    (*(rule)).dst_pipe_idx = ((__anon_rec_c5f6353d34e3::__bf_get_pipe_dest_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as i32);
    if (__anon_rec_c5f6353d34e3::__bf_get_proc_ctx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) != 0 {
        (*(rule)).hdr_type = (((2 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_c5f6353d34e3::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as i32)) << (((5 as i32)) as u32))) as u32);
    } else {
        (*(rule)).hdr_type = (((1 as i32)) as u32);
        (*(rule)).hdr_ofst = ((((((__anon_rec_c5f6353d34e3::__bf_get_hdr_offset((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as i32)) << (((2 as i32)) as u32))) as u32);
    }
    (*(rule)).hdr_lcl = (!((__anon_rec_c5f6353d34e3::__bf_get_system((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) != 0));
    (*(rule)).priority = ((__anon_rec_c5f6353d34e3::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as u32);
    (*(rule)).retain_hdr = (__anon_rec_c5f6353d34e3::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) != 0;
    (*(rule)).cnt_idx = ((__anon_rec_c5f6353d34e3::__bf_get_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as u8);
    (*(rule)).id = ((__anon_rec_c5f6353d34e3::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as u32);
    (*(rule)).close_aggr_irq_mod = ((__anon_rec_c5f6353d34e3::__bf_get_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as u8);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_c5f6353d34e3::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) as u16);
    if (__anon_rec_c5f6353d34e3::__bf_get_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c5f6353d34e3))) != 0 {
        ext_hdr = (((addr).wrapping_offset(((8u64)) as isize)) as *mut ipa5_5_rt_rule_hw_hdr_ext);
        (*(rule)).ttl_update = ((__anon_rec_38093b99335b::__bf_get_ttl((((&raw mut ((*(ext_hdr)).u).hdr)) as *const __anon_rec_38093b99335b))) as u8);
        (*(rule)).qos_class = ((__anon_rec_38093b99335b::__bf_get_qos_class((((&raw mut ((*(ext_hdr)).u).hdr)) as *const __anon_rec_38093b99335b))) as u8);
        (*(rule)).skip_ingress = ((__anon_rec_38093b99335b::__bf_get_skip_ingress((((&raw mut ((*(ext_hdr)).u).hdr)) as *const __anon_rec_38093b99335b))) as u8);
        ext_hdr_sz = (((2u64)) as u32);
    }
    return ipa_fltrt_parse_hw_rule_eq(addr, (((((8u64)).wrapping_add(((ext_hdr_sz) as u64)))) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4307
unsafe extern "C" fn ipa_flt_parse_hw_rule(mut addr: *mut u8, mut rule: *mut ipahal_flt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa3_0_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_0_flt_rule_hw_hdr);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule\0".as_ptr()) as *const u8), (4312 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa3_0_flt_rule_hw_hdr);
    atrb = (((&raw mut ((*(rule)).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    match ((((__anon_rec_01d2386999ab::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ((*(rule)).rule).action = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule\0".as_ptr()) as *const u8), (4337 as i32), ((__anon_rec_01d2386999ab::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule\0".as_ptr()) as *const u8), (4337 as i32), ((__anon_rec_01d2386999ab::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule\0".as_ptr()) as *const u8), (4337 as i32), ((__anon_rec_01d2386999ab::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as i32));
                    }
                }
            }
            (0 as i32);
            ((*(rule)).rule).action = ((__anon_rec_01d2386999ab::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as u32);
        },
    }
    ((*(rule)).rule).rt_tbl_idx = ((__anon_rec_01d2386999ab::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as u32);
    ((*(rule)).rule).retain_hdr = ((__anon_rec_01d2386999ab::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as u8);
    (*(rule)).priority = ((__anon_rec_01d2386999ab::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as u32);
    (*(rule)).id = ((__anon_rec_01d2386999ab::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as u32);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_01d2386999ab::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_01d2386999ab))) as u16);
    ((*(rule)).rule).eq_attrib_type = (((1 as i32)) as u8);
    return ipa_fltrt_parse_hw_rule_eq(addr, (((8u64)) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4353
unsafe extern "C" fn ipa_flt_parse_hw_rule_ipav4(mut addr: *mut u8, mut rule: *mut ipahal_flt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa4_0_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa4_0_flt_rule_hw_hdr);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4\0".as_ptr()) as *const u8), (4359 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa4_0_flt_rule_hw_hdr);
    atrb = (((&raw mut ((*(rule)).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    match ((((__anon_rec_d4e5cb68da93::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ((*(rule)).rule).action = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4\0".as_ptr()) as *const u8), (4384 as i32), ((__anon_rec_d4e5cb68da93::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4\0".as_ptr()) as *const u8), (4384 as i32), ((__anon_rec_d4e5cb68da93::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4\0".as_ptr()) as *const u8), (4384 as i32), ((__anon_rec_d4e5cb68da93::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as i32));
                    }
                }
            }
            (0 as i32);
            ((*(rule)).rule).action = ((__anon_rec_d4e5cb68da93::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u32);
        },
    }
    ((*(rule)).rule).rt_tbl_idx = ((__anon_rec_d4e5cb68da93::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u32);
    ((*(rule)).rule).retain_hdr = ((__anon_rec_d4e5cb68da93::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u8);
    (*(rule)).priority = ((__anon_rec_d4e5cb68da93::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u32);
    (*(rule)).id = ((__anon_rec_d4e5cb68da93::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u32);
    ((*(rule)).rule).pdn_idx = ((__anon_rec_d4e5cb68da93::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u8);
    ((*(rule)).rule).set_metadata = ((__anon_rec_d4e5cb68da93::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u8);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_d4e5cb68da93::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_d4e5cb68da93))) as u16);
    ((*(rule)).rule).eq_attrib_type = (((1 as i32)) as u8);
    return ipa_fltrt_parse_hw_rule_eq(addr, (((8u64)) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4402
unsafe extern "C" fn ipa_flt_parse_hw_rule_ipav4_5(mut addr: *mut u8, mut rule: *mut ipahal_flt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa4_5_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa4_5_flt_rule_hw_hdr);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (4408 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa4_5_flt_rule_hw_hdr);
    atrb = (((&raw mut ((*(rule)).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    match ((((__anon_rec_afbf719796a3::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ((*(rule)).rule).action = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (4433 as i32), ((__anon_rec_afbf719796a3::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (4433 as i32), ((__anon_rec_afbf719796a3::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav4_5\0".as_ptr()) as *const u8), (4433 as i32), ((__anon_rec_afbf719796a3::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32));
                    }
                }
            }
            (0 as i32);
            ((*(rule)).rule).action = ((__anon_rec_afbf719796a3::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u32);
        },
    }
    ((*(rule)).rule).rt_tbl_idx = ((__anon_rec_afbf719796a3::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u32);
    ((*(rule)).rule).retain_hdr = ((__anon_rec_afbf719796a3::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u8);
    (*(rule)).priority = ((__anon_rec_afbf719796a3::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u32);
    (*(rule)).id = ((__anon_rec_afbf719796a3::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u32);
    ((*(rule)).rule).pdn_idx = ((__anon_rec_afbf719796a3::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u8);
    ((*(rule)).rule).set_metadata = ((__anon_rec_afbf719796a3::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u8);
    (*(rule)).cnt_idx = ((((((__anon_rec_afbf719796a3::__bf_get_stats_cnt_idx_lsb((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32)) | (((((__anon_rec_afbf719796a3::__bf_get_stats_cnt_idx_msb((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as i32)) << (((6 as i32)) as u32))))) as u8);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_afbf719796a3::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_afbf719796a3))) as u16);
    ((*(rule)).rule).eq_attrib_type = (((1 as i32)) as u8);
    return ipa_fltrt_parse_hw_rule_eq(addr, (((8u64)) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4453
unsafe extern "C" fn ipa_flt_parse_hw_rule_ipav5_0(mut addr: *mut u8, mut rule: *mut ipahal_flt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa5_0_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_0_flt_rule_hw_hdr);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (4459 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa5_0_flt_rule_hw_hdr);
    atrb = (((&raw mut ((*(rule)).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    match ((((__anon_rec_7ccb3d3f6d63::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ((*(rule)).rule).action = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (4484 as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (4484 as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_0\0".as_ptr()) as *const u8), (4484 as i32), ((__anon_rec_7ccb3d3f6d63::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as i32));
                    }
                }
            }
            (0 as i32);
            ((*(rule)).rule).action = ((__anon_rec_7ccb3d3f6d63::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u32);
        },
    }
    ((*(rule)).rule).rt_tbl_idx = ((__anon_rec_7ccb3d3f6d63::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u32);
    ((*(rule)).rule).retain_hdr = ((__anon_rec_7ccb3d3f6d63::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u8);
    (*(rule)).priority = ((__anon_rec_7ccb3d3f6d63::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u32);
    (*(rule)).id = ((__anon_rec_7ccb3d3f6d63::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u32);
    ((*(rule)).rule).pdn_idx = ((__anon_rec_7ccb3d3f6d63::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u8);
    ((*(rule)).rule).set_metadata = ((__anon_rec_7ccb3d3f6d63::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u8);
    (*(rule)).cnt_idx = ((__anon_rec_7ccb3d3f6d63::__bf_get_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u8);
    ((*(rule)).rule).close_aggr_irq_mod = ((__anon_rec_7ccb3d3f6d63::__bf_get_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u8);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_7ccb3d3f6d63::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_7ccb3d3f6d63))) as u16);
    ((*(rule)).rule).eq_attrib_type = (((1 as i32)) as u8);
    return ipa_fltrt_parse_hw_rule_eq(addr, (((8u64)) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4504
unsafe extern "C" fn ipa_flt_parse_hw_rule_ipav5_5(mut addr: *mut u8, mut rule: *mut ipahal_flt_rule_entry) -> i32 {
    let mut rule_hdr: *mut ipa5_5_flt_rule_hw_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_flt_rule_hw_hdr);
    let mut ext_hdr: *mut ipa5_5_flt_rule_hw_hdr_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa5_5_flt_rule_hw_hdr_ext);
    let mut atrb: *mut ipa_ipfltri_rule_eq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ipfltri_rule_eq);
    let mut ext_hdr_sz: u32 = (0 as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (4512 as i32));
            }
        }
    }
    rule_hdr = ((addr) as *mut ipa5_5_flt_rule_hw_hdr);
    atrb = (((&raw mut ((*(rule)).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq);
    if ((((*(rule_hdr)).u).word) == ((0 as u64))) {
        (*(rule)).rule_size = (0 as u32);
        return (0 as i32);
    }
    match ((((__anon_rec_c18e85a9fc5f::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ((*(rule)).rule).action = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((*(rule)).rule).action = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (4537 as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (4537 as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Rule Action %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_parse_hw_rule_ipav5_5\0".as_ptr()) as *const u8), (4537 as i32), ((__anon_rec_c18e85a9fc5f::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as i32));
                    }
                }
            }
            (0 as i32);
            ((*(rule)).rule).action = ((__anon_rec_c18e85a9fc5f::__bf_get_action((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u32);
        },
    }
    ((*(rule)).rule).rt_tbl_idx = ((__anon_rec_c18e85a9fc5f::__bf_get_rt_tbl_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u32);
    ((*(rule)).rule).retain_hdr = ((__anon_rec_c18e85a9fc5f::__bf_get_retain_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u8);
    (*(rule)).priority = ((__anon_rec_c18e85a9fc5f::__bf_get_priority((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u32);
    (*(rule)).id = ((__anon_rec_c18e85a9fc5f::__bf_get_rule_id((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u32);
    ((*(rule)).rule).pdn_idx = ((__anon_rec_c18e85a9fc5f::__bf_get_pdn_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u8);
    ((*(rule)).rule).set_metadata = ((__anon_rec_c18e85a9fc5f::__bf_get_set_metadata((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u8);
    (*(rule)).cnt_idx = ((__anon_rec_c18e85a9fc5f::__bf_get_stats_cnt_idx((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u8);
    ((*(rule)).rule).close_aggr_irq_mod = ((__anon_rec_c18e85a9fc5f::__bf_get_close_aggr_irq_mod((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u8);
    (*(atrb)).rule_eq_bitmap = ((__anon_rec_c18e85a9fc5f::__bf_get_en_rule((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) as u16);
    ((*(rule)).rule).eq_attrib_type = (((1 as i32)) as u8);
    if (__anon_rec_c18e85a9fc5f::__bf_get_ext_hdr((((&raw mut ((*(rule_hdr)).u).hdr)) as *const __anon_rec_c18e85a9fc5f))) != 0 {
        ext_hdr = (((addr).wrapping_offset(((8u64)) as isize)) as *mut ipa5_5_flt_rule_hw_hdr_ext);
        ((*(rule)).rule).ttl_update = ((__anon_rec_c87a7f811223::__bf_get_ttl((((&raw mut ((*(ext_hdr)).u).hdr)) as *const __anon_rec_c87a7f811223))) as u8);
        ((*(rule)).rule).qos_class = ((__anon_rec_c87a7f811223::__bf_get_qos_class((((&raw mut ((*(ext_hdr)).u).hdr)) as *const __anon_rec_c87a7f811223))) as u8);
        ext_hdr_sz = (((2u64)) as u32);
    }
    return ipa_fltrt_parse_hw_rule_eq(addr, (((((8u64)).wrapping_add(((ext_hdr_sz) as u64)))) as u32), atrb, (((&raw mut (*(rule)).rule_size)) as *mut u32));
}

// source line 4572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_fltrt_init(mut ipa_hw_type: u32) -> i32 {
    let mut zero_obj: ipahal_fltrt_obj = core::mem::zeroed::<ipahal_fltrt_obj>();
    let mut i: i32 = 0 as i32;
    let mut mem: *mut ipa_mem_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mem_buffer);
    let mut rc: i32 = 0 as i32;
    let mut eq_bits: u32 = 0 as u32;
    let mut eq_bitfield: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    let mut __ret_warn_on__2: i32 = 0 as i32;
    let mut __ret_warn_on__3: i32 = 0 as i32;
    let mut __ret_warn_on__4: i32 = 0 as i32;
    let mut __ret_warn_on__5: i32 = 0 as i32;
    let mut __ret_warn_on__6: i32 = 0 as i32;
    let mut __ret_warn_on__7: i32 = 0 as i32;
    let mut __ret_warn_on__8: i32 = 0 as i32;
    let mut __ret_warn_on__9: i32 = 0 as i32;
    let mut __ret_warn_on__10: i32 = 0 as i32;
    let mut __ret_warn_on__11: i32 = 0 as i32;
    let mut __ret_warn_on__12: i32 = 0 as i32;
    let mut __ret_warn_on__13: i32 = 0 as i32;
    let mut __ret_warn_on__14: i32 = 0 as i32;
    let mut __ret_warn_on__15: i32 = 0 as i32;
    let mut __ret_warn_on__16: i32 = 0 as i32;
    let mut __ret_warn_on__17: i32 = 0 as i32;
    let mut __ret_warn_on__18: i32 = 0 as i32;
    '__lbl_clear_empty_tbl: {
        rc = ((14 as i32)).wrapping_neg();
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4581 as i32), ipa_hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4581 as i32), ipa_hw_type);
                }
            }
        }
        if ((ipa_hw_type) >= ((((26 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid H/W type\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4584 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid H/W type\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4584 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid H/W type\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4584 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        memset((((((&raw mut (zero_obj))) as *mut ipahal_fltrt_obj)) as *mut core::ffi::c_void), (0 as i32), (152u64));
        {
            i = (10 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (ipa_hw_type))) { break '__kf_loop_1; }
                if (!((memcmp((((((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_fltrt_obj)) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut ipahal_fltrt_obj)) as *const core::ffi::c_void), (152u64))) != 0)) {
                    memcpy((((((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_fltrt_obj)) as *mut core::ffi::c_void), (((((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((i) as isize))) as *mut ipahal_fltrt_obj)) as *const core::ffi::c_void), (152u64));
                } else {
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).tbl_width) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d Zero tbl width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4603 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Zero tbl width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4603 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Zero tbl width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4603 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_163();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).sysaddr_alignment) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No tbl sysaddr alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4609 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No tbl sysaddr alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4609 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No tbl sysaddr alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4609 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_164();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).lcladdr_alignment) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No tbl lcladdr alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4615 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No tbl lcladdr alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4615 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No tbl lcladdr alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4615 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__2: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__2) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_165();
}
((core::hint::unlikely((__ret_warn_on__2) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).blk_sz_alignment) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No blk sz alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4621 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No blk sz alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4621 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No blk sz alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4621 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__3: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__3) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_166();
}
((core::hint::unlikely((__ret_warn_on__3) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).rule_start_alignment) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No rule start alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4627 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No rule start alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4627 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No rule start alignment ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4627 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__4: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__4) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_167();
}
((core::hint::unlikely((__ret_warn_on__4) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).tbl_hdr_width) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d Zero tbl hdr width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4633 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Zero tbl hdr width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4633 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Zero tbl hdr width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4633 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__5: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__5) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_168();
}
((core::hint::unlikely((__ret_warn_on__5) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).tbl_addr_mask) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d Zero tbl hdr width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4639 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Zero tbl hdr width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4639 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Zero tbl hdr width ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4639 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__6: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__6) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_169();
}
((core::hint::unlikely((__ret_warn_on__6) != 0)) as i64) };
                    }
                    if ((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).rule_id_bit_len) < ((((2 as i32)) as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d Too little bits for rule_id ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4645 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Too little bits for rule_id ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4645 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Too little bits for rule_id ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4645 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__7: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__7) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_170();
}
((core::hint::unlikely((__ret_warn_on__7) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).rule_buf_size) != 0)) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d zero rule buf size ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4651 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d zero rule buf size ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4651 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d zero rule buf size ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4651 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__8: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__8) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_171();
}
((core::hint::unlikely((__ret_warn_on__8) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).write_val_to_hdr).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No write_val_to_hdr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4657 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No write_val_to_hdr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4657 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No write_val_to_hdr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4657 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__9: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__9) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_172();
}
((core::hint::unlikely((__ret_warn_on__9) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).create_flt_bitmap).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No create_flt_bitmap CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4663 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No create_flt_bitmap CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4663 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No create_flt_bitmap CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4663 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__10: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__10) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_173();
}
((core::hint::unlikely((__ret_warn_on__10) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).create_tbl_addr).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No create_tbl_addr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4669 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No create_tbl_addr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4669 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No create_tbl_addr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4669 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__11: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__11) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_174();
}
((core::hint::unlikely((__ret_warn_on__11) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).parse_tbl_addr).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No parse_tbl_addr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4675 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No parse_tbl_addr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4675 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No parse_tbl_addr CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4675 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__12: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__12) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_175();
}
((core::hint::unlikely((__ret_warn_on__12) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).rt_generate_hw_rule).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No rt_generate_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4681 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No rt_generate_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4681 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No rt_generate_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4681 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__13: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__13) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_176();
}
((core::hint::unlikely((__ret_warn_on__13) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).flt_generate_hw_rule).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No flt_generate_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4687 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No flt_generate_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4687 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No flt_generate_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4687 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__14: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__14) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_177();
}
((core::hint::unlikely((__ret_warn_on__14) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).flt_generate_eq).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No flt_generate_eq CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4693 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No flt_generate_eq CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4693 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No flt_generate_eq CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4693 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__15: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__15) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_178();
}
((core::hint::unlikely((__ret_warn_on__15) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).rt_parse_hw_rule).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No rt_parse_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4699 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No rt_parse_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4699 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No rt_parse_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4699 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__16: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__16) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_179();
}
((core::hint::unlikely((__ret_warn_on__16) != 0)) as i64) };
                    }
                    if (!((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).flt_parse_hw_rule).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipahal %s:%d No flt_parse_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4705 as i32), ((i).wrapping_add((1 as i32)))) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No flt_parse_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4705 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No flt_parse_hw_rule CB ipaver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4705 as i32), ((i).wrapping_add((1 as i32))));
                                }
                            }
                        }
                        { let mut __ret_warn_on__17: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__17) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_180();
}
((core::hint::unlikely((__ret_warn_on__17) != 0)) as i64) };
                    }
                }
            }
        }
        eq_bits = (0 as u32);
        eq_bitfield = (((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((ipa_hw_type) as isize))).eq_bitfield)) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((17 as i32)))) { break '__kf_loop_2; }
                if (!((((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((255 as i32))))) {
                    continue '__kf_loop_2;
                }
                if (((((eq_bits) as u64)) & ((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d more than eq with same bit. eq=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4718 as i32), i) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d more than eq with same bit. eq=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4718 as i32), i);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d more than eq with same bit. eq=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4718 as i32), i);
                            }
                        }
                    }
                    { let mut __ret_warn_on__18: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__18) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_181();
}
((core::hint::unlikely((__ret_warn_on__18) != 0)) as i64) };
                    return ((14 as i32)).wrapping_neg();
                }
                { let __old = eq_bits; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).eq_bitfield)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); eq_bits = __nv; __nv };
            }
        }
        mem = (((&raw mut (*(ipahal_ctx)).empty_fltrt_tbl)) as *mut ipa_mem_buffer);
        (*(mem)).size = ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((ipa_hw_type) as isize))).tbl_width;
        (*(mem)).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, (((*(mem)).size) as u64), (((&raw mut (*(mem)).phys_base)) as *mut u64), (3264 as u32));
        if (!(!((*(mem)).base).is_null())) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d DMA buff alloc fail %d bytes for empty tbl\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4735 as i32), (*(mem)).size) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d DMA buff alloc fail %d bytes for empty tbl\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4735 as i32), (*(mem)).size);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d DMA buff alloc fail %d bytes for empty tbl\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4735 as i32), (*(mem)).size);
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        if ((((*(mem)).phys_base) & (((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset((ipa_hw_type) as isize))).sysaddr_alignment) as u64)))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Empty table buf is not address aligned 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4742 as i32), (((&raw mut (*(mem)).phys_base)) as *mut u64)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Empty table buf is not address aligned 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4742 as i32), (((&raw mut (*(mem)).phys_base)) as *mut u64));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Empty table buf is not address aligned 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4742 as i32), (((&raw mut (*(mem)).phys_base)) as *mut u64));
                    }
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_clear_empty_tbl;
        }
        memset((*(mem)).base, (0 as i32), (((*(mem)).size) as u64));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d empty table allocated in system memory\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4748 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d empty table allocated in system memory\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_init\0".as_ptr()) as *const u8), (4748 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: clear_empty_tbl
    dma_free_coherent((*(ipahal_ctx)).ipa_pdev, (((*(mem)).size) as u64), (*(mem)).base, (*(mem)).phys_base);
    return rc;
    0 as i32
}

// source line 4758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_fltrt_destroy() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_destroy\0".as_ptr()) as *const u8), (4760 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_destroy\0".as_ptr()) as *const u8), (4760 as i32));
            }
        }
    }
    if ((!(ipahal_ctx).is_null()) && (!(((*(ipahal_ctx)).empty_fltrt_tbl).base).is_null())) {
        dma_free_coherent((*(ipahal_ctx)).ipa_pdev, ((((*(ipahal_ctx)).empty_fltrt_tbl).size) as u64), ((*(ipahal_ctx)).empty_fltrt_tbl).base, ((*(ipahal_ctx)).empty_fltrt_tbl).phys_base);
    }
}

// source line 4770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_hw_tbl_hdr_width() -> u32 {
    return ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).tbl_hdr_width;
}

// source line 4779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_lcl_tbl_addr_alignment() -> u32 {
    return ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).lcladdr_alignment;
}

// source line 4785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_hw_prefetch_buf_size() -> u32 {
    return ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).prefetech_buf_size;
}

// source line 4796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_rule_max_priority() -> i32 {
    return ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).rule_max_prio;
}

// source line 4804
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_rule_decrease_priority(mut prio: *mut i32) -> i32 {
    let mut obj: *mut ipahal_fltrt_obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    if (!(!(prio).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid Input\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4811 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid Input\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4811 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid Input\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4811 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(prio))) > ((*(obj)).rule_min_prio))) || ((((*(prio))) < ((*(obj)).rule_max_prio)))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid given priority %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4817 as i32), (*(prio))) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid given priority %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4817 as i32), (*(prio)));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid given priority %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4817 as i32), (*(prio)));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = (prio) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
    if (((*(prio))) > ((*(obj)).rule_min_prio)) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Cannot decrease priority. Already on min\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4824 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Cannot decrease priority. Already on min\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4824 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Cannot decrease priority. Already on min\n\0".as_ptr()) as *const u8), ((b"ipahal_rule_decrease_priority\0".as_ptr()) as *const u8), (4824 as i32));
                }
            }
        }
        { let __lp = (prio) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub((1 as i32)); *__lp = __nv; __nv };
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_is_rule_miss_id(mut id: u32) -> bool {
    return ((id) == ((((((1 as u32)) << ((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).rule_id_bit_len) as u32))).wrapping_sub((((1 as i32)) as u32)))));
}

// source line 4845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_rule_id_hi_bit() -> u32 {
    return (((((1 as u64)) << ((((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).rule_id_bit_len).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32);
}

// source line 4851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_low_rule_id() -> u32 {
    return ((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).low_rule_id;
}

// source line 4859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_is_rule_cnt_id_valid(mut cnt_id: u8) -> bool {
    if ((((((cnt_id) as i32)) < ((0 as i32)))) || (((((cnt_id) as i32)) > ((120 as i32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 4870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_low_hdl_id() -> u32 {
    return (((1 as i32)) as u32);
}

// source line 4878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_high_hdl_id() -> u32 {
    return (((128 as i32)) as u32);
}

// source line 4893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_rt_generate_empty_img(mut tbls_num: u32, mut hash_hdr_size: u32, mut nhash_hdr_size: u32, mut mem: *mut ipa_mem_buffer, mut atomic: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut addr: u64 = 0 as u64;
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut flag: i32 = 0 as i32;
    let mut retry_count: u8 = (0 as u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4902 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4902 as i32));
            }
        }
    }
    flag = (((if (((atomic) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) })) as i32);
    obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    if (((((!((tbls_num) != 0))) || ((!((nhash_hdr_size) != 0))))) || ((!(!(mem).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input Error: tbls_num=%d nhash_hdr_sz=%d mem=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4909 as i32), tbls_num, nhash_hdr_size, mem) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input Error: tbls_num=%d nhash_hdr_sz=%d mem=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4909 as i32), tbls_num, nhash_hdr_size, mem);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input Error: tbls_num=%d nhash_hdr_sz=%d mem=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4909 as i32), tbls_num, nhash_hdr_size, mem);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(obj)).support_hash) as i32)) != 0) && ((!((hash_hdr_size) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input Error: hash_hdr_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4913 as i32), hash_hdr_size) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input Error: hash_hdr_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4913 as i32), hash_hdr_size);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input Error: hash_hdr_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4913 as i32), hash_hdr_size);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((nhash_hdr_size) < (((tbls_num).wrapping_mul((*(obj)).tbl_hdr_width)))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d No enough spc at non-hash hdr blk for all tbls\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4918 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No enough spc at non-hash hdr blk for all tbls\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4918 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No enough spc at non-hash hdr blk for all tbls\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4918 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_182();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(obj)).support_hash) as i32)) != 0) && (((hash_hdr_size) < (((tbls_num).wrapping_mul((*(obj)).tbl_hdr_width)))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d No enough spc at hash hdr blk for all tbls\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4924 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No enough spc at hash hdr blk for all tbls\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4924 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No enough spc at hash hdr blk for all tbls\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4924 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_183();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(mem)).size = ((tbls_num).wrapping_mul((*(obj)).tbl_hdr_width));
    {
        retry_count = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry_count; let __nv = (__old).wrapping_add(1); retry_count = __nv; __old }; }
            if !(((((retry_count) as i32)) < ((10 as i32)))) { break '__kf_loop_1; }
            (*(mem)).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, (((*(mem)).size) as u64), (((&raw mut (*(mem)).phys_base)) as *mut u64), ((flag) as u32));
            if !((*(mem)).base).is_null() {
                break '__kf_loop_1;
            }
        }
    }
    if (!(!((*(mem)).base).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4938 as i32), (*(mem)).size) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4938 as i32), (*(mem)).size);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_empty_img\0".as_ptr()) as *const u8), (4938 as i32), (*(mem)).size);
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    addr = (((*(obj)).create_tbl_addr).unwrap_unchecked())(((0 as i32)) != 0, (((4096 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tbls_num))) { break '__kf_loop_2; }
            (((*(obj)).write_val_to_hdr).unwrap_unchecked())(addr, ((((((*(mem)).base) as *mut u8).wrapping_offset((((((i) as u32)).wrapping_mul((*(obj)).tbl_hdr_width))) as isize) as *mut core::ffi::c_void)) as *mut u8));
        }
    }
    return (0 as i32);
}

// source line 4964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_flt_generate_empty_img(mut tbls_num: u32, mut hash_hdr_size: u32, mut nhash_hdr_size: u32, mut ep_bitmap: u64, mut mem: *mut ipa_mem_buffer, mut atomic: bool) -> i32 {
    let mut flt_spc: i32 = 0 as i32;
    let mut flt_bitmap: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut addr: u64 = 0 as u64;
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut flag: i32 = 0 as i32;
    let mut retry_count: u8 = (0 as u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry - ep_bitmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4976 as i32), ep_bitmap);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - ep_bitmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4976 as i32), ep_bitmap);
            }
        }
    }
    flag = (((if (((atomic) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) })) as i32);
    obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    if (((((!((tbls_num) != 0))) || ((!((nhash_hdr_size) != 0))))) || ((!(!(mem).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input Error: tbls_num=%d nhash_hdr_sz=%d mem=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4983 as i32), tbls_num, nhash_hdr_size, mem) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input Error: tbls_num=%d nhash_hdr_sz=%d mem=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4983 as i32), tbls_num, nhash_hdr_size, mem);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input Error: tbls_num=%d nhash_hdr_sz=%d mem=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4983 as i32), tbls_num, nhash_hdr_size, mem);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(obj)).support_hash) as i32)) != 0) && ((!((hash_hdr_size) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input Error: hash_hdr_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4987 as i32), hash_hdr_size) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input Error: hash_hdr_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4987 as i32), hash_hdr_size);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input Error: hash_hdr_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4987 as i32), hash_hdr_size);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (*(obj)).support_hash {
        flt_spc = ((hash_hdr_size) as i32);
        if (ep_bitmap) != 0 {
            { let __old = flt_spc; let __nv = __old.wrapping_sub((((*(obj)).tbl_hdr_width) as i32)); flt_spc = __nv; __nv };
        }
        { let __old = flt_spc; let __nv = { let __b: i32 = (((*(obj)).tbl_hdr_width) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; flt_spc = __nv; __nv };
        if ((tbls_num) > (((flt_spc) as u32))) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d space for hash flt hdr is too small\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4998 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d space for hash flt hdr is too small\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4998 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d space for hash flt hdr is too small\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (4998 as i32));
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_184();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    flt_spc = ((nhash_hdr_size) as i32);
    if (ep_bitmap) != 0 {
        { let __old = flt_spc; let __nv = __old.wrapping_sub((((*(obj)).tbl_hdr_width) as i32)); flt_spc = __nv; __nv };
    }
    { let __old = flt_spc; let __nv = { let __b: i32 = (((*(obj)).tbl_hdr_width) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; flt_spc = __nv; __nv };
    if ((tbls_num) > (((flt_spc) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d space for non-hash flt hdr is too small\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5010 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d space for non-hash flt hdr is too small\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5010 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d space for non-hash flt hdr is too small\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5010 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_185();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((1 as i32)).wrapping_neg();
    }
    (*(mem)).size = ((tbls_num).wrapping_mul((*(obj)).tbl_hdr_width));
    if (ep_bitmap) != 0 {
        { let __lp = ((&raw mut (*(mem)).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(obj)).tbl_hdr_width); *__lp = __nv; __nv };
    }
    {
        retry_count = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry_count; let __nv = (__old).wrapping_add(1); retry_count = __nv; __old }; }
            if !(((((retry_count) as i32)) < ((10 as i32)))) { break '__kf_loop_1; }
            (*(mem)).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, (((*(mem)).size) as u64), (((&raw mut (*(mem)).phys_base)) as *mut u64), ((flag) as u32));
            if !((*(mem)).base).is_null() {
                break '__kf_loop_1;
            }
        }
    }
    if (!(!((*(mem)).base).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5026 as i32), (*(mem)).size) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5026 as i32), (*(mem)).size);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5026 as i32), (*(mem)).size);
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (ep_bitmap) != 0 {
        flt_bitmap = (((*(obj)).create_flt_bitmap).unwrap_unchecked())(ep_bitmap);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d flt bitmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5032 as i32), flt_bitmap);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d flt bitmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_empty_img\0".as_ptr()) as *const u8), (5032 as i32), flt_bitmap);
                }
            }
        }
        (((*(obj)).write_val_to_hdr).unwrap_unchecked())(flt_bitmap, (((*(mem)).base) as *mut u8));
    }
    addr = (((*(obj)).create_tbl_addr).unwrap_unchecked())(((0 as i32)) != 0, (((4096 as i32)) as u64));
    if (ep_bitmap) != 0 {
        {
            i = (1 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) <= (tbls_num))) { break '__kf_loop_2; }
                (((*(obj)).write_val_to_hdr).unwrap_unchecked())(addr, ((((((*(mem)).base) as *mut u8).wrapping_offset((((((i) as u32)).wrapping_mul((*(obj)).tbl_hdr_width))) as isize) as *mut core::ffi::c_void)) as *mut u8));
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (tbls_num))) { break '__kf_loop_3; }
                (((*(obj)).write_val_to_hdr).unwrap_unchecked())(addr, ((((((*(mem)).base) as *mut u8).wrapping_offset((((((i) as u32)).wrapping_mul((*(obj)).tbl_hdr_width))) as isize) as *mut core::ffi::c_void)) as *mut u8));
            }
        }
    }
    return (0 as i32);
}

// source line 5061
unsafe extern "C" fn ipa_fltrt_alloc_init_tbl_hdr(mut params: *mut ipahal_fltrt_alloc_imgs_params) -> i32 {
    let mut addr: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut flag: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flag = (3264 as u32);
                obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
                if (!(!(params).is_null())) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Input error: params=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5072 as i32), params) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error: params=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5072 as i32), params);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error: params=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5072 as i32), params);
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                ((*(params)).nhash_hdr).size = (((*(params)).tbls_num).wrapping_mul((*(obj)).tbl_hdr_width));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc
            1 => {
                ((*(params)).nhash_hdr).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, ((((*(params)).nhash_hdr).size) as u64), (((&raw mut ((*(params)).nhash_hdr).phys_base)) as *mut u64), flag);
                if (!(!(((*(params)).nhash_hdr).base).is_null())) {
                    if ((flag) == ((3264 as u32))) {
                        flag = (2080 as u32);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5087 as i32), ((*(params)).nhash_hdr).size) };
}
 };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5087 as i32), ((*(params)).nhash_hdr).size);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5087 as i32), ((*(params)).nhash_hdr).size);
                            }
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (*(obj)).support_hash {
                    ((*(params)).hash_hdr).size = (((*(params)).tbls_num).wrapping_mul((*(obj)).tbl_hdr_width));
                    ((*(params)).hash_hdr).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, ((((*(params)).hash_hdr).size) as u64), (((&raw mut ((*(params)).hash_hdr).phys_base)) as *mut u64), (3264 as u32));
                    if (!(!(((*(params)).hash_hdr).base).is_null())) {
                        {
                            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5098 as i32), ((*(params)).hash_hdr).size) };
}
 };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5098 as i32), ((*(params)).hash_hdr).size);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_init_tbl_hdr\0".as_ptr()) as *const u8), (5098 as i32), ((*(params)).hash_hdr).size);
                                }
                            }
                        }
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                addr = (((*(obj)).create_tbl_addr).unwrap_unchecked())(((0 as i32)) != 0, (((4096 as i32)) as u64));
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(params)).tbls_num))) { break '__kf_loop_1; }
                        (((*(obj)).write_val_to_hdr).unwrap_unchecked())(addr, (((((((*(params)).nhash_hdr).base) as *mut u8).wrapping_offset((((((i) as u32)).wrapping_mul((*(obj)).tbl_hdr_width))) as isize) as *mut core::ffi::c_void)) as *mut u8));
                        if (*(obj)).support_hash {
                            (((*(obj)).write_val_to_hdr).unwrap_unchecked())(addr, (((((((*(params)).hash_hdr).base) as *mut u8).wrapping_offset((((((i) as u32)).wrapping_mul((*(obj)).tbl_hdr_width))) as isize) as *mut core::ffi::c_void)) as *mut u8));
                        }
                    }
                }
                return (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: hash_alloc_fail
            2 => {
                ipahal_free_dma_mem((((&raw mut (*(params)).nhash_hdr)) as *mut ipa_mem_buffer));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: nhash_alloc_fail
            3 => {
                return ((12 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 5122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_fltrt_get_aligned_lcl_bdy_size(mut num_lcl_tbls: u32, mut total_sz_lcl_tbls: u32) -> u32 {
    let mut result: u32 = total_sz_lcl_tbls;
    let mut obj: *mut ipahal_fltrt_obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    { let __old = result; let __nv = __old.wrapping_add((((*(obj)).tbl_width).wrapping_mul(num_lcl_tbls))); result = __nv; __nv };
    { let __old = result; let __nv = __old.wrapping_add((((*(obj)).lcladdr_alignment).wrapping_mul(num_lcl_tbls))); result = __nv; __nv };
    { let __old = result; let __nv = __old.wrapping_add((*(obj)).blk_sz_alignment); result = __nv; __nv };
    { let __old = result; let __nv = (__old & ((!((*(obj)).blk_sz_alignment)))); result = __nv; __nv };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_lcl_tbls = %u total_sz_lcl_tbls = %u tbl_width = %u lcladdr_alignment = %u blk_sz_alignment = %u result = %u\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_get_aligned_lcl_bdy_size\0".as_ptr()) as *const u8), (5139 as i32), num_lcl_tbls, total_sz_lcl_tbls, (*(obj)).tbl_width, (*(obj)).lcladdr_alignment, (*(obj)).blk_sz_alignment, result);
            }
        }
    }
    return result;
}

// source line 5151
unsafe extern "C" fn ipa_fltrt_alloc_lcl_bdy(mut params: *mut ipahal_fltrt_alloc_imgs_params) -> i32 {
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut flag: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flag = (3264 as u32);
                obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d lcl tbl bdy total effective sizes: hash=%u nhash=%u\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5164 as i32), (*(params)).total_sz_lcl_hash_tbls, (*(params)).total_sz_lcl_nhash_tbls);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d lcl tbl bdy count: hash=%u nhash=%u\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5168 as i32), (*(params)).num_lcl_hash_tbls, (*(params)).num_lcl_nhash_tbls);
                        }
                    }
                }
                if (!((((((*(params)).total_sz_lcl_nhash_tbls).wrapping_add((*(params)).num_lcl_nhash_tbls))) > ((0 as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ((*(params)).nhash_bdy).size = ipa_fltrt_get_aligned_lcl_bdy_size((*(params)).num_lcl_nhash_tbls, (*(params)).total_sz_lcl_nhash_tbls);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d nhash lcl tbl bdy total h/w size = %u\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5179 as i32), ((*(params)).nhash_bdy).size);
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc1
            1 => {
                ((*(params)).nhash_bdy).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, ((((*(params)).nhash_bdy).size) as u64), (((&raw mut ((*(params)).nhash_bdy).phys_base)) as *mut u64), flag);
                if (!(!(((*(params)).nhash_bdy).base).is_null())) {
                    if ((flag) == ((3264 as u32))) {
                        flag = (2080 as u32);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5191 as i32), ((*(params)).nhash_bdy).size) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5191 as i32), ((*(params)).nhash_bdy).size);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5191 as i32), ((*(params)).nhash_bdy).size);
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                if (((!((*(obj)).support_hash))) && ((((*(params)).hash_bdy).size) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d No HAL Hash tbls support - Will be ignored\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5197 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No HAL Hash tbls support - Will be ignored\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5197 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No HAL Hash tbls support - Will be ignored\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5197 as i32));
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_fltrt_186();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
                if (!(((((((*(obj)).support_hash) as i32)) != 0) && ((((*(params)).hash_bdy).size) != 0)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                ((*(params)).hash_bdy).size = ipa_fltrt_get_aligned_lcl_bdy_size((*(params)).num_lcl_hash_tbls, (*(params)).total_sz_lcl_hash_tbls);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hash lcl tbl bdy total h/w size = %u\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5207 as i32), ((*(params)).hash_bdy).size);
                        }
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: alloc2
            3 => {
                ((*(params)).hash_bdy).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, ((((*(params)).hash_bdy).size) as u64), (((&raw mut ((*(params)).hash_bdy).phys_base)) as *mut u64), flag);
                if (!(!(((*(params)).hash_bdy).base).is_null())) {
                    if ((flag) == ((3264 as u32))) {
                        flag = (2080 as u32);
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5219 as i32), ((*(params)).hash_bdy).size) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5219 as i32), ((*(params)).hash_bdy).size);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_fltrt_alloc_lcl_bdy\0".as_ptr()) as *const u8), (5219 as i32), ((*(params)).hash_bdy).size);
                            }
                        }
                    }
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            4 => {
                return (0 as i32);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: hash_bdy_fail
            5 => {
                if (((*(params)).nhash_bdy).size) != 0 {
                    ipahal_free_dma_mem((((&raw mut (*(params)).nhash_bdy)) as *mut ipa_mem_buffer));
                }
                return ((12 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 5240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_fltrt_allocate_hw_tbl_imgs(mut params: *mut ipahal_fltrt_alloc_imgs_params) -> i32 {
    '__lbl_bdy_alloc_fail: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5243 as i32));
                }
            }
        }
        if (!(!(params).is_null())) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Input err: no params\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5247 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: no params\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5247 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: no params\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5247 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(params)).ipt) >= ((((2 as i32)) as u32))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5251 as i32), (*(params)).ipt) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5251 as i32), (*(params)).ipt);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5251 as i32), (*(params)).ipt);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (ipa_fltrt_alloc_init_tbl_hdr(params)) != 0 {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc and init tbl hdr\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5256 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc and init tbl hdr\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5256 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc and init tbl hdr\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5256 as i32));
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (ipa_fltrt_alloc_lcl_bdy(params)) != 0 {
            {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc tbl bodies\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5261 as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc tbl bodies\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5261 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc tbl bodies\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_tbl_imgs\0".as_ptr()) as *const u8), (5261 as i32));
                    }
                }
            }
            break '__lbl_bdy_alloc_fail;
        }
        return (0 as i32);
    } // label: bdy_alloc_fail
    ipahal_free_dma_mem((((&raw mut (*(params)).nhash_hdr)) as *mut ipa_mem_buffer));
    if (((*(params)).hash_hdr).size) != 0 {
        ipahal_free_dma_mem((((&raw mut (*(params)).hash_hdr)) as *mut ipa_mem_buffer));
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 5281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_fltrt_allocate_hw_sys_tbl(mut tbl_mem: *mut ipa_mem_buffer) -> i32 {
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut flag: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flag = (3264 as u32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5286 as i32));
                        }
                    }
                }
                if (!(!(tbl_mem).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d Input err\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5289 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5289 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5289 as i32));
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(((*(tbl_mem)).size) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d Input err: zero table size\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5294 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: zero table size\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5294 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: zero table size\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5294 as i32));
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
                { let __lp = ((&raw mut (*(tbl_mem)).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(obj)).tbl_width); *__lp = __nv; __nv };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc
            1 => {
                (*(tbl_mem)).base = dma_alloc_coherent((*(ipahal_ctx)).ipa_pdev, (((*(tbl_mem)).size) as u64), (((&raw mut (*(tbl_mem)).phys_base)) as *mut u64), flag);
                if (!(!((*(tbl_mem)).base).is_null())) {
                    if ((flag) == ((3264 as u32))) {
                        flag = (2080 as u32);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d fail to alloc DMA buf of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5311 as i32), (*(tbl_mem)).size) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to alloc DMA buf of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5311 as i32), (*(tbl_mem)).size);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to alloc DMA buf of size %d\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5311 as i32), (*(tbl_mem)).size);
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                if ((((*(tbl_mem)).phys_base) & ((((*(obj)).sysaddr_alignment) as u64)))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d sys rt tbl address is not aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5315 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d sys rt tbl address is not aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5315 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sys rt tbl address is not aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_allocate_hw_sys_tbl\0".as_ptr()) as *const u8), (5315 as i32));
                            }
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                memset((*(tbl_mem)).base, (0 as i32), (((*(tbl_mem)).size) as u64));
                return (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: align_err
            2 => {
                ipahal_free_dma_mem(tbl_mem);
                return ((1 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 5337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_fltrt_write_addr_to_hdr(mut addr: u64, mut hdr_base: *mut core::ffi::c_void, mut hdr_idx: u32, mut is_sys: bool) -> i32 {
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut hwaddr: u64 = 0 as u64;
    let mut hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_write_addr_to_hdr\0".as_ptr()) as *const u8), (5344 as i32));
            }
        }
    }
    obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    if (((!((addr) != 0))) || ((!(!(hdr_base).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: addr=0x%llx hdr_base=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_write_addr_to_hdr\0".as_ptr()) as *const u8), (5350 as i32), addr, hdr_base) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: addr=0x%llx hdr_base=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_write_addr_to_hdr\0".as_ptr()) as *const u8), (5350 as i32), addr, hdr_base);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: addr=0x%llx hdr_base=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_write_addr_to_hdr\0".as_ptr()) as *const u8), (5350 as i32), addr, hdr_base);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    hdr = ((hdr_base) as *mut u8);
    { let __old = hdr; let __nv = __old.wrapping_offset((((hdr_idx).wrapping_mul((*(obj)).tbl_hdr_width))) as isize); hdr = __nv; __nv };
    hwaddr = (((*(obj)).create_tbl_addr).unwrap_unchecked())(is_sys, addr);
    (((*(obj)).write_val_to_hdr).unwrap_unchecked())(hwaddr, hdr);
    return (0 as i32);
}

// source line 5370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_fltrt_read_addr_from_hdr(mut hdr_base: *mut core::ffi::c_void, mut hdr_idx: u32, mut addr: *mut u64, mut is_sys: *mut bool) -> i32 {
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut hwaddr: u64 = 0 as u64;
    let mut hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_read_addr_from_hdr\0".as_ptr()) as *const u8), (5377 as i32));
            }
        }
    }
    obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    if (((((!(!(addr).is_null()))) || ((!(!(hdr_base).is_null()))))) || ((!(!(is_sys).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: addr=%pK hdr_base=%pK is_sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_read_addr_from_hdr\0".as_ptr()) as *const u8), (5383 as i32), addr, hdr_base, is_sys) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: addr=%pK hdr_base=%pK is_sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_read_addr_from_hdr\0".as_ptr()) as *const u8), (5383 as i32), addr, hdr_base, is_sys);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: addr=%pK hdr_base=%pK is_sys=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_fltrt_read_addr_from_hdr\0".as_ptr()) as *const u8), (5383 as i32), addr, hdr_base, is_sys);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    hdr = ((hdr_base) as *mut u8);
    { let __old = hdr; let __nv = __old.wrapping_offset((((hdr_idx).wrapping_mul((*(obj)).tbl_hdr_width))) as isize); hdr = __nv; __nv };
    hwaddr = (*(((hdr) as *mut u64)));
    (((*(obj)).parse_tbl_addr).unwrap_unchecked())(hwaddr, addr, is_sys);
    return (0 as i32);
}

// source line 5402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_rt_generate_hw_rule(mut params: *mut ipahal_rt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5409 as i32));
            }
        }
    }
    if (((!(!(params).is_null()))) || ((!(!(hw_len).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: params=%pK hw_len=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5413 as i32), params, hw_len) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: params=%pK hw_len=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5413 as i32), params, hw_len);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: params=%pK hw_len=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5413 as i32), params, hw_len);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(params)).rule).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: invalid rule\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5417 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: invalid rule\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5417 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: invalid rule\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5417 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(params)).ipt) >= ((((2 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5421 as i32), (*(params)).ipt) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5421 as i32), (*(params)).ipt);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5421 as i32), (*(params)).ipt);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        tmp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(obj)).rule_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(obj)).rule_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        buf = tmp;
    } else {
        if (((((buf) as i64)) & ((((*(obj)).rule_start_alignment) as i64)))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d buff is not rule start aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5434 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d buff is not rule start aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5434 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d buff is not rule start aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_generate_hw_rule\0".as_ptr()) as *const u8), (5434 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    rc = (((*(obj)).rt_generate_hw_rule).unwrap_unchecked())(params, hw_len, buf);
    if (((!(!(tmp).is_null()))) && ((!((rc) != 0)))) {
        memset((((buf).wrapping_offset(((*(hw_len))) as isize)) as *mut core::ffi::c_void), (0 as i32), (((*(obj)).tbl_width) as u64));
    }
    kfree(((tmp) as *const core::ffi::c_void));
    return rc;
}

// source line 5458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_flt_generate_hw_rule(mut params: *mut ipahal_flt_rule_gen_params, mut hw_len: *mut u32, mut buf: *mut u8) -> i32 {
    let mut obj: *mut ipahal_fltrt_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_fltrt_obj);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5465 as i32));
            }
        }
    }
    if (((!(!(params).is_null()))) || ((!(!(hw_len).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: params=%pK hw_len=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5469 as i32), params, hw_len) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: params=%pK hw_len=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5469 as i32), params, hw_len);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: params=%pK hw_len=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5469 as i32), params, hw_len);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(params)).rule).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: invalid rule\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5473 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: invalid rule\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5473 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: invalid rule\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5473 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(params)).ipt) >= ((((2 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5477 as i32), (*(params)).ipt) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5477 as i32), (*(params)).ipt);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5477 as i32), (*(params)).ipt);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    obj = (((((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_fltrt_obj);
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        tmp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(obj)).rule_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(obj)).rule_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp).is_null())) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d failed to alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5487 as i32), (*(obj)).rule_buf_size) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5487 as i32), (*(obj)).rule_buf_size);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to alloc %u bytes\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5487 as i32), (*(obj)).rule_buf_size);
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        buf = tmp;
    } else {
        if (((((buf) as i64)) & ((((*(obj)).rule_start_alignment) as i64)))) != 0 {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d buff is not rule rule start aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5493 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d buff is not rule rule start aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5493 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d buff is not rule rule start aligned\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_hw_rule\0".as_ptr()) as *const u8), (5493 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    rc = (((*(obj)).flt_generate_hw_rule).unwrap_unchecked())(params, hw_len, buf);
    if (((!(!(tmp).is_null()))) && ((!((rc) != 0)))) {
        memset((((buf).wrapping_offset(((*(hw_len))) as isize)) as *mut core::ffi::c_void), (0 as i32), (((*(obj)).tbl_width) as u64));
    }
    kfree(((tmp) as *const core::ffi::c_void));
    return rc;
}

// source line 5518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_flt_generate_equation(mut ipt: u32, mut attrib: *const ipa_rule_attrib, mut eq_atrb: *mut ipa_ipfltri_rule_eq) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8), (5522 as i32));
            }
        }
    }
    if ((ipt) >= ((((2 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8), (5525 as i32), ipt) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8), (5525 as i32), ipt);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: Invalid ip type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8), (5525 as i32), ipt);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(attrib).is_null()))) || ((!(!(eq_atrb).is_null())))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d Input err: attrib=%pK eq_atrb=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8), (5531 as i32), attrib, eq_atrb) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: attrib=%pK eq_atrb=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8), (5531 as i32), attrib, eq_atrb);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: attrib=%pK eq_atrb=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_generate_equation\0".as_ptr()) as *const u8), (5531 as i32), attrib, eq_atrb);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return ((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).flt_generate_eq).unwrap_unchecked())(ipt, attrib, eq_atrb);
}

// source line 5546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_rt_parse_hw_rule(mut rule_addr: *mut u8, mut rule: *mut ipahal_rt_rule_entry) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_parse_hw_rule\0".as_ptr()) as *const u8), (5549 as i32));
            }
        }
    }
    if (((!(!(rule_addr).is_null()))) || ((!(!(rule).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: rule_addr=%pK rule=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_parse_hw_rule\0".as_ptr()) as *const u8), (5553 as i32), rule_addr, rule) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: rule_addr=%pK rule=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_parse_hw_rule\0".as_ptr()) as *const u8), (5553 as i32), rule_addr, rule);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: rule_addr=%pK rule=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_rt_parse_hw_rule\0".as_ptr()) as *const u8), (5553 as i32), rule_addr, rule);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return ((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).rt_parse_hw_rule).unwrap_unchecked())(rule_addr, rule);
}

// source line 5567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_flt_parse_hw_rule(mut rule_addr: *mut u8, mut rule: *mut ipahal_flt_rule_entry) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_parse_hw_rule\0".as_ptr()) as *const u8), (5570 as i32));
            }
        }
    }
    if (((!(!(rule_addr).is_null()))) || ((!(!(rule).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input err: rule_addr=%pK rule=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_parse_hw_rule\0".as_ptr()) as *const u8), (5574 as i32), rule_addr, rule) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input err: rule_addr=%pK rule=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_parse_hw_rule\0".as_ptr()) as *const u8), (5574 as i32), rule_addr, rule);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input err: rule_addr=%pK rule=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_flt_parse_hw_rule\0".as_ptr()) as *const u8), (5574 as i32), rule_addr, rule);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return ((((*((((&raw mut (ipahal_fltrt_objs))) as *mut ipahal_fltrt_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).flt_parse_hw_rule).unwrap_unchecked())(rule_addr, rule);
}

