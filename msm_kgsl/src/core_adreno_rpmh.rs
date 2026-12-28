// ===========================================================================
// LAYER 1: Module Core Logic — adreno_rpmh
// Source: qcom/opensource/graphics-kernel/adreno_rpmh.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 14
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_rpmh_arc_cmds(mut arc: *mut rpmh_arc_vals, mut res_id: *const u8) -> i32 {
    let mut len: u64 = (0 as u64);
    let mut dummy_res: bool = ((1 as i32)) != 0;
    (*(arc)).val = ((cmd_db_read_aux_data(res_id, (((&raw mut (len))) as *mut u64))) as *const u16);
    {
        (*(arc)).num = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __lp = ((&raw mut (*(arc)).num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }; }
            if !((((((*(arc)).num) as u64)) < (((len) >> (((1 as i32)) as u32))))) { break '__kf_loop_1; }
            if (((((*((*(arc)).val).wrapping_offset(((*(arc)).num) as isize))) as i32)) != ((0 as i32))) {
                dummy_res = ((0 as i32)) != 0;
            }
            if (((((((*((*(arc)).val).wrapping_offset(((((*(arc)).num).wrapping_sub((((1 as i32)) as u32)))) as isize))) as i32)) != ((0 as i32)))) && ((((((*((*(arc)).val).wrapping_offset(((*(arc)).num) as isize))) as i32)) == ((0 as i32))))) {
                break '__kf_loop_1;
            }
        }
    }
    if dummy_res {
        return ((61 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_rpmh_setup_volt_dependency_tbl(mut votes: *mut u32, mut pri_rail: *mut rpmh_arc_vals, mut sec_rail: *mut rpmh_arc_vals, mut vlvl: *mut u16, mut num_entries: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut cur_vlvl: u16 = 0 as u16;
    let mut found_match: bool = false;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            found_match = ((0 as i32)) != 0;
            {
                k = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as u32)) < ((*(pri_rail)).num))) { break '__kf_loop_2; }
                    if (((((*((*(pri_rail)).val).wrapping_offset((k) as isize))) as i32)) >= ((((*(vlvl).wrapping_offset((i) as isize))) as i32))) {
                        cur_vlvl = (*((*(pri_rail)).val).wrapping_offset((k) as isize));
                        found_match = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
            if (!(found_match)) {
                return ((22 as i32)).wrapping_neg();
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(sec_rail)).num))) { break '__kf_loop_3; }
                    if (((((((*((*(sec_rail)).val).wrapping_offset((j) as isize))) as i32)) >= (((cur_vlvl) as i32)))) || (((((((j).wrapping_add((1 as i32)))) as u32)) == ((*(sec_rail)).num)))) {
                        break '__kf_loop_3;
                    }
                }
            }
            if ((((j) as u32)) == ((*(sec_rail)).num)) {
                j = (0 as i32);
            }
            (*(votes).wrapping_offset((i) as isize)) = (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((cur_vlvl) as u64)) << (((16 as i32)) as u32))) & ((4294901760 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((j) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((k) as u64)) & ((255 as u64))) } }))) as u32);
        }
    }
    return (0 as i32);
}

// source line 92
unsafe extern "C" fn tcs_cmd_data(mut bcms: *mut bcm, mut count: i32, mut ab: u32, mut ib: u32, mut data: *mut u32, mut perfmode_vote: u32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut valid: bool = ((1 as i32)) != 0;
            let mut commit: bool = ((0 as i32)) != 0;
            let mut avg: u64 = 0 as u64;
            let mut peak: u64 = 0 as u64;
            let mut x: u64 = 0 as u64;
            let mut y: u64 = 0 as u64;
            if ((((i) == (((count).wrapping_sub((1 as i32)))))) || (((((((*(bcms).wrapping_offset((i) as isize))).vcd) as i32)) != (((((*(bcms).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).vcd) as i32))))) {
                commit = ((1 as i32)) != 0;
            }
            if ((*(bcms).wrapping_offset((i) as isize))).fixed {
                if (((!((ab) != 0))) && ((!((ib) != 0)))) {
                    (*(data).wrapping_offset((i) as isize)) = ((((((u32_encode_bits(((commit) as u32), (((1073741824 as u64)) as u32))) | (u32_encode_bits((0 as u32), (((536870912 as u64)) as u32))))) | (u32_encode_bits((0 as u32), (((268419072 as u64)) as u32))))) | (u32_encode_bits((0 as u32), (((16383 as u64)) as u32))));
                } else {
                    (*(data).wrapping_offset((i) as isize)) = ((((((u32_encode_bits(((commit) as u32), (((1073741824 as u64)) as u32))) | (u32_encode_bits((((1 as i32)) as u32), (((536870912 as u64)) as u32))))) | (u32_encode_bits((0 as u32), (((268419072 as u64)) as u32))))) | (u32_encode_bits(perfmode_vote, (((16383 as u64)) as u32))));
                }
                continue '__kf_loop_1;
            }
            avg = ((((ab) as u64)).wrapping_mul(((((*(bcms).wrapping_offset((i) as isize))).width) as u64)));
            { let mut __base: u32 = ((*(bcms).wrapping_offset((i) as isize))).buswidth;
let mut __rem: u32 = (({ let __a: u64 = avg; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
avg = { let __a: u64 = avg; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            peak = ((((ib) as u64)).wrapping_mul(((((*(bcms).wrapping_offset((i) as isize))).width) as u64)));
            { let mut __base: u32 = ((*(bcms).wrapping_offset((i) as isize))).buswidth;
let mut __rem: u32 = (({ let __a: u64 = peak; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
peak = { let __a: u64 = peak; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            x = ((avg).wrapping_mul((1000 as u64)));
            { let mut __base: u32 = ((*(bcms).wrapping_offset((i) as isize))).unit;
let mut __rem: u32 = (({ let __a: u64 = x; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
x = { let __a: u64 = x; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            y = ((peak).wrapping_mul((1000 as u64)));
            { let mut __base: u32 = ((*(bcms).wrapping_offset((i) as isize))).unit;
let mut __rem: u32 = (({ let __a: u64 = y; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
y = { let __a: u64 = y; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            if (((ab) != 0) && (((x) == ((0 as u64))))) {
                x = (((1 as i32)) as u64);
            }
            if (((ib) != 0) && (((y) == ((0 as u64))))) {
                y = (((1 as i32)) as u64);
            }
            x = { let mut __UNIQUE_ID_x__773: u64 = x;
let mut __UNIQUE_ID_y__774: u64 = (16383 as u64);
(if ((__UNIQUE_ID_x__773) < (__UNIQUE_ID_y__774)) { __UNIQUE_ID_x__773 } else { __UNIQUE_ID_y__774 }) };
            y = { let mut __UNIQUE_ID_x__775: u64 = y;
let mut __UNIQUE_ID_y__776: u64 = (16383 as u64);
(if ((__UNIQUE_ID_x__775) < (__UNIQUE_ID_y__776)) { __UNIQUE_ID_x__775 } else { __UNIQUE_ID_y__776 }) };
            if (((!((x) != 0))) && ((!((y) != 0)))) {
                valid = ((0 as i32)) != 0;
            }
            (*(data).wrapping_offset((i) as isize)) = ((((((u32_encode_bits(((commit) as u32), (((1073741824 as u64)) as u32))) | (u32_encode_bits(((valid) as u32), (((536870912 as u64)) as u32))))) | (u32_encode_bits(((x) as u32), (((268419072 as u64)) as u32))))) | (u32_encode_bits(((y) as u32), (((16383 as u64)) as u32))));
        }
    }
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_rpmh_free_bw_votes(mut votes: *mut rpmh_bw_votes) {
    let mut i: i32 = 0 as i32;
    if (!(!(votes).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((!((*(votes)).cmds).is_null()) && (((((i) as u32)) < ((*(votes)).num_levels))))) { break '__kf_loop_1; }
            kfree((((*((*(votes)).cmds).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    kfree((((*(votes)).cmds) as *const core::ffi::c_void));
    kfree((((*(votes)).addrs) as *const core::ffi::c_void));
    kfree(((votes) as *const core::ffi::c_void));
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_rpmh_build_bw_votes(mut bcms: *mut bcm, mut bcm_count: i32, mut levels: *mut u32, mut levels_count: i32, mut perfmode_vote: u32, mut perfmode_lvl: u32, mut gmu_ab: bool) -> *mut rpmh_bw_votes {
    let mut votes: *mut rpmh_bw_votes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmh_bw_votes);
    let mut i: i32 = 0 as i32;
    votes = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rpmh_bw_votes);
    if (!(!(votes).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut rpmh_bw_votes);
    }
    (*(votes)).addrs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((bcm_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((bcm_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if (!(!((*(votes)).addrs).is_null())) {
        adreno_rpmh_free_bw_votes(votes);
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut rpmh_bw_votes);
    }
    (*(votes)).cmds = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((levels_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((levels_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut u32);
    if (!(!((*(votes)).cmds).is_null())) {
        adreno_rpmh_free_bw_votes(votes);
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut rpmh_bw_votes);
    }
    (*(votes)).num_cmds = ((bcm_count) as u32);
    (*(votes)).num_levels = ((levels_count) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bcm_count))) { break '__kf_loop_1; }
            let mut l: u64 = 0 as u64;
            let mut data: *const bcm_data = ((cmd_db_read_aux_data(((*(bcms).wrapping_offset((i) as isize))).name, (((&raw mut (l))) as *mut u64))) as *const bcm_data);
            (*((*(votes)).addrs).wrapping_offset((i) as isize)) = cmd_db_read_addr(((*(bcms).wrapping_offset((i) as isize))).name);
            ((*(bcms).wrapping_offset((i) as isize))).unit = (*(data)).unit;
            ((*(bcms).wrapping_offset((i) as isize))).width = (*(data)).width;
            ((*(bcms).wrapping_offset((i) as isize))).vcd = (*(data)).vcd;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bcm_count))) { break '__kf_loop_2; }
            if ((((i) == (((bcm_count).wrapping_sub((1 as i32)))))) || (((((((*(bcms).wrapping_offset((i) as isize))).vcd) as i32)) != (((((*(bcms).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).vcd) as i32))))) {
                { let __lp = ((&raw mut (*(votes)).wait_bitmask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (levels_count))) { break '__kf_loop_3; }
            (*((*(votes)).cmds).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((bcm_count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((bcm_count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!((*((*(votes)).cmds).wrapping_offset((i) as isize))).is_null())) {
                adreno_rpmh_free_bw_votes(votes);
                return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut rpmh_bw_votes);
            }
            tcs_cmd_data(bcms, bcm_count, (if (((gmu_ab) as i32)) != 0 { (*(levels).wrapping_offset((i) as isize)) } else { (0 as u32) }), (*(levels).wrapping_offset((i) as isize)), (*((*(votes)).cmds).wrapping_offset((i) as isize)), (if ((((i) as u32)) >= (perfmode_lvl)) { perfmode_vote } else { (0 as u32) }));
        }
    }
    return votes;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_rpmh_to_cx_hlvl(mut cx_rail: *mut rpmh_arc_vals, mut vlvl: u32, mut hlvl: *mut u32) -> i32 {
    let mut i: u32 = 0 as u32;
    if ((vlvl) == ((4294967295 as u32))) {
        (*(hlvl)) = vlvl;
        return (0 as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cx_rail)).num))) { break '__kf_loop_1; }
            if (((((*((*(cx_rail)).val).wrapping_offset((i) as isize))) as u32)) >= (vlvl)) {
                (*(hlvl)) = i;
                return (0 as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_rpmh_build_bw_table_cmd(mut cmd: *mut hfi_bwtable_cmd, mut ddr: *mut rpmh_bw_votes, mut cnoc: *mut rpmh_bw_votes) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    core::ptr::write_unaligned(((&raw mut (*(cmd)).bw_level_num)) as *mut u32, (*(ddr)).num_levels);
    core::ptr::write_unaligned(((&raw mut (*(cmd)).ddr_cmds_num)) as *mut u32, (*(ddr)).num_cmds);
    core::ptr::write_unaligned(((&raw mut (*(cmd)).ddr_wait_bitmask)) as *mut u32, (*(ddr)).wait_bitmask);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ddr)).num_cmds))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cmd)).ddr_cmd_addrs)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(ddr)).addrs).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ddr)).num_levels))) { break '__kf_loop_2; }
            {
                j = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(ddr)).num_cmds))) { break '__kf_loop_3; }
                    (*((((((((&raw mut (*(cmd)).ddr_cmd_data)) as *mut [u32; 8])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((*((*(ddr)).cmds).wrapping_offset((i) as isize))).wrapping_offset((j) as isize));
                }
            }
        }
    }
    if (!(!(cnoc).is_null())) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(cmd)).cnoc_cmds_num)) as *mut u32, (*(cnoc)).num_cmds);
    core::ptr::write_unaligned(((&raw mut (*(cmd)).cnoc_wait_bitmask)) as *mut u32, (*(cnoc)).wait_bitmask);
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cnoc)).num_cmds))) { break '__kf_loop_4; }
            (*((((&raw mut (*(cmd)).cnoc_cmd_addrs)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(cnoc)).addrs).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cnoc)).num_levels))) { break '__kf_loop_5; }
            {
                j = (0 as u32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(cnoc)).num_cmds))) { break '__kf_loop_6; }
                    (*((((((((&raw mut (*(cmd)).cnoc_cmd_data)) as *mut [u32; 6])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((*((*(cnoc)).cmds).wrapping_offset((i) as isize))).wrapping_offset((j) as isize));
                }
            }
        }
    }
}

