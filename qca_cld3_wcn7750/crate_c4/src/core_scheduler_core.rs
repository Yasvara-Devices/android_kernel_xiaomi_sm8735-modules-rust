// ===========================================================================
// LAYER 1: Module Core Logic — scheduler_core
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/scheduler/src/scheduler_core.c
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
    pub static mut g_sched_ctx: scheduler_ctx = unsafe { core::mem::zeroed() };
    pub static mut gp_sched_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    #[unsafe(no_mangle)]
    pub static mut sched_pool: qdf_flex_mem_pool = unsafe { { let mut __init: qdf_flex_mem_pool = core::mem::zeroed();
__init.seg_list.anchor.prev = (((&raw mut (__sched_pool_head).node)) as *mut list_head);
__init.seg_list.anchor.next = (((&raw mut (__sched_pool_head).node)) as *mut list_head);
__init.reduction_limit = (0 as u16);
__init.item_size = (((48u64)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut __sched_pool_head_bytes: [u8; 1536] = [0 as u8; 1536];
    #[unsafe(no_mangle)]
    pub static mut __sched_pool_head: qdf_flex_mem_segment = unsafe { { let mut __init: qdf_flex_mem_segment = core::mem::zeroed();
__init.node.prev = (((&raw mut ((sched_pool).seg_list).anchor)) as *mut list_head);
__init.node.next = (((&raw mut ((sched_pool).seg_list).anchor)) as *mut list_head);
__init.bytes = (((&raw mut (__sched_pool_head_bytes))) as *mut u8);
__init } };
    pub static mut __sched_queue_depth: atomic_t = unsafe { core::mem::zeroed() };
    pub static mut __sched_dup_fail_count: atomic_t = unsafe { core::mem::zeroed() };
}
use __globals::g_sched_ctx;
use __globals::gp_sched_ctx;
pub use __globals::sched_pool;
pub use __globals::__sched_pool_head_bytes;
pub use __globals::__sched_pool_head;
use __globals::__sched_queue_depth;
use __globals::__sched_dup_fail_count;

// source line 141
#[inline(always)]
unsafe extern "C" fn sched_history_queue(mut queue: *mut scheduler_mq_type, mut msg: *mut scheduler_msg) {
}

// source line 143
#[inline(always)]
unsafe extern "C" fn sched_history_start(mut msg: *mut scheduler_msg) {
}

// source line 144
#[inline(always)]
unsafe extern "C" fn sched_history_stop() {
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sched_history_print() {
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_create_ctx() -> u32 {
    qdf_flex_mem_init((((&raw mut (sched_pool))) as *mut qdf_flex_mem_pool));
    gp_sched_ctx = (((&raw mut (g_sched_ctx))) as *mut scheduler_ctx);
    return (0 as u32);
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_destroy_ctx() -> u32 {
    gp_sched_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    qdf_flex_mem_deinit((((&raw mut (sched_pool))) as *mut qdf_flex_mem_pool));
    return (0 as u32);
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_get_context() -> *mut scheduler_ctx {
    {
        if (!(!(gp_sched_ctx).is_null())) {
        }
    }
    return gp_sched_ctx;
}

// source line 172
unsafe extern "C" fn scheduler_mq_init(mut msg_q: *mut scheduler_mq_type) -> u32 {
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    qdf_spinlock_create((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock), ((b"scheduler_mq_init\0".as_ptr()) as *const u8), (176 as i32));
    qdf_list_create((((&raw mut (*(msg_q)).mq_list)) as *mut qdf_list_s), (((1000 as i32)) as u32));
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 184
unsafe extern "C" fn scheduler_mq_deinit(mut msg_q: *mut scheduler_mq_type) {
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    qdf_list_destroy((((&raw mut (*(msg_q)).mq_list)) as *mut qdf_list_s));
    qdf_spinlock_destroy((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
}

// source line 197
unsafe extern "C" fn scheduler_all_queues_init(mut sched_ctx: *mut scheduler_ctx) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_atomic_set((((&raw mut (__sched_queue_depth))) as *mut atomic_t), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            status = scheduler_mq_init((((((((&raw mut ((*(sched_ctx)).queue_ctx).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset((i) as isize))) as *mut scheduler_mq_type));
            if (((0 as u32)) != (status)) {
                return status;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((167 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(sched_ctx)).queue_ctx).scheduler_msg_qid_to_qidx)) as *mut u8)).wrapping_offset((i) as isize)) = (((6 as i32)) as u8);
        }
    }
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 227
unsafe extern "C" fn scheduler_all_queues_deinit(mut sched_ctx: *mut scheduler_ctx) -> u32 {
    let mut i: i32 = 0 as i32;
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            scheduler_mq_deinit((((((((&raw mut ((*(sched_ctx)).queue_ctx).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset((i) as isize))) as *mut scheduler_mq_type));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((167 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(sched_ctx)).queue_ctx).scheduler_msg_qid_to_qidx)) as *mut u8)).wrapping_offset((i) as isize)) = (((6 as i32)) as u8);
        }
    }
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_mq_put(mut msg_q: *mut scheduler_mq_type, mut msg: *mut scheduler_msg) {
    qdf_spin_lock_irqsave((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock), ((b"scheduler_mq_put\0".as_ptr()) as *const u8));
    sched_history_queue(msg_q, msg);
    qdf_list_insert_back((((&raw mut (*(msg_q)).mq_list)) as *mut qdf_list_s), (((&raw mut (*(msg)).node)) as *mut list_head));
    qdf_spin_unlock_irqrestore((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock));
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_mq_put_front(mut msg_q: *mut scheduler_mq_type, mut msg: *mut scheduler_msg) {
    qdf_spin_lock_irqsave((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock), ((b"scheduler_mq_put_front\0".as_ptr()) as *const u8));
    sched_history_queue(msg_q, msg);
    qdf_list_insert_front((((&raw mut (*(msg_q)).mq_list)) as *mut qdf_list_s), (((&raw mut (*(msg)).node)) as *mut list_head));
    qdf_spin_unlock_irqrestore((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock));
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_mq_get(mut msg_q: *mut scheduler_mq_type) -> *mut scheduler_msg {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_spin_lock_irqsave((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock), ((b"scheduler_mq_get\0".as_ptr()) as *const u8));
    status = qdf_list_remove_front((((&raw mut (*(msg_q)).mq_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    qdf_spin_unlock_irqrestore((((&raw mut (*(msg_q)).mq_lock)) as *mut qdf_spinlock));
    if (((0 as u32)) != (status)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_msg);
    }
    return { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scheduler_msg) };
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_queues_deinit(mut sched_ctx: *mut scheduler_ctx) -> u32 {
    return scheduler_all_queues_deinit(sched_ctx);
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_queues_init(mut sched_ctx: *mut scheduler_ctx) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = scheduler_all_queues_init(sched_ctx);
    if (((0 as u32)) != (status)) {
        scheduler_all_queues_deinit(sched_ctx);
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize the msg queues\0".as_ptr()) as *const u8), ((b"scheduler_queues_init\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Queue init passed\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_core_msg_dup(mut msg: *mut scheduler_msg) -> *mut scheduler_msg {
    let mut dup: *mut scheduler_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_msg);
    '__lbl_dec_queue_count: {
        '__lbl_buffer_full: {
            if ((qdf_atomic_inc_return((((&raw mut (__sched_queue_depth))) as *mut atomic_t))) > ((1000 as i32))) {
                break '__lbl_buffer_full;
            }
            dup = ((qdf_flex_mem_alloc((((&raw mut (sched_pool))) as *mut qdf_flex_mem_pool))) as *mut scheduler_msg);
            if (!(!(dup).is_null())) {
                qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: out of memory\0".as_ptr()) as *const u8), ((b"scheduler_core_msg_dup\0".as_ptr()) as *const u8));
                break '__lbl_dec_queue_count;
            }
            qdf_mem_copy(((dup) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), (((48u64)) as u32));
            qdf_atomic_set((((&raw mut (__sched_dup_fail_count))) as *mut atomic_t), (0 as i32));
            return dup;
        } // label: buffer_full
        if ((qdf_atomic_inc_return((((&raw mut (__sched_dup_fail_count))) as *mut atomic_t))) > ((3000 as i32))) {
        }
    } // label: dec_queue_count
    qdf_atomic_dec((((&raw mut (__sched_queue_depth))) as *mut atomic_t));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_msg);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_msg)
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_core_msg_free(mut msg: *mut scheduler_msg) {
    qdf_flex_mem_free((((&raw mut (sched_pool))) as *mut qdf_flex_mem_pool), ((msg) as *mut core::ffi::c_void));
    qdf_atomic_dec((((&raw mut (__sched_queue_depth))) as *mut atomic_t));
}

// source line 351
unsafe extern "C" fn scheduler_thread_process_queues(mut sch_ctx: *mut scheduler_ctx, mut shutdown: *mut bool) {
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut msg: *mut scheduler_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_msg);
    if (!(!(sch_ctx).is_null())) {
        {
        }
        return;
    }
    i = (0 as i32);
    '__kf_loop_1: while ((i) < ((6 as i32))) {
        if (qdf_atomic_test_bit((16 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0 {
            __qdf_trace_noop((((74 as i32)) as u32), ((b"scheduler thread signaled to shutdown\0".as_ptr()) as *const u8));
            (*(shutdown)) = ((1 as i32)) != 0;
            if (qdf_atomic_test_and_clear_bit((2 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0 {
                if ((*(gp_sched_ctx)).hdd_callback).is_some() {
                    (((*(gp_sched_ctx)).hdd_callback).unwrap_unchecked())();
                }
            }
            break '__kf_loop_1;
        }
        msg = scheduler_mq_get((((((((&raw mut ((*(sch_ctx)).queue_ctx).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset((i) as isize))) as *mut scheduler_mq_type));
        if (!(!(msg).is_null())) {
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            continue '__kf_loop_1;
        }
        if ((*((((&raw mut ((*(sch_ctx)).queue_ctx).scheduler_msg_process_fn)) as *mut Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>)).wrapping_offset((i) as isize))).is_some() {
            (*(sch_ctx)).watchdog_msg_type = (*(msg)).r#type;
            (*(sch_ctx)).watchdog_callback = ((match ((*(msg)).callback) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void);
            sched_history_start(msg);
            qdf_timer_start((((&raw mut (*(sch_ctx)).watchdog_timer)) as *mut __qdf_timer_t), (((*(sch_ctx)).timeout) as i32));
            status = (((*((((&raw mut ((*(sch_ctx)).queue_ctx).scheduler_msg_process_fn)) as *mut Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>)).wrapping_offset((i) as isize))).unwrap_unchecked())(msg);
            qdf_timer_stop((((&raw mut (*(sch_ctx)).watchdog_timer)) as *mut __qdf_timer_t));
            sched_history_stop();
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed processing Qid[%d] message\0".as_ptr()) as *const u8), ((b"scheduler_thread_process_queues\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(sch_ctx)).queue_ctx).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset((i) as isize))).qid);
            }
            scheduler_core_msg_free(msg);
        }
        i = (0 as i32);
    }
    if (qdf_atomic_test_and_clear_bit((2 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0 {
        qdf_spin_lock((((&raw mut (*(sch_ctx)).sch_thread_lock)) as *mut qdf_spinlock), ((b"scheduler_thread_process_queues\0".as_ptr()) as *const u8));
        qdf_event_reset((((&raw mut (*(sch_ctx)).resume_sch_event)) as *mut qdf_evt));
        if ((*(gp_sched_ctx)).hdd_callback).is_some() {
            (((*(gp_sched_ctx)).hdd_callback).unwrap_unchecked())();
        }
        qdf_spin_unlock((((&raw mut (*(sch_ctx)).sch_thread_lock)) as *mut qdf_spinlock));
        qdf_wait_single_event((((&raw mut (*(sch_ctx)).resume_sch_event)) as *mut qdf_evt), (0 as u32));
    }
    return;
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_thread(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut sch_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    let mut retWaitStatus: i32 = 0 as i32;
    let mut shutdown: bool = false;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sch_ctx = ((arg) as *mut scheduler_ctx);
                retWaitStatus = (0 as i32);
                shutdown = ((0 as i32)) != 0;
                if (!(!(arg).is_null())) {
                    {
                    }
                    return (0 as i32);
                }
                qdf_set_user_nice(get_current(), ((((2 as i32)).wrapping_neg()) as i64));
                qdf_event_set((((&raw mut (*(sch_ctx)).sch_start_event)) as *mut qdf_evt));
                __qdf_trace_noop((((74 as i32)) as u32), ((b"scheduler thread %d (%s) starting up\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(get_current())).comm)) as *mut u8));
                '__kf_loop_1: while (!(shutdown)) {
                    retWaitStatus = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(sch_ctx)).sch_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(sch_ctx)).sch_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                    if ((retWaitStatus) == (((512 as i32)).wrapping_neg())) {
                    }
                    qdf_atomic_clear_bit((1 as i32), (((((&raw mut (*(sch_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
                    scheduler_thread_process_queues(sch_ctx, (((&raw mut (shutdown))) as *mut bool));
                }
                __qdf_trace_noop((((74 as i32)) as u32), ((b"Scheduler thread exiting\0".as_ptr()) as *const u8));
                qdf_event_set((((&raw mut (*(sch_ctx)).sch_shutdown)) as *mut qdf_evt));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 471
unsafe extern "C" fn scheduler_flush_single_queue(mut mq: *mut scheduler_mq_type) {
    let mut msg: *mut scheduler_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_msg);
    let mut flush_cb: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32> = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    '__kf_loop_1: while !({ let __v: *mut scheduler_msg = scheduler_mq_get(mq); msg = __v; __v }).is_null() {
        if ((*(msg)).flush_callback).is_some() {
            __qdf_trace_noop((((74 as i32)) as u32), ((b"Calling flush callback; type: %x\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            flush_cb = (*(msg)).flush_callback;
            ((flush_cb).unwrap_unchecked())(msg);
        } else {
            if !((*(msg)).bodyptr).is_null() {
                __qdf_trace_noop((((74 as i32)) as u32), ((b"Freeing scheduler msg bodyptr; type: %x\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
                __qdf_mem_free((*(msg)).bodyptr);
            }
        }
        scheduler_core_msg_free(msg);
    }
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_queues_flush(mut sched_ctx: *mut scheduler_ctx) {
    let mut mq: *mut scheduler_mq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_mq_type);
    let mut i: i32 = 0 as i32;
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Flushing scheduler message queues\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            mq = (((((((&raw mut ((*(sched_ctx)).queue_ctx).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset((i) as isize))) as *mut scheduler_mq_type);
            scheduler_flush_single_queue(mq);
        }
    }
}

