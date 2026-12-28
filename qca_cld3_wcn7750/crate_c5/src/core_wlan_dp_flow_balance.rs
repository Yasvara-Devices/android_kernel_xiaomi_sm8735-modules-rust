// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_flow_balance
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_flow_balance.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
unsafe extern "C" fn wlan_dp_fb_sort_flow_map_tbl(mut e1: *const core::ffi::c_void, mut e2: *const core::ffi::c_void) -> i32 {
    let mut elem1: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    let mut elem2: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    elem1 = ((e1) as *mut wlan_dp_rx_ring_fm_tbl);
    elem2 = ((e2) as *mut wlan_dp_rx_ring_fm_tbl);
    if (((((*(elem1)).ring_weightage) as i32)) > ((((*(elem2)).ring_weightage) as i32))) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((((*(elem1)).ring_weightage) as i32)) < ((((*(elem2)).ring_weightage) as i32))) {
            return (1 as i32);
        } else {
            return (0 as i32);
        }
    }
    0 as i32
}

// source line 48
unsafe extern "C" fn wlan_dp_fb_sort_targeted_wtg_dist(mut e1: *const core::ffi::c_void, mut e2: *const core::ffi::c_void) -> i32 {
    let mut elem1: *mut u32 = ((e1) as *mut u32);
    let mut elem2: *mut u32 = ((e2) as *mut u32);
    if (((*(elem1))) > ((*(elem2)))) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((*(elem1))) < ((*(elem2)))) {
            return (1 as i32);
        } else {
            return (0 as i32);
        }
    }
    0 as i32
}

// source line 62
unsafe extern "C" fn wlan_dp_fb_check_flow_balance_is_needed(mut map_tbl: *mut wlan_dp_rx_ring_fm_tbl, mut targeted_wtgs: *mut u32, mut num_rings: u8) -> bool {
    let mut ring: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    let mut cur_num_active_rings: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    let mut do_balance: bool = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            ring = ((((map_tbl).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
            if (!(((*(ring)).ring_weightage) != 0)) {
                break '__kf_loop_1;
            }
            { let __old = cur_num_active_rings; let __nv = (__old).wrapping_add(1); cur_num_active_rings = __nv; __old };
            if (((((((*(targeted_wtgs).wrapping_offset((i) as isize))).wrapping_sub((((5 as i32)) as u32)))) <= ((((*(ring)).ring_weightage) as u32)))) && ((((((*(targeted_wtgs).wrapping_offset((i) as isize))).wrapping_add((((5 as i32)) as u32)))) >= ((((*(ring)).ring_weightage) as u32))))) {
                continue '__kf_loop_1;
            } else {
                do_balance = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if ((((((num_rings) as i32)) == (((cur_num_active_rings) as i32)))) && ((!(do_balance)))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 101
#[inline(always)]
unsafe extern "C" fn wlan_dp_fb_update_cur_ring_wtgs(mut map_tbl: *mut wlan_dp_rx_ring_fm_tbl, mut balanced_wtgs: *mut wlan_dp_rx_ring_wtg, mut num_rings: u8) {
    let mut ring: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    let mut ring_wtg: *mut wlan_dp_rx_ring_wtg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_wtg);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_rings) as i32)))) { break '__kf_loop_1; }
            ring = ((((map_tbl).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
            ring_wtg = ((((balanced_wtgs).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_wtg);
            (*(ring_wtg)).weight = (((*(ring)).ring_weightage) as u32);
            (*(ring_wtg)).ring_id = (*(ring)).ring_id;
        }
    }
}

// source line 125
unsafe extern "C" fn wlan_dp_fb_add_flow_to_fwt(mut flow_wtg_tbl: *mut *mut wlan_dp_fwt_elem, mut flow: *mut wlan_dp_flow, mut napi_id: u8) {
    let mut fwt_elem: *mut wlan_dp_fwt_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_fwt_elem);
    let mut index: u32 = 0 as u32;
    fwt_elem = ((__qdf_mem_malloc((16u64), ((b"wlan_dp_fb_add_flow_to_fwt\0".as_ptr()) as *const u8), (((132 as i32)) as u32))) as *mut wlan_dp_fwt_elem);
    if (!(!(fwt_elem).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate memory for flow wtg elem\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_add_flow_to_fwt\0".as_ptr()) as *const u8));
        return;
    }
    (*(fwt_elem)).flow_id = (*(flow)).flow_id;
    (*(fwt_elem)).weightage = (*(flow)).flow_wtg;
    (*(fwt_elem)).napi_id = napi_id;
    index = (({ let __a: i32 = (((*(flow)).flow_wtg) as i32); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if ((index) == ((((10 as i32)) as u32))) {
        { let __old = index; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); index = __nv; __nv };
    }
    if !((*(flow_wtg_tbl).wrapping_offset((index) as isize))).is_null() {
        (*(fwt_elem)).next = (*(flow_wtg_tbl).wrapping_offset((index) as isize));
        (*(flow_wtg_tbl).wrapping_offset((index) as isize)) = fwt_elem;
    } else {
        (*(flow_wtg_tbl).wrapping_offset((index) as isize)) = fwt_elem;
    }
}

// source line 165
unsafe extern "C" fn wlan_dp_fb_get_flow_from_fwt(mut flow_wtg_tbl: *mut *mut wlan_dp_fwt_elem, mut weight: i32, mut skid_len: i32, mut first_search: bool) -> *mut wlan_dp_fwt_elem {
    let mut fwt_elem: *mut wlan_dp_fwt_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_fwt_elem);
    let mut index: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut max_skid: i32 = 0 as i32;
    '__lbl_found_element: {
        fwt_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_fwt_elem);
        index = { let __a: i32 = weight; let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        if ((index) >= ((10 as i32))) {
            index = (9 as i32);
        }
        {
            tmp = index;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tmp; let __nv = (__old).wrapping_sub(1); tmp = __nv; __old }; }
                if !(((tmp) >= ((0 as i32)))) { break '__kf_loop_1; }
                if (!(!((*(flow_wtg_tbl).wrapping_offset((tmp) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                break '__lbl_found_element;
            }
        }
        max_skid = (if (!(first_search)) { ((index).wrapping_add(skid_len)) } else { (10 as i32) });
        if ((max_skid) > ((10 as i32))) {
            max_skid = (10 as i32);
        }
        {
            tmp = ((index).wrapping_add((1 as i32)));
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tmp; let __nv = (__old).wrapping_add(1); tmp = __nv; __old }; }
                if !(((tmp) < (max_skid))) { break '__kf_loop_2; }
                if (!(!((*(flow_wtg_tbl).wrapping_offset((tmp) as isize))).is_null())) {
                    continue '__kf_loop_2;
                }
                break '__lbl_found_element;
            }
        }
        return fwt_elem;
    } // label: found_element
    fwt_elem = (*(flow_wtg_tbl).wrapping_offset((tmp) as isize));
    (*(flow_wtg_tbl).wrapping_offset((tmp) as isize)) = (*(fwt_elem)).next;
    return fwt_elem;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_fwt_elem)
}

// source line 232
unsafe extern "C" fn wlan_dp_fb_do_flow_balance(mut dp_ctx: *mut wlan_dp_psoc_context, mut map_tbl: *mut wlan_dp_rx_ring_fm_tbl, mut targeted_wtgs: *mut u32, mut num_rings: u8, mut balanced_wtgs: *mut wlan_dp_rx_ring_wtg) {
    let mut rx_fst: *mut dp_rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_fst);
    let mut flow_wtg_tbl: [*mut wlan_dp_fwt_elem; 10] = core::mem::zeroed::<[*mut wlan_dp_fwt_elem; 10]>();
    let mut fwt_elem: *mut wlan_dp_fwt_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_fwt_elem);
    let mut mig_list: *mut wlan_dp_mig_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_mig_flow);
    let mut flow: *mut wlan_dp_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_flow);
    let mut ring: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    let mut ring_wtg: *mut wlan_dp_rx_ring_wtg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_wtg);
    let mut flow_wtg_tbl_depth: u32 = 0 as u32;
    let mut mig_flow_idx: u32 = 0 as u32;
    let mut ring_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut delta: i32 = 0 as i32;
    let mut do_balance: bool = false;
    let mut first_search: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rx_fst = (*(dp_ctx)).rx_fst;
                flow_wtg_tbl = { let mut __init: [*mut wlan_dp_fwt_elem; 10] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_fwt_elem);
__init };
                flow_wtg_tbl_depth = (0 as u32);
                mig_flow_idx = (0 as u32);
                ring_idx = (0 as i32);
                do_balance = wlan_dp_fb_check_flow_balance_is_needed(map_tbl, targeted_wtgs, num_rings);
                if (!(do_balance)) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                mig_list = ((__qdf_mem_malloc((((((*(rx_fst)).max_entries) as u64)).wrapping_mul((4u64))), ((b"wlan_dp_fb_do_flow_balance\0".as_ptr()) as *const u8), (((265 as i32)) as u32))) as *mut wlan_dp_mig_flow);
                if (!(!(mig_list).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate mig_list for flow balance\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_do_flow_balance\0".as_ptr()) as *const u8));
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                qdf_sort(((map_tbl) as *mut core::ffi::c_void), (((8 as i32)) as u64), (24u64), Some(wlan_dp_fb_sort_flow_map_tbl), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
                qdf_sort(((targeted_wtgs) as *mut core::ffi::c_void), (((8 as i32)) as u64), (4u64), Some(wlan_dp_fb_sort_targeted_wtg_dist), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                        ring = ((((map_tbl).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
                        '__kf_loop_2: while (((((*(ring)).ring_weightage) as u32)) > ((((*(targeted_wtgs).wrapping_offset((i) as isize))).wrapping_add((((5 as i32)) as u32))))) {
                            flow = (((((*(ring)).flow_list).wrapping_offset(((((*(ring)).num_flows).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut wlan_dp_flow);
                            { let __lp = ((&raw mut (*(ring)).ring_weightage)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub((((((*(flow)).flow_wtg) as i32)) as u8)); *__lp = __nv; __nv };
                            wlan_dp_fb_add_flow_to_fwt((((&raw mut (flow_wtg_tbl))) as *mut *mut wlan_dp_fwt_elem), flow, (*(ring)).ring_id);
                            { let __lp = ((&raw mut (*(ring)).num_flows)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                            { let __old = flow_wtg_tbl_depth; let __nv = (__old).wrapping_add(1); flow_wtg_tbl_depth = __nv; __old };
                        }
                    }
                }
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < (((num_rings) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: get_next_ring
            2 => {
                if ((ring_idx) >= ((8 as i32))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                ring = ((((map_tbl).wrapping_offset((ring_idx) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
                ring_wtg = ((((balanced_wtgs).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_wtg);
                if (((((wlan_dp_check_is_ring_ipa_rx((*(dp_ctx)).cdp_soc, (*(ring)).ring_id)) as i32)) != 0) || ((((dp_rx_is_ring_latency_sensitive_reo((*(ring)).ring_id)) as i32)) != 0)) {
                    { let __old = ring_idx; let __nv = (__old).wrapping_add(1); ring_idx = __nv; __old };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                { let __old = ring_idx; let __nv = (__old).wrapping_add(1); ring_idx = __nv; __old };
                delta = (((((*(targeted_wtgs).wrapping_offset((i) as isize))).wrapping_sub((((*(ring)).ring_weightage) as u32)))) as i32);
                if ((delta) <= ((5 as i32))) {
                    (*(ring_wtg)).weight = (((*(ring)).ring_weightage) as u32);
                    (*(ring_wtg)).ring_id = (*(ring)).ring_id;
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                first_search = ((1 as i32)) != 0;
                '__kf_loop_3: while ((((delta) > ((5 as i32)))) && ((flow_wtg_tbl_depth) != 0)) {
                    fwt_elem = wlan_dp_fb_get_flow_from_fwt((((&raw mut (flow_wtg_tbl))) as *mut *mut wlan_dp_fwt_elem), delta, (2 as i32), first_search);
                    if (!(!(fwt_elem).is_null())) {
                        break '__kf_loop_3;
                    }
                    first_search = ((0 as i32)) != 0;
                    { let __old = flow_wtg_tbl_depth; let __nv = (__old).wrapping_sub(1); flow_wtg_tbl_depth = __nv; __old };
                    { let __lp = ((&raw mut (*(ring)).ring_weightage)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((((*(fwt_elem)).weightage) as i32)) as u8)); *__lp = __nv; __nv };
                    if (((((*(fwt_elem)).napi_id) as i32)) != ((((*(ring)).ring_id) as i32))) {
                        ((*(mig_list).wrapping_offset((mig_flow_idx) as isize))).flow_id = (*(fwt_elem)).flow_id;
                        ((*(mig_list).wrapping_offset((mig_flow_idx) as isize))).napi_id = (*(ring)).ring_id;
                        { let __old = mig_flow_idx; let __nv = (__old).wrapping_add(1); mig_flow_idx = __nv; __old };
                    }
                    { let __old = delta; let __nv = __old.wrapping_sub((((*(fwt_elem)).weightage) as i32)); delta = __nv; __nv };
                    __qdf_mem_free(((fwt_elem) as *mut core::ffi::c_void));
                }
                (*(ring_wtg)).weight = (((*(ring)).ring_weightage) as u32);
                (*(ring_wtg)).ring_id = (*(ring)).ring_id;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                if (mig_flow_idx) != 0 {
                    dp_fisa_update_fst_table(dp_ctx, mig_list, mig_flow_idx);
                }
                __qdf_mem_free(((mig_list) as *mut core::ffi::c_void));
                return;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: update_cur_wtgs
            5 => {
                wlan_dp_fb_update_cur_ring_wtgs(map_tbl, balanced_wtgs, num_rings);
                return;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 362
#[inline(always)]
unsafe extern "C" fn wlan_dp_fb_get_num_rings_for_flow_balance(mut num_rx_rings: u8, mut total_num_flows: i32) -> i32 {
    if ((total_num_flows) >= (((num_rx_rings) as i32))) {
        return ((num_rx_rings) as i32);
    } else {
        return total_num_flows;
    }
    0 as i32
}

// source line 388
unsafe extern "C" fn wlan_dp_fb_get_per_ring_targeted_weightage(mut cpu_load_avg: *mut cpu_load, mut num_cpus: i32, mut num_rings: i32, mut targeted_weightages: *mut u32) {
    let mut index: i32 = (0 as i32);
    let mut num_rings_per_cpu: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rem: i32 = 0 as i32;
    rem = { let __a: i32 = num_rings; let __b: i32 = num_cpus; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_cpus))) { break '__kf_loop_1; }
            num_rings_per_cpu = { let __a: i32 = num_rings; let __b: i32 = num_cpus; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            if (rem) != 0 {
                { let __old = num_rings_per_cpu; let __nv = (__old).wrapping_add(1); num_rings_per_cpu = __nv; __old };
                { let __old = rem; let __nv = (__old).wrapping_sub(1); rem = __nv; __old };
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (num_rings_per_cpu))) { break '__kf_loop_2; }
                    (*(targeted_weightages).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (({ let __a: i32 = ((*(cpu_load_avg).wrapping_offset((i) as isize))).allowed_wtg; let __b: i32 = num_rings_per_cpu; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                }
            }
        }
    }
}

// source line 421
unsafe extern "C" fn wlan_dp_fb_cal_per_flow_weightage(mut map_tbl: *mut wlan_dp_rx_ring_fm_tbl, mut total_flow_pkt_avg: u32) {
    let mut ring: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    let mut flow_info: *mut wlan_dp_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_flow);
    let mut i: i32 = 0 as i32;
    let mut flow: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            ring = ((((map_tbl).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
            if (!(((*(ring)).total_avg_pkts) != 0)) {
                continue '__kf_loop_1;
            }
            {
                flow = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = flow; let __nv = (__old).wrapping_add(1); flow = __nv; __old }; }
                    if !(((((flow) as u32)) < ((*(ring)).num_flows))) { break '__kf_loop_2; }
                    flow_info = (((((*(ring)).flow_list).wrapping_offset((flow) as isize))) as *mut wlan_dp_flow);
                    (*(flow_info)).flow_wtg = (({ let __a: u32 = (((*(flow_info)).avg_pkt_cnt).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = total_flow_pkt_avg; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
                    { let __lp = ((&raw mut (*(ring)).ring_weightage)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((((*(flow_info)).flow_wtg) as i32)) as u8)); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_fb_handler(mut dp_ctx: *mut wlan_dp_psoc_context, mut per_ring_pkt_avg: *mut u32, mut total_avg_pkts: u32, mut cpu_load: *mut cpu_load, mut num_cpus: u32, mut balanced_wtgs: *mut wlan_dp_rx_ring_wtg) -> u32 {
    let mut rx_fst: *mut dp_rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_fst);
    let mut flow_map_tbl: [wlan_dp_rx_ring_fm_tbl; 8] = core::mem::zeroed::<[wlan_dp_rx_ring_fm_tbl; 8]>();
    let mut ring: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    let mut targeted_weightages: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut total_flow_pkt_avg: u32 = 0 as u32;
    let mut total_num_flows: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut total_num_rings: u8 = 0 as u8;
    let mut num_rings: u8 = 0 as u8;
    let mut flow_thrash: bool = false;
    let mut ring_overloaded: bool = false;
    let mut flow_balance_not_eligible: bool = false;
    '__lbl_free_flow_list: {
        rx_fst = (*(dp_ctx)).rx_fst;
        flow_map_tbl = { let mut __init: [wlan_dp_rx_ring_fm_tbl; 8] = core::mem::zeroed();
__init };
        targeted_weightages = { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        total_flow_pkt_avg = (0 as u32);
        total_num_flows = (0 as u32);
        total_num_rings = ((*(dp_ctx)).lb_data).num_wlan_used_rx_rings;
        flow_thrash = ((0 as i32)) != 0;
        ring_overloaded = ((0 as i32)) != 0;
        flow_balance_not_eligible = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                ring = (((((((&raw mut (flow_map_tbl))) as *mut wlan_dp_rx_ring_fm_tbl)).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
                (*(ring)).ring_id = ((i) as u8);
                (*(ring)).flow_list = ((__qdf_mem_malloc((((((*(rx_fst)).max_entries) as u64)).wrapping_mul((8u64))), ((b"wlan_dp_fb_handler\0".as_ptr()) as *const u8), (((490 as i32)) as u32))) as *mut wlan_dp_flow);
                if (!(!((*(ring)).flow_list).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate flow list for ring %d\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_handler\0".as_ptr()) as *const u8), i);
                    flow_balance_not_eligible = ((1 as i32)) != 0;
                    break '__lbl_free_flow_list;
                }
            }
        }
        dp_fisa_flow_balance_build_flow_map_tbl(dp_ctx, (((((((&raw mut (flow_map_tbl))) as *mut wlan_dp_rx_ring_fm_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_rx_ring_fm_tbl), (((&raw mut (total_flow_pkt_avg))) as *mut u32), (((&raw mut (total_num_flows))) as *mut u32));
        if ((total_num_flows) <= ((((1 as i32)) as u32))) {
            flow_balance_not_eligible = ((1 as i32)) != 0;
            break '__lbl_free_flow_list;
        }
        wlan_dp_fb_cal_per_flow_weightage((((((((&raw mut (flow_map_tbl))) as *mut wlan_dp_rx_ring_fm_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_rx_ring_fm_tbl), total_flow_pkt_avg);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                ring = (((((((&raw mut (flow_map_tbl))) as *mut wlan_dp_rx_ring_fm_tbl)).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
                if ((((*(ring)).num_flows) != 0) && ((((*(ring)).total_avg_pkts) < ({ let __a: u32 = (((*(per_ring_pkt_avg).wrapping_offset((i) as isize))).wrapping_mul((((90 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow thrash detected on ring %d FAP %u RAP %u\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_handler\0".as_ptr()) as *const u8), i, (*(ring)).total_avg_pkts, (*(per_ring_pkt_avg).wrapping_offset((i) as isize)));
                    flow_thrash = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
                if (((((*(ring)).ring_weightage) as i32)) > ((70 as i32))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ring%d is overloaded wtg %u\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_handler\0".as_ptr()) as *const u8), i, (((*(ring)).ring_weightage) as i32));
                    ring_overloaded = ((1 as i32)) != 0;
                }
            }
        }
        if (((((flow_thrash) as i32)) != 0) || ((!(ring_overloaded)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fb is not eligible FT %s RO %s\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_handler\0".as_ptr()) as *const u8), (if (((flow_thrash) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (if (((ring_overloaded) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }));
            flow_balance_not_eligible = ((1 as i32)) != 0;
            break '__lbl_free_flow_list;
        }
        num_rings = ((wlan_dp_fb_get_num_rings_for_flow_balance(total_num_rings, ((total_num_flows) as i32))) as u8);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fb: num_rings %u num_flows %u\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_handler\0".as_ptr()) as *const u8), ((num_rings) as i32), total_num_flows);
        wlan_dp_fb_get_per_ring_targeted_weightage(cpu_load, ((num_cpus) as i32), ((num_rings) as i32), (((&raw mut (targeted_weightages))) as *mut u32));
        wlan_dp_fb_do_flow_balance(dp_ctx, (((((((&raw mut (flow_map_tbl))) as *mut wlan_dp_rx_ring_fm_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_rx_ring_fm_tbl), (((&raw mut (targeted_weightages))) as *mut u32), num_rings, balanced_wtgs);
    } // label: free_flow_list
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_3; }
            ring = (((((((&raw mut (flow_map_tbl))) as *mut wlan_dp_rx_ring_fm_tbl)).wrapping_offset((i) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
            if !((*(ring)).flow_list).is_null() {
                __qdf_mem_free((((*(ring)).flow_list) as *mut core::ffi::c_void));
            }
        }
    }
    if flow_balance_not_eligible {
        return (((1 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_fb_update_num_rx_rings(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut lb_data: *mut wlan_dp_lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
    let mut soc_param: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut num_rx_rings: u8 = (0 as u8);
    status = cdp_txrx_get_psoc_param((*(dp_ctx)).cdp_soc, (((28 as i32)) as u32), (((&raw mut (soc_param))) as *mut cdp_config_param_t));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch rx rings mapping\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_update_num_rx_rings\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((((((1 as u64)) << ((i) as u32))) & ((((soc_param).cdp_reo_rings_mapping) as u64)))) != 0) && ((!(dp_rx_is_ring_latency_sensitive_reo(((i) as u8))))))) && ((!(wlan_dp_check_is_ring_ipa_rx((*(dp_ctx)).cdp_soc, ((i) as u8)))))) {
                { let __old = num_rx_rings; let __nv = (__old).wrapping_add(1); num_rx_rings = __nv; __old };
            }
        }
    }
    (*(lb_data)).num_wlan_used_rx_rings = num_rx_rings;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fb: num_host_used_rx_rings %d\0".as_ptr()) as *const u8), ((b"wlan_dp_fb_update_num_rx_rings\0".as_ptr()) as *const u8), (((*(lb_data)).num_wlan_used_rx_rings) as i32));
}

