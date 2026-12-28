// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_load_balance
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_load_balance.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 50
unsafe extern "C" fn wlan_dp_lb_sort_ring_weightages(mut e1: *const core::ffi::c_void, mut e2: *const core::ffi::c_void) -> i32 {
    let mut w1: *mut wlan_dp_rx_ring_wtg = ((e1) as *mut wlan_dp_rx_ring_wtg);
    let mut w2: *mut wlan_dp_rx_ring_wtg = ((e2) as *mut wlan_dp_rx_ring_wtg);
    if (((*(w1)).weight) > ((*(w2)).weight)) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((*(w1)).weight) < ((*(w2)).weight)) {
            return (1 as i32);
        } else {
            return (0 as i32);
        }
    }
    0 as i32
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lb_set_default_affinity(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut lb_data: *mut wlan_dp_lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
    let mut cpu_mask: *mut cpumask = (((&raw mut (*(lb_data)).curr_cpu_mask)) as *mut cpumask);
    let mut temp_mask: cpumask = core::mem::zeroed::<cpumask>();
    let mut i: i32 = 0 as i32;
    let mut cpu: i32 = 0 as i32;
    let mut grp_id: i32 = 0 as i32;
    if qdf_cpumask_empty(((cpu_mask) as *const cpumask)) {
        return;
    }
    qdf_cpumask_copy((((&raw mut (temp_mask))) as *mut cpumask), ((cpu_mask) as *const cpumask));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if wlan_dp_check_is_ring_ipa_rx((*(dp_ctx)).cdp_soc, ((i) as u8)) {
                continue '__kf_loop_1;
            }
            grp_id = cdp_get_ext_grp_id_from_reo_num((*(dp_ctx)).cdp_soc, ((i) as u8));
            cpu = ((qdf_cpumask_first((((&raw mut (temp_mask))) as *mut cpumask))) as i32);
            hif_check_and_apply_irq_affinity((*(dp_ctx)).hif_handle, ((grp_id) as u8), ((cpu) as u32));
            (*((((&raw mut (*(lb_data)).reo_cpu_map)) as *mut u8)).wrapping_offset((i) as isize)) = ((cpu) as u8);
            qdf_cpumask_clear_cpu(((cpu) as u32), (((&raw mut (temp_mask))) as *mut cpumask));
            if qdf_cpumask_empty((((((&raw mut (temp_mask))) as *mut cpumask)) as *const cpumask)) {
                qdf_cpumask_copy((((&raw mut (temp_mask))) as *mut cpumask), ((cpu_mask) as *const cpumask));
            }
        }
    }
    (*(lb_data)).in_default_affinity = ((1 as i32)) != 0;
}

// source line 118
unsafe extern "C" fn wlan_dp_lb_irq_balance_handler(mut dp_ctx: *mut wlan_dp_psoc_context, mut cpu_load_avg: *mut cpu_load, mut num_cpus: u32, mut weightages: *mut wlan_dp_rx_ring_wtg) {
    let mut lb_data: *mut wlan_dp_lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
    let mut cpu: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut grp_id: i32 = 0 as i32;
    qdf_sort(((weightages) as *mut core::ffi::c_void), (((8 as i32)) as u64), (8u64), Some(wlan_dp_lb_sort_ring_weightages), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    cpu = (0 as i32);
    '__kf_loop_1: while (((*(weightages).wrapping_offset((i) as isize))).weight) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Applying ring%d weight %d on cpu%d\0".as_ptr()) as *const u8), ((b"wlan_dp_lb_irq_balance_handler\0".as_ptr()) as *const u8), ((((*(weightages).wrapping_offset((i) as isize))).ring_id) as i32), ((*(weightages).wrapping_offset((i) as isize))).weight, ((((*(cpu_load_avg).wrapping_offset((cpu) as isize))).cpu_id) as i32));
        grp_id = cdp_get_ext_grp_id_from_reo_num((*(dp_ctx)).cdp_soc, ((*(weightages).wrapping_offset((i) as isize))).ring_id);
        if ((grp_id) < ((0 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get grp id\0".as_ptr()) as *const u8), ((b"wlan_dp_lb_irq_balance_handler\0".as_ptr()) as *const u8));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            if ((i) >= ((8 as i32))) {
                break '__kf_loop_1;
            }
            continue '__kf_loop_1;
        }
        hif_check_and_apply_irq_affinity((*(dp_ctx)).hif_handle, ((grp_id) as u8), ((((*(cpu_load_avg).wrapping_offset((cpu) as isize))).cpu_id) as u32));
        (*((((&raw mut (*(lb_data)).reo_cpu_map)) as *mut u8)).wrapping_offset((((*(weightages).wrapping_offset((i) as isize))).ring_id) as isize)) = ((*(cpu_load_avg).wrapping_offset((cpu) as isize))).cpu_id;
        { let __lp = ((&raw mut ((*(cpu_load_avg).wrapping_offset((cpu) as isize))).allowed_wtg)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((((*(weightages).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))).weight) as i32)); *__lp = __nv; __nv };
        if ((i) >= ((8 as i32))) {
            break '__kf_loop_1;
        }
        if ((((((*(cpu_load_avg).wrapping_offset((cpu) as isize))).allowed_wtg).wrapping_add((5 as i32)))) >= (((((*(weightages).wrapping_offset((i) as isize))).weight) as i32))) {
            continue '__kf_loop_1;
        }
        { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old };
        if ((((cpu) as u32)) >= (num_cpus)) {
            cpu = (0 as i32);
        }
    }
}

// source line 179
unsafe extern "C" fn wlan_dp_lb_sort_cpu_load(mut elem1: *const core::ffi::c_void, mut elem2: *const core::ffi::c_void) -> i32 {
    let mut c1: *mut cpu_load = ((elem1) as *mut cpu_load);
    let mut c2: *mut cpu_load = ((elem2) as *mut cpu_load);
    if (((*(c1)).allowed_wtg) > ((*(c2)).allowed_wtg)) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((*(c1)).allowed_wtg) < ((*(c2)).allowed_wtg)) {
            return (1 as i32);
        } else {
            return (0 as i32);
        }
    }
    0 as i32
}

// source line 202
unsafe extern "C" fn wlan_dp_lb_update_cur_ring_wtgs(mut per_ring_pkt_avg: *mut u32, mut total_avg_pkts: u32, mut cur_ring_wtg: *mut wlan_dp_rx_ring_wtg) {
    let mut ring_wtg: *mut wlan_dp_rx_ring_wtg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_wtg);
    let mut ring: i32 = 0 as i32;
    {
        ring = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ring; let __nv = (__old).wrapping_add(1); ring = __nv; __old }; }
            if !(((ring) < ((8 as i32)))) { break '__kf_loop_1; }
            ring_wtg = ((((cur_ring_wtg).wrapping_offset((ring) as isize))) as *mut wlan_dp_rx_ring_wtg);
            (*(ring_wtg)).ring_id = ((ring) as u8);
            (*(ring_wtg)).weight = { let __a: u32 = (((*(per_ring_pkt_avg).wrapping_offset((ring) as isize))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = total_avg_pkts; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    }
}

// source line 226
#[inline(always)]
unsafe extern "C" fn wlan_dp_lb_check_eligible_for_flow_balance(mut dp_ctx: *mut wlan_dp_psoc_context, mut total_avg_pkts: u32) -> bool {
    if (((((((wlan_dp_fb_enabled(dp_ctx)) as i32)) != 0) && ((((wlan_dp_cfg_is_rx_fisa_enabled((((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg))) as i32)) != 0))) && (((total_avg_pkts) > ((((180000 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 240
#[inline(always)]
unsafe extern "C" fn wlan_dp_gb_get_curr_wlan_wtg(mut lb_data: *mut wlan_dp_lb_data, mut wtgs: *mut wlan_dp_rx_ring_wtg, mut cpu_id: u8) -> u32 {
    let mut curr_weightage: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(lb_data)).reo_cpu_map)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (((cpu_id) as i32))) {
                { let __old = curr_weightage; let __nv = __old.wrapping_add(((*(wtgs).wrapping_offset((i) as isize))).weight); curr_weightage = __nv; __nv };
            }
        }
    }
    return curr_weightage;
}

// source line 256
unsafe extern "C" fn wlan_dp_is_load_balance_needed(mut lb_data: *mut wlan_dp_lb_data, mut wtgs: *mut wlan_dp_rx_ring_wtg, mut cpu_load_avg: *mut cpu_load, mut num_cpus: u32) -> bool {
    let mut load: *mut cpu_load = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_load);
    let mut curr_wtg: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_cpus))) { break '__kf_loop_1; }
            load = ((((cpu_load_avg).wrapping_offset((i) as isize))) as *mut cpu_load);
            curr_wtg = wlan_dp_gb_get_curr_wlan_wtg(lb_data, wtgs, (*(load)).cpu_id);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: CPU%d CWW:%d AWW:%d\0".as_ptr()) as *const u8), ((b"wlan_dp_is_load_balance_needed\0".as_ptr()) as *const u8), (((*(load)).cpu_id) as i32), curr_wtg, (*(load)).allowed_wtg);
            if (((!((curr_wtg) != 0))) && ((!(((*(load)).allowed_wtg) != 0)))) {
                continue '__kf_loop_1;
            }
            if (!((((((((((*(load)).allowed_wtg).wrapping_sub((10 as i32)))) as u32)) <= (curr_wtg))) && ((((((((*(load)).allowed_wtg).wrapping_add((10 as i32)))) as u32)) >= (curr_wtg)))))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 322
unsafe extern "C" fn wlan_dp_lb_handler(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut lb_data: *mut wlan_dp_lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
    let mut weightages: [wlan_dp_rx_ring_wtg; 8] = core::mem::zeroed::<[wlan_dp_rx_ring_wtg; 8]>();
    let mut cpu_load: *mut cpu_irq_load = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_irq_load);
    let mut cpu_load_avgs: [cpu_load; 32] = core::mem::zeroed::<[cpu_load; 32]>();
    let mut cpu_load_avg: *mut cpu_load = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_load);
    let mut per_ring_pkt_avg: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut cpu_mask: *mut cpumask = (((&raw mut (*(lb_data)).curr_cpu_mask)) as *mut cpumask);
    let mut status: u32 = (((1 as i32)) as u32);
    let mut start_time: u64 = 0 as u64;
    let mut num_cpus: u32 = (0 as u32);
    let mut total_cpu_load: u32 = (0 as u32);
    let mut total_wlan_load: u32 = (0 as u32);
    let mut total_avg_pkts: u32 = (0 as u32);
    let mut cpu: i32 = 0 as i32;
    let mut targeted_load_per_cpu: u8 = 0 as u8;
    let mut non_wlan_avg_load: u8 = (0 as u8);
    let mut do_load_balance: bool = ((1 as i32)) != 0;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cpu mask for load balance %*pbl \0".as_ptr()) as *const u8), ((b"wlan_dp_lb_handler\0".as_ptr()) as *const u8), nr_cpu_ids, (((&raw mut (*(cpu_mask)).bits)) as *mut u64));
    if ((qdf_cpumask_weight(cpu_mask)) <= ((((1 as i32)) as u32))) {
        return;
    }
    start_time = qdf_sched_clock();
    qdf_spin_lock((((&raw mut (*(lb_data)).load_balance_lock)) as *mut qdf_spinlock), ((b"wlan_dp_lb_handler\0".as_ptr()) as *const u8));
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if (!((qdf_cpumask_test_cpu(((cpu) as u32), cpu_mask)) != 0)) {
                continue '__kf_loop_1;
            }
            cpu_load = (((((((&raw mut (*(lb_data)).cpu_load)) as *mut cpu_irq_load)).wrapping_offset((cpu) as isize))) as *mut cpu_irq_load);
            cpu_load_avg = (((((((&raw mut (cpu_load_avgs))) as *mut cpu_load)).wrapping_offset((num_cpus) as isize))) as *mut cpu_load);
            (*(cpu_load_avg)).total_cpu_avg_load = (*(cpu_load)).total_cpu_avg_load;
            (*(cpu_load_avg)).wlan_avg_load = (*(cpu_load)).wlan_avg_load;
            (*(cpu_load_avg)).cpu_id = (((*(cpu_load)).cpu_id) as u8);
            { let __old = total_cpu_load; let __nv = __old.wrapping_add((((*(cpu_load_avg)).total_cpu_avg_load) as u32)); total_cpu_load = __nv; __nv };
            { let __old = total_wlan_load; let __nv = __old.wrapping_add((((*(cpu_load_avg)).wlan_avg_load) as u32)); total_wlan_load = __nv; __nv };
            { let __old = num_cpus; let __nv = (__old).wrapping_add(1); num_cpus = __nv; __old };
        }
    }
    targeted_load_per_cpu = (({ let __a: u32 = total_cpu_load; let __b: u32 = num_cpus; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    {
        cpu = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !(((((cpu) as u32)) < (num_cpus))) { break '__kf_loop_2; }
            cpu_load_avg = (((((((&raw mut (cpu_load_avgs))) as *mut cpu_load)).wrapping_offset((cpu) as isize))) as *mut cpu_load);
            if (((((*(cpu_load_avg)).total_cpu_avg_load) as i32)) > ((((*(cpu_load_avg)).wlan_avg_load) as i32))) {
                non_wlan_avg_load = (((((((*(cpu_load_avg)).total_cpu_avg_load) as i32)).wrapping_sub((((*(cpu_load_avg)).wlan_avg_load) as i32)))) as u8);
            }
            if ((((non_wlan_avg_load) as i32)) >= (((targeted_load_per_cpu) as i32))) {
                (*(cpu_load_avg)).allowed_wtg = (0 as i32);
            } else {
                (*(cpu_load_avg)).allowed_wtg = (({ let __a: u32 = ((((((((targeted_load_per_cpu) as i32)).wrapping_sub(((non_wlan_avg_load) as i32)))).wrapping_mul((100 as i32)))) as u32); let __b: u32 = total_wlan_load; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cpu %d TL %d WL %d AW %d\0".as_ptr()) as *const u8), ((b"wlan_dp_lb_handler\0".as_ptr()) as *const u8), (((*(cpu_load_avg)).cpu_id) as i32), (((*(cpu_load_avg)).total_cpu_avg_load) as i32), (((*(cpu_load_avg)).wlan_avg_load) as i32), (*(cpu_load_avg)).allowed_wtg);
        }
    }
    qdf_sort((((((&raw mut (cpu_load_avgs))) as *mut cpu_load)) as *mut core::ffi::c_void), ((num_cpus) as u64), (8u64), Some(wlan_dp_lb_sort_cpu_load), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    cdp_get_per_ring_pkt_avg((*(dp_ctx)).cdp_soc, (((&raw mut (per_ring_pkt_avg))) as *mut u32), (((&raw mut (total_avg_pkts))) as *mut u32));
    if wlan_dp_lb_check_eligible_for_flow_balance(dp_ctx, total_avg_pkts) {
        status = wlan_dp_fb_handler(dp_ctx, (((&raw mut (per_ring_pkt_avg))) as *mut u32), total_avg_pkts, (((((((&raw mut (cpu_load_avgs))) as *mut cpu_load)).wrapping_offset(((0 as i32)) as isize))) as *mut cpu_load), num_cpus, (((((((&raw mut (weightages))) as *mut wlan_dp_rx_ring_wtg)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_rx_ring_wtg));
    }
    if ((status) != ((0 as u32))) {
        wlan_dp_lb_update_cur_ring_wtgs((((&raw mut (per_ring_pkt_avg))) as *mut u32), total_avg_pkts, (((((((&raw mut (weightages))) as *mut wlan_dp_rx_ring_wtg)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_rx_ring_wtg));
        do_load_balance = wlan_dp_is_load_balance_needed(lb_data, (((((((&raw mut (weightages))) as *mut wlan_dp_rx_ring_wtg)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_rx_ring_wtg), (((((((&raw mut (cpu_load_avgs))) as *mut cpu_load)).wrapping_offset(((0 as i32)) as isize))) as *mut cpu_load), num_cpus);
    }
    if (((!(do_load_balance))) || ((!(wlan_dp_cfg_is_rx_fisa_enabled((((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg)))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: load balance is not needed\0".as_ptr()) as *const u8), ((b"wlan_dp_lb_handler\0".as_ptr()) as *const u8));
    } else {
        wlan_dp_lb_irq_balance_handler(dp_ctx, (((((((&raw mut (cpu_load_avgs))) as *mut cpu_load)).wrapping_offset(((0 as i32)) as isize))) as *mut cpu_load), num_cpus, (((((((&raw mut (weightages))) as *mut wlan_dp_rx_ring_wtg)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_rx_ring_wtg));
    }
    qdf_spin_unlock((((&raw mut (*(lb_data)).load_balance_lock)) as *mut qdf_spinlock));
    (*(lb_data)).last_load_balanced_time = qdf_sched_clock();
    (*(lb_data)).in_default_affinity = ((0 as i32)) != 0;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Total time taken for load balance %lluns\0".as_ptr()) as *const u8), ((b"wlan_dp_lb_handler\0".as_ptr()) as *const u8), (((*(lb_data)).last_load_balanced_time).wrapping_sub(start_time)));
}

// source line 435
#[inline(always)]
unsafe extern "C" fn wlan_dp_lb_get_update_cpu_mask(mut lb_data: *mut wlan_dp_lb_data, mut max_num_cpus: i32, mut audio_taken_cpus: *mut cpumask, mut updated_cpu_mask: *mut cpumask, mut banned_cpu_mask: *mut cpumask) {
    let mut num_cpus: i32 = (0 as i32);
    let mut cpu: i32 = 0 as i32;
    qdf_cpumask_clear(updated_cpu_mask);
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if (qdf_cpumask_test_cpu(((cpu) as u32), banned_cpu_mask)) != 0 {
                continue '__kf_loop_1;
            }
            if (qdf_cpumask_test_cpu(((cpu) as u32), audio_taken_cpus)) != 0 {
                continue '__kf_loop_1;
            }
            qdf_cpumask_set_cpu(((cpu) as u32), updated_cpu_mask);
            { let __old = num_cpus; let __nv = (__old).wrapping_add(1); num_cpus = __nv; __old };
            if ((num_cpus) == ((2 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
}

// source line 477
unsafe extern "C" fn wlan_dp_lb_check_for_cpu_mask_change(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut lb_data: *mut wlan_dp_lb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_lb_data);
    let mut audio_taken_cpus: cpumask = core::mem::zeroed::<cpumask>();
    let mut updated_cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    let mut cur_time: u64 = 0 as u64;
    let mut banned_cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    '__lbl_load_balance: {
        cur_time = qdf_sched_clock();
        banned_cpu_mask = { let mut __init: cpumask = core::mem::zeroed();
__init };
        if (!(hif_affinity_mgr_supported((*(dp_ctx)).hif_handle))) {
            return;
        }
        lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
        audio_taken_cpus = qdf_walt_get_cpus_taken();
        if qdf_cpumask_empty((((((&raw mut (audio_taken_cpus))) as *mut cpumask)) as *const cpumask)) {
            if (!(qdf_cpumask_empty((((((&raw mut (*(lb_data)).audio_taken_cpumask)) as *mut cpumask)) as *const cpumask)))) {
                qdf_cpumask_clear((((&raw mut (*(lb_data)).audio_taken_cpumask)) as *mut cpumask));
            }
            if (!(qdf_cpumask_equal((((((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask)) as *const cpumask), (((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask)))) {
                qdf_cpumask_copy((((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask), (((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask));
                break '__lbl_load_balance;
            }
            return;
        }
        if (((!(qdf_cpumask_equal((((((&raw mut (*(lb_data)).audio_taken_cpumask)) as *mut cpumask)) as *const cpumask), (((((&raw mut (audio_taken_cpus))) as *mut cpumask)) as *const cpumask))))) && (((((cur_time).wrapping_sub((*(lb_data)).cpu_mask_change_time))) < ((((5000000000 as i64)) as u64))))) {
            wlan_dp_lb_get_update_cpu_mask(lb_data, (2 as i32), (((&raw mut (audio_taken_cpus))) as *mut cpumask), (((&raw mut (updated_cpu_mask))) as *mut cpumask), (((&raw mut (banned_cpu_mask))) as *mut cpumask));
            if qdf_cpumask_empty((((((&raw mut (updated_cpu_mask))) as *mut cpumask)) as *const cpumask)) {
                qdf_cpumask_copy((((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask), (((((&raw mut (audio_taken_cpus))) as *mut cpumask)) as *const cpumask));
            } else {
                qdf_cpumask_copy((((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask), (((((&raw mut (updated_cpu_mask))) as *mut cpumask)) as *const cpumask));
            }
            __qdf_trace_noop((((69 as i32)) as u32), ((b"Audio taken cpus old:%*pbl new:%*pbl updated_cpumask:%*pbl\0".as_ptr()) as *const u8), nr_cpu_ids, (((&raw mut (*((((&raw mut (*(lb_data)).audio_taken_cpumask)) as *mut cpumask))).bits)) as *mut u64), nr_cpu_ids, (((&raw mut (*((((&raw mut (audio_taken_cpus))) as *mut cpumask))).bits)) as *mut u64), nr_cpu_ids, (((&raw mut (*((((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask))).bits)) as *mut u64));
            qdf_cpumask_copy((((&raw mut (*(lb_data)).audio_taken_cpumask)) as *mut cpumask), (((((&raw mut (audio_taken_cpus))) as *mut cpumask)) as *const cpumask));
            (*(lb_data)).cpu_mask_change_time = cur_time;
            break '__lbl_load_balance;
        }
        return;
    } // label: load_balance
    qdf_cpumask_copy((((&raw mut (*(lb_data)).curr_cpu_mask)) as *mut cpumask), (((((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask)) as *const cpumask));
    wlan_dp_lb_set_default_affinity(dp_ctx);
    wlan_dp_lb_handler(dp_ctx);
}

// source line 563
unsafe extern "C" fn wlan_dp_lb_compute_cpu_load_average(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut kcpustat: kernel_cpustat = core::mem::zeroed::<kernel_cpustat>();
    let mut lb_data: *mut wlan_dp_lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
    let mut cpu_load: *mut cpu_irq_load = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_irq_load);
    let mut hif_ctx: *mut core::ffi::c_void = (((*(dp_ctx)).hif_handle) as *mut core::ffi::c_void);
    let mut wlan_irq_time: [u64; 32] = { let mut __init: [u64; 32] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut wlan_ksoftirqd_time: [u64; 32] = { let mut __init: [u64; 32] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut curr_time_in_ns: u64 = 0 as u64;
    let mut total_irq_time: u64 = 0 as u64;
    let mut total_irq_time_cur: u64 = 0 as u64;
    let mut wlan_irq_time_cur: u64 = 0 as u64;
    let mut wlan_ksoftirqd_time_cur: u64 = 0 as u64;
    let mut total_cpu_load: u64 = 0 as u64;
    let mut wlan_load: u64 = 0 as u64;
    let mut cpu: i32 = 0 as i32;
    hif_get_wlan_rx_time_stats(((hif_ctx) as *mut hif_opaque_softc), (((&raw mut (wlan_irq_time))) as *mut u64), (((&raw mut (wlan_ksoftirqd_time))) as *mut u64));
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            cpu_load = (((((((&raw mut (*(lb_data)).cpu_load)) as *mut cpu_irq_load)).wrapping_offset((cpu) as isize))) as *mut cpu_irq_load);
            kcpustat_cpu_fetch((((&raw mut (kcpustat))) as *mut kernel_cpustat), cpu);
            curr_time_in_ns = qdf_sched_clock();
            total_irq_time = (*((((&raw mut (kcpustat).cpustat)) as *mut u64)).wrapping_offset(((3 as i32)) as isize));
            { let __old = total_irq_time; let __nv = __old.wrapping_add((*((((&raw mut (kcpustat).cpustat)) as *mut u64)).wrapping_offset(((4 as i32)) as isize))); total_irq_time = __nv; __nv };
            if (((((!(((*(cpu_load)).irq_time_prev) != 0))) || ((((*(cpu_load)).irq_time_prev) > (total_irq_time))))) || ((((*(cpu_load)).wlan_irq_time_prev) > ((*((((&raw mut (wlan_irq_time))) as *mut u64)).wrapping_offset((cpu) as isize)))))) {
                (*(cpu_load)).irq_time_prev = total_irq_time;
                (*(cpu_load)).wlan_irq_time_prev = (*((((&raw mut (wlan_irq_time))) as *mut u64)).wrapping_offset((cpu) as isize));
                (*(cpu_load)).wlan_ksoftirqd_time_prev = (*((((&raw mut (wlan_ksoftirqd_time))) as *mut u64)).wrapping_offset((cpu) as isize));
                (*(cpu_load)).last_avg_calc_time = curr_time_in_ns;
                (*(cpu_load)).cpu_id = ((cpu) as u32);
                continue '__kf_loop_1;
            }
            total_irq_time_cur = ((total_irq_time).wrapping_sub((*(cpu_load)).irq_time_prev));
            wlan_irq_time_cur = (((*((((&raw mut (wlan_irq_time))) as *mut u64)).wrapping_offset((cpu) as isize))).wrapping_sub((*(cpu_load)).wlan_irq_time_prev));
            wlan_ksoftirqd_time_cur = (((*((((&raw mut (wlan_ksoftirqd_time))) as *mut u64)).wrapping_offset((cpu) as isize))).wrapping_sub((*(cpu_load)).wlan_ksoftirqd_time_prev));
            if ((wlan_irq_time_cur) > (total_irq_time_cur)) {
                __qdf_trace_noop((((69 as i32)) as u32), ((b"cpu_irq_time %llu wlan_irq_time %llu cpu %d\0".as_ptr()) as *const u8), total_irq_time_cur, wlan_irq_time_cur, cpu);
                continue '__kf_loop_1;
            }
            total_cpu_load = { let __a: u64 = ((((total_irq_time_cur).wrapping_add(wlan_ksoftirqd_time_cur))).wrapping_mul((((100 as i32)) as u64))); let __b: u64 = ((curr_time_in_ns).wrapping_sub((*(cpu_load)).last_avg_calc_time)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            wlan_load = { let __a: u64 = ((((wlan_irq_time_cur).wrapping_add(wlan_ksoftirqd_time_cur))).wrapping_mul((((100 as i32)) as u64))); let __b: u64 = ((curr_time_in_ns).wrapping_sub((*(cpu_load)).last_avg_calc_time)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if (!(((*(cpu_load)).total_cpu_avg_load) != 0)) {
                (*(cpu_load)).total_cpu_avg_load = ((total_cpu_load) as u8);
            } else {
                (*(cpu_load)).total_cpu_avg_load = (((((({ let __a: i32 = (((((*(cpu_load)).total_cpu_avg_load) as i32)).wrapping_mul((25 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_add({ let __a: u64 = ((total_cpu_load).wrapping_mul((((75 as i32)) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u8);
            }
            if (!(((*(cpu_load)).wlan_avg_load) != 0)) {
                (*(cpu_load)).wlan_avg_load = ((wlan_load) as u8);
            } else {
                (*(cpu_load)).wlan_avg_load = (((((({ let __a: i32 = (((((*(cpu_load)).wlan_avg_load) as i32)).wrapping_mul((25 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_add({ let __a: u64 = ((wlan_load).wrapping_mul((((75 as i32)) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u8);
            }
            (*(cpu_load)).irq_time_prev = total_irq_time;
            (*(cpu_load)).wlan_irq_time_prev = (*((((&raw mut (wlan_irq_time))) as *mut u64)).wrapping_offset((cpu) as isize));
            (*(cpu_load)).wlan_ksoftirqd_time_prev = (*((((&raw mut (wlan_ksoftirqd_time))) as *mut u64)).wrapping_offset((cpu) as isize));
            (*(cpu_load)).last_avg_calc_time = curr_time_in_ns;
        }
    }
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lb_compute_stats_average(mut dp_ctx: *mut wlan_dp_psoc_context, mut tput_level: u32) {
    let mut lb_data: *mut wlan_dp_lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
    let mut curr_time_in_ns: u64 = qdf_sched_clock();
    let mut time_delta_ns: u64 = 0 as u64;
    static mut tput_level_high_count: u32 = 0 as u32;
    static mut tput_level_low_count: u32 = 0 as u32;
    if (!(((*(dp_ctx)).dp_cfg).is_load_balance_enabled)) {
        return;
    }
    if ((tput_level) >= ((((4 as i32)) as u32))) {
        { let __old = tput_level_high_count; let __nv = (__old).wrapping_add(1); tput_level_high_count = __nv; __old };
        tput_level_low_count = (0 as u32);
    } else {
        { let __old = tput_level_low_count; let __nv = (__old).wrapping_add(1); tput_level_low_count = __nv; __old };
        tput_level_high_count = (0 as u32);
    }
    if ((((tput_level_low_count) > ((((5 as i32)) as u32)))) && ((!((*(lb_data)).in_default_affinity)))) {
        wlan_dp_lb_set_default_affinity(dp_ctx);
    }
    wlan_dp_lb_check_for_cpu_mask_change(dp_ctx);
    if (!(((*(lb_data)).last_stats_avg_comp_time) != 0)) {
        (*(lb_data)).last_stats_avg_comp_time = curr_time_in_ns;
        (*(lb_data)).last_load_balanced_time = curr_time_in_ns;
        return;
    }
    time_delta_ns = ((curr_time_in_ns).wrapping_sub((*(lb_data)).last_stats_avg_comp_time));
    if ((time_delta_ns) >= ((((1000000000 as i32)) as u64))) {
        wlan_dp_lb_compute_cpu_load_average(dp_ctx);
        cdp_calculate_per_ring_pkt_avg((*(dp_ctx)).cdp_soc);
        dp_fisa_calc_flow_stats_avg(dp_ctx);
        (*(lb_data)).last_stats_avg_comp_time = curr_time_in_ns;
    }
    time_delta_ns = ((curr_time_in_ns).wrapping_sub((*(lb_data)).last_load_balanced_time));
    if ((((time_delta_ns) >= ((((5000000000 as i64)) as u64)))) && (((tput_level_high_count) > ((((5 as i32)) as u32))))) {
        wlan_dp_lb_handler(dp_ctx);
    }
}

// source line 702
unsafe extern "C" fn wlan_dp_lb_update_cpu_mask(mut context: *mut core::ffi::c_void, mut cpu: u32, mut cpu_up: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut lb_data: *mut wlan_dp_lb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_lb_data);
    let mut preferred_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    let mut cur_cpu_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    let mut updated_cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    let mut banned_cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    '__lbl_load_balance: {
        dp_ctx = ((context) as *mut wlan_dp_psoc_context);
        lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
        preferred_mask = (((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask);
        cur_cpu_mask = (((&raw mut (*(lb_data)).curr_cpu_mask)) as *mut cpumask);
        banned_cpu_mask = { let mut __init: cpumask = core::mem::zeroed();
__init };
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cpu %u cpu_up %d LB_CPU_masks [cur:%*pbl preferred:%*pbl] preferred_mask_change_by_cpuhp %d\0".as_ptr()) as *const u8), ((b"wlan_dp_lb_update_cpu_mask\0".as_ptr()) as *const u8), cpu, ((cpu_up) as i32), nr_cpu_ids, (((&raw mut (*(cur_cpu_mask)).bits)) as *mut u64), nr_cpu_ids, (((&raw mut (*(preferred_mask)).bits)) as *mut u64), (((*(lb_data)).preferred_mask_change_by_cpuhp) as i32));
        if cpu_up {
            if (!((qdf_cpumask_test_cpu(cpu, preferred_mask)) != 0)) {
                if (((qdf_cpumask_test_cpu(cpu, (((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask))) != 0) && (((((*(lb_data)).preferred_mask_change_by_cpuhp) as i32)) != 0)) {
                    qdf_cpumask_copy(preferred_mask, (((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask));
                    qdf_cpumask_clear(cur_cpu_mask);
                    qdf_cpumask_set_cpu(cpu, cur_cpu_mask);
                    (*(lb_data)).preferred_mask_change_by_cpuhp = ((0 as i32)) != 0;
                    break '__lbl_load_balance;
                }
                return;
            }
            qdf_cpumask_set_cpu(cpu, cur_cpu_mask);
        } else {
            qdf_cpumask_clear_cpu(cpu, cur_cpu_mask);
            if qdf_cpumask_empty(((cur_cpu_mask) as *const cpumask)) {
                qdf_cpumask_set_cpu(cpu, (((&raw mut (banned_cpu_mask))) as *mut cpumask));
                wlan_dp_lb_get_update_cpu_mask(lb_data, (2 as i32), (((&raw mut (*(lb_data)).audio_taken_cpumask)) as *mut cpumask), (((&raw mut (updated_cpu_mask))) as *mut cpumask), (((&raw mut (banned_cpu_mask))) as *mut cpumask));
                if (((qdf_cpumask_intersects(preferred_mask, (((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask))) != 0) && ((!((qdf_cpumask_intersects((((&raw mut (updated_cpu_mask))) as *mut cpumask), (((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask))) != 0)))) {
                    (*(lb_data)).preferred_mask_change_by_cpuhp = ((1 as i32)) != 0;
                }
                qdf_cpumask_copy(preferred_mask, (((((&raw mut (updated_cpu_mask))) as *mut cpumask)) as *const cpumask));
                qdf_cpumask_copy(cur_cpu_mask, ((preferred_mask) as *const cpumask));
            }
        }
    } // label: load_balance
    wlan_dp_lb_set_default_affinity(dp_ctx);
    wlan_dp_lb_handler(dp_ctx);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Updated LB_CPU_masks [cur:%*pbl preferred:%*pbl] preferred_mask_change_by_cpuhp %d\0".as_ptr()) as *const u8), ((b"wlan_dp_lb_update_cpu_mask\0".as_ptr()) as *const u8), nr_cpu_ids, (((&raw mut (*(cur_cpu_mask)).bits)) as *mut u64), nr_cpu_ids, (((&raw mut (*(preferred_mask)).bits)) as *mut u64), (((*(lb_data)).preferred_mask_change_by_cpuhp) as i32));
}

// source line 780
unsafe extern "C" fn wlan_dp_lb_cpu_hotplug_notify(mut context: *mut core::ffi::c_void, mut cpu: u32, mut cpu_up: bool) {
    let mut op_sync: *mut qdf_op_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_op_sync);
    if (__qdf_op_protect((((&raw mut (op_sync))) as *mut *mut qdf_op_sync), ((b"wlan_dp_lb_cpu_hotplug_notify\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wlan_dp_lb_update_cpu_mask(context, cpu, cpu_up);
    __qdf_op_unprotect(op_sync, ((b"wlan_dp_lb_cpu_hotplug_notify\0".as_ptr()) as *const u8));
}

// source line 791
unsafe extern "C" fn wlan_dp_lb_cpu_online_cb(mut context: *mut core::ffi::c_void, mut cpu: u32) {
    wlan_dp_lb_cpu_hotplug_notify(context, cpu, ((1 as i32)) != 0);
}

// source line 796
unsafe extern "C" fn wlan_dp_lb_cpu_before_offline_cb(mut context: *mut core::ffi::c_void, mut cpu: u32) {
    wlan_dp_lb_cpu_hotplug_notify(context, cpu, ((0 as i32)) != 0);
}

// source line 807
unsafe extern "C" fn wlan_dp_lb_cpuhp_register(mut dp_ctx: *mut wlan_dp_psoc_context) {
    qdf_cpuhp_register((((&raw mut (*(dp_ctx)).cpuhp_event_handle)) as *mut *mut qdf_cpuhp_handler), ((dp_ctx) as *mut core::ffi::c_void), Some(wlan_dp_lb_cpu_online_cb), Some(wlan_dp_lb_cpu_before_offline_cb));
}

// source line 820
unsafe extern "C" fn wlan_dp_lb_cpuhp_unregister(mut dp_ctx: *mut wlan_dp_psoc_context) {
    qdf_cpuhp_unregister((((&raw mut (*(dp_ctx)).cpuhp_event_handle)) as *mut *mut qdf_cpuhp_handler));
}

// source line 831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_load_balancer_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut lb_data: *mut wlan_dp_lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
    if (!(((*(dp_ctx)).dp_cfg).is_load_balance_enabled)) {
        return;
    }
    wlan_dp_lb_cpuhp_unregister(dp_ctx);
    qdf_spinlock_destroy((((&raw mut (*(lb_data)).load_balance_lock)) as *mut qdf_spinlock));
}

// source line 873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_load_balancer_init(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut lb_data: *mut wlan_dp_lb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_lb_data);
    let mut cpus: u32 = 0 as u32;
    let mut package_id: i32 = 0 as i32;
    let mut num_cpus: i32 = 0 as i32;
    let mut cpumask: u32 = 0 as u32;
    '__lbl_update_cpumask: {
        dp_ctx = dp_psoc_get_priv(psoc);
        num_cpus = (0 as i32);
        cpumask = (0 as u32);
        if ((*(dp_ctx)).dp_cfg).is_load_balance_enabled {
            hif_set_load_balance_enabled_flag((*(dp_ctx)).hif_handle);
        } else {
            return;
        }
        lb_data = (((&raw mut (*(dp_ctx)).lb_data)) as *mut wlan_dp_lb_data);
        qdf_spinlock_create((((&raw mut (*(lb_data)).load_balance_lock)) as *mut qdf_spinlock), ((b"wlan_dp_load_balancer_init\0".as_ptr()) as *const u8), (888 as i32));
        pld_get_cpumask_for_wlan_rx_interrupts((*((*(dp_ctx)).qdf_dev)).dev, (((&raw mut (cpumask))) as *mut u32));
        if (cpumask) != 0 {
            {
                cpus = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
                    if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
                    if ((((((1 as u64)) << ((cpus) as u32))) & (((cpumask) as u64)))) != 0 {
                        qdf_cpumask_set_cpu(cpus, (((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask));
                    }
                }
            }
        }
        if (!(qdf_cpumask_empty((((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask)))) {
            break '__lbl_update_cpumask;
        }
        {
            cpus = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
                if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_2; }
                package_id = qdf_topology_physical_package_id(cpus);
                if ((package_id) == ((0 as i32))) {
                    qdf_cpumask_set_cpu(cpus, (((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask));
                    { let __old = num_cpus; let __nv = (__old).wrapping_add(1); num_cpus = __nv; __old };
                    if ((num_cpus) >= ((2 as i32))) {
                        break '__kf_loop_2;
                    }
                }
            }
        }
    } // label: update_cpumask
    qdf_cpumask_copy((((&raw mut (*(lb_data)).preferred_cpu_mask)) as *mut cpumask), (((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask));
    qdf_cpumask_copy((((&raw mut (*(lb_data)).curr_cpu_mask)) as *mut cpumask), (((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask)) as *const cpumask));
    wlan_dp_lb_cpuhp_register(dp_ctx);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: default cpus for load balance: %*pbl\0".as_ptr()) as *const u8), ((b"wlan_dp_load_balancer_init\0".as_ptr()) as *const u8), nr_cpu_ids, (((&raw mut (*((((&raw mut (*(lb_data)).def_cpumask)) as *mut cpumask))).bits)) as *mut u64));
}

