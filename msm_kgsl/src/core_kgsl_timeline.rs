// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_timeline
// Source: qcom/opensource/graphics-kernel/kgsl_timeline.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_alloc"]
    fn trace_kgsl_timeline_alloc(id: u32, seqno: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_destroy"]
    fn trace_kgsl_timeline_destroy(id: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_fence_alloc"]
    fn trace_kgsl_timeline_fence_alloc(timeline: u32, seqno: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_fence_release"]
    fn trace_kgsl_timeline_fence_release(timeline: u32, seqno: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_signal"]
    fn trace_kgsl_timeline_signal(id: u32, seqno: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_wait"]
    fn trace_kgsl_timeline_wait(flags: u32, tv_sec: i64, tv_nsec: i64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static timeline_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(timeline_get_driver_name);
__init.get_timeline_name = Some(timeline_get_timeline_name);
__init.signaled = Some(timeline_fence_signaled);
__init.release = Some(timeline_fence_release);
__init.enable_signaling = Some(timeline_fence_enable_signaling);
__init } };
}
use __globals::timeline_fence_ops;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timelines_to_fence_array(mut device: *mut kgsl_device, mut timelines: u64, mut count: u32, mut usize: u64, mut any: bool) -> *mut dma_fence {
    let mut uptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut fences: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut val: kgsl_timeline_val = core::mem::zeroed::<kgsl_timeline_val>();
    let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    '__lbl_err: {
        uptr = { (1 as i32);
((timelines) as *mut core::ffi::c_void) };
        ret = (0 as i32);
        if (((!((count) != 0))) || (((count) > ((((((2147483647 as u32)) as i32)) as u32))))) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
        }
        fences = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (77248 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (77248 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut dma_fence);
        if (!(!(fences).is_null())) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                if (copy_struct_from_user((((((&raw mut (val))) as *mut kgsl_timeline_val)) as *mut core::ffi::c_void), (16u64), ((uptr) as *const core::ffi::c_void), usize)) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                if ((val).padding) != 0 {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                timeline = kgsl_timeline_by_id(device, (val).timeline);
                if (!(!(timeline).is_null())) {
                    ret = ((2 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                (*(fences).wrapping_offset((i) as isize)) = kgsl_timeline_fence_alloc(timeline, (val).seqno);
                kgsl_timeline_put(timeline);
                if __kforge_is_err((((*(fences).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err((((*(fences).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                    break '__lbl_err;
                }
                { let __old = uptr; let __nv = (((__old) as *mut u8).wrapping_offset((usize) as isize) as *mut core::ffi::c_void); uptr = __nv; __nv };
            }
        }
        if ((count) == ((((1 as i32)) as u32))) {
            fence = (*(fences).wrapping_offset(((0 as i32)) as isize));
            kfree(((fences) as *const core::ffi::c_void));
            return fence;
        }
        array = dma_fence_array_create(((count) as i32), fences, dma_fence_context_alloc((((1 as i32)) as u32)), (0 as u32));
        if !(array).is_null() {
            return (((&raw mut (*(array)).base)) as *mut dma_fence);
        }
        ret = ((12 as i32)).wrapping_neg();
    } // label: err
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_2; }
            if (!(IS_ERR_OR_NULL((((*(fences).wrapping_offset((i) as isize))) as *const core::ffi::c_void)))) {
                dma_fence_put((*(fences).wrapping_offset((i) as isize)));
            }
        }
    }
    kfree(((fences) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut dma_fence);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence)
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timeline_destroy(mut kref: *mut kref) {
    let mut timeline: *mut kgsl_timeline = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline) };
    { let mut __ret_warn_on: i32 = (((!((!((!((list_empty((((((&raw mut (*(timeline)).fences)) as *mut list_head)) as *const list_head))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_timeline_62();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    { let mut __ret_warn_on: i32 = (((!((!((!((list_empty((((((&raw mut (*(timeline)).events)) as *mut list_head)) as *const list_head))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_timeline_63();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    trace_kgsl_timeline_destroy((((*(timeline)).id) as u32));
    kfree(((timeline) as *const core::ffi::c_void));
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timeline_get(mut timeline: *mut kgsl_timeline) -> *mut kgsl_timeline {
    if !(timeline).is_null() {
        if (!((kref_get_unless_zero((((&raw mut (*(timeline)).r#ref)) as *mut kref))) != 0)) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
        }
    }
    return timeline;
}

// source line 121
unsafe extern "C" fn kgsl_timeline_alloc(mut dev_priv: *mut kgsl_device_private, mut initial: u64) -> *mut kgsl_timeline {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
    let mut id: i32 = 0 as i32;
    timeline = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_timeline);
    if (!(!(timeline).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_timeline);
    }
    idr_preload((3264 as u32));
    spin_lock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    id = idr_alloc((((&raw mut (*(device)).timelines)) as *mut idr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (1 as i32), (0 as i32), (10240 as u32));
    spin_unlock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    idr_preload_end();
    if ((id) < ((0 as i32))) {
        kfree(((timeline) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((id) as i64)) as i64)) as *mut kgsl_timeline);
    }
    (*(timeline)).context = dma_fence_context_alloc((((1 as i32)) as u32));
    (*(timeline)).id = id;
    INIT_LIST_HEAD((((&raw mut (*(timeline)).fences)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(timeline)).events)) as *mut list_head));
    (*(timeline)).value = initial;
    (*(timeline)).dev_priv = dev_priv;
    snprintf((((((&raw mut (*(timeline)).name)) as *const u8)) as *mut u8), (32u64), ((b"kgsl-sw-timeline-%d\0".as_ptr()) as *const u8), id);
    trace_kgsl_timeline_alloc(((id) as u32), initial);
    {
        spinlock_check((((&raw mut (*(timeline)).lock)) as *mut spinlock));
        (*((((&raw mut (*(timeline)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock));
        (*((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    kref_init((((&raw mut (*(timeline)).r#ref)) as *mut kref));
    return timeline;
}

// source line 164
unsafe extern "C" fn to_timeline_fence(mut fence: *mut dma_fence) -> *mut kgsl_timeline_fence {
    return { {
}
(((((((fence) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) };
}

// source line 169
unsafe extern "C" fn timeline_fence_release(mut fence: *mut dma_fence) {
    let mut f: *mut kgsl_timeline_fence = to_timeline_fence(fence);
    let mut timeline: *mut kgsl_timeline = (*(f)).timeline;
    let mut cur: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    let mut temp: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut kgsl_timeline_fence = { {
}
((((((((*((((&raw mut (*(timeline)).fences)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; cur = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(cur)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_timeline_fence = temp; cur = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(temp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cur)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(timeline)).fences)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((f) != (cur)) {
                continue '__kf_loop_1;
            }
            list_del_init((((&raw mut (*(f)).node)) as *mut list_head));
            break '__kf_loop_1;
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock), flags);
    trace_kgsl_timeline_fence_release((((*((*(f)).timeline)).id) as u32), (*(fence)).seqno);
    log_kgsl_timeline_fence_release_event((((*((*(f)).timeline)).id) as u32), (*(fence)).seqno);
    kgsl_timeline_put((*(f)).timeline);
    dma_fence_free(fence);
}

// source line 194
unsafe extern "C" fn timeline_fence_signaled(mut fence: *mut dma_fence) -> bool {
    let mut f: *mut kgsl_timeline_fence = to_timeline_fence(fence);
    return (!(__dma_fence_is_later(fence, (*(fence)).seqno, (*((*(f)).timeline)).value)));
}

// source line 201
unsafe extern "C" fn timeline_fence_enable_signaling(mut fence: *mut dma_fence) -> bool {
    return (!(timeline_fence_signaled(fence)));
}

// source line 211
unsafe extern "C" fn timeline_get_driver_name(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"kgsl-sw-timeline\0".as_ptr()) as *const u8);
}

// source line 216
unsafe extern "C" fn timeline_get_timeline_name(mut fence: *mut dma_fence) -> *const u8 {
    let mut f: *mut kgsl_timeline_fence = to_timeline_fence(fence);
    return (((&raw mut (*((*(f)).timeline)).name)) as *const u8);
}

// source line 231
unsafe extern "C" fn kgsl_timeline_add_fence(mut timeline: *mut kgsl_timeline, mut fence: *mut kgsl_timeline_fence) {
    let mut entry: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        entry = { {
}
((((((((*((((&raw mut (*(timeline)).fences)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(timeline)).fences)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(fence)).base).seqno) < (((*(entry)).base).seqno)) {
                list_add_tail((((&raw mut (*(fence)).node)) as *mut list_head), (((&raw mut (*(entry)).node)) as *mut list_head));
                spin_unlock_irqrestore((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock), flags);
                return;
            }
        }
    }
    list_add_tail((((&raw mut (*(fence)).node)) as *mut list_head), (((&raw mut (*(timeline)).fences)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock), flags);
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timeline_add_signal(mut signal: *mut kgsl_timeline_event) {
    let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
    let mut event: *mut kgsl_timeline_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_event);
    let mut flags: u64 = 0 as u64;
    '__lbl_done: {
        timeline = (*(signal)).timeline;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(timeline)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((*(timeline)).value) >= ((*(signal)).seqno)) {
            break '__lbl_done;
        }
        {
            event = { {
}
((((((((*((((&raw mut (*(timeline)).events)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_event) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_timeline_event = { {
}
(((((((((*(event)).node).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_event) }; event = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(timeline)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(event)).seqno) <= ((*(signal)).seqno)) {
                    break '__kf_loop_1;
                }
            }
        }
        list_add((((&raw mut (*(signal)).node)) as *mut list_head), (((&raw mut (*(event)).node)) as *mut list_head));
    } // label: done
    spin_unlock_irqrestore((((&raw mut (*(timeline)).lock)) as *mut spinlock), flags);
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timeline_signal(mut timeline: *mut kgsl_timeline, mut seqno: u64) {
    let mut fence: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    let mut tmp: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    let mut event: *mut kgsl_timeline_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_event);
    let mut tmp_event: *mut kgsl_timeline_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_event);
    let mut temp: list_head = core::mem::zeroed::<list_head>();
    '__lbl_unlock: {
        INIT_LIST_HEAD((((&raw mut (temp))) as *mut list_head));
        spin_lock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
        if ((seqno) < ((*(timeline)).value)) {
            break '__lbl_unlock;
        }
        trace_kgsl_timeline_signal((((*(timeline)).id) as u32), seqno);
        (*(timeline)).value = seqno;
        {
            { { let __v: *mut kgsl_timeline_event = { {
}
((((((((*((((&raw mut (*(timeline)).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_event) }; event = __v; __v }; { let __v: *mut kgsl_timeline_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_event) }; tmp_event = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_timeline_event = tmp_event; event = __v; __v }; { let __v: *mut kgsl_timeline_event = { {
}
(((((((((*(tmp_event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_event) }; tmp_event = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(timeline)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(event)).seqno) > (seqno)) {
                    break '__kf_loop_1;
                }
                list_del((((&raw mut (*(event)).node)) as *mut list_head));
            }
        }
        spin_lock((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock));
        {
            { { let __v: *mut kgsl_timeline_fence = { {
}
((((((((*((((&raw mut (*(timeline)).fences)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(fence)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut kgsl_timeline_fence = tmp; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(fence)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(timeline)).fences)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (((((timeline_fence_signaled((((&raw mut (*(fence)).base)) as *mut dma_fence))) as i32)) != 0) && ((kref_get_unless_zero((((&raw mut ((*(fence)).base).refcount)) as *mut kref))) != 0)) {
                    list_move((((&raw mut (*(fence)).node)) as *mut list_head), (((&raw mut (temp))) as *mut list_head));
                }
            }
        }
        spin_unlock((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock));
        {
            { { let __v: *mut kgsl_timeline_fence = { {
}
((((((((*((((&raw mut (temp))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(fence)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut kgsl_timeline_fence = tmp; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(fence)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (temp))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                dma_fence_signal_locked((((&raw mut (*(fence)).base)) as *mut dma_fence));
                dma_fence_put((((&raw mut (*(fence)).base)) as *mut dma_fence));
            }
        }
    } // label: unlock
    spin_unlock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timeline_fence_alloc(mut timeline: *mut kgsl_timeline, mut seqno: u64) -> *mut dma_fence {
    let mut fence: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    fence = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_timeline_fence);
    if (!(!(fence).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
    }
    (*(fence)).timeline = kgsl_timeline_get(timeline);
    if (!(!((*(fence)).timeline).is_null())) {
        kfree(((fence) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((2 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
    }
    dma_fence_init64((((&raw mut (*(fence)).base)) as *mut dma_fence), (((&raw const (timeline_fence_ops))) as *const dma_fence_ops), (((&raw mut (*(timeline)).lock)) as *mut spinlock), (*(timeline)).context, seqno);
    INIT_LIST_HEAD((((&raw mut (*(fence)).node)) as *mut list_head));
    spin_lock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
    if (!(dma_fence_is_signaled_locked((((&raw mut (*(fence)).base)) as *mut dma_fence)))) {
        kgsl_timeline_add_fence(timeline, fence);
    }
    trace_kgsl_timeline_fence_alloc((((*(timeline)).id) as u32), seqno);
    spin_unlock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
    log_kgsl_timeline_fence_alloc_event((((*(timeline)).id) as u32), seqno);
    return (((&raw mut (*(fence)).base)) as *mut dma_fence);
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_timeline_create(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut param: *mut kgsl_timeline_create = ((data) as *mut kgsl_timeline_create);
    let mut timeline: *mut kgsl_timeline = kgsl_timeline_alloc(dev_priv, (*(param)).seqno);
    if __kforge_is_err(((timeline) as *const core::ffi::c_void)) {
        return __kforge_ptr_err(((timeline) as *const core::ffi::c_void));
    }
    spin_lock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    idr_replace((((&raw mut (*(device)).timelines)) as *mut idr), ((timeline) as *mut core::ffi::c_void), (((*(timeline)).id) as u64));
    (*(param)).id = (((*(timeline)).id) as u32);
    spin_unlock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    return (0 as i64);
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timeline_by_id(mut device: *mut kgsl_device, mut id: u32) -> *mut kgsl_timeline {
    let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
    let mut ret: i32 = (0 as i32);
    spin_lock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    timeline = ((idr_find((((((&raw mut (*(device)).timelines)) as *mut idr)) as *const idr), ((id) as u64))) as *mut kgsl_timeline);
    if !(timeline).is_null() {
        ret = kref_get_unless_zero((((&raw mut (*(timeline)).r#ref)) as *mut kref));
    }
    spin_unlock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    return (if (ret) != 0 { timeline } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline) });
}

// source line 385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_timeline_wait(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut param: *mut kgsl_timeline_wait = ((data) as *mut kgsl_timeline_wait);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut timeout: u64 = 0 as u64;
    let mut ret: i64 = 0 as i64;
    if (((((*(param)).flags) != ((((2 as i32)) as u32)))) && ((((*(param)).flags) != ((((1 as i32)) as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((*(param)).padding) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    fence = kgsl_timelines_to_fence_array(device, (*(param)).timelines, (*(param)).count, (((*(param)).timelines_size) as u64), (((*(param)).flags) == ((((2 as i32)) as u32))));
    if __kforge_is_err(((fence) as *const core::ffi::c_void)) {
        return __kforge_ptr_err(((fence) as *const core::ffi::c_void));
    }
    if (((*(param)).tv_sec) >= ((9223372036 as i64))) {
        timeout = (((((9223372036854775807 as u64)) as i64)) as u64);
    } else {
        let mut time: i64 = ktime_set((*(param)).tv_sec, (((*(param)).tv_nsec) as u64));
        timeout = msecs_to_jiffies(((ktime_to_ms(time)) as u32));
    }
    trace_kgsl_timeline_wait((*(param)).flags, (*(param)).tv_sec, (*(param)).tv_nsec);
    if (!((timeout) != 0)) {
        ret = (((if (((dma_fence_is_signaled(fence)) as i32)) != 0 { (0 as i32) } else { ((16 as i32)).wrapping_neg() })) as i64);
    } else {
        ret = dma_fence_wait_timeout(fence, ((1 as i32)) != 0, ((timeout) as i64));
        if (!((ret) != 0)) {
            ret = ((((110 as i32)).wrapping_neg()) as i64);
        } else {
            if ((ret) > ((0 as i64))) {
                ret = (0 as i64);
            }
        }
    }
    dma_fence_put(fence);
    return ret;
}

// source line 435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_timeline_query(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_timeline_val = ((data) as *mut kgsl_timeline_val);
    let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
    let mut event: *mut kgsl_timeline_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_event);
    let mut seqno: u64 = 0 as u64;
    if ((*(param)).padding) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    timeline = kgsl_timeline_by_id((*(dev_priv)).device, (*(param)).timeline);
    if (!(!(timeline).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    spin_lock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
    seqno = (*(timeline)).value;
    {
        event = { {
}
((((((((*((((&raw mut (*(timeline)).events)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_event) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_timeline_event = { {
}
(((((((((*(event)).node).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_event) }; event = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(timeline)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if kgsl_check_timestamp((*((*(event)).context)).device, (*(event)).context, (*(event)).timestamp) {
                seqno = (*(event)).seqno;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
    (*(param)).seqno = seqno;
    kgsl_timeline_put(timeline);
    return (0 as i64);
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_timeline_fence_get(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut param: *mut kgsl_timeline_fence_get = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence_get);
    let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut ret: i32 = 0 as i32;
    let mut fd: i32 = 0 as i32;
    '__lbl_out: {
        device = (*(dev_priv)).device;
        param = ((data) as *mut kgsl_timeline_fence_get);
        ret = (0 as i32);
        timeline = kgsl_timeline_by_id(device, (*(param)).timeline);
        if (!(!(timeline).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        fence = kgsl_timeline_fence_alloc(timeline, (*(param)).seqno);
        if __kforge_is_err(((fence) as *const core::ffi::c_void)) {
            kgsl_timeline_put(timeline);
            return __kforge_ptr_err(((fence) as *const core::ffi::c_void));
        }
        fd = get_unused_fd_flags((((524288 as i32)) as u32));
        if ((fd) < ((0 as i32))) {
            ret = fd;
            break '__lbl_out;
        }
        sync_file = sync_file_create(fence);
        if !(sync_file).is_null() {
            fd_install(((fd) as u32), (*(sync_file)).file);
            (*(param)).handle = fd;
        } else {
            put_unused_fd(((fd) as u32));
            ret = ((12 as i32)).wrapping_neg();
        }
    } // label: out
    dma_fence_put(fence);
    kgsl_timeline_put(timeline);
    return ((ret) as i64);
    0 as i64
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_timeline_signal(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut param: *mut kgsl_timeline_signal = ((data) as *mut kgsl_timeline_signal);
    let mut timelines: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    if (!(((*(param)).timelines_size) != 0)) {
        (*(param)).timelines_size = (((16u64)) as u32);
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    if (!(((*(param)).count) != 0)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    timelines = (*(param)).timelines;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(param)).count))) { break '__kf_loop_1; }
            let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
            let mut val: kgsl_timeline_val = core::mem::zeroed::<kgsl_timeline_val>();
            if (copy_struct_from_user((((((&raw mut (val))) as *mut kgsl_timeline_val)) as *mut core::ffi::c_void), (16u64), (({ (1 as i32);
((timelines) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(param)).timelines_size) as u64))) != 0 {
                return ((((14 as i32)).wrapping_neg()) as i64);
            }
            if ((val).padding) != 0 {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            timeline = kgsl_timeline_by_id(device, (val).timeline);
            if (!(!(timeline).is_null())) {
                return ((((19 as i32)).wrapping_neg()) as i64);
            }
            kgsl_timeline_signal(timeline, (val).seqno);
            kgsl_timeline_put(timeline);
            { let __old = timelines; let __nv = __old.wrapping_add((((*(param)).timelines_size) as u64)); timelines = __nv; __nv };
        }
    }
    return (0 as i64);
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_timeline_destroy(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut fence: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    let mut tmp: *mut kgsl_timeline_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline_fence);
    let mut timeline: *mut kgsl_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline);
    let mut temp: list_head = core::mem::zeroed::<list_head>();
    let mut param: *mut u32 = ((data) as *mut u32);
    if (((*(param))) == ((0 as u32))) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    spin_lock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    timeline = ((idr_find((((((&raw mut (*(device)).timelines)) as *mut idr)) as *const idr), (((*(param))) as u64))) as *mut kgsl_timeline);
    if ((timeline) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_timeline))) {
        spin_unlock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if (((*(timeline)).dev_priv) != (dev_priv)) {
        spin_unlock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    idr_remove((((&raw mut (*(device)).timelines)) as *mut idr), (((*(timeline)).id) as u64));
    spin_unlock((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
    INIT_LIST_HEAD((((&raw mut (temp))) as *mut list_head));
    let mut __fence_flags: u64 = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock)));
    {
        { { let __v: *mut kgsl_timeline_fence = { {
}
((((((((*((((&raw mut (*(timeline)).fences)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(fence)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_timeline_fence = tmp; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(fence)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(timeline)).fences)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((kref_get_unless_zero((((&raw mut ((*(fence)).base).refcount)) as *mut kref))) != 0)) {
                list_del_init((((&raw mut (*(fence)).node)) as *mut list_head));
            }
        }
    }
    list_replace_init((((&raw mut (*(timeline)).fences)) as *mut list_head), (((&raw mut (temp))) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(timeline)).fence_lock)) as *mut spinlock), __fence_flags);
    spin_lock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
    {
        { { let __v: *mut kgsl_timeline_fence = { {
}
((((((((*((((&raw mut (temp))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(fence)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut kgsl_timeline_fence = tmp; fence = __v; __v }; { let __v: *mut kgsl_timeline_fence = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_timeline_fence) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(fence)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (temp))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            dma_fence_set_error((((&raw mut (*(fence)).base)) as *mut dma_fence), ((2 as i32)).wrapping_neg());
            dma_fence_signal_locked((((&raw mut (*(fence)).base)) as *mut dma_fence));
            dma_fence_put((((&raw mut (*(fence)).base)) as *mut dma_fence));
        }
    }
    spin_unlock_irq((((&raw mut (*(timeline)).lock)) as *mut spinlock));
    kgsl_timeline_put(timeline);
    return (0 as i64);
}

