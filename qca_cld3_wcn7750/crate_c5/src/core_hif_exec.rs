// ===========================================================================
// LAYER 1: Module Core Logic — hif_exec
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_exec.c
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
    #[unsafe(no_mangle)]
    pub static mut napi_sched_ops: hif_execution_ops = unsafe { { let mut __init: hif_execution_ops = core::mem::zeroed();
__init.schedule = Some(hif_exec_napi_schedule);
__init.kill = Some(hif_exec_napi_kill);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tasklet_sched_ops: hif_execution_ops = unsafe { { let mut __init: hif_execution_ops = core::mem::zeroed();
__init.schedule = Some(hif_exec_tasklet_schedule);
__init.kill = Some(hif_exec_tasklet_kill);
__init } };
}
pub use __globals::napi_sched_ops;
pub use __globals::tasklet_sched_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_clear_napi_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_clear_napi_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_print_napi_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_print_napi_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_int_ctx_irq_num: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_int_ctx_irq_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_configure_ext_group_interrupts: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_configure_ext_group_interrupts ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_deconfigure_ext_group_interrupts: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_deconfigure_ext_group_interrupts ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_register_ext_group: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_register_ext_group ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_deregister_exec_group: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_deregister_exec_group ; .previous");

// source line 263
unsafe extern "C" fn hif_print_napi_latency_stats(mut hif_state: *mut HIF_CE_state) {
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_clear_napi_stats(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut i: u64 = 0 as u64;
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(hif_state)).hif_num_extgroup) as u64)))) { break '__kf_loop_1; }
            hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize));
            if (!(!(hif_ext_group).is_null())) {
                return;
            }
            qdf_mem_set((((((&raw mut (*(hif_ext_group)).sched_latency_stats)) as *mut u64)) as *mut core::ffi::c_void), (((64u64)) as u32), (0 as u32));
        }
    }
}

// source line 303
unsafe extern "C" fn hif_get_poll_times_hist_str(mut stats: *mut qca_napi_stat, mut buf: *mut u8, mut buf_len: u8) {
    let mut i: i32 = 0 as i32;
    let mut str_index: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            { let __old = str_index; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((str_index) as isize), ((((((buf_len) as i32)).wrapping_sub(str_index))) as u64), ((b"%u|\0".as_ptr()) as *const u8), (*((((&raw mut (*(stats)).poll_time_buckets)) as *mut u32)).wrapping_offset((i) as isize)))); str_index = __nv; __nv };
        }
    }
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_print_napi_stats(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut napi_stats: *mut qca_napi_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_stat);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut hist_str: [u8; 45] = { let mut __init: [u8; 45] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"NAPI[#]CPU[#] |scheds |polls  |comps  |dones  |t-lim  |max(us)|hist(500us buckets)\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(hif_state)).hif_num_extgroup))) && (!((*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize))).is_null()))) { break '__kf_loop_1; }
            hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (num_possible_cpus()))) { break '__kf_loop_2; }
                    napi_stats = (((((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((j) as isize))) as *mut qca_napi_stat);
                    if (!(((*(napi_stats)).napi_schedules) != 0)) {
                        continue '__kf_loop_2;
                    }
                    hif_get_poll_times_hist_str(napi_stats, (((&raw mut (hist_str))) as *mut u8), (((45u64)) as u8));
                    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"NAPI[%d]CPU[%d]: %7u %7u %7u %7u %7u %7llu %s\0".as_ptr()) as *const u8), i, j, (*(napi_stats)).napi_schedules, (*(napi_stats)).napi_polls, (*(napi_stats)).napi_completes, (*(napi_stats)).napi_workdone, (*(napi_stats)).time_limit_reached, qdf_do_div((*(napi_stats)).napi_max_poll_time, (((1000 as i32)) as u32)), (((&raw mut (hist_str))) as *mut u8));
                }
            }
        }
    }
    hif_print_napi_latency_stats(hif_state);
}

// source line 415
#[inline(always)]
unsafe extern "C" fn hif_exec_update_service_start_time(mut hif_ext_group: *mut hif_exec_context) {
    (*(hif_ext_group)).poll_start_time = qdf_time_sched_clock();
}

// source line 446
unsafe extern "C" fn hif_exec_fill_poll_time_histogram(mut hif_ext_group: *mut hif_exec_context) {
    let mut napi_stat: *mut qca_napi_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_stat);
    let mut poll_time_ns: u64 = 0 as u64;
    let mut poll_time_us: u32 = 0 as u32;
    let mut bucket_size_us: u32 = (((500 as i32)) as u32);
    let mut bucket: u32 = 0 as u32;
    let mut cpu_id: u32 = ((qdf_get_cpu()) as u32);
    poll_time_ns = ((qdf_time_sched_clock()).wrapping_sub((*(hif_ext_group)).poll_start_time));
    poll_time_us = ((qdf_do_div(poll_time_ns, (((1000 as i32)) as u32))) as u32);
    napi_stat = (((((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))) as *mut qca_napi_stat);
    if ((poll_time_ns) > (((*((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))).napi_max_poll_time)) {
        ((*((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))).napi_max_poll_time = poll_time_ns;
    }
    bucket = { let __a: u32 = poll_time_us; let __b: u32 = bucket_size_us; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((bucket) >= ((((4 as i32)) as u32))) {
        bucket = (((3 as i32)) as u32);
    }
    { let __lp = ((((((&raw mut (*(napi_stat)).poll_time_buckets)) as *mut u32)).wrapping_offset((bucket) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
}

// source line 474
unsafe extern "C" fn hif_exec_poll_should_yield(mut hif_ext_group: *mut hif_exec_context) -> bool {
    let mut time_limit_reached: bool = ((0 as i32)) != 0;
    let mut poll_time_ns: u64 = 0 as u64;
    let mut cpu_id: i32 = qdf_get_cpu();
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    let mut cfg: *mut hif_config_info = (((&raw mut (*(scn)).hif_config)) as *mut hif_config_info);
    poll_time_ns = ((qdf_time_sched_clock()).wrapping_sub((*(hif_ext_group)).poll_start_time));
    time_limit_reached = ((if ((poll_time_ns) > ((*(cfg)).rx_softirq_max_yield_duration_ns)) { (1 as i32) } else { (0 as i32) })) != 0;
    if time_limit_reached {
        { let __lp = ((&raw mut ((*((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu_id) as isize))).time_limit_reached)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(hif_ext_group)).force_break = ((1 as i32)) != 0;
    }
    return time_limit_reached;
}

// source line 494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_should_yield(mut hif_ctx: *mut hif_opaque_softc, mut grp_id: u32) -> bool {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut ret_val: bool = ((0 as i32)) != 0;
    if (((!(((grp_id) < ((*(hif_state)).hif_num_extgroup))))) || ((!(((grp_id) < ((((18 as i32)) as u32))))))) {
        return ((0 as i32)) != 0;
    }
    hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((grp_id) as isize));
    if (((*(hif_ext_group)).r#type) == ((0 as u32))) {
        ret_val = hif_exec_poll_should_yield(hif_ext_group);
    }
    return ret_val;
}

// source line 519
unsafe extern "C" fn hif_exec_tasklet_schedule(mut ctx: *mut hif_exec_context) {
    let mut t_ctx: *mut hif_tasklet_exec_context = hif_exec_get_tasklet(ctx);
    tasklet_schedule((((&raw mut (*(t_ctx)).tasklet)) as *mut tasklet_struct));
}

// source line 532
unsafe extern "C" fn hif_exec_tasklet_fn(mut data: u64) {
    let mut hif_ext_group: *mut hif_exec_context = ((data) as *mut hif_exec_context);
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    let mut work_done: u32 = 0 as u32;
    let mut cpu: i32 = (((*(((get_current()) as *mut thread_info))).cpu) as i32);
    work_done = (((*(hif_ext_group)).handler).unwrap_unchecked())((*(hif_ext_group)).context, (((65535 as i32)) as u32), cpu);
    if (((*(hif_ext_group)).work_complete).unwrap_unchecked())(hif_ext_group, ((work_done) as i32)) {
        qdf_atomic_dec((((&raw mut (*(scn)).active_grp_tasklet_cnt)) as *mut atomic_t));
        (((*(hif_ext_group)).irq_enable).unwrap_unchecked())(hif_ext_group);
    } else {
        hif_exec_tasklet_schedule(hif_ext_group);
    }
}

// source line 592
#[inline(always)]
unsafe extern "C" fn hif_latency_profile_measure(mut hif_ext_group: *mut hif_exec_context) {
}

// source line 610
#[inline(always)]
unsafe extern "C" fn hif_latency_profile_start(mut hif_ext_group: *mut hif_exec_context) {
}

// source line 618
#[inline(always)]
unsafe extern "C" fn hif_is_force_napi_complete_required(mut hif_ext_group: *mut hif_exec_context) -> i32 {
    return qdf_atomic_inc_not_zero((((&raw mut (*(hif_ext_group)).force_napi_complete)) as *mut atomic_t));
}

// source line 638
unsafe extern "C" fn hif_irq_disabled_time_limit_reached(mut hif_ext_group: *mut hif_exec_context) -> bool {
    let mut irq_disabled_duration_ns: u64 = 0 as u64;
    if (((*(hif_ext_group)).r#type) != ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    irq_disabled_duration_ns = ((qdf_time_sched_clock()).wrapping_sub((*(hif_ext_group)).irq_disabled_start_time));
    if ((irq_disabled_duration_ns) >= ((((100000000 as i32)) as u64))) {
        hif_record_event((*(hif_ext_group)).hif, (((*(hif_ext_group)).grp_id) as u8), (0 as u8), (0 as u32), (0 as u32), (((8 as i32)) as u32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 664
#[inline(always)]
unsafe extern "C" fn hif_exec_update_soft_irq_time(mut hif_ext_group: *mut hif_exec_context) {
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    let mut cpu: i32 = 0 as i32;
    let mut time: u64 = 0 as u64;
    if (!((*(scn)).is_load_balance_enabled)) {
        return;
    }
    cpu = qdf_get_cpu();
    time = ((qdf_time_sched_clock()).wrapping_sub((*(hif_ext_group)).poll_start_time));
    if ((get_current()) != (this_cpu_ksoftirqd())) {
        { let __lp = ((((((&raw mut (*(hif_ext_group)).total_irq_time)) as *mut u64)).wrapping_offset((cpu) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(time); *__lp = __nv; __nv };
    } else {
        { let __lp = ((((((&raw mut (*(hif_ext_group)).ksoftirqd_time)) as *mut u64)).wrapping_offset((cpu) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(time); *__lp = __nv; __nv };
    }
}

// source line 689
#[inline(always)]
unsafe extern "C" fn hif_update_irq_handler_start_time(mut hif_ext_group: *mut hif_exec_context) {
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    if (*(scn)).is_load_balance_enabled {
        (*(hif_ext_group)).irq_start_time = qdf_time_sched_clock();
    }
}

// source line 704
#[inline(always)]
unsafe extern "C" fn hif_update_irq_handle_time(mut hif_ext_group: *mut hif_exec_context) {
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    let mut cur_time: u64 = 0 as u64;
    let mut cpu: i32 = 0 as i32;
    if (!((*(scn)).is_load_balance_enabled)) {
        return;
    }
    cur_time = qdf_time_sched_clock();
    cpu = qdf_get_cpu();
    { let __lp = ((((((&raw mut (*(hif_ext_group)).total_irq_time)) as *mut u64)).wrapping_offset((cpu) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((cur_time).wrapping_sub((*(hif_ext_group)).irq_start_time))); *__lp = __nv; __nv };
}

// source line 728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_wlan_rx_time_stats(mut hif_ctx: *mut hif_opaque_softc, mut wlan_irq_time: *mut u64, mut wlan_ksoftirqd_time: *mut u64) {
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut i: i32 = 0 as i32;
    let mut grp: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_possible_cpus()))) { break '__kf_loop_1; }
            {
                grp = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = grp; let __nv = (__old).wrapping_add(1); grp = __nv; __old }; }
                    if !(((((grp) as u32)) < ((*(hif_state)).hif_num_extgroup))) { break '__kf_loop_2; }
                    hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((grp) as isize));
                    if !(hif_ext_group).is_null() {
                        { let __lp = (((wlan_irq_time).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(hif_ext_group)).total_irq_time)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = (((wlan_ksoftirqd_time).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(hif_ext_group)).ksoftirqd_time)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_check_and_apply_irq_affinity(mut hif_ctx: *mut hif_opaque_softc, mut grp_id: u8, mut cpu_id: u32) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    qdf_cpumask_clear((((&raw mut (cpu_mask))) as *mut cpumask));
    qdf_cpumask_set_cpu(cpu_id, (((&raw mut (cpu_mask))) as *mut cpumask));
    if ((((grp_id) as u32)) >= ((*(hif_state)).hif_num_extgroup)) {
        __qdf_trace_noop((((61 as i32)) as u32), ((b"Invalid group id received %d\0".as_ptr()) as *const u8), ((grp_id) as i32));
        return;
    }
    hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((grp_id) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_1; }
            if qdf_cpumask_equal((((((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask)) as *const cpumask), (((((&raw mut (cpu_mask))) as *mut cpumask)) as *const cpumask)) {
                __qdf_trace_noop((((61 as i32)) as u32), ((b"Skip affining same cpu for grp_id %d cpu_mask %*pbl\0".as_ptr()) as *const u8), (*(hif_ext_group)).grp_id, nr_cpu_ids, (((&raw mut (*((((&raw mut (cpu_mask))) as *mut cpumask))).bits)) as *mut u64));
                continue '__kf_loop_1;
            }
            status = hif_irq_set_affinity_hint((((*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize))) as i32), (((&raw mut (cpu_mask))) as *mut cpumask));
            if (((0 as u32)) == (status)) {
                qdf_cpumask_copy((((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask), (((((&raw mut (cpu_mask))) as *mut cpumask)) as *const cpumask));
                qdf_atomic_set((((&raw mut (*(hif_ext_group)).force_napi_complete)) as *mut atomic_t), ((1 as i32)).wrapping_neg());
                __qdf_trace_noop((((61 as i32)) as u32), ((b"Affined IRQ %d to cpu_mask %*pbl\0".as_ptr()) as *const u8), (*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize)), nr_cpu_ids, (((&raw mut (*((((((((&raw mut (*(hif_ext_group)).new_cpu_mask)) as *mut cpumask)).wrapping_offset((i) as isize))) as *mut cpumask))).bits)) as *mut u64));
            } else {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set affinity failed for IRQ %d\0".as_ptr()) as *const u8), ((b"hif_check_and_apply_irq_affinity\0".as_ptr()) as *const u8), (*((((&raw mut (*(hif_ext_group)).os_irq)) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 827
unsafe extern "C" fn hif_exec_poll(mut napi: *mut napi_struct, mut budget: i32) -> i32 {
    let mut napi_exec_ctx: *mut hif_napi_exec_context = { {
}
(((((((napi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((3472 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_napi_exec_context) };
    let mut hif_ext_group: *mut hif_exec_context = (((&raw mut (*(napi_exec_ctx)).exec_ctx)) as *mut hif_exec_context);
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    let mut work_done: i32 = 0 as i32;
    let mut normalized_budget: i32 = (0 as i32);
    let mut actual_dones: i32 = 0 as i32;
    let mut shift: i32 = (((*(hif_ext_group)).scale_bin_shift) as i32);
    let mut cpu: i32 = (((*(((get_current()) as *mut thread_info))).cpu) as i32);
    let mut force_complete: bool = ((0 as i32)) != 0;
    hif_exec_update_service_start_time(hif_ext_group);
    hif_record_event((*(hif_ext_group)).hif, (((*(hif_ext_group)).grp_id) as u8), (0 as u8), (0 as u32), (0 as u32), (((3 as i32)) as u32));
    (*(hif_ext_group)).force_break = ((0 as i32)) != 0;
    if (budget) != 0 {
        normalized_budget = ((((budget) << ((shift) as u32))).wrapping_sub((1 as i32)));
    }
    hif_latency_profile_measure(hif_ext_group);
    work_done = (((((*(hif_ext_group)).handler).unwrap_unchecked())((*(hif_ext_group)).context, ((normalized_budget) as u32), cpu)) as i32);
    actual_dones = work_done;
    if (hif_is_force_napi_complete_required(hif_ext_group)) != 0 {
        force_complete = ((1 as i32)) != 0;
        if ((work_done) >= (normalized_budget)) {
            work_done = ((normalized_budget).wrapping_sub((1 as i32)));
        }
    }
    if ((((core::hint::unlikely(force_complete)) || ((((!((*(hif_ext_group)).force_break))) && (((work_done) < (normalized_budget))))))) || ((((((pld_is_one_msi((*((*(scn)).qdf_dev)).dev)) as i32)) != 0) && ((((hif_irq_disabled_time_limit_reached(hif_ext_group)) as i32)) != 0)))) {
        hif_record_event((*(hif_ext_group)).hif, (((*(hif_ext_group)).grp_id) as u8), (0 as u8), (0 as u32), (0 as u32), (((6 as i32)) as u32));
        napi_complete(napi);
        qdf_atomic_dec((((&raw mut (*(scn)).active_grp_tasklet_cnt)) as *mut atomic_t));
        (((*(hif_ext_group)).irq_enable).unwrap_unchecked())(hif_ext_group);
        { let __lp = ((&raw mut ((*((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_completes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        hif_record_event((*(hif_ext_group)).hif, (((*(hif_ext_group)).grp_id) as u8), (0 as u8), (0 as u32), (0 as u32), (((7 as i32)) as u32));
        work_done = normalized_budget;
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_polls)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut ((*((((&raw mut (*(hif_ext_group)).stats)) as *mut qca_napi_stat)).wrapping_offset((cpu) as isize))).napi_workdone)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((actual_dones) as u32)); *__lp = __nv; __nv };
    if (work_done) != 0 {
        work_done = ((((work_done).wrapping_add((1 as i32)))) >> ((shift) as u32));
    }
    hif_exec_fill_poll_time_histogram(hif_ext_group);
    hif_exec_update_soft_irq_time(hif_ext_group);
    return work_done;
}

// source line 897
unsafe extern "C" fn hif_exec_napi_schedule(mut ctx: *mut hif_exec_context) {
    let mut n_ctx: *mut hif_napi_exec_context = hif_exec_get_napi(ctx);
    { let __lp = ((&raw mut ((*((((&raw mut (*(ctx)).stats)) as *mut qca_napi_stat)).wrapping_offset(((*(((get_current()) as *mut thread_info))).cpu) as isize))).napi_schedules)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    napi_schedule((((&raw mut (*(n_ctx)).napi)) as *mut napi_struct));
}

// source line 913
#[inline(always)]
unsafe extern "C" fn qdf_napi_get_dummy_nd_ptr(mut ctx: *mut hif_napi_exec_context) -> *mut net_device {
    return (*(ctx)).netdev;
}

// source line 919
#[inline(always)]
unsafe extern "C" fn qdf_napi_set_dummy_nd_ptr(mut ctx: *mut hif_napi_exec_context, mut nd: *mut net_device) {
    (*(ctx)).netdev = nd;
}

// source line 942
unsafe extern "C" fn hif_exec_napi_kill(mut ctx: *mut hif_exec_context) {
    let mut n_ctx: *mut hif_napi_exec_context = hif_exec_get_napi(ctx);
    let mut irq_ind: i32 = 0 as i32;
    let mut dummy_nd: *mut net_device = qdf_napi_get_dummy_nd_ptr(n_ctx);
    if (*(ctx)).inited {
        qdf_napi_disable((((&raw mut (*(n_ctx)).napi)) as *mut napi_struct));
        qdf_netif_napi_del((((&raw mut (*(n_ctx)).napi)) as *mut napi_struct));
        (*(ctx)).inited = ((0 as i32)) != 0;
    }
    {
        irq_ind = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = irq_ind; let __nv = (__old).wrapping_add(1); irq_ind = __nv; __old }; }
            if !(((((irq_ind) as u32)) < ((*(ctx)).numirq))) { break '__kf_loop_1; }
            hif_irq_affinity_remove((((*((((&raw mut (*(ctx)).os_irq)) as *mut u32)).wrapping_offset((irq_ind) as isize))) as i32));
        }
    }
    hif_core_ctl_set_boost(((0 as i32)) != 0);
    qdf_net_if_destroy_dummy_if(((dummy_nd) as *mut qdf_net_if));
    qdf_napi_set_dummy_nd_ptr(n_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
}

// source line 972
unsafe extern "C" fn hif_exec_napi_create(mut scale: u32) -> *mut hif_exec_context {
    let mut ctx: *mut hif_napi_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_napi_exec_context);
    let mut dummy_nd: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    ctx = ((__qdf_mem_malloc((3984u64), ((b"hif_exec_napi_create\0".as_ptr()) as *const u8), (((977 as i32)) as u32))) as *mut hif_napi_exec_context);
    if (!(!(ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    }
    ((*(ctx)).exec_ctx).sched_ops = (((&raw mut (napi_sched_ops))) as *mut hif_execution_ops);
    ((*(ctx)).exec_ctx).inited = ((1 as i32)) != 0;
    ((*(ctx)).exec_ctx).scale_bin_shift = scale;
    dummy_nd = qdf_napi_get_dummy_nd_ptr(ctx);
    qdf_net_if_create_dummy_if((((((&raw mut (dummy_nd))) as *mut *mut net_device)) as *mut *mut qdf_net_if));
    qdf_napi_set_dummy_nd_ptr(ctx, dummy_nd);
    qdf_netif_napi_add(dummy_nd, (((&raw mut (*(ctx)).napi)) as *mut napi_struct), Some(hif_exec_poll), (64 as i32));
    qdf_napi_enable((((&raw mut (*(ctx)).napi)) as *mut napi_struct));
    return (((&raw mut (*(ctx)).exec_ctx)) as *mut hif_exec_context);
}

// source line 1006
unsafe extern "C" fn hif_exec_tasklet_kill(mut ctx: *mut hif_exec_context) {
    let mut t_ctx: *mut hif_tasklet_exec_context = hif_exec_get_tasklet(ctx);
    let mut irq_ind: i32 = 0 as i32;
    if (*(ctx)).inited {
        tasklet_disable((((&raw mut (*(t_ctx)).tasklet)) as *mut tasklet_struct));
        tasklet_kill((((&raw mut (*(t_ctx)).tasklet)) as *mut tasklet_struct));
    }
    (*(ctx)).inited = ((0 as i32)) != 0;
    {
        irq_ind = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = irq_ind; let __nv = (__old).wrapping_add(1); irq_ind = __nv; __old }; }
            if !(((((irq_ind) as u32)) < ((*(ctx)).numirq))) { break '__kf_loop_1; }
            hif_irq_affinity_remove((((*((((&raw mut (*(ctx)).os_irq)) as *mut u32)).wrapping_offset((irq_ind) as isize))) as i32));
        }
    }
}

// source line 1029
unsafe extern "C" fn hif_exec_tasklet_create() -> *mut hif_exec_context {
    let mut ctx: *mut hif_tasklet_exec_context = ((__qdf_mem_malloc((3504u64), ((b"hif_exec_tasklet_create\0".as_ptr()) as *const u8), (((1033 as i32)) as u32))) as *mut hif_tasklet_exec_context);
    if (!(!(ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    }
    ((*(ctx)).exec_ctx).sched_ops = (((&raw mut (tasklet_sched_ops))) as *mut hif_execution_ops);
    tasklet_init((((&raw mut (*(ctx)).tasklet)) as *mut tasklet_struct), Some(hif_exec_tasklet_fn), ((ctx) as u64));
    ((*(ctx)).exec_ctx).inited = ((1 as i32)) != 0;
    return (((&raw mut (*(ctx)).exec_ctx)) as *mut hif_exec_context);
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_get_ctx(mut softc: *mut hif_opaque_softc, mut id: u8) -> *mut hif_exec_context {
    let mut hif_state: *mut HIF_CE_state = ((softc) as *mut HIF_CE_state);
    if ((((id) as u32)) < ((*(hif_state)).hif_num_extgroup)) {
        return (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((id) as isize));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
}

// source line 1064
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_int_ctx_irq_num(mut softc: *mut hif_opaque_softc, mut id: u8) -> i32 {
    let mut hif_state: *mut HIF_CE_state = ((softc) as *mut HIF_CE_state);
    if ((((id) as u32)) < ((*(hif_state)).hif_num_extgroup)) {
        return (((*((((&raw mut (*((*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((id) as isize)))).os_irq)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_configure_ext_group_interrupts(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut i: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    if (*(scn)).ext_grp_irq_configured {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Called after ext grp irq configured\0".as_ptr()) as *const u8), ((b"hif_configure_ext_group_interrupts\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_state)).hif_num_extgroup))) { break '__kf_loop_1; }
            hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize));
            status = (0 as i32);
            qdf_spinlock_create((((&raw mut (*(hif_ext_group)).irq_lock)) as *mut qdf_spinlock), ((b"hif_configure_ext_group_interrupts\0".as_ptr()) as *const u8), (1091 as i32));
            if ((((((*(hif_ext_group)).configured) as i32)) != 0) && ((((((*(hif_ext_group)).irq_requested) as i32)) == ((0 as i32))))) {
                (*(hif_ext_group)).irq_enabled = ((1 as i32)) != 0;
                status = hif_grp_irq_configure(scn, hif_ext_group);
            }
            if ((status) != ((0 as i32))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed for group %d\0".as_ptr()) as *const u8), ((b"hif_configure_ext_group_interrupts\0".as_ptr()) as *const u8), i);
                (*(hif_ext_group)).irq_enabled = ((0 as i32)) != 0;
            }
        }
    }
    (*(scn)).ext_grp_irq_configured = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 1110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_deconfigure_ext_group_interrupts(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if (((!(!(scn).is_null()))) || ((!((*(scn)).ext_grp_irq_configured)))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn(%pk) is NULL or grp irq not configured\0".as_ptr()) as *const u8), ((b"hif_deconfigure_ext_group_interrupts\0".as_ptr()) as *const u8), scn);
        return;
    }
    hif_grp_irq_deconfigure(scn);
    (*(scn)).ext_grp_irq_configured = ((0 as i32)) != 0;
}

// source line 1146
#[inline(always)]
unsafe extern "C" fn hif_check_and_trigger_ut_resume(mut scn: *mut hif_softc) {
}

// source line 1160
#[inline(always)]
unsafe extern "C" fn hif_check_and_trigger_sys_resume(mut scn: *mut hif_softc, mut irq: i32) {
    if ((((((*(scn)).bus_suspended) as i32)) != 0) && (((*(scn)).linkstate_vote) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: interrupt rcvd:%d trigger sys resume\0".as_ptr()) as *const u8), ((b"hif_check_and_trigger_sys_resume\0".as_ptr()) as *const u8), irq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        qdf_pm_system_wakeup();
    }
}

// source line 1177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ext_group_interrupt_handler(mut irq: i32, mut context: *mut core::ffi::c_void) -> u32 {
    let mut hif_ext_group: *mut hif_exec_context = ((context) as *mut hif_exec_context);
    let mut scn: *mut hif_softc = (((*(hif_ext_group)).hif) as *mut hif_softc);
    if (*(hif_ext_group)).irq_requested {
        hif_update_irq_handler_start_time(hif_ext_group);
        hif_latency_profile_start(hif_ext_group);
        hif_record_event((*(hif_ext_group)).hif, (((*(hif_ext_group)).grp_id) as u8), (0 as u8), (0 as u32), (0 as u32), (0 as u32));
        (((*(hif_ext_group)).irq_disable).unwrap_unchecked())(hif_ext_group);
        if pld_is_one_msi((*((*(scn)).qdf_dev)).dev) {
            (*(hif_ext_group)).irq_disabled_start_time = qdf_time_sched_clock();
        }
        hif_check_and_trigger_ut_resume(scn);
        hif_check_and_trigger_sys_resume(scn, irq);
        qdf_atomic_inc((((&raw mut (*(scn)).active_grp_tasklet_cnt)) as *mut atomic_t));
        (((*((*(hif_ext_group)).sched_ops)).schedule).unwrap_unchecked())(hif_ext_group);
        hif_update_irq_handle_time(hif_ext_group);
    }
    return (((1 as i32)) as u32);
}

// source line 1225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_kill(mut hif_ctx: *mut hif_opaque_softc) {
    let mut i: i32 = 0 as i32;
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_state)).hif_num_extgroup))) { break '__kf_loop_1; }
            (((*((*((*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize)))).sched_ops)).kill).unwrap_unchecked())((*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize)));
        }
    }
    qdf_atomic_set((((&raw mut ((*(hif_state)).ol_sc).active_grp_tasklet_cnt)) as *mut atomic_t), (0 as i32));
}

// source line 1239
#[inline(always)]
unsafe extern "C" fn hif_init_force_napi_complete(mut hif_ext_group: *mut hif_exec_context) {
    qdf_atomic_init((((&raw mut (*(hif_ext_group)).force_napi_complete)) as *mut atomic_t));
}

// source line 1264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_register_ext_group(mut hif_ctx: *mut hif_opaque_softc, mut numirq: u32, mut irq: *mut u32, mut handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, i32) -> u32>, mut cb_ctx: *mut core::ffi::c_void, mut context_name: *const u8, mut r#type: u32, mut scale: u32) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    if (*(scn)).ext_grp_irq_configured {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Called after ext grp irq configured\0".as_ptr()) as *const u8), ((b"hif_register_ext_group\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(hif_state)).hif_num_extgroup) >= ((((18 as i32)) as u32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Max groups: %d reached\0".as_ptr()) as *const u8), ((b"hif_register_ext_group\0".as_ptr()) as *const u8), (*(hif_state)).hif_num_extgroup);
        return (((16 as i32)) as u32);
    }
    if ((numirq) >= ((((25 as i32)) as u32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid numirq: %d\0".as_ptr()) as *const u8), ((b"hif_register_ext_group\0".as_ptr()) as *const u8), numirq);
        return (((16 as i32)) as u32);
    }
    hif_ext_group = hif_exec_create(r#type, scale);
    if (!(!(hif_ext_group).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset(((*(hif_state)).hif_num_extgroup) as isize)) = hif_ext_group;
    (*(hif_ext_group)).numirq = numirq;
    qdf_mem_copy((((((((((&raw mut (*(hif_ext_group)).irq)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((irq) as *const core::ffi::c_void), ((((((numirq) as u64)).wrapping_mul((4u64)))) as u32));
    (*(hif_ext_group)).context = cb_ctx;
    (*(hif_ext_group)).handler = handler;
    (*(hif_ext_group)).configured = ((1 as i32)) != 0;
    (*(hif_ext_group)).grp_id = (*(hif_state)).hif_num_extgroup;
    (*(hif_ext_group)).hif = hif_ctx;
    (*(hif_ext_group)).context_name = context_name;
    (*(hif_ext_group)).r#type = r#type;
    hif_init_force_napi_complete(hif_ext_group);
    { let __lp = ((&raw mut (*(hif_state)).hif_num_extgroup)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 1317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_create(mut r#type: u32, mut scale: u32) -> *mut hif_exec_context {
    __qdf_trace_noop((((61 as i32)) as u32), ((b"%s: create exec_type %d budget %d\0".as_ptr()) as *const u8), ((b"hif_exec_create\0".as_ptr()) as *const u8), r#type, (((((64 as i32)) as u32)).wrapping_mul(scale)));
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return hif_exec_napi_create(scale);
        },
        1 => '__kf_sw_1: {
            return hif_exec_tasklet_create();
        },
        _ => '__kf_sw_1: {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context)
}

// source line 1340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_exec_destroy(mut ctx: *mut hif_exec_context) {
    let mut scn: *mut hif_softc = (((*(ctx)).hif) as *mut hif_softc);
    if (*(scn)).ext_grp_irq_configured {
        qdf_spinlock_destroy((((&raw mut (*(ctx)).irq_lock)) as *mut qdf_spinlock));
    }
    __qdf_mem_free(((ctx) as *mut core::ffi::c_void));
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_deregister_exec_group(mut hif_ctx: *mut hif_opaque_softc, mut context_name: *const u8) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize));
            if (!(!(hif_ext_group).is_null())) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((61 as i32)) as u32), ((b"%s: Deregistering grp id %d name %s\0".as_ptr()) as *const u8), ((b"hif_deregister_exec_group\0".as_ptr()) as *const u8), (*(hif_ext_group)).grp_id, (*(hif_ext_group)).context_name);
            if ((strcmp((*(hif_ext_group)).context_name, context_name)) == ((0 as i32))) {
                (((*((*(hif_ext_group)).sched_ops)).kill).unwrap_unchecked())(hif_ext_group);
                (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
                hif_exec_destroy(hif_ext_group);
                { let __lp = ((&raw mut (*(hif_state)).hif_num_extgroup)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
    }
}

