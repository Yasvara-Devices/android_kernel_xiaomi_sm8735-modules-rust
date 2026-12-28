// ===========================================================================
// LAYER 1: Module Core Logic — mmrm_clk_rsrc_mgr_sw
// Source: qcom/opensource/mmrm-driver/driver/src/mmrm_clk_rsrc_mgr_sw.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_mmrm_t4_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut mmrm_sw_vdd_corner: [i32; 6] = unsafe { { let mut __init: [i32; 6] = core::mem::zeroed();
__init[0] = (64 as i32);
__init[1] = (128 as i32);
__init[2] = (192 as i32);
__init[3] = (256 as i32);
__init[4] = (320 as i32);
__init[5] = (384 as i32);
__init } };
    pub static mut clk_client_swops: mmrm_clk_mgr_client_ops = unsafe { { let mut __init: mmrm_clk_mgr_client_ops = core::mem::zeroed();
__init.clk_client_reg = Some(mmrm_sw_clk_client_register);
__init.clk_client_dereg = Some(mmrm_sw_clk_client_deregister);
__init.clk_client_setval = Some(mmrm_sw_clk_client_setval);
__init.clk_client_setval_inrange = Some(mmrm_sw_clk_client_setval_inrange);
__init.clk_client_getval = Some(mmrm_sw_clk_client_getval);
__init.clk_print_enabled_client_info = Some(mmrm_sw_clk_print_enabled_client_info);
__init } };
}
use __globals::mmrm_sw_vdd_corner;
use __globals::clk_client_swops;

// source line 24
unsafe extern "C" fn mmrm_sw_update_freq(mut sinfo: *mut mmrm_sw_clk_mgr_info, mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut __loc_drv_data: *mut mmrm_driver_data = (((*(sinfo)).driver_data) as *mut mmrm_driver_data);
    let mut cres: *mut mmrm_clk_platform_resources = (((&raw mut (*(__loc_drv_data)).clk_res)) as *mut mmrm_clk_platform_resources);
    let mut cset: *mut voltage_corner_set = (((&raw mut (*(cres)).corner_set)) as *mut voltage_corner_set);
    let mut clk_val_min: i64 = 0 as i64;
    let mut clk_val_max: i64 = 0 as i64;
    let mut clk_val: i64 = 0 as i64;
    let mut clk_val_round: i64 = 0 as i64;
    let mut voltage_corner: i32 = 0 as i32;
    clk_val_min = clk_round_rate((*(tbl_entry)).clk, (((1 as i32)) as u64));
    clk_val_max = clk_round_rate((*(tbl_entry)).clk, (!((0 as u64))));
    {
        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x): min_clk_rate(%lu) max_clk_rate(%lu)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_update_freq\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val_min, clk_val_max) };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(tbl_entry)).freq)) as *mut u64)).wrapping_offset((i) as isize)) = ((clk_val_min) as u64);
        }
    }
    {
        clk_val = clk_val_min;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = clk_val; let __nv = __old.wrapping_add((((1000000 as i32)) as i64)); clk_val = __nv; __nv }; }
            if !(((clk_val) < (clk_val_max))) { break '__kf_loop_2; }
            clk_val_round = clk_round_rate((*(tbl_entry)).clk, ((clk_val) as u64));
            if ((clk_val_round) > (clk_val_min)) {
                clk_val_min = clk_val_round;
                voltage_corner = qcom_clk_get_voltage((*(tbl_entry)).clk, ((clk_val_round) as u64));
                if ((((voltage_corner) < ((0 as i32)))) || (((voltage_corner) > ((*((((&raw mut (mmrm_sw_vdd_corner))) as *mut i32)).wrapping_offset(((5 as i32)) as isize)))))) {
                    break '__kf_loop_2;
                }
                if ((voltage_corner) < ((*((((&raw mut (mmrm_sw_vdd_corner))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)))) {
                    voltage_corner = (*((((&raw mut (mmrm_sw_vdd_corner))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_3; }
                        if ((voltage_corner) == ((*((((&raw mut (mmrm_sw_vdd_corner))) as *mut i32)).wrapping_offset((i) as isize)))) {
                            break '__kf_loop_3;
                        }
                    }
                }
                '__kf_loop_4: while ((i) < ((((6 as i32)) as u32))) {
                    (*((((&raw mut (*(tbl_entry)).freq)) as *mut u64)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = ((clk_val_round) as u64);
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_5; }
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) corner(%s) clk_rate(%llu)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_update_freq\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, ((*((*(cset)).corner_tbl).wrapping_offset((i) as isize))).name, (*((((&raw mut (*(tbl_entry)).freq)) as *mut u64)).wrapping_offset((i) as isize))) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 90
unsafe extern "C" fn mmrm_sw_print_client_data(mut sinfo: *mut mmrm_sw_clk_mgr_info, mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry) {
    let mut __loc_drv_data: *mut mmrm_driver_data = (((*(sinfo)).driver_data) as *mut mmrm_driver_data);
    let mut cres: *mut mmrm_clk_platform_resources = (((&raw mut (*(__loc_drv_data)).clk_res)) as *mut mmrm_clk_platform_resources);
    let mut cset: *mut voltage_corner_set = (((&raw mut (*(cres)).corner_set)) as *mut voltage_corner_set);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                if (((msm_mmrm_debug) & ((16 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) corner(%s) dyn_pwr(%u) leak_pwr(%u)\n\0".as_ptr()) as *const u8), get_debug_level_str((16 as i32)), ((b"mmrm_sw_print_client_data\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, ((*((*(cset)).corner_tbl).wrapping_offset((i) as isize))).name, (*((((&raw mut (*(tbl_entry)).dyn_pwr)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(tbl_entry)).leak_pwr)) as *mut u32)).wrapping_offset((i) as isize))) };
                    }
                }
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((6 as i32)) as u32)))) { break '__kf_loop_2; }
                    {
                        if (((msm_mmrm_debug) & ((16 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) total_pwr(%u) cur_ma(%u)\n\0".as_ptr()) as *const u8), get_debug_level_str((16 as i32)), ((b"mmrm_sw_print_client_data\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (((*((((&raw mut (*(tbl_entry)).dyn_pwr)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_add((*((((&raw mut (*(tbl_entry)).leak_pwr)) as *mut u32)).wrapping_offset((i) as isize)))), (*((((((((&raw mut (*(tbl_entry)).current_ma)) as *mut [u32; 6])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) };
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 116
unsafe extern "C" fn mmrm_sw_print_crm_table(mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry) {
    let mut i: i32 = 0 as i32;
    if (!((*(tbl_entry)).is_crm_client)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(tbl_entry)).crm_client_tbl_size))) { break '__kf_loop_1; }
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) client tbl idx %d val %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_print_crm_table\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, i, (*((*(tbl_entry)).crm_client_tbl).wrapping_offset((i) as isize))) };
                }
            }
        }
    }
    {
        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) client tbl max rate (idx %d) : %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_print_crm_table\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (*(tbl_entry)).max_rate_idx, (*(tbl_entry)).clk_rate) };
            }
        }
    }
}

// source line 132
unsafe extern "C" fn mmrm_sw_get_max_crm_rate(mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry, mut client_data: *mut mmrm_client_data, mut new_clk_val: u64, mut new_max_rate_idx: *mut i32) -> u64 {
    let mut crm_max_rate: u64 = 0 as u64;
    let mut new_val_idx: u32 = 0 as u32;
    crm_max_rate = (*(tbl_entry)).clk_rate;
    (*(new_max_rate_idx)) = (((*(tbl_entry)).max_rate_idx) as i32);
    new_val_idx = (if (((*(client_data)).drv_type) == ((0 as u32))) { (((*(tbl_entry)).crm_client_tbl_size).wrapping_sub((((1 as i32)) as u32))) } else { (((((*(tbl_entry)).num_pwr_states).wrapping_mul((*(client_data)).crm_drv_idx))).wrapping_add((*(client_data)).pwr_st)) });
    if ((new_clk_val) > (crm_max_rate)) {
        crm_max_rate = new_clk_val;
        (*(new_max_rate_idx)) = ((new_val_idx) as i32);
    } else {
        if ((new_val_idx) == ((*(tbl_entry)).max_rate_idx)) {
            let mut i: i32 = 0 as i32;
            crm_max_rate = (0 as u64);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(tbl_entry)).crm_client_tbl_size))) { break '__kf_loop_1; }
                    if ((((i) as u32)) == ((*(tbl_entry)).max_rate_idx)) {
                        continue '__kf_loop_1;
                    }
                    if (((*((*(tbl_entry)).crm_client_tbl).wrapping_offset((i) as isize))) > (crm_max_rate)) {
                        crm_max_rate = (*((*(tbl_entry)).crm_client_tbl).wrapping_offset((i) as isize));
                        (*(new_max_rate_idx)) = i;
                    }
                }
            }
            if ((new_clk_val) >= (crm_max_rate)) {
                crm_max_rate = new_clk_val;
                (*(new_max_rate_idx)) = (((*(tbl_entry)).max_rate_idx) as i32);
            }
        }
    }
    {
        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) new clk rate(idx %d) = %lu, crm_max_rate(idx %d) = %lu\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_get_max_crm_rate\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, new_val_idx, new_clk_val, (*(new_max_rate_idx)), crm_max_rate) };
            }
        }
    }
    return crm_max_rate;
}

// source line 186
unsafe extern "C" fn mmrm_sw_update_curr(mut sinfo: *mut mmrm_sw_clk_mgr_info, mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut __loc_drv_data: *mut mmrm_driver_data = (((*(sinfo)).driver_data) as *mut mmrm_driver_data);
    let mut cres: *mut mmrm_clk_platform_resources = (((&raw mut (*(__loc_drv_data)).clk_res)) as *mut mmrm_clk_platform_resources);
    let mut cset: *mut voltage_corner_set = (((&raw mut (*(cres)).corner_set)) as *mut voltage_corner_set);
    let mut scaling_factor: u32 = (0 as u32);
    let mut voltage_factor: u32 = (0 as u32);
    let mut nom_dyn_pwr: u64 = 0 as u64;
    let mut nom_leak_pwr: u64 = 0 as u64;
    let mut dyn_sc: u64 = 0 as u64;
    let mut leak_sc: u64 = 0 as u64;
    let mut volt: u64 = 0 as u64;
    let mut dyn_pwr: u64 = 0 as u64;
    let mut leak_pwr: u64 = 0 as u64;
    let mut pwr_mw: u64 = 0 as u64;
    let mut nom_freq: u64 = 0 as u64;
    let mut c: u32 = 0 as u32;
    let mut nom_tbl_entry: *mut nom_clk_src_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_info);
    {
        c = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
            if !(((c) < ((*(sinfo)).tot_clk_clients))) { break '__kf_loop_1; }
            if (((*(tbl_entry)).clk_src_id) == (((*((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))).clk_src_id)) {
                nom_tbl_entry = ((((((*(cres)).nom_clk_set).clk_src_tbl).wrapping_offset((c) as isize))) as *mut nom_clk_src_info);
                break '__kf_loop_1;
            }
        }
    }
    if ((nom_tbl_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_info))) {
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: can't find 0x%x clock src ID\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_update_curr\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    nom_dyn_pwr = (((((((((*(nom_tbl_entry)).nom_dyn_pwr) >> (((16 as i32)) as u32))) as u64)) << (((16 as u64)) as u32))).wrapping_add((({ let __a: u32 = (((((((((*(nom_tbl_entry)).nom_dyn_pwr) & ((((65535 as i32)) as u32)))).wrapping_mul((((100 as i32)) as u32)))) >> (((16 as i32)) as u32))) << (((16 as u64)) as u32)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)));
    nom_leak_pwr = (((((((((*(nom_tbl_entry)).nom_leak_pwr) >> (((16 as i32)) as u32))) as u64)) << (((16 as u64)) as u32))).wrapping_add((({ let __a: u32 = (((((((((*(nom_tbl_entry)).nom_leak_pwr) & ((((65535 as i32)) as u32)))).wrapping_mul((((100 as i32)) as u32)))) >> (((16 as i32)) as u32))) << (((16 as u64)) as u32)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)));
    nom_freq = (*((((&raw mut (*(tbl_entry)).freq)) as *mut u64)).wrapping_offset(((3 as i32)) as isize));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_2; }
            scaling_factor = ((*((*(cset)).corner_tbl).wrapping_offset((i) as isize))).scaling_factor_dyn;
            dyn_sc = ((((((((scaling_factor) >> (((16 as i32)) as u32))) as u64)) << (((16 as u64)) as u32))).wrapping_add((({ let __a: u32 = ((((((((scaling_factor) & ((((65535 as i32)) as u32)))).wrapping_mul((((100 as i32)) as u32)))) >> (((16 as i32)) as u32))) << (((16 as u64)) as u32)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)));
            scaling_factor = ((*((*(cset)).corner_tbl).wrapping_offset((i) as isize))).scaling_factor_leak;
            leak_sc = ((((((((scaling_factor) >> (((16 as i32)) as u32))) as u64)) << (((16 as u64)) as u32))).wrapping_add((({ let __a: u32 = ((((((((scaling_factor) & ((((65535 as i32)) as u32)))).wrapping_mul((((100 as i32)) as u32)))) >> (((16 as i32)) as u32))) << (((16 as u64)) as u32)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)));
            pwr_mw = fp_mult(nom_dyn_pwr, (*((((&raw mut (*(tbl_entry)).freq)) as *mut u64)).wrapping_offset((i) as isize)));
            pwr_mw = fp_div(pwr_mw, nom_freq);
            dyn_pwr = fp_mult(pwr_mw, dyn_sc);
            leak_pwr = fp_mult(nom_leak_pwr, leak_sc);
            (*((((&raw mut (*(tbl_entry)).dyn_pwr)) as *mut u32)).wrapping_offset((i) as isize)) = ((fp_round(dyn_pwr)) as u32);
            (*((((&raw mut (*(tbl_entry)).leak_pwr)) as *mut u32)).wrapping_offset((i) as isize)) = ((fp_round(leak_pwr)) as u32);
            {
                j = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((6 as i32)) as u32)))) { break '__kf_loop_3; }
                    voltage_factor = ((*((*(cset)).corner_tbl).wrapping_offset((j) as isize))).volt_factor;
                    volt = ((((((((voltage_factor) >> (((16 as i32)) as u32))) as u64)) << (((16 as u64)) as u32))).wrapping_add((({ let __a: u32 = ((((((((voltage_factor) & ((((65535 as i32)) as u32)))).wrapping_mul((((100 as i32)) as u32)))) >> (((16 as i32)) as u32))) << (((16 as u64)) as u32)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)));
                    (*((((((((&raw mut (*(tbl_entry)).current_ma)) as *mut [u32; 6])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = ((fp_round(fp_div(((dyn_pwr).wrapping_add(leak_pwr)), volt))) as u32);
                }
            }
        }
    }
    mmrm_sw_print_client_data(sinfo, tbl_entry);
    return (0 as i32);
}

// source line 252
unsafe extern "C" fn mmrm_sw_clk_client_register(mut sw_clk_mgr: *mut mmrm_clk_mgr, mut clk_desc: mmrm_clk_client_desc, mut priority: u32, mut pvt_data: *mut core::ffi::c_void, mut not_fn_cb: Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>) -> *mut mmrm_client {
    let mut rc: i32 = 0 as i32;
    let mut clk_client: *mut mmrm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info);
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut c: u32 = 0 as u32;
    let mut clk_client_src_id: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_already_registered: {
        '__lbl_err_nofree_entry: {
            '__lbl_err_fail_alloc_clk_client: {
                '__lbl_err_invalid_crm_data: {
                    '__lbl_err_fail_alloc_crm_tbl: {
                        '__lbl_err_fail_update_entry: {
                            '__lbl_exit_found: {
                                rc = (0 as i32);
                                clk_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
                                sinfo = (((&raw mut ((*(sw_clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
                                c = (0 as u32);
                                clk_client_src_id = (0 as u32);
                                mutex_lock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
                                if (((*(sinfo)).tot_clk_clients) == ((*(sinfo)).enabled_clk_clients)) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: no free entry to register a clk client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_nofree_entry;
                                }
                                clk_client_src_id = (((((clk_desc).client_domain) << (((16 as i32)) as u32))) | ((clk_desc).client_id));
                                {
                                    c = (0 as u32);
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                                        if !(((c) < ((*(sinfo)).tot_clk_clients))) { break '__kf_loop_1; }
                                        if ((clk_client_src_id) == (((*((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))).clk_src_id)) {
                                            break '__kf_loop_1;
                                        }
                                    }
                                }
                                if ((c) == ((*(sinfo)).tot_clk_clients)) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unknown clk client 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), clk_client_src_id) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_nofree_entry;
                                }
                                tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
                                if !((*(tbl_entry)).client).is_null() {
                                    if (msm_mmrm_allow_multiple_register) != 0 {
                                        { let __lp = ((&raw mut (*(tbl_entry)).ref_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                        {
                                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: client csid(0x%x) already registered ref:%d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (*(tbl_entry)).ref_count) };
                                                }
                                            }
                                        }
                                        clk_client = (*(tbl_entry)).client;
                                        mmrm_sw_print_client_data(sinfo, tbl_entry);
                                        break '__lbl_exit_found;
                                    }
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: client csid(0x%x) already registered\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_already_registered;
                                }
                                clk_client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut mmrm_client);
                                if (!(!(clk_client).is_null())) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to allocate memory for clk_client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                    }
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_fail_alloc_clk_client;
                                }
                                (*(clk_client)).client_uid = c;
                                (*(clk_client)).client_type = (0 as u32);
                                (*(tbl_entry)).ref_count = (((1 as i32)) as u32);
                                (*(tbl_entry)).client = clk_client;
                                sized_strscpy((((&raw mut (*(tbl_entry)).name)) as *mut u8), (((&raw mut (clk_desc).name)) as *const u8), (((128 as i32)) as u64));
                                (*(tbl_entry)).clk = (clk_desc).clk;
                                (*(tbl_entry)).pri = priority;
                                (*(tbl_entry)).pvt_data = pvt_data;
                                (*(tbl_entry)).notifier_cb_fn = not_fn_cb;
                                if (((((clk_desc).hw_drv_instances) > ((((6 as i32)) as u32)))) || ((((clk_desc).num_pwr_states) > ((((5 as i32)) as u32))))) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Invalid CRM data: HW DRV instances %d power states %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), (clk_desc).hw_drv_instances, (clk_desc).num_pwr_states) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_invalid_crm_data;
                                }
                                if (((((clk_desc).hw_drv_instances) > ((0 as u32)))) && ((((clk_desc).num_pwr_states) > ((0 as u32))))) {
                                    {
                                        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: CRM-managed clock client: HW DRV instances %d, power states %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), (clk_desc).hw_drv_instances, (clk_desc).num_pwr_states) };
                                            }
                                        }
                                    }
                                    (*(tbl_entry)).crm_client_tbl_size = (((((clk_desc).hw_drv_instances).wrapping_mul((clk_desc).num_pwr_states))).wrapping_add((((1 as i32)) as u32)));
                                    (*(tbl_entry)).crm_client_tbl = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((*(tbl_entry)).crm_client_tbl_size) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((*(tbl_entry)).crm_client_tbl_size) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u64);
                                    if (!(!((*(tbl_entry)).crm_client_tbl).is_null())) {
                                        {
                                            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to allocate CRM client table\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                        }
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__lbl_err_fail_alloc_crm_tbl;
                                    }
                                    (*(tbl_entry)).is_crm_client = ((1 as i32)) != 0;
                                    (*(tbl_entry)).max_rate_idx = (0 as u32);
                                    (*(tbl_entry)).hw_drv_instances = (clk_desc).hw_drv_instances;
                                    (*(tbl_entry)).num_pwr_states = (clk_desc).num_pwr_states;
                                }
                                {
                                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) name(%s) pri(%d) pvt(%p) notifier(%p) hw_drv_instances(%d) num_pwr_states(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (((&raw mut (*(tbl_entry)).name)) as *mut u8), (*(tbl_entry)).pri, (*(tbl_entry)).pvt_data, (*(tbl_entry)).notifier_cb_fn, (*(tbl_entry)).hw_drv_instances, (*(tbl_entry)).num_pwr_states) };
                                        }
                                    }
                                }
                                rc = mmrm_sw_update_freq(sinfo, tbl_entry);
                                if (rc) != 0 {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) failed to update freq\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id) };
                                            }
                                        }
                                    }
                                    break '__lbl_err_fail_update_entry;
                                }
                                rc = mmrm_sw_update_curr(sinfo, tbl_entry);
                                if (rc) != 0 {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) failed to update current\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id) };
                                            }
                                        }
                                    }
                                    break '__lbl_err_fail_update_entry;
                                }
                            } // label: exit_found
                            mutex_unlock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
                            return clk_client;
                        } // label: err_fail_update_entry
                        (*(tbl_entry)).is_crm_client = ((0 as i32)) != 0;
                        (*(tbl_entry)).max_rate_idx = (0 as u32);
                        (*(tbl_entry)).hw_drv_instances = (0 as u32);
                        (*(tbl_entry)).num_pwr_states = (0 as u32);
                        kfree((((*(tbl_entry)).crm_client_tbl) as *const core::ffi::c_void));
                        (*(tbl_entry)).crm_client_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
                    } // label: err_fail_alloc_crm_tbl
                    (*(tbl_entry)).crm_client_tbl_size = (0 as u32);
                } // label: err_invalid_crm_data
                kfree(((clk_client) as *const core::ffi::c_void));
            } // label: err_fail_alloc_clk_client
            (*(tbl_entry)).client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
            (*(tbl_entry)).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            (*(tbl_entry)).pri = (0 as u32);
            (*(tbl_entry)).pvt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(tbl_entry)).notifier_cb_fn = (Option::<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>::None);
        } // label: err_nofree_entry
    } // label: err_already_registered
    mutex_unlock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_register\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client)
}

// source line 418
unsafe extern "C" fn mmrm_sw_clk_client_deregister(mut sw_clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info);
    '__lbl_err_invalid_client: {
        rc = (0 as i32);
        sinfo = (((&raw mut ((*(sw_clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
        if (!(!(client).is_null())) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_deregister\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_invalid_client;
        }
        if (((*(client)).client_uid) >= ((*(sinfo)).tot_clk_clients)) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid client uid (%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_deregister\0".as_ptr()) as *const u8), (*(client)).client_uid) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_invalid_client;
        }
        mutex_lock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
        tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset(((*(client)).client_uid) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
        if (((*(tbl_entry)).ref_count) > ((0 as u32))) {
            { let __lp = ((&raw mut (*(tbl_entry)).ref_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if (((*(tbl_entry)).ref_count) == ((0 as u32))) {
            kfree((((*(tbl_entry)).crm_client_tbl) as *const core::ffi::c_void));
            (*(tbl_entry)).crm_client_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
            kfree((((*(tbl_entry)).client) as *const core::ffi::c_void));
            (*(tbl_entry)).vdd_level = (0 as u32);
            (*(tbl_entry)).clk_rate = (0 as u64);
            (*(tbl_entry)).client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
            (*(tbl_entry)).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            (*(tbl_entry)).pri = (0 as u32);
            (*(tbl_entry)).pvt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(tbl_entry)).notifier_cb_fn = (Option::<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>::None);
            (*(tbl_entry)).is_crm_client = ((0 as i32)) != 0;
            (*(tbl_entry)).max_rate_idx = (0 as u32);
            (*(tbl_entry)).hw_drv_instances = (0 as u32);
            (*(tbl_entry)).num_pwr_states = (0 as u32);
            (*(tbl_entry)).crm_client_tbl_size = (0 as u32);
        }
        mutex_unlock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
        return rc;
    } // label: err_invalid_client
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_deregister\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 473
unsafe extern "C" fn mmrm_sw_get_req_level(mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry, mut clk_val: u64, mut req_level: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut voltage_corner: i32 = 0 as i32;
    let mut clk_round_val: u64 = 0 as u64;
    let mut level: u32 = 0 as u32;
    '__lbl_err_invalid_corner: {
        '__lbl_exit_no_err: {
            rc = (0 as i32);
            clk_round_val = (0 as u64);
            clk_round_val = ((clk_round_rate((*(tbl_entry)).clk, clk_val)) as u64);
            voltage_corner = qcom_clk_get_voltage((*(tbl_entry)).clk, clk_round_val);
            if ((((voltage_corner) < ((0 as i32)))) || (((voltage_corner) > ((*((((&raw mut (mmrm_sw_vdd_corner))) as *mut i32)).wrapping_offset(((5 as i32)) as isize)))))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x): invalid voltage corner(%d) for rounded clk rate(%lu)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_get_req_level\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, voltage_corner, clk_round_val) };
                        }
                    }
                }
                rc = voltage_corner;
                break '__lbl_err_invalid_corner;
            }
            if ((voltage_corner) < ((*((((&raw mut (mmrm_sw_vdd_corner))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)))) {
                {
                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x): lower voltage corner(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_get_req_level\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, voltage_corner) };
                        }
                    }
                }
                (*(req_level)) = (0 as u32);
                break '__lbl_exit_no_err;
            }
            {
                level = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = level; let __nv = (__old).wrapping_add(1); level = __nv; __old }; }
                    if !(((level) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
                    if ((voltage_corner) == ((*((((&raw mut (mmrm_sw_vdd_corner))) as *mut i32)).wrapping_offset((level) as isize)))) {
                        break '__kf_loop_1;
                    }
                }
            }
            if ((level) == ((((6 as i32)) as u32))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x): invalid voltage corner(%d) for rounded clk rate(%lu)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_get_req_level\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, voltage_corner, clk_round_val) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_invalid_corner;
            }
            (*(req_level)) = level;
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: req_level(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_get_req_level\0".as_ptr()) as *const u8), level) };
                    }
                }
            }
        } // label: exit_no_err
        return rc;
    } // label: err_invalid_corner
    return rc;
    0 as i32
}

// source line 536
unsafe extern "C" fn mmrm_sw_check_req_level(mut sinfo: *mut mmrm_sw_clk_mgr_info, mut clk_src_id: u32, mut req_level: u32, mut adj_level: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut peak_data: *mut mmrm_sw_peak_current_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_peak_current_data);
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut next_max_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut c: u32 = 0 as u32;
    let mut level: u32 = 0 as u32;
    '__lbl_err_invalid_level: {
        rc = (0 as i32);
        peak_data = (((&raw mut (*(sinfo)).peak_cur_data)) as *mut mmrm_sw_peak_current_data);
        tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
        next_max_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
        level = req_level;
        if ((req_level) >= ((((6 as i32)) as u32))) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid level %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_check_req_level\0".as_ptr()) as *const u8), req_level) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_invalid_level;
        }
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) level(%d) peak_data->aggreg_level(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_check_req_level\0".as_ptr()) as *const u8), clk_src_id, level, (*(peak_data)).aggreg_level) };
                }
            }
        }
        if ((req_level) < ((*(peak_data)).aggreg_level)) {
            {
                c = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                    if !(((c) < ((*(sinfo)).tot_clk_clients))) { break '__kf_loop_1; }
                    tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
                    if (((((((IS_ERR_OR_NULL((((*(tbl_entry)).clk) as *const core::ffi::c_void))) as i32)) != 0) || ((!(((*(tbl_entry)).clk_rate) != 0))))) || ((((*(tbl_entry)).clk_src_id) == (clk_src_id)))) {
                        continue '__kf_loop_1;
                    }
                    if (((*(tbl_entry)).vdd_level) == ((*(peak_data)).aggreg_level)) {
                        break '__kf_loop_1;
                    }
                    if (((((*(tbl_entry)).vdd_level) < ((*(peak_data)).aggreg_level))) && ((((*(tbl_entry)).vdd_level) > (req_level)))) {
                        next_max_entry = tbl_entry;
                    }
                }
            }
            if ((c) < ((*(sinfo)).tot_clk_clients)) {
                level = (*(peak_data)).aggreg_level;
            } else {
                if (((!(IS_ERR_OR_NULL(((next_max_entry) as *const core::ffi::c_void))))) && ((((*(next_max_entry)).vdd_level) > (req_level)))) {
                    level = (*(next_max_entry)).vdd_level;
                }
            }
        }
        (*(adj_level)) = level;
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: adj_level(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_check_req_level\0".as_ptr()) as *const u8), level) };
                }
            }
        }
        return rc;
    } // label: err_invalid_level
    return rc;
    0 as i32
}

// source line 587
unsafe extern "C" fn mmrm_sw_calculate_total_current(mut sinfo: *mut mmrm_sw_clk_mgr_info, mut req_level: u32, mut total_cur: *mut u32, mut tbl_entry_new: *mut mmrm_sw_clk_client_tbl_entry) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut c: u32 = 0 as u32;
    let mut sum_cur: u32 = 0 as u32;
    '__lbl_err_invalid_level: {
        rc = (0 as i32);
        sum_cur = (0 as u32);
        if ((req_level) >= ((((6 as i32)) as u32))) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid level %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_calculate_total_current\0".as_ptr()) as *const u8), req_level) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_invalid_level;
        }
        {
            c = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                if !(((c) < ((*(sinfo)).tot_clk_clients))) { break '__kf_loop_1; }
                tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
                if (((((((IS_ERR_OR_NULL((((*(tbl_entry)).clk) as *const core::ffi::c_void))) as i32)) != 0) || ((!(((*(tbl_entry)).clk_rate) != 0))))) || (((tbl_entry) == (tbl_entry_new)))) {
                    continue '__kf_loop_1;
                }
                { let __old = sum_cur; let __nv = __old.wrapping_add((((*((((((((&raw mut (*(tbl_entry)).current_ma)) as *mut [u32; 6])).wrapping_offset(((*(tbl_entry)).vdd_level) as isize))) as *mut u32)).wrapping_offset((req_level) as isize))).wrapping_mul((*(tbl_entry)).num_hw_blocks))); sum_cur = __nv; __nv };
            }
        }
        (*(total_cur)) = sum_cur;
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: total_cur(%u)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_calculate_total_current\0".as_ptr()) as *const u8), (*(total_cur))) };
                }
            }
        }
        return rc;
    } // label: err_invalid_level
    return rc;
    0 as i32
}

// source line 620
unsafe extern "C" fn mmrm_sw_throttle_low_priority_client(mut sinfo: *mut mmrm_sw_clk_mgr_info, mut delta_cur: *mut i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut start_ts: u64 = (0 as u64);
    let mut end_ts: u64 = (0 as u64);
    let mut tbl_entry_throttle_client: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut notifier_data: mmrm_client_notifier_data = core::mem::zeroed::<mmrm_client_notifier_data>();
    let mut timeout: completion = core::mem::zeroed::<completion>();
    let mut peak_data: *mut mmrm_sw_peak_current_data = (((&raw mut (*(sinfo)).peak_cur_data)) as *mut mmrm_sw_peak_current_data);
    let mut tc_data: *mut mmrm_sw_throttled_clients_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_throttled_clients_data);
    let mut now_cur_ma: u32 = 0 as u32;
    let mut min_cur_ma: u32 = 0 as u32;
    let mut clk_min_level: i64 = (0 as i64);
    init_completion((((&raw mut (timeout))) as *mut completion));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(sinfo)).throttle_clients_data_length) as i32)))) { break '__kf_loop_1; }
            tbl_entry_throttle_client = (((((*(sinfo)).clk_client_tbl).wrapping_offset((((*((((&raw mut (*(sinfo)).throttle_clients_info)) as *mut mmrm_throttle_info)).wrapping_offset((i) as isize))).tbl_entry_id) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
            if IS_ERR_OR_NULL(((tbl_entry_throttle_client) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            now_cur_ma = (*((((((((&raw mut (*(tbl_entry_throttle_client)).current_ma)) as *mut [u32; 6])).wrapping_offset(((*(tbl_entry_throttle_client)).vdd_level) as isize))) as *mut u32)).wrapping_offset(((*(peak_data)).aggreg_level) as isize));
            min_cur_ma = (*((((((((&raw mut (*(tbl_entry_throttle_client)).current_ma)) as *mut [u32; 6])).wrapping_offset((clk_min_level) as isize))) as *mut u32)).wrapping_offset(((*(peak_data)).aggreg_level) as isize));
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s:csid(0x%x) name(%s)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), (*(tbl_entry_throttle_client)).clk_src_id, (((&raw mut (*(tbl_entry_throttle_client)).name)) as *mut u8)) };
                    }
                }
            }
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s:now_cur_ma(%u) min_cur_ma(%u) delta_cur(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), now_cur_ma, min_cur_ma, (*(delta_cur))) };
                    }
                }
            }
            if ((((now_cur_ma) <= (min_cur_ma))) || (((((now_cur_ma).wrapping_sub(min_cur_ma))) <= ((((*(delta_cur))) as u32))))) {
                continue '__kf_loop_1;
            }
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Throttle client csid(0x%x) name(%s)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), (*(tbl_entry_throttle_client)).clk_src_id, (((&raw mut (*(tbl_entry_throttle_client)).name)) as *mut u8)) };
                    }
                }
            }
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s:now_cur_ma %u-min_cur_ma %u>delta_cur %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), now_cur_ma, min_cur_ma, (*(delta_cur))) };
                    }
                }
            }
            (notifier_data).cb_type = (((1 as i32)) as u32);
            (((notifier_data).cb_data).val_chng).old_val = (*((((&raw mut (*(tbl_entry_throttle_client)).freq)) as *mut u64)).wrapping_offset(((*(tbl_entry_throttle_client)).vdd_level) as isize));
            (((notifier_data).cb_data).val_chng).new_val = (*((((&raw mut (*(tbl_entry_throttle_client)).freq)) as *mut u64)).wrapping_offset((clk_min_level) as isize));
            (notifier_data).pvt_data = (*(tbl_entry_throttle_client)).pvt_data;
            start_ts = ktime_get_ns();
            if ((*(tbl_entry_throttle_client)).notifier_cb_fn).is_some() {
                rc = (((*(tbl_entry_throttle_client)).notifier_cb_fn).unwrap_unchecked())((((&raw mut (notifier_data))) as *mut mmrm_client_notifier_data));
            }
            end_ts = ktime_get_ns();
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Client notifier cbk processing time %llu ns\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), ((end_ts).wrapping_sub(start_ts))) };
                    }
                }
            }
            if (rc) != 0 {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Client failed to send SUCCESS in callback(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), (*(tbl_entry_throttle_client)).clk_src_id) };
                        }
                    }
                }
                rc = (0 as i32);
                continue '__kf_loop_1;
            }
            if ((((end_ts).wrapping_sub(start_ts))) > ((((100000000 as i32)) as u64))) {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s:Client notifier cbk took %llu ns more than timeout %d ns\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), ((end_ts).wrapping_sub(start_ts)), (100000000 as i32)) };
                    }
                }
            }
            if (((((*(tbl_entry_throttle_client)).reserve) as i32)) == ((0 as i32))) {
                rc = clk_set_rate((*(tbl_entry_throttle_client)).clk, (*((((&raw mut (*(tbl_entry_throttle_client)).freq)) as *mut u64)).wrapping_offset((clk_min_level) as isize)));
                if (rc) != 0 {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Failed to throttle the clk csid(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), (*(tbl_entry_throttle_client)).clk_src_id) };
                            }
                        }
                    }
                    continue '__kf_loop_1;
                }
            }
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: %s throttled to %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8), (((&raw mut (*(tbl_entry_throttle_client)).name)) as *mut u8), (*((((&raw mut (*(tbl_entry_throttle_client)).freq)) as *mut u64)).wrapping_offset((clk_min_level) as isize))) };
                    }
                }
            }
            { let __lp = (delta_cur) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((((now_cur_ma).wrapping_sub(min_cur_ma))) as i32)); *__lp = __nv; __nv };
            tc_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut mmrm_sw_throttled_clients_data);
            if IS_ERR_OR_NULL(((tc_data) as *const core::ffi::c_void)) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Failed to allocate memory\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_throttle_low_priority_client\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            (*(tc_data)).table_id = ((i) as u32);
            (*(tc_data)).delta_cu_ma = ((now_cur_ma).wrapping_sub(min_cur_ma));
            (*(tc_data)).prev_vdd_level = (*(tbl_entry_throttle_client)).vdd_level;
            list_add_tail((((&raw mut (*(tc_data)).list)) as *mut list_head), (((&raw mut (*(sinfo)).throttled_clients)) as *mut list_head));
            (*(tbl_entry_throttle_client)).clk_rate = (*((((&raw mut (*(tbl_entry_throttle_client)).freq)) as *mut u64)).wrapping_offset((clk_min_level) as isize));
            (*(tbl_entry_throttle_client)).vdd_level = ((clk_min_level) as u32);
            (*(tbl_entry_throttle_client)).reserve = ((0 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    return rc;
}

// source line 734
unsafe extern "C" fn mmrm_sw_dump_enabled_client_info(mut sinfo: *mut mmrm_sw_clk_mgr_info) {
    let mut c: u32 = 0 as u32;
    let mut peak_data: *mut mmrm_sw_peak_current_data = (((&raw mut (*(sinfo)).peak_cur_data)) as *mut mmrm_sw_peak_current_data);
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    {
        c = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
            if !(((c) < ((*(sinfo)).tot_clk_clients))) { break '__kf_loop_1; }
            tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
            if ((*(tbl_entry)).clk_rate) != 0 {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) clk_rate(%llu) vdd_level(%u) cur_ma(%u) num_hw_blocks(%u)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_dump_enabled_client_info\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (*(tbl_entry)).clk_rate, (*(tbl_entry)).vdd_level, (((*((((((((&raw mut (*(tbl_entry)).current_ma)) as *mut [u32; 6])).wrapping_offset(((*(tbl_entry)).vdd_level) as isize))) as *mut u32)).wrapping_offset(((*(peak_data)).aggreg_level) as isize))).wrapping_mul((*(tbl_entry)).num_hw_blocks)), (*(tbl_entry)).num_hw_blocks) };
                        }
                    }
                }
            }
        }
    }
    if !(peak_data).is_null() {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: aggreg_val(%u) aggreg_level(%u)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_dump_enabled_client_info\0".as_ptr()) as *const u8), (*(peak_data)).aggreg_val, (*(peak_data)).aggreg_level) };
                }
            }
        }
    }
}

// source line 759
unsafe extern "C" fn mmrm_reinstate_throttled_client(mut sinfo: *mut mmrm_sw_clk_mgr_info) -> i32 {
    let mut peak_data: *mut mmrm_sw_peak_current_data = (((&raw mut (*(sinfo)).peak_cur_data)) as *mut mmrm_sw_peak_current_data);
    let mut iter: *mut mmrm_sw_throttled_clients_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_throttled_clients_data);
    let mut safe_iter: *mut mmrm_sw_throttled_clients_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_throttled_clients_data);
    let mut notifier_data: mmrm_client_notifier_data = core::mem::zeroed::<mmrm_client_notifier_data>();
    let mut re_entry_throttle_client: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut rc: i32 = (0 as i32);
    let mut start_ts: u64 = (0 as u64);
    let mut end_ts: u64 = (0 as u64);
    {
        { { let __v: *mut mmrm_sw_throttled_clients_data = { {
}
((((((((*((((&raw mut (*(sinfo)).throttled_clients)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_sw_throttled_clients_data) }; iter = __v; __v }; { let __v: *mut mmrm_sw_throttled_clients_data = { {
}
(((((((((*(iter)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_sw_throttled_clients_data) }; safe_iter = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut mmrm_sw_throttled_clients_data = safe_iter; iter = __v; __v }; { let __v: *mut mmrm_sw_throttled_clients_data = { {
}
(((((((((*(safe_iter)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_sw_throttled_clients_data) }; safe_iter = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(iter)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sinfo)).throttled_clients)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((!(IS_ERR_OR_NULL(((iter) as *const core::ffi::c_void))))) && ((((((*(peak_data)).aggreg_val).wrapping_add((*(iter)).delta_cu_ma))) <= ((*(peak_data)).threshold)))) {
                {
                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: table_id = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_reinstate_throttled_client\0".as_ptr()) as *const u8), (*(iter)).table_id) };
                        }
                    }
                }
                re_entry_throttle_client = (((((*(sinfo)).clk_client_tbl).wrapping_offset((((*((((&raw mut (*(sinfo)).throttle_clients_info)) as *mut mmrm_throttle_info)).wrapping_offset(((*(iter)).table_id) as isize))).tbl_entry_id) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
                if (!(IS_ERR_OR_NULL(((re_entry_throttle_client) as *const core::ffi::c_void)))) {
                    {
                        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s:found throttled client name(%s) clsid (0x%x)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_reinstate_throttled_client\0".as_ptr()) as *const u8), (((&raw mut (*(re_entry_throttle_client)).name)) as *mut u8), (*(re_entry_throttle_client)).clk_src_id) };
                            }
                        }
                    }
                    (notifier_data).cb_type = (((1 as i32)) as u32);
                    (((notifier_data).cb_data).val_chng).old_val = (*((((&raw mut (*(re_entry_throttle_client)).freq)) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
                    (((notifier_data).cb_data).val_chng).new_val = (*((((&raw mut (*(re_entry_throttle_client)).freq)) as *mut u64)).wrapping_offset(((*(iter)).prev_vdd_level) as isize));
                    (notifier_data).pvt_data = (*(re_entry_throttle_client)).pvt_data;
                    start_ts = ktime_get_ns();
                    if ((*(re_entry_throttle_client)).notifier_cb_fn).is_some() {
                        rc = (((*(re_entry_throttle_client)).notifier_cb_fn).unwrap_unchecked())((((&raw mut (notifier_data))) as *mut mmrm_client_notifier_data));
                        end_ts = ktime_get_ns();
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Client notifier cbk processing time(%llu)ns\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_reinstate_throttled_client\0".as_ptr()) as *const u8), ((end_ts).wrapping_sub(start_ts))) };
                                }
                            }
                        }
                        if (rc) != 0 {
                            {
                                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Client notifier callback failed(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_reinstate_throttled_client\0".as_ptr()) as *const u8), (*(re_entry_throttle_client)).clk_src_id) };
                                    }
                                }
                            }
                        }
                        if ((((end_ts).wrapping_sub(start_ts))) > ((((100000000 as i32)) as u64))) {
                            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Client notifier took %llu ns\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_reinstate_throttled_client\0".as_ptr()) as *const u8), ((end_ts).wrapping_sub(start_ts))) };
                                }
                            }
                        }
                    }
                    list_del((((&raw mut (*(iter)).list)) as *mut list_head));
                    kfree(((iter) as *const core::ffi::c_void));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 816
unsafe extern "C" fn mmrm_sw_check_peak_current(mut sinfo: *mut mmrm_sw_clk_mgr_info, mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry, mut req_level: u32, mut clk_val: u32, mut num_hw_blocks: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut peak_data: *mut mmrm_sw_peak_current_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_peak_current_data);
    let mut adj_level: u32 = 0 as u32;
    let mut peak_cur: u32 = 0 as u32;
    let mut old_cur: u32 = 0 as u32;
    let mut new_cur: u32 = 0 as u32;
    let mut delta_cur: i32 = 0 as i32;
    '__lbl_err_peak_overshoot: {
        '__lbl_err_invalid_level: {
            '__lbl_exit_no_err: {
                rc = (0 as i32);
                peak_data = (((&raw mut (*(sinfo)).peak_cur_data)) as *mut mmrm_sw_peak_current_data);
                adj_level = req_level;
                peak_cur = (*(peak_data)).aggreg_val;
                old_cur = (0 as u32);
                new_cur = (0 as u32);
                delta_cur = (0 as i32);
                rc = mmrm_sw_check_req_level(sinfo, (*(tbl_entry)).clk_src_id, req_level, (((&raw mut (adj_level))) as *mut u32));
                if (rc) != 0 {
                    break '__lbl_err_invalid_level;
                }
                if (clk_val) != 0 {
                    new_cur = (((*((((((((&raw mut (*(tbl_entry)).current_ma)) as *mut [u32; 6])).wrapping_offset((req_level) as isize))) as *mut u32)).wrapping_offset((adj_level) as isize))).wrapping_mul(num_hw_blocks));
                }
                if ((*(tbl_entry)).clk_rate) != 0 {
                    old_cur = (((*((((((((&raw mut (*(tbl_entry)).current_ma)) as *mut [u32; 6])).wrapping_offset(((*(tbl_entry)).vdd_level) as isize))) as *mut u32)).wrapping_offset(((*(peak_data)).aggreg_level) as isize))).wrapping_mul((*(tbl_entry)).num_hw_blocks));
                }
                if ((adj_level) != ((*(peak_data)).aggreg_level)) {
                    rc = mmrm_sw_calculate_total_current(sinfo, adj_level, (((&raw mut (peak_cur))) as *mut u32), tbl_entry);
                    if (rc) != 0 {
                        break '__lbl_err_invalid_level;
                    }
                    { let __old = peak_cur; let __nv = __old.wrapping_add(new_cur); peak_cur = __nv; __nv };
                } else {
                    delta_cur = ((((((((new_cur) as i32)) as u32)).wrapping_sub(old_cur))) as i32);
                }
                {
                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid (0x%x) peak_cur(%u) new_cur(%u) old_cur(%u) delta_cur(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_check_peak_current\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, peak_cur, new_cur, old_cur, delta_cur) };
                        }
                    }
                }
                if ((((((peak_cur) as i32)).wrapping_add(delta_cur))) <= ((0 as i32))) {
                    (*(peak_data)).aggreg_val = (0 as u32);
                    (*(peak_data)).aggreg_level = adj_level;
                    break '__lbl_exit_no_err;
                }
                if ((((((((peak_cur) as i32)).wrapping_add(delta_cur))) as u32)) >= ((*(peak_data)).threshold)) {
                    if (((((*(tbl_entry)).pri) == ((((1 as i32)) as u32)))) && (((((msm_mmrm_enable_throttle_feature) as i32)) > ((0 as i32))))) {
                        rc = mmrm_sw_throttle_low_priority_client(sinfo, (((&raw mut (delta_cur))) as *mut i32));
                        if ((rc) != ((0 as i32))) {
                            {
                                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Failed to throttle the low priority client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_check_peak_current\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                            mmrm_sw_dump_enabled_client_info(sinfo);
                            break '__lbl_err_peak_overshoot;
                        }
                    } else {
                        {
                            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Client csid(0x%x) name(%s) can't request throtlling\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_check_peak_current\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (((&raw mut (*(tbl_entry)).name)) as *mut u8)) };
                                }
                            }
                        }
                        mmrm_sw_dump_enabled_client_info(sinfo);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_err_peak_overshoot;
                    }
                }
                (*(peak_data)).aggreg_val = ((peak_cur).wrapping_add(((delta_cur) as u32)));
                (*(peak_data)).aggreg_level = adj_level;
                mmrm_reinstate_throttled_client(sinfo);
            } // label: exit_no_err
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: aggreg_val(%u) aggreg_level(%u)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_check_peak_current\0".as_ptr()) as *const u8), (*(peak_data)).aggreg_val, (*(peak_data)).aggreg_level) };
                    }
                }
            }
            return rc;
        } // label: err_invalid_level
    } // label: err_peak_overshoot
    return rc;
    0 as i32
}

// source line 913
unsafe extern "C" fn mmrm_sw_clk_client_setval(mut sw_clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client, mut client_data: *mut mmrm_client_data, mut clk_val: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info);
    let mut req_reserve: bool = false;
    let mut req_level: u32 = 0 as u32;
    let mut crm_max_rate: u64 = 0 as u64;
    let mut max_rate_idx: i32 = 0 as i32;
    '__lbl_err_clk_set_fail: {
        '__lbl_err_peak_overshoot: {
            '__lbl_err_invalid_clk_val: {
                '__lbl_err_invalid_client_data: {
                    '__lbl_err_invalid_client: {
                        '__lbl_exit_no_err: {
                            '__lbl_set_clk_rate: {
                                rc = (0 as i32);
                                sinfo = (((&raw mut ((*(sw_clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
                                crm_max_rate = (0 as u64);
                                max_rate_idx = (0 as i32);
                                if (!(!(client).is_null())) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_invalid_client;
                                }
                                if (((*(client)).client_uid) >= ((*(sinfo)).tot_clk_clients)) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid client uid (%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(client)).client_uid) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_invalid_client;
                                }
                                if (!(!(client_data).is_null())) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid client data\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_invalid_client_data;
                                }
                                tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset(((*(client)).client_uid) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
                                if IS_ERR_OR_NULL((((*(tbl_entry)).clk) as *const core::ffi::c_void)) {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: clk src not registered\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_invalid_client;
                                }
                                {
                                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) clk rate %lu\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val) };
                                        }
                                    }
                                }
                                if (*(tbl_entry)).is_crm_client {
                                    if (((((*(client_data)).crm_drv_idx) >= ((*(tbl_entry)).hw_drv_instances))) || ((((*(client_data)).pwr_st) >= ((*(tbl_entry)).num_pwr_states)))) {
                                        {
                                            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid CRM data\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                        }
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_err_invalid_client_data;
                                    }
                                    crm_max_rate = mmrm_sw_get_max_crm_rate(tbl_entry, client_data, clk_val, (((&raw mut (max_rate_idx))) as *mut i32));
                                }
                                req_reserve = ((((*(client_data)).flags) & ((((1 as i32)) as u32)))) != 0;
                                if (((((((*(tbl_entry)).clk_rate) == (clk_val))) && ((((*(tbl_entry)).num_hw_blocks) == ((*(client_data)).num_hw_blocks))))) && ((((((*(tbl_entry)).is_crm_client) as i32)) == ((0 as i32))))) {
                                    {
                                        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) same as previous clk rate %lu\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val) };
                                            }
                                        }
                                    }
                                    if (((((*(tbl_entry)).reserve) as i32)) == (((req_reserve) as i32))) {
                                        break '__lbl_exit_no_err;
                                    }
                                    mutex_lock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
                                    (*(tbl_entry)).reserve = req_reserve;
                                    mutex_unlock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
                                    if req_reserve {
                                        break '__lbl_exit_no_err;
                                    } else {
                                        break '__lbl_set_clk_rate;
                                    }
                                }
                                if (clk_val) != 0 {
                                    if (!((*(tbl_entry)).is_crm_client)) {
                                        rc = mmrm_sw_get_req_level(tbl_entry, clk_val, (((&raw mut (req_level))) as *mut u32));
                                    } else {
                                        rc = mmrm_sw_get_req_level(tbl_entry, crm_max_rate, (((&raw mut (req_level))) as *mut u32));
                                    }
                                    if (((rc) != 0) || (((req_level) >= ((((6 as i32)) as u32))))) {
                                        {
                                            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) unable to get level for clk rate %lu crm_max_rate %lu\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val, crm_max_rate) };
                                                }
                                            }
                                        }
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_err_invalid_clk_val;
                                    }
                                    if (!((((((*(client_data)).num_hw_blocks) >= ((((1 as i32)) as u32)))) && ((((*(client_data)).num_hw_blocks) <= ((*(tbl_entry)).max_num_hw_blocks)))))) {
                                        {
                                            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) num_hw_block:%d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (*(client_data)).num_hw_blocks) };
                                                }
                                            }
                                        }
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_err_invalid_client_data;
                                    }
                                } else {
                                    req_level = (0 as u32);
                                }
                                mutex_lock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
                                if (!((*(tbl_entry)).is_crm_client)) {
                                    rc = mmrm_sw_check_peak_current(sinfo, tbl_entry, req_level, ((clk_val) as u32), (*(client_data)).num_hw_blocks);
                                } else {
                                    rc = mmrm_sw_check_peak_current(sinfo, tbl_entry, req_level, ((crm_max_rate) as u32), (*(client_data)).num_hw_blocks);
                                }
                                if (rc) != 0 {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid (0x%x) peak overshoot peak_cur(%u)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, ((*(sinfo)).peak_cur_data).aggreg_val) };
                                            }
                                        }
                                    }
                                    mutex_unlock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
                                    break '__lbl_err_peak_overshoot;
                                }
                                if (!((*(tbl_entry)).is_crm_client)) {
                                    (*(tbl_entry)).clk_rate = clk_val;
                                } else {
                                    (*(tbl_entry)).max_rate_idx = ((max_rate_idx) as u32);
                                    (*(tbl_entry)).clk_rate = crm_max_rate;
                                    if (((*(client_data)).drv_type) == ((0 as u32))) {
                                        (*((*(tbl_entry)).crm_client_tbl).wrapping_offset(((((*(tbl_entry)).crm_client_tbl_size).wrapping_sub((((1 as i32)) as u32)))) as isize)) = clk_val;
                                    } else {
                                        (*((*(tbl_entry)).crm_client_tbl).wrapping_offset(((((((*(tbl_entry)).num_pwr_states).wrapping_mul((*(client_data)).crm_drv_idx))).wrapping_add((*(client_data)).pwr_st))) as isize)) = clk_val;
                                    }
                                    mmrm_sw_print_crm_table(tbl_entry);
                                }
                                (*(tbl_entry)).vdd_level = req_level;
                                (*(tbl_entry)).reserve = req_reserve;
                                (*(tbl_entry)).num_hw_blocks = (*(client_data)).num_hw_blocks;
                                mutex_unlock((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
                                if (((((req_reserve) as i32)) != 0) && ((!((*(tbl_entry)).is_crm_client)))) {
                                    {
                                        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) skip setting clk rate\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id) };
                                            }
                                        }
                                    }
                                    rc = (0 as i32);
                                    break '__lbl_exit_no_err;
                                }
                            } // label: set_clk_rate
                            if (((!((*(tbl_entry)).is_crm_client))) || ((((*(client_data)).drv_type) == ((0 as u32))))) {
                                {
                                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) setting clk rate %lu\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val) };
                                        }
                                    }
                                }
                                rc = clk_set_rate((*(tbl_entry)).clk, clk_val);
                                if (rc) != 0 {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) failed to set clk rate %lu\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_clk_set_fail;
                                }
                            } else {
                                {
                                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) setting clk rate %lu drv_type %u, crm_drv_idx %u, pwr_st %u\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val, (0 as i32), (*(client_data)).crm_drv_idx, (*(client_data)).pwr_st) };
                                        }
                                    }
                                }
                                rc = qcom_clk_crm_set_rate((*(tbl_entry)).clk, (0 as u32), (*(client_data)).crm_drv_idx, (*(client_data)).pwr_st, clk_val);
                                if (rc) != 0 {
                                    {
                                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: csid(0x%x) failed to set clk rate %lu\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, clk_val) };
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_clk_set_fail;
                                }
                            }
                        } // label: exit_no_err
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: clk rate %lu set successfully for %s\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), clk_val, (((&raw mut (*(tbl_entry)).name)) as *mut u8)) };
                                }
                            }
                        }
                        return rc;
                    } // label: err_invalid_client
                } // label: err_invalid_client_data
            } // label: err_invalid_clk_val
        } // label: err_peak_overshoot
    } // label: err_clk_set_fail
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_setval\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 1121
unsafe extern "C" fn mmrm_sw_clk_client_setval_inrange(mut sw_clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client, mut client_data: *mut mmrm_client_data, mut val: *mut mmrm_client_res_value) -> i32 {
    return mmrm_sw_clk_client_setval(sw_clk_mgr, client, client_data, (*(val)).cur);
}

// source line 1131
unsafe extern "C" fn mmrm_sw_clk_client_getval(mut sw_clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client, mut val: *mut mmrm_client_res_value) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info);
    '__lbl_err_invalid_client: {
        rc = (0 as i32);
        sinfo = (((&raw mut ((*(sw_clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
        if (!(!(client).is_null())) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_getval\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_invalid_client;
        }
        if (((*(client)).client_uid) >= ((*(sinfo)).tot_clk_clients)) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid client uid (%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_getval\0".as_ptr()) as *const u8), (*(client)).client_uid) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_invalid_client;
        }
        tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset(((*(client)).client_uid) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
        if (!(!((*(tbl_entry)).clk).is_null())) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: clk src not registered\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_getval\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_invalid_client;
        }
        (*(val)).min = (*(tbl_entry)).clk_rate;
        (*(val)).cur = (*(tbl_entry)).clk_rate;
        (*(val)).max = (*(tbl_entry)).clk_rate;
        return rc;
    } // label: err_invalid_client
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_sw_clk_client_getval\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 1173
unsafe extern "C" fn mmrm_sw_clk_print_enabled_client_info(mut sw_clk_mgr: *mut mmrm_clk_mgr, mut buf: *mut u8, mut sz: i32) -> i32 {
    let mut c: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut left_spaces: u32 = ((sz) as u32);
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (((&raw mut ((*(sw_clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
    let mut peak_data: *mut mmrm_sw_peak_current_data = (((&raw mut (*(sinfo)).peak_cur_data)) as *mut mmrm_sw_peak_current_data);
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    len = ((scnprintf(buf, ((left_spaces) as u64), ((b"  csid    clk_rate     vdd_level   cur_ma   num_hw_blocks\n\0".as_ptr()) as *const u8))) as u32);
    { let __old = left_spaces; let __nv = __old.wrapping_sub(len); left_spaces = __nv; __nv };
    { let __old = buf; let __nv = __old.wrapping_offset((len) as isize); buf = __nv; __nv };
    if ((((sinfo) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info)))) && (((peak_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_peak_current_data))))) {
        {
            c = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                if !(((((c) < ((*(sinfo)).tot_clk_clients))) && (((left_spaces) > ((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
                tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
                if ((((tbl_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry)))) && (((*(tbl_entry)).clk_rate) != 0)) {
                    len = ((scnprintf(buf, ((left_spaces) as u64), ((b"0x%x    %llu   %u   %u   %u\n\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (*(tbl_entry)).clk_rate, (*(tbl_entry)).vdd_level, (((*((((((((&raw mut (*(tbl_entry)).current_ma)) as *mut [u32; 6])).wrapping_offset(((*(tbl_entry)).vdd_level) as isize))) as *mut u32)).wrapping_offset(((*(peak_data)).aggreg_level) as isize))).wrapping_mul((*(tbl_entry)).num_hw_blocks)), (*(tbl_entry)).num_hw_blocks)) as u32);
                    { let __old = left_spaces; let __nv = __old.wrapping_sub(len); left_spaces = __nv; __nv };
                    { let __old = buf; let __nv = __old.wrapping_offset((len) as isize); buf = __nv; __nv };
                }
            }
        }
        if ((left_spaces) > ((((1 as i32)) as u32))) {
            len = ((scnprintf(buf, ((left_spaces) as u64), ((b"aggreg_val(%u) aggreg_level(%u)\n\0".as_ptr()) as *const u8), (*(peak_data)).aggreg_val, (*(peak_data)).aggreg_level)) as u32);
            { let __old = left_spaces; let __nv = __old.wrapping_sub(len); left_spaces = __nv; __nv };
        }
    }
    return ((((((sz) as u32)).wrapping_sub(left_spaces))) as i32);
}

// source line 1220
unsafe extern "C" fn mmrm_sw_prepare_table(mut cres: *mut mmrm_clk_platform_resources, mut sinfo: *mut mmrm_sw_clk_mgr_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut c: u32 = 0 as u32;
    let mut tbl_entry: *mut mmrm_sw_clk_client_tbl_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_client_tbl_entry);
    let mut nom_tbl_entry: *mut nom_clk_src_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_info);
    {
        c = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
            if !(((c) < ((*(sinfo)).tot_clk_clients))) { break '__kf_loop_1; }
            tbl_entry = (((((*(sinfo)).clk_client_tbl).wrapping_offset((c) as isize))) as *mut mmrm_sw_clk_client_tbl_entry);
            nom_tbl_entry = ((((((*(cres)).nom_clk_set).clk_src_tbl).wrapping_offset((c) as isize))) as *mut nom_clk_src_info);
            (*(tbl_entry)).clk_src_id = (((((*(nom_tbl_entry)).domain) << (((16 as i32)) as u32))) | ((*(nom_tbl_entry)).clk_src_id));
            (*((((&raw mut (*(tbl_entry)).dyn_pwr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(nom_tbl_entry)).nom_dyn_pwr;
            (*((((&raw mut (*(tbl_entry)).leak_pwr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(nom_tbl_entry)).nom_leak_pwr;
            (*(tbl_entry)).max_num_hw_blocks = (*(nom_tbl_entry)).num_hw_block;
            {
                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: updating csid(0x%x) dyn_pwr(%d) leak_pwr(%d) num(%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_sw_prepare_table\0".as_ptr()) as *const u8), (*(tbl_entry)).clk_src_id, (*((((&raw mut (*(tbl_entry)).dyn_pwr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(tbl_entry)).leak_pwr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*(tbl_entry)).num_hw_blocks) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 1252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_init_sw_clk_mgr(mut driver_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut __loc_drv_data: *mut mmrm_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_driver_data);
    let mut cres: *mut mmrm_clk_platform_resources = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_clk_platform_resources);
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info);
    let mut sw_clk_mgr: *mut mmrm_clk_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_clk_mgr);
    let mut tbl_size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_fail_sw_clk_mgr: {
        '__lbl_err_fail_clk_tbl: {
            '__lbl_err_fail_prep_tbl: {
                rc = (0 as i32);
                __loc_drv_data = ((driver_data) as *mut mmrm_driver_data);
                cres = (((&raw mut (*(__loc_drv_data)).clk_res)) as *mut mmrm_clk_platform_resources);
                sinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info);
                sw_clk_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_clk_mgr);
                tbl_size = (0 as u32);
                sw_clk_mgr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut mmrm_clk_mgr);
                if (!(!(sw_clk_mgr).is_null())) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to allocate memory for sw_clk_mgr\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_init_sw_clk_mgr\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_fail_sw_clk_mgr;
                }
                tbl_size = (((((488u64)).wrapping_mul(((((*(cres)).nom_clk_set).count) as u64)))) as u32);
                sinfo = (((&raw mut ((*(sw_clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
                (*(sinfo)).driver_data = ((__loc_drv_data) as *mut core::ffi::c_void);
                (*(sinfo)).clk_client_tbl = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((tbl_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((tbl_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut mmrm_sw_clk_client_tbl_entry);
                if (!(!((*(sinfo)).clk_client_tbl).is_null())) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to allocate memory for clk_client_tbl (%d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_init_sw_clk_mgr\0".as_ptr()) as *const u8), ((*(cres)).nom_clk_set).count) };
                            }
                        }
                    }
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_fail_clk_tbl;
                }
                (*(sinfo)).tot_clk_clients = ((*(cres)).nom_clk_set).count;
                (*(sinfo)).enabled_clk_clients = (0 as u32);
                INIT_LIST_HEAD((((&raw mut (*(sinfo)).throttled_clients)) as *mut list_head));
                rc = mmrm_sw_prepare_table(cres, sinfo);
                if (rc) != 0 {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to prepare clk table\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_init_sw_clk_mgr\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_fail_prep_tbl;
                }
                ((*(sinfo)).peak_cur_data).threshold = (*(cres)).peak_threshold;
                ((*(sinfo)).peak_cur_data).aggreg_val = (0 as u32);
                ((*(sinfo)).peak_cur_data).aggreg_level = (0 as u32);
                (*(sinfo)).throttle_clients_data_length = (*(cres)).throttle_clients_data_length;
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(sinfo)).throttle_clients_data_length) as i32)))) { break '__kf_loop_1; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < ((*(sinfo)).tot_clk_clients))) { break '__kf_loop_2; }
                                if ((((*((*(sinfo)).clk_client_tbl).wrapping_offset((j) as isize))).clk_src_id) == ((*((((&raw mut (*(cres)).clsid_threshold_clients)) as *mut u32)).wrapping_offset((i) as isize)))) {
                                    ((*((((&raw mut (*(sinfo)).throttle_clients_info)) as *mut mmrm_throttle_info)).wrapping_offset((i) as isize))).csid_throttle_client = (*((((&raw mut (*(cres)).clsid_threshold_clients)) as *mut u32)).wrapping_offset((i) as isize));
                                    ((*((((&raw mut (*(sinfo)).throttle_clients_info)) as *mut mmrm_throttle_info)).wrapping_offset((i) as isize))).tbl_entry_id = ((j) as u16);
                                    break '__kf_loop_2;
                                }
                            }
                        }
                    }
                }
                {
                    __mutex_init((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex), ((b"&sw_clk_mgr->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                (*(sw_clk_mgr)).scheme = ((*(__loc_drv_data)).clk_res).scheme;
                (*(sw_clk_mgr)).clk_client_ops = (((&raw mut (clk_client_swops))) as *mut mmrm_clk_mgr_client_ops);
                (*(__loc_drv_data)).clk_mgr = sw_clk_mgr;
                return rc;
            } // label: err_fail_prep_tbl
            kfree((((*(sinfo)).clk_client_tbl) as *const core::ffi::c_void));
        } // label: err_fail_clk_tbl
        kfree(((sw_clk_mgr) as *const core::ffi::c_void));
        (*(__loc_drv_data)).clk_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_clk_mgr);
    } // label: err_fail_sw_clk_mgr
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_init_sw_clk_mgr\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 1334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_destroy_sw_clk_mgr(mut sw_clk_mgr: *mut mmrm_clk_mgr) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (((&raw mut ((*(sw_clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
    let mut iter: *mut mmrm_sw_throttled_clients_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_throttled_clients_data);
    let mut safe_iter: *mut mmrm_sw_throttled_clients_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_throttled_clients_data);
    {
        { { let __v: *mut mmrm_sw_throttled_clients_data = { {
}
((((((((*((((&raw mut (*(sinfo)).throttled_clients)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_sw_throttled_clients_data) }; iter = __v; __v }; { let __v: *mut mmrm_sw_throttled_clients_data = { {
}
(((((((((*(iter)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_sw_throttled_clients_data) }; safe_iter = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut mmrm_sw_throttled_clients_data = safe_iter; iter = __v; __v }; { let __v: *mut mmrm_sw_throttled_clients_data = { {
}
(((((((((*(safe_iter)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_sw_throttled_clients_data) }; safe_iter = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(iter)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sinfo)).throttled_clients)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(iter)).list)) as *mut list_head));
            kfree(((iter) as *const core::ffi::c_void));
        }
    }
    if (!(!(sw_clk_mgr).is_null())) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: sw_clk_mgr null\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_destroy_sw_clk_mgr\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    kfree((((((*(sw_clk_mgr)).data).sw_info).clk_client_tbl) as *const core::ffi::c_void));
    mutex_destroy((((&raw mut (*(sw_clk_mgr)).lock)) as *mut mutex));
    kfree(((sw_clk_mgr) as *const core::ffi::c_void));
    return rc;
}

