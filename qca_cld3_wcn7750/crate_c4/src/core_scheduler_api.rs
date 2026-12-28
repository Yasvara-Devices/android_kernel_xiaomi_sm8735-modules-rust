// ===========================================================================
// LAYER 1: Module Core Logic — scheduler_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/scheduler/src/scheduler_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_scheduler_post_message_debug: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad scheduler_post_message_debug ; .previous");

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_disable() -> u32 {
    let mut sched_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Disabling Scheduler\0".as_ptr()) as *const u8));
    sched_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(!((*(sched_ctx)).sch_thread).is_null())) {
        __qdf_trace_noop((((74 as i32)) as u32), ((b"Scheduler already disabled\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_atomic_set_bit((16 as i32), (((((&raw mut (*(sched_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
    qdf_atomic_set_bit((1 as i32), (((((&raw mut (*(sched_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
    __wake_up((((&raw mut (*(sched_ctx)).sch_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    qdf_wait_single_event((((&raw mut (*(sched_ctx)).sch_shutdown)) as *mut qdf_evt), (0 as u32));
    (*(sched_ctx)).sch_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    scheduler_queues_flush(sched_ctx);
    return (0 as u32);
}

// source line 62
#[inline(always)]
unsafe extern "C" fn scheduler_watchdog_notify(mut sched: *mut scheduler_ctx) {
    let mut symbol: [u8; 666] = core::mem::zeroed::<[u8; 666]>();
    if !((*(sched)).watchdog_callback).is_null() {
        qdf_sprint_symbol((((&raw mut (symbol))) as *mut u8), (*(sched)).watchdog_callback);
    }
    qdf_trace_msg((((74 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Callback %s (type 0x%x) exceeded its allotted time of %ds\0".as_ptr()) as *const u8), ((b"scheduler_watchdog_notify\0".as_ptr()) as *const u8), (if !((*(sched)).watchdog_callback).is_null() { (((&raw mut (symbol))) as *mut u8) } else { ((b"<null>\0".as_ptr()) as *mut u8) }), (((*(sched)).watchdog_msg_type) as i32), { let __a: u32 = (*(sched)).timeout; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
}

// source line 75
unsafe extern "C" fn scheduler_watchdog_timeout(mut arg: *mut core::ffi::c_void) {
    let mut sched: *mut scheduler_ctx = ((arg) as *mut scheduler_ctx);
    if qdf_is_recovering() {
        __qdf_trace_noop((((74 as i32)) as u32), ((b"Recovery is in progress ignore timeout\0".as_ptr()) as *const u8));
        return;
    }
    scheduler_watchdog_notify(sched);
    if !((*(sched)).sch_thread).is_null() {
        qdf_print_thread_trace((*(sched)).sch_thread);
    }
    if (qdf_atomic_test_bit((16 as i32), (((((&raw mut (*(sched)).sch_event_flag)) as *mut u64)) as *mut u64))) != 0 {
        return;
    }
    qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Triggering self recovery on sheduler timeout\0".as_ptr()) as *const u8), ((b"scheduler_watchdog_timeout\0".as_ptr()) as *const u8));
    __qdf_trigger_self_recovery((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((30 as i32)) as u32), ((b"scheduler_watchdog_timeout\0".as_ptr()) as *const u8), (((93 as i32)) as u32));
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_enable() -> u32 {
    let mut sched_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enabling Scheduler\0".as_ptr()) as *const u8));
    sched_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_atomic_clear_bit((16 as i32), (((((&raw mut (*(sched_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
    qdf_atomic_clear_bit((1 as i32), (((((&raw mut (*(sched_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
    (*(sched_ctx)).sch_thread = qdf_create_thread(Some(scheduler_thread), ((sched_ctx) as *mut core::ffi::c_void), ((b"scheduler_thread\0".as_ptr()) as *mut u8));
    if (!(!((*(sched_ctx)).sch_thread).is_null())) {
        qdf_trace_msg((((74 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to create scheduler thread\0".as_ptr()) as *const u8), ((b"scheduler_enable\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Scheduler thread created\0".as_ptr()) as *const u8));
    qdf_wake_up_process((*(sched_ctx)).sch_thread);
    qdf_wait_single_event((((&raw mut (*(sched_ctx)).sch_start_event)) as *mut qdf_evt), (0 as u32));
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Scheduler thread started\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_init() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut sched_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_ctx_destroy: {
        '__lbl_queues_deinit: {
            '__lbl_start_event_destroy: {
                '__lbl_shutdown_event_destroy: {
                    __qdf_trace_noop((((74 as i32)) as u32), ((b"Initializing Scheduler\0".as_ptr()) as *const u8));
                    status = scheduler_create_ctx();
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((74 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to create context; status:%d\0".as_ptr()) as *const u8), ((b"scheduler_init\0".as_ptr()) as *const u8), status);
                        return status;
                    }
                    sched_ctx = scheduler_get_context();
                    {
                        if (!(!(sched_ctx).is_null())) {
                        }
                    }
                    if (!(!(sched_ctx).is_null())) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_ctx_destroy;
                    }
                    status = scheduler_queues_init(sched_ctx);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((74 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to init queues; status:%d\0".as_ptr()) as *const u8), ((b"scheduler_init\0".as_ptr()) as *const u8), status);
                        break '__lbl_ctx_destroy;
                    }
                    status = qdf_event_create((((&raw mut (*(sched_ctx)).sch_start_event)) as *mut qdf_evt));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((74 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to create start event; status:%d\0".as_ptr()) as *const u8), ((b"scheduler_init\0".as_ptr()) as *const u8), status);
                        break '__lbl_queues_deinit;
                    }
                    status = qdf_event_create((((&raw mut (*(sched_ctx)).sch_shutdown)) as *mut qdf_evt));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((74 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to create shutdown event; status:%d\0".as_ptr()) as *const u8), ((b"scheduler_init\0".as_ptr()) as *const u8), status);
                        break '__lbl_start_event_destroy;
                    }
                    status = qdf_event_create((((&raw mut (*(sched_ctx)).resume_sch_event)) as *mut qdf_evt));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((74 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to create resume event; status:%d\0".as_ptr()) as *const u8), ((b"scheduler_init\0".as_ptr()) as *const u8), status);
                        break '__lbl_shutdown_event_destroy;
                    }
                    qdf_spinlock_create((((&raw mut (*(sched_ctx)).sch_thread_lock)) as *mut qdf_spinlock), ((b"scheduler_init\0".as_ptr()) as *const u8), (176 as i32));
                    {
                        __init_waitqueue_head((((&raw mut (*(sched_ctx)).sch_wait_queue)) as *mut wait_queue_head), ((b"&sched_ctx->sch_wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    (*(sched_ctx)).sch_event_flag = (0 as u64);
                    (*(sched_ctx)).timeout = (((10000 as i32)) as u32);
                    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(sched_ctx)).watchdog_timer)) as *mut __qdf_timer_t), Some(scheduler_watchdog_timeout), ((sched_ctx) as *mut core::ffi::c_void), (0 as u32));
                    qdf_register_mc_timer_callback(Some(scheduler_mc_timer_callback));
                    return (0 as u32);
                } // label: shutdown_event_destroy
                qdf_event_destroy((((&raw mut (*(sched_ctx)).sch_shutdown)) as *mut qdf_evt));
            } // label: start_event_destroy
            qdf_event_destroy((((&raw mut (*(sched_ctx)).sch_start_event)) as *mut qdf_evt));
        } // label: queues_deinit
        scheduler_queues_deinit(sched_ctx);
    } // label: ctx_destroy
    scheduler_destroy_ctx();
    return status;
    0 as u32
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut sched_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Deinitializing Scheduler\0".as_ptr()) as *const u8));
    sched_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_timer_free((((&raw mut (*(sched_ctx)).watchdog_timer)) as *mut __qdf_timer_t));
    qdf_spinlock_destroy((((&raw mut (*(sched_ctx)).sch_thread_lock)) as *mut qdf_spinlock));
    qdf_event_destroy((((&raw mut (*(sched_ctx)).resume_sch_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(sched_ctx)).sch_shutdown)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(sched_ctx)).sch_start_event)) as *mut qdf_evt));
    status = scheduler_queues_deinit(sched_ctx);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deinit queues; status:%d\0".as_ptr()) as *const u8), ((b"scheduler_deinit\0".as_ptr()) as *const u8), status);
    }
    status = scheduler_destroy_ctx();
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy context; status:%d\0".as_ptr()) as *const u8), ((b"scheduler_deinit\0".as_ptr()) as *const u8), status);
    }
    return (0 as u32);
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_post_msg_by_priority(mut qid: u32, mut msg: *mut scheduler_msg, mut is_high_priority: bool) -> u32 {
    let mut qidx: u8 = 0 as u8;
    let mut target_mq: *mut scheduler_mq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_mq_type);
    let mut queue_msg: *mut scheduler_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_msg);
    let mut sched_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    let mut src_id: u16 = 0 as u16;
    let mut dest_id: u16 = 0 as u16;
    let mut que_id: u16 = 0 as u16;
    {
        if (!(!(msg).is_null())) {
        }
    }
    if (!(!(msg).is_null())) {
        return (((4 as i32)) as u32);
    }
    sched_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(!((*(sched_ctx)).sch_thread).is_null())) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot post message; scheduler thread is stopped\0".as_ptr()) as *const u8), ((b"scheduler_post_msg_by_priority\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((((*(msg)).reserved) as i32)) != ((0 as i32)))) && ((((((*(msg)).reserved) as i32)) != ((64206 as i32))))) {
        {
        }
        return (((16 as i32)) as u32);
    }
    dest_id = ((((((qid) >> (((10 as i32)) as u32))) & ((((1023 as i32)) as u32)))) as u16);
    src_id = ((((((qid) >> (((20 as i32)) as u32))) & ((((1023 as i32)) as u32)))) as u16);
    que_id = ((((qid) & ((((1023 as i32)) as u32)))) as u16);
    if ((((((((que_id) as i32)) >= ((167 as i32)))) || (((((src_id) as i32)) >= ((167 as i32)))))) || (((((dest_id) as i32)) >= ((167 as i32))))) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Src_id/Dest_id invalid, cannot post message\0".as_ptr()) as *const u8), ((b"scheduler_post_msg_by_priority\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((54 as i32)) == (((que_id) as i32))) {
        (*(msg)).callback = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
        que_id = (((73 as i32)) as u16);
    }
    qdf_mtrace(((src_id) as u32), ((dest_id) as u32), (*(msg)).r#type, (((255 as i32)) as u8), (0 as u32));
    qidx = (*((((&raw mut ((*(sched_ctx)).queue_ctx).scheduler_msg_qid_to_qidx)) as *mut u8)).wrapping_offset((que_id) as isize));
    if ((((qidx) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scheduler is deinitialized ignore msg\0".as_ptr()) as *const u8), ((b"scheduler_post_msg_by_priority\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*((((&raw mut ((*(sched_ctx)).queue_ctx).scheduler_msg_process_fn)) as *mut Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>)).wrapping_offset((qidx) as isize))).is_some())) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered for qid[%d]\0".as_ptr()) as *const u8), ((b"scheduler_post_msg_by_priority\0".as_ptr()) as *const u8), ((que_id) as i32));
        return (((16 as i32)) as u32);
    }
    target_mq = (((((((&raw mut ((*(sched_ctx)).queue_ctx).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset((qidx) as isize))) as *mut scheduler_mq_type);
    queue_msg = scheduler_core_msg_dup(msg);
    if (!(!(queue_msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    if is_high_priority {
        scheduler_mq_put_front(target_mq, queue_msg);
    } else {
        scheduler_mq_put(target_mq, queue_msg);
    }
    qdf_atomic_set_bit((1 as i32), (((((&raw mut (*(sched_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
    __wake_up((((&raw mut (*(sched_ctx)).sch_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_register_module(mut qid: u32, mut callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>) -> u32 {
    let mut ctx: *mut scheduler_mq_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_mq_ctx);
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((((*(sched_ctx)).sch_last_qidx) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Already registered max %d no of message queues\0".as_ptr()) as *const u8), ((b"scheduler_register_module\0".as_ptr()) as *const u8), (6 as i32));
        return (((16 as i32)) as u32);
    }
    ctx = (((&raw mut (*(sched_ctx)).queue_ctx)) as *mut scheduler_mq_ctx);
    (*((((&raw mut (*(ctx)).scheduler_msg_qid_to_qidx)) as *mut u8)).wrapping_offset((qid) as isize)) = (*(sched_ctx)).sch_last_qidx;
    ((*((((&raw mut (*(ctx)).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset(((*(sched_ctx)).sch_last_qidx) as isize))).qid = qid;
    (*((((&raw mut (*(ctx)).scheduler_msg_process_fn)) as *mut Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>)).wrapping_offset(((*(sched_ctx)).sch_last_qidx) as isize)) = callback;
    { let __lp = ((&raw mut (*(sched_ctx)).sch_last_qidx)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_deregister_module(mut qid: u32) -> u32 {
    let mut ctx: *mut scheduler_mq_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_mq_ctx);
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    let mut qidx: u8 = 0 as u8;
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    ctx = (((&raw mut (*(sched_ctx)).queue_ctx)) as *mut scheduler_mq_ctx);
    qidx = (*((((&raw mut (*(ctx)).scheduler_msg_qid_to_qidx)) as *mut u8)).wrapping_offset((qid) as isize));
    (*((((&raw mut (*(ctx)).scheduler_msg_process_fn)) as *mut Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>)).wrapping_offset((qidx) as isize)) = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    { let __lp = ((&raw mut (*(sched_ctx)).sch_last_qidx)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (*((((&raw mut (*(ctx)).scheduler_msg_qid_to_qidx)) as *mut u8)).wrapping_offset((qidx) as isize)) = (((6 as i32)) as u8);
    __qdf_trace_noop((((74 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_resume() {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    if !(sched_ctx).is_null() {
        qdf_event_set((((&raw mut (*(sched_ctx)).resume_sch_event)) as *mut qdf_evt));
    }
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_register_hdd_suspend_callback(mut callback: Option<unsafe extern "C" fn()>) {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    if !(sched_ctx).is_null() {
        (*(sched_ctx)).hdd_callback = callback;
    }
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_wake_up_controller_thread() {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    if !(sched_ctx).is_null() {
        __wake_up((((&raw mut (*(sched_ctx)).sch_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_set_event_mask(mut event_mask: u32) {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    if !(sched_ctx).is_null() {
        qdf_atomic_set_bit(((event_mask) as i32), (((((&raw mut (*(sched_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
    }
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_clear_event_mask(mut event_mask: u32) {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    if !(sched_ctx).is_null() {
        qdf_atomic_clear_bit(((event_mask) as i32), (((((&raw mut (*(sched_ctx)).sch_event_flag)) as *mut u64)) as *mut u64));
    }
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_target_if_mq_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    let mut target_if_msg_handler: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32> = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    {
        if (!(!(msg).is_null())) {
        }
    }
    if (!(!(msg).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    target_if_msg_handler = (*(msg)).callback;
    if (!((target_if_msg_handler).is_some())) {
        status = (((*(sched_ctx)).legacy_wma_handler).unwrap_unchecked())(msg);
    } else {
        status = ((target_if_msg_handler).unwrap_unchecked())(msg);
    }
    return status;
}

// source line 444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_os_if_mq_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut os_if_msg_handler: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32> = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    {
        if (!(!(msg).is_null())) {
        }
    }
    if (!(!(msg).is_null())) {
        return (((16 as i32)) as u32);
    }
    os_if_msg_handler = (*(msg)).callback;
    {
        if (!((os_if_msg_handler).is_some())) {
        }
    }
    if (!((os_if_msg_handler).is_some())) {
        return (((16 as i32)) as u32);
    }
    ((os_if_msg_handler).unwrap_unchecked())(msg);
    return (0 as u32);
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_qdf_mc_timer_init(mut timer_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut data: *mut core::ffi::c_void) -> *mut sched_qdf_mc_timer_cb_wrapper {
    let mut wrapper_ptr: *mut sched_qdf_mc_timer_cb_wrapper = ((__qdf_mem_malloc((16u64), ((b"scheduler_qdf_mc_timer_init\0".as_ptr()) as *const u8), (((469 as i32)) as u32))) as *mut sched_qdf_mc_timer_cb_wrapper);
    if (!(!(wrapper_ptr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sched_qdf_mc_timer_cb_wrapper);
    }
    (*(wrapper_ptr)).timer_callback = timer_callback;
    (*(wrapper_ptr)).data = data;
    return wrapper_ptr;
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_qdf_mc_timer_deinit_return_data_ptr(mut wrapper_ptr: *mut sched_qdf_mc_timer_cb_wrapper) -> *mut core::ffi::c_void {
    let mut data_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(wrapper_ptr).is_null())) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pointer to wrapper ptr is NULL\0".as_ptr()) as *const u8), ((b"scheduler_qdf_mc_timer_deinit_return_data_ptr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    data_ptr = (*(wrapper_ptr)).data;
    __qdf_mem_free(((wrapper_ptr) as *mut core::ffi::c_void));
    return data_ptr;
}

// source line 493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_qdf_mc_timer_callback_t_wrapper(mut msg: *mut scheduler_msg) -> u32 {
    let mut mc_timer_wrapper: *mut sched_qdf_mc_timer_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sched_qdf_mc_timer_cb_wrapper);
    let mut timer_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    '__lbl_sched_qdf_mc_timer_err: {
        mc_timer_wrapper = (((*(msg)).bodyptr) as *mut sched_qdf_mc_timer_cb_wrapper);
        if (!(!(mc_timer_wrapper).is_null())) {
            qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL mc_timer_wrapper from msg body\0".as_ptr()) as *const u8), ((b"scheduler_qdf_mc_timer_callback_t_wrapper\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        timer_cb = (*(mc_timer_wrapper)).timer_callback;
        {
            if (!((timer_cb).is_some())) {
            }
        }
        if (!((timer_cb).is_some())) {
            break '__lbl_sched_qdf_mc_timer_err;
        }
        ((timer_cb).unwrap_unchecked())((*(mc_timer_wrapper)).data);
        __qdf_mem_free(((mc_timer_wrapper) as *mut core::ffi::c_void));
        return (0 as u32);
    } // label: sched_qdf_mc_timer_err
    qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get timer cb is NULL\0".as_ptr()) as *const u8), ((b"scheduler_qdf_mc_timer_callback_t_wrapper\0".as_ptr()) as *const u8));
    __qdf_mem_free(((mc_timer_wrapper) as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_timer_q_mq_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    let mut sched_mc_timer_callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32> = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    {
        if (!(!(msg).is_null())) {
        }
    }
    if (!(!(msg).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((((((*(msg)).reserved) as i32)) != ((64206 as i32)))) || ((((((*(msg)).r#type) as i32)) != ((0 as i32))))) {
        return (((*(sched_ctx)).legacy_sys_handler).unwrap_unchecked())(msg);
    }
    sched_mc_timer_callback = (*(msg)).callback;
    {
        if (!((sched_mc_timer_callback).is_some())) {
        }
    }
    if (!((sched_mc_timer_callback).is_some())) {
        return (((16 as i32)) as u32);
    }
    return ((sched_mc_timer_callback).unwrap_unchecked())(msg);
}

// source line 546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_mlme_mq_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut mlme_msg_handler: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32> = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    {
        if (!(!(msg).is_null())) {
        }
    }
    if (!(!(msg).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlme_msg_handler = (*(msg)).callback;
    {
        if (!((mlme_msg_handler).is_some())) {
        }
    }
    if (!((mlme_msg_handler).is_some())) {
        return (((16 as i32)) as u32);
    }
    ((mlme_msg_handler).unwrap_unchecked())(msg);
    return (0 as u32);
}

// source line 565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_scan_mq_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut scan_q_msg_handler: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32> = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    {
        if (!(!(msg).is_null())) {
        }
    }
    if (!(!(msg).is_null())) {
        return (((16 as i32)) as u32);
    }
    scan_q_msg_handler = (*(msg)).callback;
    {
        if (!((scan_q_msg_handler).is_some())) {
        }
    }
    if (!((scan_q_msg_handler).is_some())) {
        return (((16 as i32)) as u32);
    }
    ((scan_q_msg_handler).unwrap_unchecked())(msg);
    return (0 as u32);
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_set_watchdog_timeout(mut timeout: u32) {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return;
    }
    (*(sched_ctx)).timeout = timeout;
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_register_wma_legacy_handler(mut wma_callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>) -> u32 {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(sched_ctx)).legacy_wma_handler = wma_callback;
    return (0 as u32);
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_register_sys_legacy_handler(mut sys_callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>) -> u32 {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(sched_ctx)).legacy_sys_handler = sys_callback;
    return (0 as u32);
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_deregister_wma_legacy_handler() -> u32 {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(sched_ctx)).legacy_wma_handler = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    return (0 as u32);
}

// source line 636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_deregister_sys_legacy_handler() -> u32 {
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    {
        if (!(!(sched_ctx).is_null())) {
        }
    }
    if (!(!(sched_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(sched_ctx)).legacy_sys_handler = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    return (0 as u32);
}

// source line 649
unsafe extern "C" fn scheduler_msg_flush_mc(mut msg: *mut scheduler_msg) -> u32 {
    scheduler_qdf_mc_timer_deinit_return_data_ptr((((*(msg)).bodyptr) as *mut sched_qdf_mc_timer_cb_wrapper));
    return (0 as u32);
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_mc_timer_callback(mut timer: *mut qdf_mc_timer_s) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    let mut mc_timer_wrapper: *mut sched_qdf_mc_timer_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sched_qdf_mc_timer_cb_wrapper);
    let mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    let mut user_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut r#type: u32 = (0 as u32);
    {
        if (!(!(timer).is_null())) {
        }
    }
    if (!(!(timer).is_null())) {
        return;
    }
    (*(timer)).timer_end_jiffies = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    qdf_spin_lock_irqsave((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"scheduler_mc_timer_callback\0".as_ptr()) as *const u8));
    match (((*(timer)).state) as i128) {
        20 => '__kf_sw_1: {
            (*(timer)).state = (((19 as i32)) as u32);
            status = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            status = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            status = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(timer)).state = (((19 as i32)) as u32);
            callback = (*(timer)).callback;
            user_data = (*(timer)).user_data;
            r#type = (*(timer)).r#type;
            status = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            status = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((74 as i32)) as u32), ((b"MC timer fired but is not running; skip callback\0".as_ptr()) as *const u8));
        return;
    }
    qdf_try_allowing_sleep(r#type);
    {
        if (!((callback).is_some())) {
        }
    }
    if (!((callback).is_some())) {
        return;
    }
    mc_timer_wrapper = scheduler_qdf_mc_timer_init(callback, user_data);
    if (!(!(mc_timer_wrapper).is_null())) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate sched_qdf_mc_timer_cb_wrapper\0".as_ptr()) as *const u8), ((b"scheduler_mc_timer_callback\0".as_ptr()) as *const u8));
        return;
    }
    (msg).r#type = (0 as u16);
    (msg).reserved = (((64206 as i32)) as u16);
    (msg).callback = Some(scheduler_qdf_mc_timer_callback_t_wrapper);
    (msg).bodyptr = ((mc_timer_wrapper) as *mut core::ffi::c_void);
    (msg).bodyval = (0 as u32);
    (msg).flush_callback = Some(scheduler_msg_flush_mc);
    status = scheduler_post_message_debug((((74 as i32)) as u32), (((74 as i32)) as u32), (((55 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (745 as i32), ((b"scheduler_mc_timer_callback\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not enqueue timer to timer queue\0".as_ptr()) as *const u8), ((b"scheduler_mc_timer_callback\0".as_ptr()) as *const u8));
        __qdf_mem_free(((mc_timer_wrapper) as *mut core::ffi::c_void));
    }
}

// source line 752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_get_queue_size(mut qid: u32, mut size: *mut u32) -> u32 {
    let mut qidx: u8 = 0 as u8;
    let mut target_mq: *mut scheduler_mq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_mq_type);
    let mut sched_ctx: *mut scheduler_ctx = scheduler_get_context();
    if (!(!(sched_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (((((54 as i32)) as u32)) == (qid)) {
        qid = (((73 as i32)) as u32);
    }
    qidx = (*((((&raw mut ((*(sched_ctx)).queue_ctx).scheduler_msg_qid_to_qidx)) as *mut u8)).wrapping_offset((qid) as isize));
    if ((((qidx) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scheduler is deinitialized\0".as_ptr()) as *const u8), ((b"scheduler_get_queue_size\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    target_mq = (((((((&raw mut ((*(sched_ctx)).queue_ctx).sch_msg_q)) as *mut scheduler_mq_type)).wrapping_offset((qidx) as isize))) as *mut scheduler_mq_type);
    (*(size)) = qdf_list_size((((&raw mut (*(target_mq)).mq_list)) as *mut qdf_list_s));
    return (0 as u32);
}

// source line 779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scheduler_post_message_debug(mut src_id: u32, mut dest_id: u32, mut que_id: u32, mut msg: *mut scheduler_msg, mut line: i32, mut func: *const u8) -> u32 {
    let mut status: u32 = scheduler_post_msg(((((que_id) | (((dest_id) << (((10 as i32)) as u32))))) | (((src_id) << (((20 as i32)) as u32)))), msg);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((74 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't post from %d to %d - called from %d, %s\0".as_ptr()) as *const u8), ((b"scheduler_post_message_debug\0".as_ptr()) as *const u8), src_id, dest_id, line, func);
    }
    return status;
}

