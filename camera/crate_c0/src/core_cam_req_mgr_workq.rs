// ===========================================================================
// LAYER 1: Module Core Logic — cam_req_mgr_workq
// Source: qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_workq.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_workq_get_task(mut workq: *mut cam_req_mgr_core_workq) -> *mut crm_workq_task {
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut flags: u64 = 0 as u64;
    '__lbl_end: {
        task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
        flags = (0 as u64);
        if (!(!(workq).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
        }
        {
            if ((*(workq)).in_irq) != 0 {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(workq)).lock_bh)) as *mut spinlock)));
                }
                {
                }
                {
                }
            } else {
                spin_lock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
            }
        }
        if (list_empty((((((&raw mut ((*(workq)).task).empty_head)) as *mut list_head)) as *const list_head))) != 0 {
            break '__lbl_end;
        }
        task = { {
}
((((((((*((((&raw mut ((*(workq)).task).empty_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crm_workq_task) };
        if !(task).is_null() {
            atomic_sub((1 as i32), (((&raw mut ((*(workq)).task).free_cnt)) as *mut atomic_t));
            list_del_init((((&raw mut (*(task)).entry)) as *mut list_head));
        }
    } // label: end
    {
        if ((*(workq)).in_irq) != 0 {
            spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
        } else {
            spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
        }
    }
    return task;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task)
}

// source line 52
unsafe extern "C" fn cam_req_mgr_workq_put_task(mut task: *mut crm_workq_task) {
    let mut workq: *mut cam_req_mgr_core_workq = (((*(task)).parent) as *mut cam_req_mgr_core_workq);
    let mut flags: u64 = (0 as u64);
    list_del_init((((&raw mut (*(task)).entry)) as *mut list_head));
    (*(task)).cancel = (0 as u8);
    (*(task)).process_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(task)).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        if ((*(workq)).in_irq) != 0 {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(workq)).lock_bh)) as *mut spinlock)));
            }
            {
            }
            {
            }
        } else {
            spin_lock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
        }
    }
    list_add_tail((((&raw mut (*(task)).entry)) as *mut list_head), (((&raw mut ((*(workq)).task).empty_head)) as *mut list_head));
    atomic_add((1 as i32), (((&raw mut ((*(workq)).task).free_cnt)) as *mut atomic_t));
    {
        if ((*(workq)).in_irq) != 0 {
            spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
        } else {
            spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
        }
    }
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_workq_flush(mut workq: *mut cam_req_mgr_core_workq) {
    if (!(!(workq).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_workq_flush\0".as_ptr()) as *const u8), (72 as i32), ((b"workq is null\0".as_ptr()) as *const u8));
 };
        return;
    }
    atomic_set((((&raw mut (*(workq)).flush)) as *mut atomic_t), (1 as i32));
    cancel_work_sync((((&raw mut (*(workq)).work)) as *mut work_struct));
    atomic_set((((&raw mut (*(workq)).flush)) as *mut atomic_t), (0 as i32));
}

// source line 85
unsafe extern "C" fn cam_req_mgr_process_task(mut task: *mut crm_workq_task) -> i32 {
    if (!(!(task).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(task)).process_cb).is_some() {
        (((*(task)).process_cb).unwrap_unchecked())((*(task)).r#priv, (*(task)).payload);
    } else {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_task\0".as_ptr()) as *const u8), (93 as i32), ((b"FATAL:no task handler registered for workq\0".as_ptr()) as *const u8));
 };
    }
    cam_req_mgr_workq_put_task(task);
    return (0 as i32);
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_process_workq(mut w: *mut work_struct) {
    let mut workq: *mut cam_req_mgr_core_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut i: i32 = (0 as i32);
    let mut flags: u64 = (0 as u64);
    let mut sched_start_time: i64 = 0 as i64;
    let mut cb: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(w).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_workq\0".as_ptr()) as *const u8), (113 as i32), ((b"NULL task pointer can not schedule\0".as_ptr()) as *const u8));
 };
        return;
    }
    workq = { {
}
(((((((w) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_workq) };
    '__kf_loop_1: while ((i) < ((2 as i32))) {
        {
            if ((*(workq)).in_irq) != 0 {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(workq)).lock_bh)) as *mut spinlock)));
                }
                {
                }
                {
                }
            } else {
                spin_lock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
            }
        }
        '__kf_loop_2: while (!((list_empty((((((((((&raw mut ((*(workq)).task).process_head)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0)) {
            task = { {
}
((((((((*((((((((&raw mut ((*(workq)).task).process_head)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crm_workq_task) };
            cb = ((match ((*(task)).process_cb) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void);
            cam_common_util_thread_switch_delay_detect((((&raw mut (*(workq)).workq_name)) as *mut u8), ((b"schedule\0".as_ptr()) as *const u8), cb, (*(task)).task_scheduled_ts, (((5 as i32)) as u32));
            sched_start_time = ktime_get();
            atomic_sub((1 as i32), (((&raw mut ((*(workq)).task).pending_cnt)) as *mut atomic_t));
            list_del_init((((&raw mut (*(task)).entry)) as *mut list_head));
            {
                if ((*(workq)).in_irq) != 0 {
                    spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
                } else {
                    spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
                }
            }
            if core::hint::likely((!((atomic_read((((((&raw mut (*(workq)).flush)) as *mut atomic_t)) as *const atomic_t))) != 0))) {
                cam_req_mgr_process_task(task);
            }
            cam_common_util_thread_switch_delay_detect((((&raw mut (*(workq)).workq_name)) as *mut u8), ((b"execution\0".as_ptr()) as *const u8), cb, sched_start_time, (((5 as i32)) as u32));
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_workq\0".as_ptr()) as *const u8), (140 as i32), ((b"processed task %pK free_cnt %d\0".as_ptr()) as *const u8), task, atomic_read((((((&raw mut ((*(workq)).task).free_cnt)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
            {
                if ((*(workq)).in_irq) != 0 {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(workq)).lock_bh)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                } else {
                    spin_lock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
                }
            }
        }
        {
            if ((*(workq)).in_irq) != 0 {
                spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
            } else {
                spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_workq_enqueue_task(mut task: *mut crm_workq_task, mut r#priv: *mut core::ffi::c_void, mut prio: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut workq: *mut cam_req_mgr_core_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq);
    let mut flags: u64 = 0 as u64;
    '__lbl_abort: {
        rc = (0 as i32);
        workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq);
        flags = (0 as u64);
        if (!(!(task).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_workq_enqueue_task\0".as_ptr()) as *const u8), (156 as i32), ((b"NULL task pointer can not schedule\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        workq = (((*(task)).parent) as *mut cam_req_mgr_core_workq);
        if (!(!(workq).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_workq_enqueue_task\0".as_ptr()) as *const u8), (161 as i32), ((b"NULL workq pointer suspect mem corruption\0".as_ptr()) as *const u8));
 };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((((*(task)).cancel) as i32)) == ((1 as i32)))) || ((atomic_read((((((&raw mut (*(workq)).flush)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            rc = (0 as i32);
            break '__lbl_abort;
        }
        (*(task)).r#priv = r#priv;
        (*(task)).priority = (if ((((prio) < ((2 as i32)))) && (((prio) >= ((0 as i32))))) { prio } else { (0 as i32) });
        (*(task)).task_scheduled_ts = ktime_get();
        {
            if ((*(workq)).in_irq) != 0 {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(workq)).lock_bh)) as *mut spinlock)));
                }
                {
                }
                {
                }
            } else {
                spin_lock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
            }
        }
        if (!(!((*(workq)).job).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            {
                if ((*(workq)).in_irq) != 0 {
                    spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
                } else {
                    spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
                }
            }
            break '__lbl_abort;
        }
        list_add_tail((((&raw mut (*(task)).entry)) as *mut list_head), (((((((&raw mut ((*(workq)).task).process_head)) as *mut list_head)).wrapping_offset(((*(task)).priority) as isize))) as *mut list_head));
        atomic_add((1 as i32), (((&raw mut ((*(workq)).task).pending_cnt)) as *mut atomic_t));
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_workq_enqueue_task\0".as_ptr()) as *const u8), (187 as i32), ((b"enq task %pK pending_cnt %d\0".as_ptr()) as *const u8), task, atomic_read((((((&raw mut ((*(workq)).task).pending_cnt)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
        queue_work((*(workq)).job, (((&raw mut (*(workq)).work)) as *mut work_struct));
        {
            if ((*(workq)).in_irq) != 0 {
                spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
            } else {
                spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
            }
        }
        return rc;
    } // label: abort
    cam_req_mgr_workq_put_task(task);
    { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_workq_enqueue_task\0".as_ptr()) as *const u8), (195 as i32), ((b"task aborted and queued back to pool\0".as_ptr()) as *const u8));
 };
    return rc;
    0 as i32
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_workq_create(mut name: *mut u8, mut num_tasks: i32, mut workq: *mut *mut cam_req_mgr_core_workq, mut in_irq: u32, mut flags: i32, mut func: Option<unsafe extern "C" fn(*mut work_struct)>) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut wq_flags: i32 = (0 as i32);
    let mut max_active_tasks: i32 = (0 as i32);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut crm_workq: *mut cam_req_mgr_core_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq);
    let mut buf: [u8; 128] = [99u8, 114u8, 109u8, 95u8, 119u8, 111u8, 114u8, 107u8, 113u8, 45u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    if (!(!((*(workq))).is_null())) {
        crm_workq = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((288u64), (3264 as u32), ((b"cam_req_mgr_workq_create\0".as_ptr()) as *const u8), (210 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((288u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((288u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_core_workq);
        if ((crm_workq) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq))) {
            return ((12 as i32)).wrapping_neg();
        }
        { let __old = wq_flags; let __nv = (__old | ((2 as i32))); wq_flags = __nv; __nv };
        if (((flags) & ((1 as i32)))) != 0 {
            { let __old = wq_flags; let __nv = (__old | ((16 as i32))); wq_flags = __nv; __nv };
        }
        if (((flags) & ((2 as i32)))) != 0 {
            max_active_tasks = (1 as i32);
        }
        strlcat((((&raw mut (buf))) as *mut u8), ((name) as *const u8), (128u64));
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_workq_create\0".as_ptr()) as *const u8), (222 as i32), ((b"create workque crm_workq-%s\0".as_ptr()) as *const u8), name);
 };
}
 };
        (*(crm_workq)).job = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof((((((&raw mut (buf))) as *mut u8)) as *const u8), ((wq_flags) as u32), max_active_tasks, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    {
    }
} else {
    _res = alloc_workqueue_noprof((((((&raw mut (buf))) as *mut u8)) as *const u8), ((wq_flags) as u32), max_active_tasks, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}
_res } };
        if (!(!((*(crm_workq)).job).is_null())) {
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((crm_workq) as *const core::ffi::c_void)); } } else { { kvfree(((crm_workq) as *const core::ffi::c_void)); } });
            return ((12 as i32)).wrapping_neg();
        }
        sized_strscpy((((&raw mut (*(crm_workq)).workq_name)) as *mut u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), (128 as u64));
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*(crm_workq)).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(crm_workq)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(crm_workq)).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(crm_workq)).work)) as *mut work_struct))).func = func;
            }
        }
        {
            spinlock_check((((&raw mut (*(crm_workq)).lock_bh)) as *mut spinlock));
            (*((((&raw mut (*(crm_workq)).lock_bh)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_workq_create\0".as_ptr()) as *const u8), (235 as i32), ((b"LOCK_DBG workq %s lock %pK\0".as_ptr()) as *const u8), name, (((&raw mut (*(crm_workq)).lock_bh)) as *mut spinlock));
 };
}
 };
        atomic_set((((&raw mut ((*(crm_workq)).task).pending_cnt)) as *mut atomic_t), (0 as i32));
        atomic_set((((&raw mut ((*(crm_workq)).task).free_cnt)) as *mut atomic_t), (0 as i32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                INIT_LIST_HEAD((((((((&raw mut ((*(crm_workq)).task).process_head)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head));
            }
        }
        INIT_LIST_HEAD((((&raw mut ((*(crm_workq)).task).empty_head)) as *mut list_head));
        atomic_set((((&raw mut (*(crm_workq)).flush)) as *mut atomic_t), (0 as i32));
        (*(crm_workq)).in_irq = in_irq;
        ((*(crm_workq)).task).num_task = ((num_tasks) as u32);
        ((*(crm_workq)).task).pool = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((((*(crm_workq)).task).num_task) as u64)).wrapping_mul((72u64))), (3264 as u32), ((b"cam_req_mgr_workq_create\0".as_ptr()) as *const u8), (247 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((((*(crm_workq)).task).num_task) as u64)).wrapping_mul((72u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((((*(crm_workq)).task).num_task) as u64)).wrapping_mul((72u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((((*(crm_workq)).task).num_task) as u64), (72u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((((*(crm_workq)).task).num_task) as u64), (72u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut crm_workq_task);
        if (!(!(((*(crm_workq)).task).pool).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_workq_create\0".as_ptr()) as *const u8), (251 as i32), ((b"Insufficient memory %zu\0".as_ptr()) as *const u8), (((72u64)).wrapping_mul(((((*(crm_workq)).task).num_task) as u64))));
 };
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((crm_workq) as *const core::ffi::c_void)); } } else { { kvfree(((crm_workq) as *const core::ffi::c_void)); } });
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(crm_workq)).task).num_task))) { break '__kf_loop_2; }
                task = ((((((*(crm_workq)).task).pool).wrapping_offset((i) as isize))) as *mut crm_workq_task);
                (*(task)).parent = ((crm_workq) as *mut core::ffi::c_void);
                INIT_LIST_HEAD((((&raw mut (*(task)).entry)) as *mut list_head));
                cam_req_mgr_workq_put_task(task);
            }
        }
        (*(workq)) = crm_workq;
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_workq_create\0".as_ptr()) as *const u8), (265 as i32), ((b"free tasks %d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut ((*(crm_workq)).task).free_cnt)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
    }
    return (0 as i32);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_workq_destroy(mut crm_workq: *mut *mut cam_req_mgr_core_workq) {
    let mut flags: u64 = (0 as u64);
    let mut job: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut workq: *mut cam_req_mgr_core_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq);
    let mut i: i32 = 0 as i32;
    if ((!(crm_workq).is_null()) && (!((*(crm_workq))).is_null())) {
        workq = (*(crm_workq));
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_workq_destroy\0".as_ptr()) as *const u8), (280 as i32), ((b"destroy workque %s\0".as_ptr()) as *const u8), (((&raw mut (*(workq)).workq_name)) as *mut u8));
 };
}
 };
        {
            if ((*(workq)).in_irq) != 0 {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(workq)).lock_bh)) as *mut spinlock)));
                }
                {
                }
                {
                }
            } else {
                spin_lock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
            }
        }
        atomic_set((((&raw mut (*(workq)).flush)) as *mut atomic_t), (1 as i32));
        if !((*(workq)).job).is_null() {
            job = (*(workq)).job;
            (*(workq)).job = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
            {
                if ((*(workq)).in_irq) != 0 {
                    spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
                } else {
                    spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
                }
            }
            destroy_workqueue(job);
            {
                if ((*(workq)).in_irq) != 0 {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(workq)).lock_bh)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                } else {
                    spin_lock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
                }
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(((*(workq)).task).pool).wrapping_offset(((0 as i32)) as isize))).payload) as *const core::ffi::c_void)); } } else { { kvfree(((((*(((*(workq)).task).pool).wrapping_offset(((0 as i32)) as isize))).payload) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(workq)).task).pool) as *const core::ffi::c_void)); } } else { { kvfree(((((*(workq)).task).pool) as *const core::ffi::c_void)); } });
        INIT_LIST_HEAD((((&raw mut ((*(workq)).task).empty_head)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                INIT_LIST_HEAD((((((((&raw mut ((*(workq)).task).process_head)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head));
            }
        }
        (*(crm_workq)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq);
        {
            if ((*(workq)).in_irq) != 0 {
                spin_unlock_irqrestore((((&raw mut (*(workq)).lock_bh)) as *mut spinlock), flags);
            } else {
                spin_unlock_bh((((&raw mut (*(workq)).lock_bh)) as *mut spinlock));
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((workq) as *const core::ffi::c_void)); } } else { { kvfree(((workq) as *const core::ffi::c_void)); } });
    }
}

