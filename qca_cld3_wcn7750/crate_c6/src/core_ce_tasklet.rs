// ===========================================================================
// LAYER 1: Module Core Logic — ce_tasklet
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_tasklet.c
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
    pub static mut tasklet_workers: [tasklet_work; 12] = [unsafe { core::mem::zeroed() }; 12];
    #[unsafe(no_mangle)]
    pub static mut ce_name: [*const u8; 12] = unsafe { { let mut __init: [*const u8; 12] = core::mem::zeroed();
__init[0] = ((b"WLAN_CE_0\0".as_ptr()) as *const u8);
__init[1] = ((b"WLAN_CE_1\0".as_ptr()) as *const u8);
__init[2] = ((b"WLAN_CE_2\0".as_ptr()) as *const u8);
__init[3] = ((b"WLAN_CE_3\0".as_ptr()) as *const u8);
__init[4] = ((b"WLAN_CE_4\0".as_ptr()) as *const u8);
__init[5] = ((b"WLAN_CE_5\0".as_ptr()) as *const u8);
__init[6] = ((b"WLAN_CE_6\0".as_ptr()) as *const u8);
__init[7] = ((b"WLAN_CE_7\0".as_ptr()) as *const u8);
__init[8] = ((b"WLAN_CE_8\0".as_ptr()) as *const u8);
__init[9] = ((b"WLAN_CE_9\0".as_ptr()) as *const u8);
__init[10] = ((b"WLAN_CE_10\0".as_ptr()) as *const u8);
__init[11] = ((b"WLAN_CE_11\0".as_ptr()) as *const u8);
__init } };
}
use __globals::tasklet_workers;
pub use __globals::ce_name;

// source line 59
#[inline(always)]
unsafe extern "C" fn ce_tasklet_schedule(mut tasklet_entry: *mut ce_tasklet_entry) {
    if (*(tasklet_entry)).hi_tasklet_ce {
        tasklet_hi_schedule((((&raw mut (*(tasklet_entry)).intr_tq)) as *mut tasklet_struct));
    } else {
        tasklet_schedule((((&raw mut (*(tasklet_entry)).intr_tq)) as *mut tasklet_struct));
    }
}

// source line 73
unsafe extern "C" fn reschedule_ce_tasklet_work_handler(mut work: *mut work_struct) {
    let mut reg_work: *mut __qdf_work_t = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut __qdf_work_t) };
    let mut ce_work: *mut tasklet_work = { {
}
(((((((reg_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tasklet_work) };
    let mut scn: *mut hif_softc = (((*(ce_work)).data) as *mut hif_softc);
    let mut hif_ce_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    if (!(!(scn).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tasklet scn is null\0".as_ptr()) as *const u8), ((b"reschedule_ce_tasklet_work_handler\0".as_ptr()) as *const u8));
        return;
    }
    hif_ce_state = ((scn) as *mut HIF_CE_state);
    if (((((*(scn)).hif_init_done) as i32)) == ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan driver is unloaded\0".as_ptr()) as *const u8), ((b"reschedule_ce_tasklet_work_handler\0".as_ptr()) as *const u8));
        return;
    }
    if ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset(((*(ce_work)).id) as isize))).inited {
        ce_tasklet_schedule((((((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset(((*(ce_work)).id) as isize))) as *mut ce_tasklet_entry));
    }
}

// source line 106
unsafe extern "C" fn init_tasklet_work(mut work: *mut work_struct, mut work_handler: Option<unsafe extern "C" fn(*mut work_struct)>) {
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work(work, (0 as i32));
            (*(work)).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*(work)).entry)) as *mut list_head));
            (*(work)).func = work_handler;
        }
    }
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_tasklet_worker_by_ceid(mut scn: *mut hif_opaque_softc, mut ce_id: i32) {
    ((*((((&raw mut (tasklet_workers))) as *mut tasklet_work)).wrapping_offset((ce_id) as isize))).id = ((ce_id) as u32);
    ((*((((&raw mut (tasklet_workers))) as *mut tasklet_work)).wrapping_offset((ce_id) as isize))).data = ((scn) as *mut core::ffi::c_void);
    init_tasklet_work((((&raw mut (((*((((&raw mut (tasklet_workers))) as *mut tasklet_work)).wrapping_offset((ce_id) as isize))).reg_work).work)) as *mut work_struct), Some(reschedule_ce_tasklet_work_handler));
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn deinit_tasklet_workers(mut scn: *mut hif_opaque_softc) {
    let mut id: u32 = 0 as u32;
    {
        id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < ((((12 as i32)) as u32)))) { break '__kf_loop_1; }
            qdf_cancel_work((((&raw mut ((*((((&raw mut (tasklet_workers))) as *mut tasklet_work)).wrapping_offset((id) as isize))).reg_work)) as *mut __qdf_work_t));
        }
    }
}

// source line 323
#[inline(always)]
unsafe extern "C" fn hif_record_tasklet_exec_entry_ts(mut scn: *mut hif_softc, mut ce_id: u8) {
}

// source line 327
unsafe extern "C" fn ce_tasklet_update_bucket(mut hif_ce_state: *mut HIF_CE_state, mut ce_id: u8) {
}

// source line 333
#[inline(always)]
unsafe extern "C" fn hif_record_tasklet_sched_entry_ts(mut scn: *mut hif_softc, mut ce_id: u8) {
}

// source line 338
unsafe extern "C" fn hif_ce_latency_stats(mut hif_ctx: *mut hif_softc) {
}

// source line 360
#[inline(always)]
unsafe extern "C" fn hif_reset_ce_full_count(mut scn: *mut hif_softc, mut ce_id: u8) {
}

// source line 400
unsafe extern "C" fn ce_execute_custom_cb(mut CE_state: *mut CE_state) {
}

// source line 411
unsafe extern "C" fn ce_tasklet(mut data: u64) {
    let mut tasklet_entry: *mut ce_tasklet_entry = ((data) as *mut ce_tasklet_entry);
    let mut hif_ce_state: *mut HIF_CE_state = (((*(tasklet_entry)).hif_ce_state) as *mut HIF_CE_state);
    let mut scn: *mut hif_softc = ((hif_ce_state) as *mut hif_softc);
    let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(tasklet_entry)).ce_id) as isize))) as *mut CE_state);
    hif_record_ce_desc_event(scn, (((*(tasklet_entry)).ce_id) as i32), (((17 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (0 as i32));
    if ((*(scn)).ce_latency_stats) != 0 {
        hif_record_tasklet_exec_entry_ts(scn, (((*(tasklet_entry)).ce_id) as u8));
    }
    hif_tasklet_latency_record_exec(scn, (((*(tasklet_entry)).ce_id) as i32));
    if (qdf_atomic_read((((&raw mut (*(scn)).link_suspended)) as *mut atomic_t))) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ce %d tasklet fired after link suspend\0".as_ptr()) as *const u8), ((b"ce_tasklet\0".as_ptr()) as *const u8), (*(tasklet_entry)).ce_id);
        {
            {
            }
        }
    }
    ce_execute_custom_cb(CE_state);
    ce_per_engine_service(scn, (*(tasklet_entry)).ce_id);
    if (((((ce_check_rx_pending(CE_state)) as i32)) != 0) && (((((*(tasklet_entry)).inited) as i32)) != 0)) {
        if (qdf_atomic_test_bit((0 as i32), (((((&raw mut ((*(tasklet_entry)).intr_tq).state)) as *mut u64)) as *mut u64))) != 0 {
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ce_id%d tasklet was scheduled, return\0".as_ptr()) as *const u8), ((b"ce_tasklet\0".as_ptr()) as *const u8), (*(tasklet_entry)).ce_id);
            qdf_atomic_dec((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t));
            return;
        }
        hif_record_ce_desc_event(scn, (((*(tasklet_entry)).ce_id) as i32), (((18 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (0 as i32));
        ce_tasklet_schedule(tasklet_entry);
        hif_tasklet_latency_record_sched(scn, (((*(tasklet_entry)).ce_id) as i32));
        hif_reset_ce_full_count(scn, (((*(tasklet_entry)).ce_id) as u8));
        if ((*(scn)).ce_latency_stats) != 0 {
            ce_tasklet_update_bucket(hif_ce_state, (((*(tasklet_entry)).ce_id) as u8));
            hif_record_tasklet_sched_entry_ts(scn, (((*(tasklet_entry)).ce_id) as u8));
        }
        return;
    }
    hif_record_ce_desc_event(scn, (((*(tasklet_entry)).ce_id) as i32), (((20 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (0 as i32));
    if ((*(scn)).ce_latency_stats) != 0 {
        ce_tasklet_update_bucket(hif_ce_state, (((*(tasklet_entry)).ce_id) as u8));
    }
    if (((((*(scn)).target_status) != ((((1 as i32)) as u32)))) && ((!((*(scn)).free_irq_done)))) {
        hif_irq_enable(scn, (((*(tasklet_entry)).ce_id) as i32));
    }
    qdf_atomic_dec((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t));
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_tasklet_init(mut hif_ce_state: *mut HIF_CE_state, mut mask: u32) {
    let mut i: i32 = 0 as i32;
    let mut attr: *mut CE_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_attr);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if (((mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).ce_id = ((i) as u32);
                ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).inited = ((1 as i32)) != 0;
                ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).hif_ce_state = ((hif_ce_state) as *mut core::ffi::c_void);
                attr = (((((*(hif_ce_state)).host_ce_config).wrapping_offset((i) as isize))) as *mut CE_attr);
                if ((((*(attr)).flags) & ((((128 as i32)) as u32)))) != 0 {
                    ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).hi_tasklet_ce = ((1 as i32)) != 0;
                } else {
                    ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).hi_tasklet_ce = ((0 as i32)) != 0;
                }
                tasklet_init((((&raw mut ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).intr_tq)) as *mut tasklet_struct), Some(ce_tasklet), (((((((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))) as *mut ce_tasklet_entry)) as u64));
            }
        }
    }
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_tasklet_kill(mut scn: *mut hif_softc) {
    let mut i: i32 = 0 as i32;
    let mut hif_ce_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).inited {
                ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).inited = ((0 as i32)) != 0;
                qdf_cancel_work((((&raw mut ((*((((&raw mut (tasklet_workers))) as *mut tasklet_work)).wrapping_offset((i) as isize))).reg_work)) as *mut __qdf_work_t));
                tasklet_kill((((&raw mut ((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))).intr_tq)) as *mut tasklet_struct));
            }
        }
    }
    qdf_atomic_set((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t), (0 as i32));
}

// source line 549
unsafe extern "C" fn ce_tasklet_entry_dump(mut hif_ce_state: *mut HIF_CE_state) {
    let mut tasklet_entry: *mut ce_tasklet_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_tasklet_entry);
    let mut i: i32 = 0 as i32;
    if !(hif_ce_state).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
                tasklet_entry = (((((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((i) as isize))) as *mut ce_tasklet_entry);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %02d: ce_id=%d, inited=%d, hi_tasklet_ce=%d hif_ce_state=%pK\0".as_ptr()) as *const u8), ((b"ce_tasklet_entry_dump\0".as_ptr()) as *const u8), i, (*(tasklet_entry)).ce_id, (((*(tasklet_entry)).inited) as i32), (((*(tasklet_entry)).hi_tasklet_ce) as i32), (*(tasklet_entry)).hif_ce_state);
            }
        }
    }
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_drain_tasklets(mut scn: *mut hif_softc) -> i32 {
    let mut ce_drain_wait_cnt: u32 = (0 as u32);
    let mut tasklet_cnt: i32 = 0 as i32;
    '__kf_loop_1: while ({ let __v: i32 = qdf_atomic_read((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t)); tasklet_cnt = __v; __v }) != 0 {
        if (({ let __old = ce_drain_wait_cnt; let __nv = (__old).wrapping_add(1); ce_drain_wait_cnt = __nv; __nv }) > ((((20 as i32)) as u32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CE still not done with access: %d\0".as_ptr()) as *const u8), ((b"hif_drain_tasklets\0".as_ptr()) as *const u8), tasklet_cnt);
            return ((14 as i32)).wrapping_neg();
        }
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Waiting for CE to finish access\0".as_ptr()) as *const u8), ((b"hif_drain_tasklets\0".as_ptr()) as *const u8));
        msleep((((10 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 624
#[inline(always)]
unsafe extern "C" fn hif_interrupt_is_ut_resume(mut scn: *mut hif_softc, mut ce_id: i32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 637
unsafe extern "C" fn hif_snoc_interrupt_handler(mut irq: i32, mut context: *mut core::ffi::c_void) -> u32 {
    let mut tasklet_entry: *mut ce_tasklet_entry = ((context) as *mut ce_tasklet_entry);
    let mut scn: *mut hif_softc = (((*(tasklet_entry)).hif_ce_state) as *mut hif_softc);
    return ce_dispatch_interrupt(pld_get_ce_id((*((*(scn)).qdf_dev)).dev, irq), tasklet_entry);
}

// source line 654
#[inline(always)]
unsafe extern "C" fn hif_ce_increment_interrupt_count(mut hif_ce_state: *mut HIF_CE_state, mut ce_id: i32) {
    let mut cpu_id: i32 = qdf_get_cpu();
    { let __lp = ((((((((((&raw mut ((*(hif_ce_state)).stats).ce_per_cpu)) as *mut [u32; 32])).wrapping_offset((ce_id) as isize))) as *mut u32)).wrapping_offset((cpu_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_display_ce_stats(mut hif_ctx: *mut hif_softc) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut pos: u8 = 0 as u8;
    let mut str_buffer: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut size: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut hif_ce_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    __qdf_trace_noop((((56 as i32)) as u32), ((b"CE interrupt statistics:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_1; }
            size = (128 as i32);
            pos = (0 as u8);
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((32 as i32)))) { break '__kf_loop_2; }
                    ret = snprintf(((((&raw mut (str_buffer))) as *mut u8)).wrapping_offset((((pos) as i32)) as isize), ((size) as u64), ((b"[%d]:%d \0".as_ptr()) as *const u8), ((j) as i32), (*((((((((&raw mut ((*(hif_ce_state)).stats).ce_per_cpu)) as *mut [u32; 32])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)));
                    if ((((ret) <= ((0 as i32)))) || (((ret) >= (size)))) {
                        break '__kf_loop_2;
                    }
                    { let __old = size; let __nv = __old.wrapping_sub(ret); size = __nv; __nv };
                    { let __old = pos; let __nv = __old.wrapping_add(((ret) as u8)); pos = __nv; __nv };
                }
            }
            __qdf_trace_noop((((56 as i32)) as u32), ((b"CE id[%2d] - %s\0".as_ptr()) as *const u8), ((i) as i32), (((&raw mut (str_buffer))) as *mut u8));
        }
    }
    if ((*(hif_ctx)).ce_latency_stats) != 0 {
        hif_ce_latency_stats(hif_ctx);
    }
}

// source line 701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_clear_ce_stats(mut hif_ce_state: *mut HIF_CE_state) {
    qdf_mem_zero((((((&raw mut (*(hif_ce_state)).stats)) as *mut ce_stats)) as *mut core::ffi::c_void), (((1536u64)) as u32));
}

// source line 716
#[inline(always)]
unsafe extern "C" fn hif_set_ce_tasklet_sched_time(mut scn: *mut hif_softc, mut ce_id: u8) {
    let mut ce_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
    (*(ce_state)).ce_tasklet_sched_time = qdf_time_sched_clock();
}

// source line 736
#[inline(always)]
unsafe extern "C" fn hif_tasklet_schedule(mut hif_ctx: *mut hif_opaque_softc, mut tasklet_entry: *mut ce_tasklet_entry) -> bool {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if (qdf_atomic_test_bit((0 as i32), (((((&raw mut ((*(tasklet_entry)).intr_tq).state)) as *mut u64)) as *mut u64))) != 0 {
        __qdf_trace_noop((((61 as i32)) as u32), ((b"tasklet scheduled, return\0".as_ptr()) as *const u8));
        qdf_atomic_dec((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t));
        return ((0 as i32)) != 0;
    }
    hif_set_ce_tasklet_sched_time(scn, (((*(tasklet_entry)).ce_id) as u8));
    hif_tasklet_latency_record_sched(scn, (((*(tasklet_entry)).ce_id) as i32));
    ce_tasklet_schedule(tasklet_entry);
    hif_reset_ce_full_count(scn, (((*(tasklet_entry)).ce_id) as u8));
    if ((*(scn)).ce_latency_stats) != 0 {
        hif_record_tasklet_sched_entry_ts(scn, (((*(tasklet_entry)).ce_id) as u8));
    }
    return ((1 as i32)) != 0;
}

// source line 774
unsafe extern "C" fn ce_poll_reap_by_id(mut scn: *mut hif_softc, mut ce_id: u32) -> i32 {
    let mut hif_ce_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
    let mut i: i32 = 0 as i32;
    if ((*(scn)).ce_latency_stats) != 0 {
        hif_record_tasklet_exec_entry_ts(scn, ((ce_id) as u8));
    }
    hif_record_ce_desc_event(scn, ((ce_id) as i32), (((21 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((20 as i32)))) { break '__kf_loop_1; }
            ce_per_engine_service(scn, ce_id);
            if ce_check_rx_pending(CE_state) {
                hif_record_ce_desc_event(scn, ((ce_id) as i32), (((19 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (0 as i32));
            } else {
                break '__kf_loop_1;
            }
        }
    }
    if (((((ce_check_rx_pending(CE_state)) as i32)) != 0) && (((i) == ((20 as i32))))) {
        return ((16 as i32)).wrapping_neg();
    }
    hif_record_ce_desc_event(scn, ((ce_id) as i32), (((22 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (0 as i32));
    if ((*(scn)).ce_latency_stats) != 0 {
        ce_tasklet_update_bucket(hif_ce_state, ((ce_id) as u8));
    }
    return (0 as i32);
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_drain_fw_diag_ce(mut scn: *mut hif_softc) -> i32 {
    let mut ce_id: u8 = 0 as u8;
    let mut hif_ce_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut tasklet_entry: *mut ce_tasklet_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_tasklet_entry);
    if (hif_get_fw_diag_ce_id(scn, (((&raw mut (ce_id))) as *mut u8))) != 0 {
        return (0 as i32);
    }
    tasklet_entry = (((((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((ce_id) as isize))) as *mut ce_tasklet_entry);
    if (((qdf_atomic_test_bit((0 as i32), (((((&raw mut ((*(tasklet_entry)).intr_tq).state)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((1 as i32), (((((&raw mut ((*(tasklet_entry)).intr_tq).state)) as *mut u64)) as *mut u64))) != 0)) {
        return ((16 as i32)).wrapping_neg();
    }
    return ce_poll_reap_by_id(scn, ((ce_id) as u32));
}

// source line 879
#[inline(always)]
unsafe extern "C" fn ce_check_tasklet_status(mut ce_id: i32, mut entry: *mut ce_tasklet_entry) -> i32 {
    return (0 as i32);
}

// source line 885
#[inline(always)]
unsafe extern "C" fn ce_interrupt_lock(mut ce_state: *mut CE_state) {
}

// source line 889
#[inline(always)]
unsafe extern "C" fn ce_interrupt_unlock(mut ce_state: *mut CE_state) {
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_dispatch_interrupt(mut ce_id: i32, mut tasklet_entry: *mut ce_tasklet_entry) -> u32 {
    let mut hif_ce_state: *mut HIF_CE_state = (((*(tasklet_entry)).hif_ce_state) as *mut HIF_CE_state);
    let mut scn: *mut hif_softc = ((hif_ce_state) as *mut hif_softc);
    let mut hif_hdl: *mut hif_opaque_softc = ((scn) as *mut hif_opaque_softc);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    if (((*(tasklet_entry)).ce_id) != (((ce_id) as u32))) {
        let mut rl: bool = false;
        rl = { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ce_id (expect %d, received %d) does not match, inited=%d, ce_count=%u\0".as_ptr()) as *const u8), ((b"ce_dispatch_interrupt\0".as_ptr()) as *const u8), (*(tasklet_entry)).ce_id, ce_id, (((*(tasklet_entry)).inited) as i32), (*(scn)).ce_count);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        if (!(rl)) {
            ce_tasklet_entry_dump(hif_ce_state);
        }
        return (0 as u32);
    }
    if core::hint::unlikely(((ce_id) >= ((12 as i32)))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ce_id=%d > CE_COUNT_MAX=%d\0".as_ptr()) as *const u8), ((b"ce_dispatch_interrupt\0".as_ptr()) as *const u8), (*(tasklet_entry)).ce_id, (12 as i32));
        return (0 as u32);
    }
    ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
    ce_interrupt_lock(ce_state);
    if (ce_check_tasklet_status(ce_id, tasklet_entry)) != 0 {
        ce_interrupt_unlock(ce_state);
        return (0 as u32);
    }
    if (!(hif_is_target_register_access_allowed(scn))) {
        ce_interrupt_unlock(ce_state);
        return (((1 as i32)) as u32);
    }
    hif_irq_disable(scn, ce_id);
    hif_record_ce_desc_event(scn, ce_id, (((16 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as i32), (0 as i32));
    hif_ce_increment_interrupt_count(hif_ce_state, ce_id);
    if core::hint::unlikely(hif_interrupt_is_ut_resume(scn, ce_id)) {
        hif_ut_fw_resume(scn);
        hif_irq_enable(scn, ce_id);
        ce_interrupt_unlock(ce_state);
        return (((1 as i32)) as u32);
    }
    qdf_atomic_inc((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t));
    if (hif_napi_enabled(hif_hdl, ce_id)) != 0 {
        hif_napi_schedule(hif_hdl, ce_id);
    } else {
        hif_tasklet_schedule(hif_hdl, tasklet_entry);
    }
    ce_interrupt_unlock(ce_state);
    return (((1 as i32)) as u32);
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_unregister_irq(mut hif_ce_state: *mut HIF_CE_state, mut mask: u32) -> u32 {
    let mut id: i32 = 0 as i32;
    let mut ce_count: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    if (!(!(hif_ce_state).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: hif_ce_state = NULL\0".as_ptr()) as *const u8), ((b"ce_unregister_irq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    scn = ((hif_ce_state) as *mut hif_softc);
    ce_count = (((*(scn)).ce_count) as i32);
    ret = hif_napi_event(((scn) as *mut hif_opaque_softc), (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((ret) != ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: napi_event INT_STATE returned %d\0".as_ptr()) as *const u8), ((b"ce_unregister_irq\0".as_ptr()) as *const u8), ret);
    }
    { let __old = mask; let __nv = (__old & ((*(hif_ce_state)).ce_register_irq_done)); mask = __nv; __nv };
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < (ce_count))) { break '__kf_loop_1; }
            if (((((mask) & ((((((1 as i32)) << ((id) as u32))) as u32)))) != 0) && ((((((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((id) as isize))).inited) as i32)) != 0)) {
                ret = pld_ce_free_irq((*((*(scn)).qdf_dev)).dev, ((id) as u32), (((((((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((id) as isize))) as *mut ce_tasklet_entry)) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pld_unregister_irq error - ce_id = %d, ret = %d\0".as_ptr()) as *const u8), ((b"ce_unregister_irq\0".as_ptr()) as *const u8), id, ret);
                }
            }
            ce_disable_polling((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)));
        }
    }
    { let __lp = ((&raw mut (*(hif_ce_state)).ce_register_irq_done)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(mask)))); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 1044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_register_irq(mut hif_ce_state: *mut HIF_CE_state, mut mask: u32) -> u32 {
    let mut id: i32 = 0 as i32;
    let mut ce_count: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut irqflags: u64 = (((1 as i32)) as u64);
    let mut done_mask: u32 = (0 as u32);
    let mut scn: *mut hif_softc = ((hif_ce_state) as *mut hif_softc);
    ce_count = (((*(scn)).ce_count) as i32);
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < (ce_count))) { break '__kf_loop_1; }
            if (((((mask) & ((((((1 as i32)) << ((id) as u32))) as u32)))) != 0) && ((((((*((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((id) as isize))).inited) as i32)) != 0)) {
                ret = pld_ce_request_irq((*((*(scn)).qdf_dev)).dev, ((id) as u32), Some(hif_snoc_interrupt_handler), irqflags, (*((((&raw mut (ce_name))) as *mut *const u8)).wrapping_offset((id) as isize)), (((((((((&raw mut (*(hif_ce_state)).tasklets)) as *mut ce_tasklet_entry)).wrapping_offset((id) as isize))) as *mut ce_tasklet_entry)) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot register CE %d irq handler, ret = %d\0".as_ptr()) as *const u8), ((b"ce_register_irq\0".as_ptr()) as *const u8), id, ret);
                    ce_unregister_irq(hif_ce_state, done_mask);
                    return (((5 as i32)) as u32);
                }
                { let __old = done_mask; let __nv = (__old | ((((((1 as i32)) << ((id) as u32))) as u32))); done_mask = __nv; __nv };
            }
        }
    }
    { let __lp = ((&raw mut (*(hif_ce_state)).ce_register_irq_done)) as *mut u32; let __old = *__lp; let __nv = (__old | (done_mask)); *__lp = __nv; __nv };
    return (0 as u32);
}

