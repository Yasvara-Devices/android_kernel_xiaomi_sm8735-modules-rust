// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_drawobj
// Source: qcom/opensource/graphics-kernel/kgsl_drawobj.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t2_trace_kgsl_drawobj_timeline"]
    fn trace_kgsl_drawobj_timeline(timeline: u32, seqno: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t2_trace_syncpoint_fence"]
    fn trace_syncpoint_fence(syncobj: *mut kgsl_drawobj_sync, name: *mut u8);
    #[link_name = "__kabi_wrap_msm_kgsl_t2_trace_syncpoint_fence_expire"]
    fn trace_syncpoint_fence_expire(syncobj: *mut kgsl_drawobj_sync, name: *mut u8);
    #[link_name = "__kabi_wrap_msm_kgsl_t2_trace_syncpoint_timestamp"]
    fn trace_syncpoint_timestamp(syncobj: *mut kgsl_drawobj_sync, context: *mut kgsl_context, timestamp: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t2_trace_syncpoint_timestamp_expire"]
    fn trace_syncpoint_timestamp_expire(syncobj: *mut kgsl_drawobj_sync, context: *mut kgsl_context, timestamp: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut memobjs_cache: *mut kmem_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
}
use __globals::memobjs_cache;

// source line 41
unsafe extern "C" fn syncobj_destroy_object(mut drawobj: *mut kgsl_drawobj) {
    let mut syncobj: *mut kgsl_drawobj_sync = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(syncobj)).numsyncs))) { break '__kf_loop_1; }
            let mut event: *mut kgsl_drawobj_sync_event = (((((*(syncobj)).synclist).wrapping_offset((i) as isize))) as *mut kgsl_drawobj_sync_event);
            if (((*(event)).r#type) == ((1 as i32))) {
                let mut r#priv: *mut event_fence_info = (((*(event)).r#priv) as *mut event_fence_info);
                if !(r#priv).is_null() {
                    kfree((((*(r#priv)).fences) as *const core::ffi::c_void));
                    kfree(((r#priv) as *const core::ffi::c_void));
                }
                if !((*(event)).handle).is_null() {
                    let mut kcb: *mut kgsl_sync_fence_cb = (*(event)).handle;
                    dma_fence_put((*(kcb)).fence);
                    kfree(((kcb) as *const core::ffi::c_void));
                }
            } else {
                if (((*(event)).r#type) == ((2 as i32))) {
                    kfree((((*(event)).r#priv) as *const core::ffi::c_void));
                }
            }
        }
    }
    kfree((((*(syncobj)).hw_fences) as *const core::ffi::c_void));
    kfree((((*(syncobj)).synclist) as *const core::ffi::c_void));
    kfree(((syncobj) as *const core::ffi::c_void));
}

// source line 74
unsafe extern "C" fn cmdobj_destroy_object(mut drawobj: *mut kgsl_drawobj) {
    kfree((({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) }) as *const core::ffi::c_void));
}

// source line 79
unsafe extern "C" fn bindobj_destroy_object(mut drawobj: *mut kgsl_drawobj) {
    kfree(((BINDOBJ(drawobj)) as *const core::ffi::c_void));
}

// source line 84
unsafe extern "C" fn timelineobj_destroy_object(mut drawobj: *mut kgsl_drawobj) {
    kfree(((TIMELINEOBJ(drawobj)) as *const core::ffi::c_void));
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_destroy_object(mut kref: *mut kref) {
    let mut drawobj: *mut kgsl_drawobj = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj) };
    kgsl_context_put((*(drawobj)).context);
    (((*(drawobj)).destroy_object).unwrap_unchecked())(drawobj);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_dump_syncpoints(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync) {
    let mut event: *mut kgsl_drawobj_sync_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event);
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(syncobj)).numsyncs))) { break '__kf_loop_1; }
            event = (((((*(syncobj)).synclist).wrapping_offset((i) as isize))) as *mut kgsl_drawobj_sync_event);
            if (!(kgsl_drawobj_event_pending(syncobj, i))) {
                continue '__kf_loop_1;
            }
            match (((*(event)).r#type) as i128) {
                0 => '__kf_sw_2: {
                    {
                        let mut retired: u32 = 0 as u32;
                        kgsl_readtimestamp((*(event)).device, (((*(event)).context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (retired))) as *mut u32));
                        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"  [timestamp] context %u timestamp %u (retired %u)\n\0".as_ptr()) as *const u8), (*((*(event)).context)).id, (*(event)).timestamp, retired);
 };
                        break '__kf_sw_2;
                    }
                },
                1 => '__kf_sw_2: {
                    {
                        let mut j: i32 = 0 as i32;
                        let mut info: *mut event_fence_info = (((*(event)).r#priv) as *mut event_fence_info);
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((!(info).is_null()) && (((j) < ((*(info)).num_fences))))) { break '__kf_loop_3; }
                                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"[%d]  fence: %s\n\0".as_ptr()) as *const u8), i, (((&raw mut ((*((*(info)).fences).wrapping_offset((j) as isize))).name)) as *mut u8));
 };
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                2 => '__kf_sw_2: {
                    {
                        let mut j: i32 = 0 as i32;
                        let mut info: *mut event_timeline_info = (((*(event)).r#priv) as *mut event_timeline_info);
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((!(info).is_null()) && ((((*(info).wrapping_offset((j) as isize))).timeline) != 0))) { break '__kf_loop_4; }
                                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"[%d]  timeline: %d seqno %lld\n\0".as_ptr()) as *const u8), i, ((*(info).wrapping_offset((j) as isize))).timeline, ((*(info).wrapping_offset((j) as isize))).seqno);
 };
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                _ => {}
            }
        }
    }
}

// source line 146
unsafe extern "C" fn syncobj_timer(mut t: *mut timer_list) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut syncobj: *mut kgsl_drawobj_sync = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut event: *mut kgsl_drawobj_sync_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event);
    let mut i: u32 = 0 as u32;
    if ((syncobj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync))) {
        return;
    }
    drawobj = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
    if (!((kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0)) {
        return;
    }
    if (((*(drawobj)).context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        kgsl_drawobj_put(drawobj);
        return;
    }
    device = (*((*(drawobj)).context)).device;
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"kgsl: possible gpu syncpoint deadlock for context %u timestamp %u\n\0".as_ptr()) as *const u8), (*((*(drawobj)).context)).id, (*(drawobj)).timestamp);
 };
    set_bit((((22 as i32)) as i64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *mut u64));
    kgsl_context_dump((*(drawobj)).context);
    clear_bit((((22 as i32)) as i64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *mut u64));
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"      pending events:\n\0".as_ptr()) as *const u8));
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(syncobj)).numsyncs))) { break '__kf_loop_1; }
            event = (((((*(syncobj)).synclist).wrapping_offset((i) as isize))) as *mut kgsl_drawobj_sync_event);
            if (!(kgsl_drawobj_event_pending(syncobj, i))) {
                continue '__kf_loop_1;
            }
            match (((*(event)).r#type) as i128) {
                0 => '__kf_sw_2: {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"       [%u] TIMESTAMP %u:%u\n\0".as_ptr()) as *const u8), i, (*((*(event)).context)).id, (*(event)).timestamp);
 };
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    {
                        let mut j: i32 = 0 as i32;
                        let mut info: *mut event_fence_info = (((*(event)).r#priv) as *mut event_fence_info);
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((!(info).is_null()) && (((j) < ((*(info)).num_fences))))) { break '__kf_loop_3; }
                                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"       [%u] FENCE %s\n\0".as_ptr()) as *const u8), i, (((&raw mut ((*((*(info)).fences).wrapping_offset((j) as isize))).name)) as *mut u8));
 };
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                2 => '__kf_sw_2: {
                    {
                        let mut j: i32 = 0 as i32;
                        let mut info: *mut event_timeline_info = (((*(event)).r#priv) as *mut event_timeline_info);
                        let mut fence: *mut dma_fence = (*(event)).fence;
                        let mut retired: bool = ((0 as i32)) != 0;
                        let mut signaled: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
                        let mut str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                        __rcu_read_lock();
                        let __ops = core::ptr::read_volatile(&raw const (*(fence)).ops);
                        if !__ops.is_null() {
                            if let Some(s) = (*(__ops)).signaled {
                                if s(fence) {
                                    retired = true;
                                }
                            }
                        } else if signaled {
                            retired = true;
                        }
                        __rcu_read_unlock();
                        if (!(retired)) {
                            str = ((b"not retired\0".as_ptr()) as *const u8);
                        } else {
                            if (((((retired) as i32)) != 0) && ((((signaled) as i32)) != 0)) {
                                str = ((b"signaled\0".as_ptr()) as *const u8);
                            } else {
                                if (((((retired) as i32)) != 0) && ((!(signaled)))) {
                                    str = ((b"retired but not signaled\0".as_ptr()) as *const u8);
                                }
                            }
                        }
                        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"       [%u] FENCE %s\n\0".as_ptr()) as *const u8), i, str);
 };
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((!(info).is_null()) && ((((*(info).wrapping_offset((j) as isize))).timeline) != 0))) { break '__kf_loop_4; }
                                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"       TIMELINE %d SEQNO %lld\n\0".as_ptr()) as *const u8), ((*(info).wrapping_offset((j) as isize))).timeline, ((*(info).wrapping_offset((j) as isize))).seqno);
 };
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                _ => {}
            }
        }
    }
    kgsl_drawobj_put(drawobj);
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"--gpu syncpoint deadlock print end--\n\0".as_ptr()) as *const u8));
 };
}

// source line 238
unsafe extern "C" fn drawobj_sync_expire(mut device: *mut kgsl_device, mut event: *mut kgsl_drawobj_sync_event) -> bool {
    let mut syncobj: *mut kgsl_drawobj_sync = (*(event)).syncobj;
    if (!(test_and_clear_bit((((*(event)).id) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64)))) {
        return ((0 as i32)) != 0;
    }
    if (!(kgsl_drawobj_events_pending((*(event)).syncobj))) {
        timer_delete((((&raw mut (*(syncobj)).timer)) as *mut timer_list));
        if ((*((*(device)).ftbl)).drawctxt_sched).is_some() {
            (((*((*(device)).ftbl)).drawctxt_sched).unwrap_unchecked())(device, ((*((*(event)).syncobj)).base).context);
        }
    }
    return ((1 as i32)) != 0;
}

// source line 267
unsafe extern "C" fn drawobj_sync_func(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut r#priv: *mut core::ffi::c_void, mut result: i32) {
    let mut event: *mut kgsl_drawobj_sync_event = ((r#priv) as *mut kgsl_drawobj_sync_event);
    trace_syncpoint_timestamp_expire((*(event)).syncobj, (*(event)).context, (*(event)).timestamp);
    if drawobj_sync_expire(device, event) {
        kgsl_context_put((*(event)).context);
    }
    kgsl_drawobj_put((((&raw mut (*((*(event)).syncobj)).base)) as *mut kgsl_drawobj));
}

// source line 285
unsafe extern "C" fn drawobj_sync_timeline_fence_work(mut work: *mut work_struct) {
    let mut event: *mut kgsl_drawobj_sync_event = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync_event) };
    dma_fence_put((*(event)).fence);
    kgsl_drawobj_put((((&raw mut (*((*(event)).syncobj)).base)) as *mut kgsl_drawobj));
}

// source line 294
unsafe extern "C" fn trace_syncpoint_timeline_fence(mut syncobj: *mut kgsl_drawobj_sync, mut f: *mut dma_fence, mut expire: bool) {
    let mut array: *mut dma_fence_array = to_dma_fence_array(f);
    let mut fences: *mut *mut dma_fence = (((&raw mut (f))) as *mut *mut dma_fence);
    let mut num_fences: u32 = (((1 as i32)) as u32);
    let mut i: i32 = 0 as i32;
    if !(array).is_null() {
        num_fences = (*(array)).num_fences;
        fences = (*(array)).fences;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_1; }
            let mut fence_name: [u8; 74] = core::mem::zeroed::<[u8; 74]>();
            let __fi = *(fences).wrapping_offset((i) as isize);
            __rcu_read_lock();
            snprintf((((&raw mut (fence_name))) as *mut u8), (74u64), ((b"%s:%llu\0".as_ptr()) as *const u8), dma_fence_timeline_name(__fi), (*(__fi)).seqno);
            __rcu_read_unlock();
            if expire {
                trace_syncpoint_fence_expire(syncobj, (((&raw mut (fence_name))) as *mut u8));
                log_kgsl_syncpoint_fence_expire_event((*(((*(syncobj)).base).context)).id, (((&raw mut (fence_name))) as *mut u8));
            } else {
                trace_syncpoint_fence(syncobj, (((&raw mut (fence_name))) as *mut u8));
                log_kgsl_syncpoint_fence_event((*(((*(syncobj)).base).context)).id, (((&raw mut (fence_name))) as *mut u8));
            }
        }
    }
}

// source line 325
unsafe extern "C" fn drawobj_sync_timeline_fence_callback(mut f: *mut dma_fence, mut cb: *mut dma_fence_cb) {
    let mut event: *mut kgsl_drawobj_sync_event = { {
}
(((((((cb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync_event) };
    trace_syncpoint_timeline_fence((*(event)).syncobj, f, ((1 as i32)) != 0);
    if drawobj_sync_expire((*(event)).device, event) {
        queue_work((kgsl_driver).lockless_workqueue, (((&raw mut (*(event)).work)) as *mut work_struct));
    }
}

// source line 341
unsafe extern "C" fn syncobj_destroy(mut drawobj: *mut kgsl_drawobj) {
    let mut syncobj: *mut kgsl_drawobj_sync = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
    let mut i: u32 = 0 as u32;
    timer_delete_sync((((&raw mut (*(syncobj)).timer)) as *mut timer_list));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(syncobj)).numsyncs))) { break '__kf_loop_1; }
            let mut event: *mut kgsl_drawobj_sync_event = (((((*(syncobj)).synclist).wrapping_offset((i) as isize))) as *mut kgsl_drawobj_sync_event);
            if (!(test_and_clear_bit(((i) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64)))) {
                continue '__kf_loop_1;
            }
            match (((*(event)).r#type) as i128) {
                0 => '__kf_sw_2: {
                    kgsl_cancel_event((*(drawobj)).device, (((&raw mut (*((*(event)).context)).events)) as *mut kgsl_event_group), (*(event)).timestamp, Some(drawobj_sync_func), ((event) as *mut core::ffi::c_void));
                    kgsl_context_put((*(event)).context);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    kgsl_sync_fence_async_cancel((*(event)).handle);
                    kgsl_drawobj_put(drawobj);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    dma_fence_remove_callback((*(event)).fence, (((&raw mut (*(event)).cb)) as *mut dma_fence_cb));
                    dma_fence_put((*(event)).fence);
                    kgsl_drawobj_put(drawobj);
                    break '__kf_sw_2;
                },
                _ => {}
            }
        }
    }
    if (((!(bitmap_empty((((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *const u64), (((32 as i32)) as u32))))) && (((*((*((*(drawobj)).device)).ftbl)).drawctxt_sched).is_some())) {
        (((*((*((*(drawobj)).device)).ftbl)).drawctxt_sched).unwrap_unchecked())((*(drawobj)).device, (*(drawobj)).context);
    }
}

// source line 398
unsafe extern "C" fn _drawobj_timelineobj_retire(mut kref: *mut kref) {
    let mut i: i32 = 0 as i32;
    let mut timelineobj: *mut kgsl_drawobj_timeline = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_timeline) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(timelineobj)).count))) { break '__kf_loop_1; }
            kgsl_timeline_signal(((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).timeline, ((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).seqno);
            kgsl_timeline_put(((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).timeline);
            kgsl_context_put(((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).context);
        }
    }
    kvfree((((*(timelineobj)).timelines) as *const core::ffi::c_void));
    (*(timelineobj)).timelines = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_event);
    (*(timelineobj)).count = (0 as i32);
}

// source line 417
unsafe extern "C" fn kgsl_timelineobj_signal(mut timelineobj: *mut kgsl_drawobj_timeline) {
    kref_put((((&raw mut (*(timelineobj)).sig_refcount)) as *mut kref), Some(_drawobj_timelineobj_retire));
}

// source line 422
unsafe extern "C" fn timelineobj_destroy(mut drawobj: *mut kgsl_drawobj) {
    let mut timelineobj: *mut kgsl_drawobj_timeline = TIMELINEOBJ(drawobj);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(timelineobj)).count))) { break '__kf_loop_1; }
            kgsl_timeline_add_signal((((((*(timelineobj)).timelines).wrapping_offset((i) as isize))) as *mut kgsl_timeline_event));
        }
    }
    kgsl_timelineobj_signal(timelineobj);
}

// source line 443
unsafe extern "C" fn bindobj_destroy(mut drawobj: *mut kgsl_drawobj) {
    let mut bindobj: *mut kgsl_drawobj_bind = BINDOBJ(drawobj);
    kgsl_sharedmem_put_bind_op((*(bindobj)).bind);
}

// source line 450
unsafe extern "C" fn cmdobj_destroy(mut drawobj: *mut kgsl_drawobj) {
    let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
    let mut mem: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    let mut tmpmem: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    if (((((*(cmdobj)).base).flags) & ((((16 as i32)) as u64)))) != 0 {
        kgsl_mem_entry_put((*(cmdobj)).profiling_buf_entry);
    }
    {
        { { let __v: *mut kgsl_memobj_node = { {
}
((((((((*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; mem = __v; __v }; { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(mem)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; tmpmem = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_memobj_node = tmpmem; mem = __v; __v }; { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(tmpmem)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; tmpmem = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(mem)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_init((((&raw mut (*(mem)).node)) as *mut list_head));
            kmem_cache_free(memobjs_cache, ((mem) as *mut core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut kgsl_memobj_node = { {
}
((((((((*((((&raw mut (*(cmdobj)).memlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; mem = __v; __v }; { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(mem)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; tmpmem = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut kgsl_memobj_node = tmpmem; mem = __v; __v }; { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(tmpmem)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; tmpmem = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(mem)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).memlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del_init((((&raw mut (*(mem)).node)) as *mut list_head));
            kmem_cache_free(memobjs_cache, ((mem) as *mut core::ffi::c_void));
        }
    }
    if ((((((*(drawobj)).r#type) as u64)) & ((1 as u64)))) != 0 {
        atomic_dec((((&raw mut (*((*((*(drawobj)).context)).proc_priv)).cmd_count)) as *mut atomic_t));
        atomic_dec((((&raw mut (*((*((*((*(drawobj)).context)).proc_priv)).period)).active_cmds)) as *mut atomic_t));
    }
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_destroy(mut drawobj: *mut kgsl_drawobj) {
    if IS_ERR_OR_NULL(((drawobj) as *const core::ffi::c_void)) {
        return;
    }
    (((*(drawobj)).destroy).unwrap_unchecked())(drawobj);
    kgsl_drawobj_put(drawobj);
}

// source line 498
unsafe extern "C" fn drawobj_sync_fence_func(mut r#priv: *mut core::ffi::c_void) -> bool {
    let mut event: *mut kgsl_drawobj_sync_event = ((r#priv) as *mut kgsl_drawobj_sync_event);
    let mut info: *mut event_fence_info = (((*(event)).r#priv) as *mut event_fence_info);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((!(info).is_null()) && (((i) < ((*(info)).num_fences))))) { break '__kf_loop_1; }
            trace_syncpoint_fence_expire((*(event)).syncobj, (((&raw mut ((*((*(info)).fences).wrapping_offset((i) as isize))).name)) as *mut u8));
            log_kgsl_syncpoint_fence_expire_event((*(((*((*(event)).syncobj)).base).context)).id, (((&raw mut ((*((*(info)).fences).wrapping_offset((i) as isize))).name)) as *mut u8));
        }
    }
    if drawobj_sync_expire((*(event)).device, event) {
        kgsl_drawobj_put((((&raw mut (*((*(event)).syncobj)).base)) as *mut kgsl_drawobj));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 523
unsafe extern "C" fn drawobj_get_sync_timeline_priv(mut uptr: *mut core::ffi::c_void, mut usize: u64, mut count: u32) -> *mut event_timeline_info {
    let mut i: i32 = 0 as i32;
    let mut r#priv: *mut event_timeline_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut event_timeline_info);
    if ((count) == ((!((0 as u32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut event_timeline_info);
    }
    r#priv = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((((count).wrapping_add((((1 as i32)) as u32)))) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((((count).wrapping_add((((1 as i32)) as u32)))) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut event_timeline_info);
    if (!(!(r#priv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut event_timeline_info);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = uptr; let __nv = (((__old) as *mut u8).wrapping_offset((usize) as isize) as *mut core::ffi::c_void); uptr = __nv; __nv } }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            let mut val: kgsl_timeline_val = core::mem::zeroed::<kgsl_timeline_val>();
            if (copy_struct_from_user((((((&raw mut (val))) as *mut kgsl_timeline_val)) as *mut core::ffi::c_void), (16u64), ((uptr) as *const core::ffi::c_void), usize)) != 0 {
                continue '__kf_loop_1;
            }
            ((*(r#priv).wrapping_offset((i) as isize))).timeline = (val).timeline;
            ((*(r#priv).wrapping_offset((i) as isize))).seqno = (val).seqno;
        }
    }
    ((*(r#priv).wrapping_offset((i) as isize))).timeline = (0 as u32);
    return r#priv;
}

// source line 550
unsafe extern "C" fn drawobj_add_sync_timeline(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync, mut uptr: *mut core::ffi::c_void, mut usize: u64) -> i32 {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
    let mut sync: kgsl_cmd_syncpoint_timeline = core::mem::zeroed::<kgsl_cmd_syncpoint_timeline>();
    let mut event: *mut kgsl_drawobj_sync_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (copy_struct_from_user((((((&raw mut (sync))) as *mut kgsl_cmd_syncpoint_timeline)) as *mut core::ffi::c_void), (16u64), ((uptr) as *const core::ffi::c_void), usize)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    fence = kgsl_timelines_to_fence_array(device, (sync).timelines, (sync).count, (((sync).timelines_size) as u64), ((0 as i32)) != 0);
    if __kforge_is_err(((fence) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((fence) as *const core::ffi::c_void))) as i32);
    }
    kref_get((((&raw mut (*(drawobj)).refcount)) as *mut kref));
    id = { let __lp = ((&raw mut (*(syncobj)).numsyncs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    event = (((((*(syncobj)).synclist).wrapping_offset((id) as isize))) as *mut kgsl_drawobj_sync_event);
    (*(event)).id = id;
    (*(event)).r#type = (2 as i32);
    (*(event)).syncobj = syncobj;
    (*(event)).device = device;
    (*(event)).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    (*(event)).fence = fence;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(event)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(event)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(event)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(event)).work)) as *mut work_struct))).func = Some(drawobj_sync_timeline_fence_work);
        }
    }
    INIT_LIST_HEAD((((&raw mut ((*(event)).cb).node)) as *mut list_head));
    (*(event)).r#priv = ((drawobj_get_sync_timeline_priv({ (1 as i32);
(((sync).timelines) as *mut core::ffi::c_void) }, (((sync).timelines_size) as u64), (sync).count)) as *mut core::ffi::c_void);
    set_bit((((*(event)).id) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64));
    dma_fence_get((*(event)).fence);
    ret = dma_fence_add_callback((*(event)).fence, (((&raw mut (*(event)).cb)) as *mut dma_fence_cb), Some(drawobj_sync_timeline_fence_callback));
    if (ret) != 0 {
        clear_bit((((*(event)).id) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64));
        if dma_fence_is_signaled((*(event)).fence) {
            trace_syncpoint_fence_expire(syncobj, ((b"signaled\0".as_ptr()) as *mut u8));
            log_kgsl_syncpoint_fence_expire_event((*(((*(syncobj)).base).context)).id, ((b"signaled\0".as_ptr()) as *mut u8));
            dma_fence_put((*(event)).fence);
            ret = (0 as i32);
        }
        dma_fence_put((*(event)).fence);
        kgsl_drawobj_put(drawobj);
        return ret;
    }
    trace_syncpoint_timeline_fence((*(event)).syncobj, (*(event)).fence, ((0 as i32)) != 0);
    dma_fence_put((*(event)).fence);
    return (0 as i32);
}

// source line 622
unsafe extern "C" fn drawobj_add_sync_fence(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync, mut data: *mut core::ffi::c_void, mut datasize: u64) -> i32 {
    let mut sync: kgsl_cmd_syncpoint_fence = core::mem::zeroed::<kgsl_cmd_syncpoint_fence>();
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
    let mut event: *mut kgsl_drawobj_sync_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event);
    let mut r#priv: *mut event_fence_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut event_fence_info);
    let mut id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (copy_struct_from_user((((((&raw mut (sync))) as *mut kgsl_cmd_syncpoint_fence)) as *mut core::ffi::c_void), (4u64), ((data) as *const core::ffi::c_void), datasize)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    kref_get((((&raw mut (*(drawobj)).refcount)) as *mut kref));
    id = { let __lp = ((&raw mut (*(syncobj)).numsyncs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    event = (((((*(syncobj)).synclist).wrapping_offset((id) as isize))) as *mut kgsl_drawobj_sync_event);
    (*(event)).id = id;
    (*(event)).r#type = (1 as i32);
    (*(event)).syncobj = syncobj;
    (*(event)).device = device;
    (*(event)).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    r#priv = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut event_fence_info);
    set_bit((((*(event)).id) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64));
    (*(event)).handle = kgsl_sync_fence_async_wait((sync).fd, Some(drawobj_sync_fence_func), ((event) as *mut core::ffi::c_void));
    (*(event)).r#priv = ((r#priv) as *mut core::ffi::c_void);
    if IS_ERR_OR_NULL((((*(event)).handle) as *const core::ffi::c_void)) {
        let mut ret: i32 = ((__kforge_ptr_err((((*(event)).handle) as *const core::ffi::c_void))) as i32);
        clear_bit((((*(event)).id) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64));
        (*(event)).handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_cb);
        kgsl_drawobj_put(drawobj);
        if ((ret) == ((0 as i32))) {
            trace_syncpoint_fence_expire(syncobj, ((b"signaled\0".as_ptr()) as *mut u8));
            log_kgsl_syncpoint_fence_expire_event((*(((*(syncobj)).base).context)).id, ((b"signaled\0".as_ptr()) as *mut u8));
        }
        return ret;
    }
    kgsl_get_fence_info(event);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((!(r#priv).is_null()) && (((i) < ((((*(r#priv)).num_fences) as u32)))))) { break '__kf_loop_1; }
            trace_syncpoint_fence(syncobj, (((&raw mut ((*((*(r#priv)).fences).wrapping_offset((i) as isize))).name)) as *mut u8));
            log_kgsl_syncpoint_fence_event((*(((*(syncobj)).base).context)).id, (((&raw mut ((*((*(r#priv)).fences).wrapping_offset((i) as isize))).name)) as *mut u8));
        }
    }
    return (0 as i32);
}

// source line 694
unsafe extern "C" fn drawobj_add_sync_timestamp(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync, mut timestamp: *mut kgsl_cmd_syncpoint_timestamp) -> i32 {
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut event: *mut kgsl_drawobj_sync_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event);
    let mut ret: i32 = 0 as i32;
    let mut id: u32 = 0 as u32;
    let mut queued: u32 = 0 as u32;
    '__lbl_done: {
        drawobj = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
        context = kgsl_context_get(device, (*(timestamp)).context_id);
        ret = ((22 as i32)).wrapping_neg();
        if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((context) == ((*(drawobj)).context)) {
            kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((3 as i32)) as u32), (((&raw mut (queued))) as *mut u32));
            if ((timestamp_cmp((*(timestamp)).timestamp, queued)) > ((0 as i32))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Cannot create syncpoint for future timestamp %d (current %d)\n\0".as_ptr()) as *const u8), (*(timestamp)).timestamp, queued);
 };
                break '__lbl_done;
            }
        }
        kref_get((((&raw mut (*(drawobj)).refcount)) as *mut kref));
        id = { let __lp = ((&raw mut (*(syncobj)).numsyncs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        event = (((((*(syncobj)).synclist).wrapping_offset((id) as isize))) as *mut kgsl_drawobj_sync_event);
        (*(event)).id = id;
        (*(event)).r#type = (0 as i32);
        (*(event)).syncobj = syncobj;
        (*(event)).context = context;
        (*(event)).timestamp = (*(timestamp)).timestamp;
        (*(event)).device = device;
        set_bit((((*(event)).id) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64));
        ret = kgsl_add_event(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), (*(timestamp)).timestamp, Some(drawobj_sync_func), ((event) as *mut core::ffi::c_void));
        if (ret) != 0 {
            clear_bit((((*(event)).id) as i64), (((((&raw mut (*(syncobj)).pending)) as *mut u64)) as *mut u64));
            kgsl_drawobj_put(drawobj);
        } else {
            trace_syncpoint_timestamp(syncobj, context, (*(timestamp)).timestamp);
        }
    } // label: done
    if (ret) != 0 {
        kgsl_context_put(context);
    }
    return ret;
    0 as i32
}

// source line 763
unsafe extern "C" fn drawobj_add_sync_timestamp_from_user(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync, mut data: *mut core::ffi::c_void, mut datasize: u64) -> i32 {
    let mut timestamp: kgsl_cmd_syncpoint_timestamp = core::mem::zeroed::<kgsl_cmd_syncpoint_timestamp>();
    if (copy_struct_from_user((((((&raw mut (timestamp))) as *mut kgsl_cmd_syncpoint_timestamp)) as *mut core::ffi::c_void), (8u64), ((data) as *const core::ffi::c_void), datasize)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return drawobj_add_sync_timestamp(device, syncobj, (((&raw mut (timestamp))) as *mut kgsl_cmd_syncpoint_timestamp));
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_sync_add_sync(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync, mut sync: *mut kgsl_cmd_syncpoint) -> i32 {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
    if (((*(sync)).r#type) != ((1 as i32))) {
        { let __lp = ((&raw mut (*(syncobj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(sync)).r#type) == ((0 as i32))) {
        return drawobj_add_sync_timestamp_from_user(device, syncobj, (*(sync)).r#priv, (*(sync)).size);
    } else {
        if (((*(sync)).r#type) == ((1 as i32))) {
            return drawobj_add_sync_fence(device, syncobj, (*(sync)).r#priv, (*(sync)).size);
        } else {
            if (((*(sync)).r#type) == ((2 as i32))) {
                return drawobj_add_sync_timeline(device, syncobj, (*(sync)).r#priv, (*(sync)).size);
            }
        }
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"bad syncpoint type %d for ctxt %u\n\0".as_ptr()) as *const u8), (*(sync)).r#type, (*((*(drawobj)).context)).id);
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 811
unsafe extern "C" fn add_profiling_buffer(mut device: *mut kgsl_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut gpuaddr: u64, mut size: u64, mut id: u32, mut offset: u64) {
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut start: u64 = 0 as u64;
    if (!(((((*(drawobj)).flags) & ((((16 as i32)) as u64)))) != 0)) {
        return;
    }
    if (((*(cmdobj)).profiling_buf_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return;
    }
    if ((id) != ((0 as u32))) {
        entry = kgsl_sharedmem_find_id((*((*(drawobj)).context)).proc_priv, id);
    } else {
        entry = kgsl_sharedmem_find((*((*(drawobj)).context)).proc_priv, gpuaddr);
    }
    if ((entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        start = (if (id) != 0 { ((((*(entry)).memdesc).gpuaddr).wrapping_add(offset)) } else { gpuaddr });
        if (((!(kgsl_gpuaddr_in_memdesc((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc), gpuaddr, size)))) || ((!(kgsl_gpuaddr_in_memdesc((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc), start, (40u64)))))) {
            kgsl_mem_entry_put(entry);
            entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
        }
    }
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"ignore bad profile buffer ctxt %u id %d offset %lld gpuaddr %llx size %lld\n\0".as_ptr()) as *const u8), (*((*(drawobj)).context)).id, id, offset, gpuaddr, size);
 };
        return;
    }
    (*(cmdobj)).profiling_buffer_gpuaddr = start;
    (*(cmdobj)).profiling_buf_entry = entry;
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_cmd_add_ibdesc(mut device: *mut kgsl_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut ibdesc: *mut kgsl_ibdesc) -> i32 {
    let mut gpuaddr: u64 = (*(ibdesc)).gpuaddr;
    let mut size: u64 = (((*(ibdesc)).sizedwords) << (((2 as i32)) as u32));
    let mut mem: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    { let __lp = ((&raw mut (*(ibdesc)).ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((3 as i32)) as u32))); *__lp = __nv; __nv };
    if ((((((*(drawobj)).flags) & ((((1 as i32)) as u64)))) != 0) && (((((*(ibdesc)).ctrl) & ((((1 as i32)) as u32)))) != 0)) {
        if ((((*(ibdesc)).ctrl) & ((((2 as i32)) as u32)))) != 0 {
            add_profiling_buffer(device, cmdobj, gpuaddr, size, (0 as u32), (0 as u64));
            return (0 as i32);
        }
    }
    if ((((((*(drawobj)).r#type) as u64)) & ((6 as u64)))) != 0 {
        return (0 as i32);
    }
    mem = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(memobjs_cache, (3264 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(memobjs_cache, (3264 as u32));
}
_res } }) as *mut kgsl_memobj_node);
    if ((mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(mem)).gpuaddr = gpuaddr;
    (*(mem)).size = size;
    (*(mem)).r#priv = (0 as u64);
    (*(mem)).id = (0 as u32);
    (*(mem)).offset = (0 as u64);
    (*(mem)).flags = (0 as u64);
    if ((((((*(drawobj)).flags) & ((((1 as i32)) as u64)))) != 0) && (((((*(ibdesc)).ctrl) & ((((1 as i32)) as u32)))) != 0)) {
        list_add_tail((((&raw mut (*(mem)).node)) as *mut list_head), (((&raw mut (*(cmdobj)).memlist)) as *mut list_head));
    } else {
        if ((((((*((*(drawobj)).context)).flags) & ((((16 as i32)) as u32)))) != 0) && ((list_empty((((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(mem)).flags = (((2 as u32)) as u64);
        }
        list_add_tail((((&raw mut (*(mem)).node)) as *mut list_head), (((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head));
    }
    return (0 as i32);
}

// source line 920
unsafe extern "C" fn drawobj_init(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut drawobj: *mut kgsl_drawobj, mut r#type: i32) -> i32 {
    if (!((_kgsl_context_get(context)) != 0)) {
        return ((2 as i32)).wrapping_neg();
    }
    kref_init((((&raw mut (*(drawobj)).refcount)) as *mut kref));
    (*(drawobj)).device = device;
    (*(drawobj)).context = context;
    (*(drawobj)).r#type = ((r#type) as u32);
    return (0 as i32);
}

// source line 940
unsafe extern "C" fn get_aux_command(mut ptr: *mut core::ffi::c_void, mut generic_size: u64, mut r#type: i32, mut auxcmd: *mut core::ffi::c_void, mut auxcmd_size: u64) -> i32 {
    let mut generic: kgsl_gpu_aux_command_generic = core::mem::zeroed::<kgsl_gpu_aux_command_generic>();
    let mut size: u64 = 0 as u64;
    if (copy_struct_from_user((((((&raw mut (generic))) as *mut kgsl_gpu_aux_command_generic)) as *mut core::ffi::c_void), (24u64), ((ptr) as *const core::ffi::c_void), generic_size)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if (((generic).r#type) != (((r#type) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    size = { let mut __UNIQUE_ID_x__711: u64 = auxcmd_size;
let mut __UNIQUE_ID_y__712: u64 = (generic).size;
(if ((__UNIQUE_ID_x__711) < (__UNIQUE_ID_y__712)) { __UNIQUE_ID_x__711 } else { __UNIQUE_ID_y__712 }) };
    if (copy_from_user(auxcmd, (({ (1 as i32);
(((generic).r#priv) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), size)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_timeline_create(mut device: *mut kgsl_device, mut context: *mut kgsl_context) -> *mut kgsl_drawobj_timeline {
    let mut ret: i32 = 0 as i32;
    let mut timelineobj: *mut kgsl_drawobj_timeline = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_timeline);
    if (!(!(timelineobj).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_drawobj_timeline);
    }
    ret = drawobj_init(device, context, (((&raw mut (*(timelineobj)).base)) as *mut kgsl_drawobj), (((16 as u64)) as i32));
    if (ret) != 0 {
        kfree(((timelineobj) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_drawobj_timeline);
    }
    kref_init((((&raw mut (*(timelineobj)).sig_refcount)) as *mut kref));
    ((*(timelineobj)).base).destroy = Some(timelineobj_destroy);
    ((*(timelineobj)).base).destroy_object = Some(timelineobj_destroy_object);
    return timelineobj;
}

// source line 994
unsafe extern "C" fn _timeline_signaled(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut r#priv: *mut core::ffi::c_void, mut ret: i32) {
    let mut timelineobj: *mut kgsl_drawobj_timeline = ((r#priv) as *mut kgsl_drawobj_timeline);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(timelineobj)).base)) as *mut kgsl_drawobj);
    kgsl_timelineobj_signal(timelineobj);
    kgsl_drawobj_put(drawobj);
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_add_timeline(mut dev_priv: *mut kgsl_device_private, mut timelineobj: *mut kgsl_drawobj_timeline, mut src: *mut core::ffi::c_void, mut cmdsize: u64) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut cmd: kgsl_gpu_aux_command_timeline = core::mem::zeroed::<kgsl_gpu_aux_command_timeline>();
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut queued: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut val: kgsl_timeline_val = core::mem::zeroed::<kgsl_timeline_val>();
    '__lbl_err: {
        '__lbl_event_err: {
            device = (*(dev_priv)).device;
            drawobj = (((&raw mut (*(timelineobj)).base)) as *mut kgsl_drawobj);
            context = (*(drawobj)).context;
            memset((((((&raw mut (cmd))) as *mut kgsl_gpu_aux_command_timeline)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            ret = get_aux_command(src, cmdsize, (2 as i32), (((((&raw mut (cmd))) as *mut kgsl_gpu_aux_command_timeline)) as *mut core::ffi::c_void), (16u64));
            if (ret) != 0 {
                return ret;
            }
            if (!(((cmd).count) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(timelineobj)).timelines = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((cmd).count) as u64), (48u64), (77248 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((cmd).count) as u64), (48u64), (77248 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_timeline_event);
            if (!(!((*(timelineobj)).timelines).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            src = { (1 as i32);
(((cmd).timelines) as *mut core::ffi::c_void) };
            ret = kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((3 as i32)) as u32), (((&raw mut (queued))) as *mut u32));
            if (ret) != 0 {
                return ret;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((cmd).count))) { break '__kf_loop_1; }
                    if (copy_struct_from_user((((((&raw mut (val))) as *mut kgsl_timeline_val)) as *mut core::ffi::c_void), (16u64), ((src) as *const core::ffi::c_void), (((cmd).timelines_size) as u64))) != 0 {
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    if ((val).padding) != 0 {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).timeline = kgsl_timeline_by_id((*(dev_priv)).device, (val).timeline);
                    if (!(!(((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).timeline).is_null())) {
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    if (!((_kgsl_context_get(context)) != 0)) {
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    trace_kgsl_drawobj_timeline((val).timeline, (val).seqno);
                    ((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).seqno = (val).seqno;
                    ((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).context = context;
                    ((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).timestamp = queued;
                    { let __old = src; let __nv = (((__old) as *mut u8).wrapping_offset(((cmd).timelines_size) as isize) as *mut core::ffi::c_void); src = __nv; __nv };
                }
            }
            (*(timelineobj)).count = (((cmd).count) as i32);
            kref_get((((&raw mut (*(drawobj)).refcount)) as *mut kref));
            kref_get((((&raw mut (*(timelineobj)).sig_refcount)) as *mut kref));
            ret = kgsl_add_event(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), queued, Some(_timeline_signaled), ((timelineobj) as *mut core::ffi::c_void));
            if (ret) != 0 {
                break '__lbl_event_err;
            }
            return (0 as i32);
        } // label: event_err
        kgsl_timelineobj_signal(timelineobj);
        kgsl_drawobj_put(drawobj);
    } // label: err
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((cmd).count))) { break '__kf_loop_2; }
            kgsl_timeline_put(((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).timeline);
            kgsl_context_put(((*((*(timelineobj)).timelines).wrapping_offset((i) as isize))).context);
        }
    }
    kvfree((((*(timelineobj)).timelines) as *const core::ffi::c_void));
    (*(timelineobj)).timelines = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_event);
    return ret;
    0 as i32
}

// source line 1116
unsafe extern "C" fn kgsl_drawobj_bind_callback(mut op: *mut kgsl_sharedmem_bind_op) {
    let mut bindobj: *mut kgsl_drawobj_bind = (((*(op)).data) as *mut kgsl_drawobj_bind);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(bindobj)).base)) as *mut kgsl_drawobj);
    let mut device: *mut kgsl_device = (*(drawobj)).device;
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(bindobj)).state)) as *mut u64)) as *mut u64));
    if ((*((*(device)).ftbl)).drawctxt_sched).is_some() {
        (((*((*(device)).ftbl)).drawctxt_sched).unwrap_unchecked())(device, (*(drawobj)).context);
    }
    kgsl_context_put((*(drawobj)).context);
    kgsl_drawobj_put(drawobj);
}

// source line 1134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_add_bind(mut dev_priv: *mut kgsl_device_private, mut bindobj: *mut kgsl_drawobj_bind, mut src: *mut core::ffi::c_void, mut cmdsize: u64) -> i32 {
    let mut cmd: kgsl_gpu_aux_command_bind = core::mem::zeroed::<kgsl_gpu_aux_command_bind>();
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut op: *mut kgsl_sharedmem_bind_op = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sharedmem_bind_op);
    let mut ret: i32 = get_aux_command(src, cmdsize, (1 as i32), (((((&raw mut (cmd))) as *mut kgsl_gpu_aux_command_bind)) as *mut core::ffi::c_void), (32u64));
    if (ret) != 0 {
        return ret;
    }
    op = kgsl_sharedmem_create_bind_op(private, (cmd).target, { (1 as i32);
(((cmd).rangeslist) as *mut core::ffi::c_void) }, (((cmd).numranges) as u32), (cmd).rangesize);
    if __kforge_is_err(((op) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((op) as *const core::ffi::c_void))) as i32);
    }
    (*(op)).callback = Some(kgsl_drawobj_bind_callback);
    (*(op)).data = ((bindobj) as *mut core::ffi::c_void);
    (*(bindobj)).bind = op;
    return (0 as i32);
}

// source line 1162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_bind_create(mut device: *mut kgsl_device, mut context: *mut kgsl_context) -> *mut kgsl_drawobj_bind {
    let mut ret: i32 = 0 as i32;
    let mut bindobj: *mut kgsl_drawobj_bind = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_bind);
    if (!(!(bindobj).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_drawobj_bind);
    }
    ret = drawobj_init(device, context, (((&raw mut (*(bindobj)).base)) as *mut kgsl_drawobj), (((8 as u64)) as i32));
    if (ret) != 0 {
        kfree(((bindobj) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_drawobj_bind);
    }
    ((*(bindobj)).base).destroy = Some(bindobj_destroy);
    ((*(bindobj)).base).destroy_object = Some(bindobj_destroy_object);
    return bindobj;
}

// source line 1192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_sync_create(mut device: *mut kgsl_device, mut context: *mut kgsl_context) -> *mut kgsl_drawobj_sync {
    let mut syncobj: *mut kgsl_drawobj_sync = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_sync);
    let mut ret: i32 = 0 as i32;
    if (!(!(syncobj).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_drawobj_sync);
    }
    ret = drawobj_init(device, context, (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj), (((4 as u64)) as i32));
    if (ret) != 0 {
        kfree(((syncobj) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_drawobj_sync);
    }
    ((*(syncobj)).base).destroy = Some(syncobj_destroy);
    ((*(syncobj)).base).destroy_object = Some(syncobj_destroy_object);
    timer_init_key((((&raw mut (*(syncobj)).timer)) as *mut timer_list), Some(syncobj_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    return syncobj;
}

// source line 1226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_cmd_create(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut flags: u32, mut r#type: u32) -> *mut kgsl_drawobj_cmd {
    let mut cmdobj: *mut kgsl_drawobj_cmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((168u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((168u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_cmd);
    let mut ret: i32 = 0 as i32;
    if (!(!(cmdobj).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_drawobj_cmd);
    }
    ret = drawobj_init(device, context, (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj), ((((((r#type) as u64)) & ((3 as u64)))) as i32));
    if (ret) != 0 {
        kfree(((cmdobj) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_drawobj_cmd);
    }
    ((*(cmdobj)).base).destroy = Some(cmdobj_destroy);
    ((*(cmdobj)).base).destroy_object = Some(cmdobj_destroy_object);
    ((*(cmdobj)).base).flags = ((((flags) & ((((3148091 as i32)) as u32)))) as u64);
    INIT_LIST_HEAD((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(cmdobj)).memlist)) as *mut list_head));
    (*(cmdobj)).requeue_cnt = (0 as u32);
    if (!((((((r#type) as u64)) & ((1 as u64)))) != 0)) {
        return cmdobj;
    }
    atomic_inc((((&raw mut (*((*(context)).proc_priv)).cmd_count)) as *mut atomic_t));
    atomic_inc((((&raw mut (*((*((*(context)).proc_priv)).period)).active_cmds)) as *mut atomic_t));
    spin_lock((((&raw mut (*(device)).work_period_lock)) as *mut spinlock));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(device)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((generic___test_and_set_bit((0 as u64), (((((&raw mut (*(device)).flags)) as *mut u64)) as *mut u64))) as i32) } else { ((generic___test_and_set_bit((0 as u64), (((((&raw mut (*(device)).flags)) as *mut u64)) as *mut u64))) as i32) })) != 0)) {
        mod_timer((((&raw mut (*(device)).work_period_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((900 as i32)) as u32)))));
        ((*(device)).gpu_period).begin = ktime_get_ns();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*((*(context)).proc_priv)).period)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((generic___test_and_set_bit((0 as u64), (((((&raw mut (*((*((*(context)).proc_priv)).period)).flags)) as *mut u64)) as *mut u64))) as i32) } else { ((generic___test_and_set_bit((0 as u64), (((((&raw mut (*((*((*(context)).proc_priv)).period)).flags)) as *mut u64)) as *mut u64))) as i32) })) != 0)) {
        kref_get((((&raw mut (*((*((*(context)).proc_priv)).period)).refcount)) as *mut kref));
    }
    spin_unlock((((&raw mut (*(device)).work_period_lock)) as *mut spinlock));
    return cmdobj;
}

// source line 1359
unsafe extern "C" fn _verify_input_list(mut count: u32, mut ptr: *mut core::ffi::c_void, mut size: u32) -> i32 {
    if ((((((count) == ((0 as u32)))) && (((ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) && (((size) == ((0 as u32))))) {
        return (0 as i32);
    }
    if ((((((count) == ((0 as u32)))) || (((ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) || (((size) == ((0 as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (1 as i32);
}

// source line 1373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_cmd_add_ibdesc_list(mut device: *mut kgsl_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut ptr: *mut core::ffi::c_void, mut count: i32) -> i32 {
    let mut ibdesc: kgsl_ibdesc = core::mem::zeroed::<kgsl_ibdesc>();
    let mut baseobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if ((((((*(baseobj)).r#type) as u64)) & ((2 as u64)))) != 0 {
        return (0 as i32);
    }
    ret = _verify_input_list(((count) as u32), ptr, (((32u64)) as u32));
    if ((ret) <= ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            memset((((((&raw mut (ibdesc))) as *mut kgsl_ibdesc)) as *mut core::ffi::c_void), (0 as i32), (32u64));
            if (copy_from_user((((((&raw mut (ibdesc))) as *mut kgsl_ibdesc)) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), (32u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            ret = kgsl_drawobj_cmd_add_ibdesc(device, cmdobj, (((&raw mut (ibdesc))) as *mut kgsl_ibdesc));
            if (ret) != 0 {
                return ret;
            }
            { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((32u64)) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 1407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_sync_add_syncpoints(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync, mut ptr: *mut core::ffi::c_void, mut count: i32) -> i32 {
    let mut sync: kgsl_cmd_syncpoint = core::mem::zeroed::<kgsl_cmd_syncpoint>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if ((count) == ((0 as i32))) {
        return (0 as i32);
    }
    (*(syncobj)).synclist = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (120u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (120u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_sync_event);
    if (((*(syncobj)).synclist) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event))) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            memset((((((&raw mut (sync))) as *mut kgsl_cmd_syncpoint)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            if (copy_from_user((((((&raw mut (sync))) as *mut kgsl_cmd_syncpoint)) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), (24u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            ret = kgsl_drawobj_sync_add_sync(device, syncobj, (((&raw mut (sync))) as *mut kgsl_cmd_syncpoint));
            if (ret) != 0 {
                return ret;
            }
            { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 1441
unsafe extern "C" fn kgsl_drawobj_add_memobject(mut head: *mut list_head, mut obj: *mut kgsl_command_object) -> i32 {
    let mut mem: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    mem = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(memobjs_cache, (3264 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(memobjs_cache, (3264 as u32));
}
_res } }) as *mut kgsl_memobj_node);
    if ((mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(mem)).gpuaddr = (*(obj)).gpuaddr;
    (*(mem)).size = (*(obj)).size;
    (*(mem)).id = (*(obj)).id;
    (*(mem)).offset = (*(obj)).offset;
    (*(mem)).flags = (((*(obj)).flags) as u64);
    (*(mem)).r#priv = (0 as u64);
    list_add_tail((((&raw mut (*(mem)).node)) as *mut list_head), head);
    return (0 as i32);
}

// source line 1467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_cmd_add_cmdlist(mut device: *mut kgsl_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut ptr: *mut core::ffi::c_void, mut size: u32, mut count: u32) -> i32 {
    let mut obj: kgsl_command_object = core::mem::zeroed::<kgsl_command_object>();
    let mut baseobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if ((((((*(baseobj)).r#type) as u64)) & ((2 as u64)))) != 0 {
        return (0 as i32);
    }
    ret = _verify_input_list(count, ptr, size);
    if ((ret) <= ((0 as i32))) {
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            if (copy_struct_from_user((((((&raw mut (obj))) as *mut kgsl_command_object)) as *mut core::ffi::c_void), (32u64), ((ptr) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            if (!(((((obj).flags) & ((7 as u32)))) != 0)) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"invalid cmdobj ctxt %u flags %d id %d offset %llu addr %llx size %llu\n\0".as_ptr()) as *const u8), (*((*(baseobj)).context)).id, (obj).flags, (obj).id, (obj).offset, (obj).gpuaddr, (obj).size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            ret = kgsl_drawobj_add_memobject((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head), (((&raw mut (obj))) as *mut kgsl_command_object));
            if (ret) != 0 {
                return ret;
            }
            { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((32u64)) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 1506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_cmd_add_memlist(mut device: *mut kgsl_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut ptr: *mut core::ffi::c_void, mut size: u32, mut count: u32) -> i32 {
    let mut obj: kgsl_command_object = core::mem::zeroed::<kgsl_command_object>();
    let mut baseobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if ((((((*(baseobj)).r#type) as u64)) & ((2 as u64)))) != 0 {
        return (0 as i32);
    }
    ret = _verify_input_list(count, ptr, size);
    if ((ret) <= ((0 as i32))) {
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            if (copy_struct_from_user((((((&raw mut (obj))) as *mut kgsl_command_object)) as *mut core::ffi::c_void), (32u64), ((ptr) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            if (!(((((obj).flags) & ((8 as u32)))) != 0)) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"invalid memobj ctxt %u flags %d id %d offset %lld addr %lld size %lld\n\0".as_ptr()) as *const u8), (*((*((((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj))).context)).id, (obj).flags, (obj).id, (obj).offset, (obj).gpuaddr, (obj).size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if ((((obj).flags) & ((16 as u32)))) != 0 {
                add_profiling_buffer(device, cmdobj, (obj).gpuaddr, (obj).size, (obj).id, (obj).offset);
            } else {
                ret = kgsl_drawobj_add_memobject((((&raw mut (*(cmdobj)).memlist)) as *mut list_head), (((&raw mut (obj))) as *mut kgsl_command_object));
                if (ret) != 0 {
                    return ret;
                }
            }
            { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((32u64)) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 1552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_create_timestamp_syncobj(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut timestamp: u32) -> *mut kgsl_drawobj_sync {
    let mut syncobj: *mut kgsl_drawobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync);
    let mut r#priv: kgsl_cmd_syncpoint_timestamp = core::mem::zeroed::<kgsl_cmd_syncpoint_timestamp>();
    let mut ret: i32 = 0 as i32;
    syncobj = kgsl_drawobj_sync_create(device, context);
    if __kforge_is_err(((syncobj) as *const core::ffi::c_void)) {
        return syncobj;
    }
    (*(syncobj)).synclist = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_sync_event);
    if (!(!((*(syncobj)).synclist).is_null())) {
        kgsl_drawobj_destroy((((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj));
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_drawobj_sync);
    }
    (r#priv).timestamp = timestamp;
    (r#priv).context_id = (*(context)).id;
    ret = drawobj_add_sync_timestamp(device, syncobj, (((&raw mut (r#priv))) as *mut kgsl_cmd_syncpoint_timestamp));
    if (ret) != 0 {
        kgsl_drawobj_destroy((((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_drawobj_sync);
    }
    return syncobj;
}

// source line 1581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobj_sync_add_synclist(mut device: *mut kgsl_device, mut syncobj: *mut kgsl_drawobj_sync, mut ptr: *mut core::ffi::c_void, mut size: u32, mut count: u32) -> i32 {
    let mut syncpoint: kgsl_command_syncpoint = core::mem::zeroed::<kgsl_command_syncpoint>();
    let mut sync: kgsl_cmd_syncpoint = core::mem::zeroed::<kgsl_cmd_syncpoint>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    ret = _verify_input_list(count, ptr, size);
    if ((ret) <= ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(syncobj)).synclist = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (120u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (120u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_sync_event);
    if (((*(syncobj)).synclist) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event))) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            if (copy_struct_from_user((((((&raw mut (syncpoint))) as *mut kgsl_command_syncpoint)) as *mut core::ffi::c_void), (24u64), ((ptr) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            (sync).r#type = (((syncpoint).r#type) as i32);
            (sync).r#priv = { (1 as i32);
(((syncpoint).r#priv) as *mut core::ffi::c_void) };
            (sync).size = (syncpoint).size;
            ret = kgsl_drawobj_sync_add_sync(device, syncobj, (((&raw mut (sync))) as *mut kgsl_cmd_syncpoint));
            if (ret) != 0 {
                return ret;
            }
            { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 1618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobjs_cache_exit() {
    kmem_cache_destroy(memobjs_cache);
}

// source line 1623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_drawobjs_cache_init() -> i32 {
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    memobjs_cache = __kmem_cache_create_args(((b"kgsl_memobj_node\0".as_ptr()) as *const u8), (((64u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
    if (!(!(memobjs_cache).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

