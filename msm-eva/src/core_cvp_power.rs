// ===========================================================================
// LAYER 1: Module Core Logic — cvp_power
// Source: qcom/opensource/eva-kernel/msm/eva/cvp_power.c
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
    pub static mut hw_names: [[u8; 8]; 9] = unsafe { { let mut __init: [[u8; 8]; 9] = core::mem::zeroed();
__init[0][0] = 70u8;
__init[0][1] = 68u8;
__init[0][2] = 85u8;
__init[1][0] = 77u8;
__init[1][1] = 80u8;
__init[1][2] = 85u8;
__init[2][0] = 79u8;
__init[2][1] = 68u8;
__init[3][0] = 73u8;
__init[3][1] = 67u8;
__init[3][2] = 65u8;
__init[4][0] = 86u8;
__init[4][1] = 65u8;
__init[4][2] = 68u8;
__init[4][3] = 76u8;
__init[5][0] = 84u8;
__init[5][1] = 79u8;
__init[5][2] = 70u8;
__init[6][0] = 82u8;
__init[6][1] = 71u8;
__init[6][2] = 69u8;
__init[7][0] = 88u8;
__init[7][1] = 82u8;
__init[7][2] = 65u8;
__init[8][0] = 76u8;
__init[8][1] = 83u8;
__init[8][2] = 82u8;
__init } };
}
use __globals::hw_names;

// source line 11
#[inline(always)]
unsafe extern "C" fn find_max(mut array: *mut u64, mut num: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut max: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num))) { break '__kf_loop_1; }
            max = (((if (((*(array).wrapping_offset((i) as isize))) > (((max) as u64))) { (*(array).wrapping_offset((i) as isize)) } else { ((max) as u64) })) as i32);
        }
    }
    return max;
}

// source line 21
unsafe extern "C" fn is_subblock_profile_existed(mut inst: *mut msm_cvp_inst) -> bool {
    return ((((((((((((((((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) != 0) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0))) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0))) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) != 0))) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) != 0))) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) != 0))) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) != 0))) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) != 0))) || (((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) != 0));
}

// source line 37
unsafe extern "C" fn aggregate_power_update(mut core: *mut msm_cvp_core, mut nrt_pwr: *mut cvp_power_level, mut rt_pwr: *mut cvp_power_level, mut max_clk_rate: u32) {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut blocks_sum: [[u64; 9]; 2] = { let mut __init: [[u64; 9]; 2] = core::mem::zeroed();
__init };
    let mut fw_sum: [u64; 2] = { let mut __init: [u64; 2] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut max_cycle: [u64; 2] = { let mut __init: [u64; 2] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut op_max_cycle: [u64; 2] = { let mut __init: [u64; 2] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut op_blocks_max: [[u64; 9]; 2] = { let mut __init: [[u64; 9]; 2] = core::mem::zeroed();
__init };
    let mut op_fw_max: [u64; 2] = { let mut __init: [u64; 2] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut bw_sum: [u64; 2] = { let mut __init: [u64; 2] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut op_bw_max: [u64; 2] = { let mut __init: [u64; 2] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(inst)).state) == ((((9 as i32)) as u32)))) || ((((*(inst)).state) == ((((8 as i32)) as u32)))))) || ((!(is_subblock_profile_existed(inst))))) {
                continue '__kf_loop_1;
            }
            if ((((*(inst)).prop).priority) <= ((((1 as i32)) as u32))) {
                i = (0 as i32);
            } else {
                i = (1 as i32);
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((9 as i32)))) { break '__kf_loop_2; }
                    if ((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset((j) as isize))) != 0 {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: pwrUpdate %s %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (((((((&raw mut (hw_names))) as *mut [u8; 8])).wrapping_offset((j) as isize))) as *mut u8), (*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset((j) as isize))) };
                                }
                            }
                        }
                    }
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((9 as i32)))) { break '__kf_loop_3; }
                    if ((*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset((j) as isize))) != 0 {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: pwrUpdate_OP %s %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (((((((&raw mut (hw_names))) as *mut [u8; 8])).wrapping_offset((j) as isize))) as *mut u8), (*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset((j) as isize))) };
                                }
                            }
                        }
                    }
                }
            }
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s:  fw %u fw_o %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((*(inst)).prop).fw_cycles, ((*(inst)).prop).fw_op_cycles) };
                        }
                    }
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((9 as i32)))) { break '__kf_loop_4; }
                    { let __lp = ((((((((((&raw mut (blocks_sum))) as *mut [u64; 9])).wrapping_offset((i) as isize))) as *mut u64)).wrapping_offset((j) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset((j) as isize))) as u64)); *__lp = __nv; __nv };
                }
            }
            { let __lp = ((((((&raw mut (fw_sum))) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(inst)).prop).fw_cycles) as u64)); *__lp = __nv; __nv };
            {
                j = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((9 as i32)))) { break '__kf_loop_5; }
                    (*((((((((&raw mut (op_blocks_max))) as *mut [u64; 9])).wrapping_offset((i) as isize))) as *mut u64)).wrapping_offset((j) as isize)) = (if (((*((((((((&raw mut (op_blocks_max))) as *mut [u64; 9])).wrapping_offset((i) as isize))) as *mut u64)).wrapping_offset((j) as isize))) >= ((((*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset((j) as isize))) as u64))) { (*((((((((&raw mut (op_blocks_max))) as *mut [u64; 9])).wrapping_offset((i) as isize))) as *mut u64)).wrapping_offset((j) as isize)) } else { (((*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset((j) as isize))) as u64) });
                }
            }
            (*((((&raw mut (op_fw_max))) as *mut u64)).wrapping_offset((i) as isize)) = (if (((*((((&raw mut (op_fw_max))) as *mut u64)).wrapping_offset((i) as isize))) >= (((((*(inst)).prop).fw_op_cycles) as u64))) { (*((((&raw mut (op_fw_max))) as *mut u64)).wrapping_offset((i) as isize)) } else { ((((*(inst)).prop).fw_op_cycles) as u64) });
            { let __lp = ((((((&raw mut (bw_sum))) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(inst)).prop).ddr_bw) as u64)); *__lp = __nv; __nv };
            (*((((&raw mut (op_bw_max))) as *mut u64)).wrapping_offset((i) as isize)) = (if (((*((((&raw mut (op_bw_max))) as *mut u64)).wrapping_offset((i) as isize))) >= (((((*(inst)).prop).ddr_op_bw) as u64))) { (*((((&raw mut (op_bw_max))) as *mut u64)).wrapping_offset((i) as isize)) } else { ((((*(inst)).prop).ddr_op_bw) as u64) });
            {
                j = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((9 as i32)))) { break '__kf_loop_6; }
                    if ((*((((&raw mut ((*(inst)).prop).fps)) as *mut u32)).wrapping_offset((j) as isize))) != 0 {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: fps %s %d \0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (((((((&raw mut (hw_names))) as *mut [u8; 8])).wrapping_offset((j) as isize))) as *mut u8), (*((((&raw mut ((*(inst)).prop).fps)) as *mut u32)).wrapping_offset((j) as isize))) };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_7; }
            (*((((&raw mut (max_cycle))) as *mut u64)).wrapping_offset((i) as isize)) = ((find_max((((((((((((&raw mut (blocks_sum))) as *mut [u64; 9])).wrapping_offset((i) as isize))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64), (((9 as i32)) as u32))) as u64);
            (*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset((i) as isize)) = ((find_max((((((((((((&raw mut (op_blocks_max))) as *mut [u64; 9])).wrapping_offset((i) as isize))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64), (((9 as i32)) as u32))) as u64);
            (*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset((i) as isize)) = (if (((*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset((i) as isize))) > (((max_clk_rate) as u64))) { ((max_clk_rate) as u64) } else { (*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset((i) as isize)) });
            (*((((&raw mut (bw_sum))) as *mut u64)).wrapping_offset((i) as isize)) = (if (((*((((&raw mut (bw_sum))) as *mut u64)).wrapping_offset((i) as isize))) >= ((*((((&raw mut (op_bw_max))) as *mut u64)).wrapping_offset((i) as isize)))) { (*((((&raw mut (bw_sum))) as *mut u64)).wrapping_offset((i) as isize)) } else { (*((((&raw mut (op_bw_max))) as *mut u64)).wrapping_offset((i) as isize)) });
        }
    }
    { let __lp = ((&raw mut (*(nrt_pwr)).core_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (max_cycle))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))); *__lp = __nv; __nv };
    (*(nrt_pwr)).op_core_sum = (if (((*(nrt_pwr)).op_core_sum) >= ((*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)))) { (*(nrt_pwr)).op_core_sum } else { (*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) });
    { let __lp = ((&raw mut (*(nrt_pwr)).bw_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (bw_sum))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(rt_pwr)).core_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (max_cycle))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))); *__lp = __nv; __nv };
    (*(rt_pwr)).op_core_sum = (if (((*(rt_pwr)).op_core_sum) >= ((*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)))) { (*(rt_pwr)).op_core_sum } else { (*((((&raw mut (op_max_cycle))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) });
    { let __lp = ((&raw mut (*(rt_pwr)).bw_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (bw_sum))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))); *__lp = __nv; __nv };
}

// source line 135
unsafe extern "C" fn adjust_bw_freqs(mut max_bw: u32, mut min_bw: u32) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut hdev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut tbl: *mut allowed_clock_rates_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut allowed_clock_rates_table);
    let mut tbl_size: u32 = 0 as u32;
    let mut cvp_min_rate: u32 = 0 as u32;
    let mut cvp_max_rate: u32 = 0 as u32;
    let mut rt_pwr: cvp_power_level = { let mut __init: cvp_power_level = core::mem::zeroed();
__init.core_sum = (0 as u64);
__init };
    let mut nrt_pwr: cvp_power_level = { let mut __init: cvp_power_level = core::mem::zeroed();
__init.core_sum = (0 as u64);
__init };
    let mut tmp: u64 = 0 as u64;
    let mut core_sum: u64 = 0 as u64;
    let mut op_core_sum: u64 = 0 as u64;
    let mut bw_sum: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    core = (*(cvp_driver)).cvp_core;
    hdev = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    tbl = ((*(core)).resources).allowed_clks_tbl;
    tbl_size = ((*(core)).resources).allowed_clks_tbl_size;
    cvp_min_rate = ((*(tbl).wrapping_offset(((0 as i32)) as isize))).clock_rate;
    cvp_max_rate = ((*(tbl).wrapping_offset((((tbl_size).wrapping_sub((((1 as i32)) as u32)))) as isize))).clock_rate;
    aggregate_power_update(core, (((&raw mut (nrt_pwr))) as *mut cvp_power_level), (((&raw mut (rt_pwr))) as *mut cvp_power_level), cvp_max_rate);
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: PwrUpdate nrt %u %u rt %u %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (nrt_pwr).core_sum, (nrt_pwr).op_core_sum, (rt_pwr).core_sum, (rt_pwr).op_core_sum) };
                }
            }
        }
    }
    if (((rt_pwr).core_sum) > (((cvp_max_rate) as u64))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s clk vote out of range %lld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"adjust_bw_freqs\0".as_ptr()) as *const u8), (rt_pwr).core_sum) };
                    }
                }
            }
        }
        return ((524 as i32)).wrapping_neg();
    }
    core_sum = (((rt_pwr).core_sum).wrapping_add((nrt_pwr).core_sum));
    op_core_sum = (if (((rt_pwr).op_core_sum) >= ((nrt_pwr).op_core_sum)) { (rt_pwr).op_core_sum } else { (nrt_pwr).op_core_sum });
    core_sum = (if ((core_sum) >= (op_core_sum)) { core_sum } else { op_core_sum });
    if ((core_sum) > (((cvp_max_rate) as u64))) {
        core_sum = ((cvp_max_rate) as u64);
    } else {
        if ((core_sum) <= (((cvp_min_rate) as u64))) {
            core_sum = ((cvp_min_rate) as u64);
        } else {
            {
                i = (1 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (tbl_size))) { break '__kf_loop_1; }
                    if ((core_sum) <= (((((*(tbl).wrapping_offset((i) as isize))).clock_rate) as u64))) {
                        break '__kf_loop_1;
                    }
                }
            }
            core_sum = ((((*(tbl).wrapping_offset((i) as isize))).clock_rate) as u64);
        }
    }
    bw_sum = (((rt_pwr).bw_sum).wrapping_add((nrt_pwr).bw_sum));
    bw_sum = ((bw_sum) >> (((10 as i32)) as u32));
    bw_sum = (if ((bw_sum) > (((max_bw) as u64))) { ((max_bw) as u64) } else { bw_sum });
    bw_sum = (if ((bw_sum) < (((min_bw) as u64))) { ((min_bw) as u64) } else { bw_sum });
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s %lld %lld\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"adjust_bw_freqs\0".as_ptr()) as *const u8), core_sum, bw_sum) };
                }
            }
        }
    }
    tmp = (*(core)).curr_freq;
    (*(core)).curr_freq = core_sum;
    (*(core)).orig_core_sum = tmp;
    (*(hdev)).clk_freq = (((*(core)).curr_freq) as u32);
    (*(core)).bw_sum = bw_sum;
    return (0 as i32);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_update_power(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut clocks: *mut clock_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_set);
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut bus_count: i32 = 0 as i32;
    let mut max_bw: u32 = 0 as u32;
    let mut min_bw: u32 = 0 as u32;
    '__lbl_adjust_exit: {
        rc = (0 as i32);
        bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
        bus_count = (0 as i32);
        max_bw = (0 as u32);
        min_bw = (0 as u32);
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_update_power\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
        if (!(!(s).is_null())) {
            return ((104 as i32)).wrapping_neg();
        }
        core = (*(inst)).core;
        if (((!(!(core).is_null()))) || ((((*(core)).state) == ((0 as u32))))) {
            rc = ((104 as i32)).wrapping_neg();
            break '__lbl_adjust_exit;
        }
        clocks = (((&raw mut ((*(core)).resources).clock_set)) as *mut clock_set);
        cl = (((((*(clocks)).clock_tbl).wrapping_offset(((((*(clocks)).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut clock_info);
        if (!((*(cl)).has_scaling)) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Cannot scale CVP clock\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_adjust_exit;
        }
        {
            bus_count = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bus_count; let __nv = (__old).wrapping_add(1); bus_count = __nv; __old }; }
                if !(((((bus_count) as u32)) < ((((*(core)).resources).bus_set).count))) { break '__kf_loop_1; }
                if (!((strcmp(((*((((*(core)).resources).bus_set).bus_tbl).wrapping_offset((bus_count) as isize))).name, ((b"eva-ddr\0".as_ptr()) as *const u8))) != 0)) {
                    bus = (((((((*(core)).resources).bus_set).bus_tbl).wrapping_offset((bus_count) as isize))) as *mut bus_info);
                    max_bw = (*((((&raw mut (*(bus)).range)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                    min_bw = { let __a: u32 = max_bw; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
        }
        if (!(!(bus).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: bus node is NULL for eva-ddr\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_adjust_exit;
        }
        mutex_lock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
        rc = adjust_bw_freqs(max_bw, min_bw);
        mutex_unlock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
        if (rc) != 0 {
            break '__lbl_adjust_exit;
        }
        rc = msm_cvp_set_clocks(core);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to set clock rate %u %s: %d %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(core)).curr_freq, (*(cl)).name, rc, ((b"msm_cvp_update_power\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(core)).curr_freq = (*(core)).orig_core_sum;
            break '__lbl_adjust_exit;
        }
        rc = msm_cvp_set_bw(core, bus, (*(core)).bw_sum);
    } // label: adjust_exit
    cvp_put_inst(s);
    return rc;
    0 as i32
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_get_hw_aggregate_cycles(mut hwblk: u32) -> u32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut cycles_sum: u64 = (0 as u64);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_get_hw_aggregate_cycles\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    mutex_lock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(inst)).state) == ((((9 as i32)) as u32)))) || ((((*(inst)).state) == ((((8 as i32)) as u32)))))) || ((!(is_subblock_profile_existed(inst))))) {
                continue '__kf_loop_1;
            }
            match ((hwblk) as i128) {
                0 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                3 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                1 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                2 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                4 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                5 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                6 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                7 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                8 => '__kf_sw_2: {
                    {
                        { let __old = cycles_sum; let __nv = __old.wrapping_add((((*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) as u64)); cycles_sum = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                _ => '__kf_sw_2: {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: unrecognized hw block %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), hwblk) };
                                }
                            }
                        }
                    }
                    break '__kf_sw_2;
                },
            }
        }
    }
    mutex_unlock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
    cycles_sum = ((cycles_sum) & ((((4294967295 as u32)) as u64)));
    return ((cycles_sum) as u32);
}

