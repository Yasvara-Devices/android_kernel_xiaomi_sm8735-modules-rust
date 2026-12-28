// ===========================================================================
// LAYER 1: Module Core Logic — cam_tasklet_util
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/hw_utils/cam_tasklet_util.c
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
    pub static mut tasklet_bh_api: cam_irq_bh_api = unsafe { { let mut __init: cam_irq_bh_api = core::mem::zeroed();
__init.bottom_half_enqueue_func = Some(cam_tasklet_enqueue_cmd);
__init.get_bh_payload_func = Some(cam_tasklet_get_cmd);
__init.put_bh_payload_func = Some(cam_tasklet_put_cmd);
__init } };
}
pub use __globals::tasklet_bh_api;

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tasklet_get_cmd(mut bottom_half: *mut core::ffi::c_void, mut bh_cmd: *mut *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut tasklet: *mut cam_tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_info);
    let mut tasklet_cmd: *mut cam_tasklet_queue_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_queue_cmd);
    '__lbl_spin_unlock: {
        rc = (0 as i32);
        tasklet = ((bottom_half) as *mut cam_tasklet_info);
        tasklet_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_queue_cmd);
        (*(bh_cmd)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if ((tasklet) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_info))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_tasklet_get_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_get_cmd\0".as_ptr()) as *const u8), (98 as i32), ((b"tasklet is NULL\0".as_ptr()) as *const u8));
 };
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!((atomic_read((((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_tasklet_get_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_get_cmd\0".as_ptr()) as *const u8), (104 as i32), ((b"Tasklet idx:%d is not active\0".as_ptr()) as *const u8), (*(tasklet)).index);
 };
 };
            rc = ((32 as i32)).wrapping_neg();
            return rc;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (list_empty((((((&raw mut (*(tasklet)).free_cmd_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"cam_tasklet_get_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_get_cmd\0".as_ptr()) as *const u8), (112 as i32), ((b"No more free tasklet cmd idx:%d\0".as_ptr()) as *const u8), (*(tasklet)).index);
 };
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_spin_unlock;
        } else {
            tasklet_cmd = { {
}
((((((((*((((&raw mut (*(tasklet)).free_cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_tasklet_queue_cmd) };
            list_del_init((((&raw mut (*(tasklet_cmd)).list)) as *mut list_head));
            (*(bh_cmd)) = ((tasklet_cmd) as *mut core::ffi::c_void);
        }
    } // label: spin_unlock
    spin_unlock_irqrestore((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock), flags);
    return rc;
    0 as i32
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tasklet_put_cmd(mut bottom_half: *mut core::ffi::c_void, mut bh_cmd: *mut *mut core::ffi::c_void) {
    let mut flags: u64 = 0 as u64;
    let mut tasklet: *mut cam_tasklet_info = ((bottom_half) as *mut cam_tasklet_info);
    let mut tasklet_cmd: *mut cam_tasklet_queue_cmd = (((*(bh_cmd))) as *mut cam_tasklet_queue_cmd);
    if ((tasklet) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_info))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_tasklet_put_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_put_cmd\0".as_ptr()) as *const u8), (136 as i32), ((b"tasklet is NULL\0".as_ptr()) as *const u8));
 };
 };
        return;
    }
    if ((tasklet_cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_queue_cmd))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_tasklet_put_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_put_cmd\0".as_ptr()) as *const u8), (141 as i32), ((b"Invalid tasklet_cmd\0".as_ptr()) as *const u8));
 };
 };
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_del_init((((&raw mut (*(tasklet_cmd)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(tasklet_cmd)).list)) as *mut list_head), (((&raw mut (*(tasklet)).free_cmd_list)) as *mut list_head));
    (*(bh_cmd)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    spin_unlock_irqrestore((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock), flags);
}

// source line 166
unsafe extern "C" fn cam_tasklet_dequeue_cmd(mut tasklet: *mut cam_tasklet_info, mut tasklet_cmd: *mut *mut cam_tasklet_queue_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_spin_unlock: {
        rc = (0 as i32);
        (*(tasklet_cmd)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_queue_cmd);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_tasklet_dequeue_cmd\0".as_ptr()) as *const u8), (175 as i32), ((b"Dequeue before lock tasklet idx:%d\0".as_ptr()) as *const u8), (*(tasklet)).index);
 };
}
 };
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (list_empty((((((&raw mut (*(tasklet)).used_cmd_list)) as *mut list_head)) as *const list_head))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_tasklet_dequeue_cmd\0".as_ptr()) as *const u8), (178 as i32), ((b"End of list reached. Exit\0".as_ptr()) as *const u8));
 };
}
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_spin_unlock;
        } else {
            (*(tasklet_cmd)) = { {
}
((((((((*((((&raw mut (*(tasklet)).used_cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_tasklet_queue_cmd) };
            list_del_init((((&raw mut (*((*(tasklet_cmd)))).list)) as *mut list_head));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_tasklet_dequeue_cmd\0".as_ptr()) as *const u8), (185 as i32), ((b"Dequeue Successful\0".as_ptr()) as *const u8));
 };
}
 };
        }
    } // label: spin_unlock
    spin_unlock_irqrestore((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock), flags);
    return rc;
    0 as i32
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tasklet_enqueue_cmd(mut bottom_half: *mut core::ffi::c_void, mut bh_cmd: *mut core::ffi::c_void, mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void, mut bottom_half_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>) {
    let mut flags: u64 = 0 as u64;
    let mut tasklet_cmd: *mut cam_tasklet_queue_cmd = ((bh_cmd) as *mut cam_tasklet_queue_cmd);
    let mut tasklet: *mut cam_tasklet_info = ((bottom_half) as *mut cam_tasklet_info);
    if (!(!(bottom_half).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_tasklet_enqueue_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_enqueue_cmd\0".as_ptr()) as *const u8), (205 as i32), ((b"NULL bottom half\0".as_ptr()) as *const u8));
 };
 };
        return;
    }
    if (!(!(bh_cmd).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_tasklet_enqueue_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_enqueue_cmd\0".as_ptr()) as *const u8), (210 as i32), ((b"NULL bh cmd\0".as_ptr()) as *const u8));
 };
 };
        return;
    }
    if (!((atomic_read((((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_tasklet_enqueue_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_tasklet_enqueue_cmd\0".as_ptr()) as *const u8), (216 as i32), ((b"Tasklet is not active idx:%d\0".as_ptr()) as *const u8), (*(tasklet)).index);
 };
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_tasklet_enqueue_cmd\0".as_ptr()) as *const u8), (220 as i32), ((b"Enqueue tasklet cmd idx:%d\0".as_ptr()) as *const u8), (*(tasklet)).index);
 };
}
 };
    if (!(cam_presil_mode_enabled())) {
        (*(tasklet_cmd)).bottom_half_handler = bottom_half_handler;
        (*(tasklet_cmd)).payload = evt_payload_priv;
        (*(tasklet_cmd)).handler_priv = handler_priv;
        (*(tasklet_cmd)).tasklet_enqueue_ts = ktime_get();
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(tasklet_cmd)).list)) as *mut list_head), (((&raw mut (*(tasklet)).used_cmd_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock), flags);
        tasklet_hi_schedule((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct));
    } else {
        cam_presil_enqueue_presil_irq_tasklet(bottom_half_handler, handler_priv, evt_payload_priv);
    }
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tasklet_init(mut tasklet_info: *mut *mut core::ffi::c_void, mut hw_mgr_ctx: *mut core::ffi::c_void, mut idx: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut tasklet: *mut cam_tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_info);
    tasklet = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((12400u64), (3264 as u32), ((b"cam_tasklet_init\0".as_ptr()) as *const u8), (246 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((12400u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((12400u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_tasklet_info);
    if (!(!(tasklet).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_tasklet_init\0".as_ptr()) as *const u8), (249 as i32), ((b"Error! Unable to allocate memory for tasklet\0".as_ptr()) as *const u8));
 };
}
 };
        (*(tasklet_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return ((12 as i32)).wrapping_neg();
    }
    (*(tasklet)).ctx_priv = hw_mgr_ctx;
    (*(tasklet)).index = idx;
    {
        spinlock_check((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock));
        (*((((&raw mut (*(tasklet)).tasklet_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    memset((((((&raw mut (*(tasklet)).cmd_queue)) as *mut cam_tasklet_queue_cmd)) as *mut core::ffi::c_void), (0 as i32), (12288u64));
    INIT_LIST_HEAD((((&raw mut (*(tasklet)).free_cmd_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(tasklet)).used_cmd_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(tasklet)).cmd_queue)) as *mut cam_tasklet_queue_cmd)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((((&raw mut (*(tasklet)).cmd_queue)) as *mut cam_tasklet_queue_cmd)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(tasklet)).free_cmd_list)) as *mut list_head));
        }
    }
    tasklet_init((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct), Some(cam_tasklet_action), ((tasklet) as u64));
    tasklet_disable((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct));
    (*(tasklet_info)) = ((tasklet) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tasklet_deinit(mut tasklet_info: *mut *mut core::ffi::c_void) {
    let mut tasklet: *mut cam_tasklet_info = (((*(tasklet_info))) as *mut cam_tasklet_info);
    if (atomic_read((((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        atomic_set((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t), (0 as i32));
        tasklet_kill((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct));
        tasklet_disable((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct));
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((tasklet) as *const core::ffi::c_void)); } } else { { kvfree(((tasklet) as *const core::ffi::c_void)); } });
    (*(tasklet_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 287
#[inline(always)]
unsafe extern "C" fn cam_tasklet_flush(mut tasklet_info: *mut cam_tasklet_info) {
    cam_tasklet_action(((tasklet_info) as u64));
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tasklet_start(mut tasklet_info: *mut core::ffi::c_void) -> i32 {
    let mut tasklet: *mut cam_tasklet_info = ((tasklet_info) as *mut cam_tasklet_info);
    let mut i: i32 = (0 as i32);
    if (atomic_read((((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_tasklet_start\0".as_ptr()) as *const u8), (299 as i32), ((b"Tasklet already active idx:%d\0".as_ptr()) as *const u8), (*(tasklet)).index);
 };
        return ((16 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            list_del_init((((&raw mut ((*((((&raw mut (*(tasklet)).cmd_queue)) as *mut cam_tasklet_queue_cmd)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((((&raw mut (*(tasklet)).cmd_queue)) as *mut cam_tasklet_queue_cmd)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(tasklet)).free_cmd_list)) as *mut list_head));
        }
    }
    atomic_set((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t), (1 as i32));
    tasklet_enable((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct));
    return (0 as i32);
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tasklet_stop(mut tasklet_info: *mut core::ffi::c_void) {
    let mut tasklet: *mut cam_tasklet_info = ((tasklet_info) as *mut cam_tasklet_info);
    if (!((atomic_read((((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        return;
    }
    atomic_set((((&raw mut (*(tasklet)).tasklet_active)) as *mut atomic_t), (0 as i32));
    tasklet_kill((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct));
    tasklet_disable((((&raw mut (*(tasklet)).tasklet)) as *mut tasklet_struct));
    cam_tasklet_flush(tasklet);
}

// source line 340
unsafe extern "C" fn cam_tasklet_action(mut data: u64) {
    let mut tasklet_info: *mut cam_tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_info);
    let mut tasklet_cmd: *mut cam_tasklet_queue_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tasklet_queue_cmd);
    let mut tasklet_exec_start_time: i64 = 0 as i64;
    let mut cb: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    tasklet_info = ((data) as *mut cam_tasklet_info);
    '__kf_loop_1: while (!((cam_tasklet_dequeue_cmd(tasklet_info, (((&raw mut (tasklet_cmd))) as *mut *mut cam_tasklet_queue_cmd))) != 0)) {
        cb = ((match ((*(tasklet_cmd)).bottom_half_handler) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void);
        cam_common_util_thread_switch_delay_detect(((b"ISP Tasklet\0".as_ptr()) as *mut u8), ((b"schedule\0".as_ptr()) as *const u8), cb, (*(tasklet_cmd)).tasklet_enqueue_ts, (((5 as i32)) as u32));
        tasklet_exec_start_time = ktime_get();
        (((*(tasklet_cmd)).bottom_half_handler).unwrap_unchecked())((*(tasklet_cmd)).handler_priv, (*(tasklet_cmd)).payload);
        cam_common_util_thread_switch_delay_detect(((b"ISP Tasklet\0".as_ptr()) as *mut u8), ((b"execution\0".as_ptr()) as *const u8), cb, tasklet_exec_start_time, (((5 as i32)) as u32));
        cam_tasklet_put_cmd(((tasklet_info) as *mut core::ffi::c_void), (((((&raw mut (tasklet_cmd))) as *mut *mut cam_tasklet_queue_cmd)) as *mut *mut core::ffi::c_void));
    }
}

