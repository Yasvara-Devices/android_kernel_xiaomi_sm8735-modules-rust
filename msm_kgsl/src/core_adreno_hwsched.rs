// ===========================================================================
// LAYER 1: Module Core Logic — adreno_hwsched
// Source: qcom/opensource/graphics-kernel/adreno_hwsched.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t64_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_done"]
    fn trace_adreno_cmdbatch_done(ctx_id: u32, ctx_prio: u32, timestamp: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_fault"]
    fn trace_adreno_cmdbatch_fault(cmdobj: *mut kgsl_drawobj_cmd, fault: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_queued"]
    fn trace_adreno_cmdbatch_queued(drawobj: *mut kgsl_drawobj, queued: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_ready"]
    fn trace_adreno_cmdbatch_ready(ctx_id: u32, ctx_prio: u32, timestamp: u32, requeue_cnt: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_submitted"]
    fn trace_adreno_cmdbatch_submitted(drawobj: *mut kgsl_drawobj, info: *mut submission_info, ticks: u64, secs: u64, usecs: u64, q_inflight: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_cmdbatch_sync"]
    fn trace_adreno_cmdbatch_sync(ctx_id: u32, ctx_prio: u32, timestamp: u32, ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_drawctxt_sleep"]
    fn trace_adreno_drawctxt_sleep(drawctxt: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_drawctxt_wake"]
    fn trace_adreno_drawctxt_wake(drawctxt: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_gpu_fault"]
    fn trace_adreno_gpu_fault(ctx: u32, ts: u32, status: u32, rptr: u32, wptr: u32, ib1base: u64, ib1size: u32, ib2base: u64, ib2size: u32, rb_id: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_adreno_syncobj_submitted"]
    fn trace_adreno_syncobj_submitted(id: u32, timestamp: u32, num_syncobj: u32, ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_dispatch_queue_context"]
    fn trace_dispatch_queue_context(drawctxt: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t64_trace_kgsl_hfi_send"]
    fn trace_kgsl_hfi_send(id: u32, size: u32, seqnum: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static _context_drawqueue_size: u32 = (((127 as i32)) as u32);
    pub static _context_queue_wait: u32 = (((10000 as i32)) as u32);
    pub static _fault_throttle_time: u32 = (((2000 as i32)) as u32);
    pub static _fault_throttle_burst: u32 = (((3 as i32)) as u32);
    pub static mut jobs_cache: *mut kmem_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
    pub static mut obj_cache: *mut kmem_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
    pub static adreno_attr_preemption: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"preemption\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_preemption_show);
__init.store = Some(_preemption_store);
__init } };
    pub static adreno_attr_preempt_count: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"preempt_count\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>::None);
__init.show = Some(_preempt_count_show);
__init } };
    pub static adreno_attr_ft_long_ib_detect: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"ft_long_ib_detect\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_ft_long_ib_detect_show);
__init.store = Some(_ft_long_ib_detect_store);
__init } };
    pub static mut _hwsched_attr_list: [*const attribute; 4] = unsafe { { let mut __init: [*const attribute; 4] = core::mem::zeroed();
__init[0] = (((&raw const ((adreno_attr_preemption).attr).attr)) as *const attribute);
__init[1] = (((&raw const ((adreno_attr_preempt_count).attr).attr)) as *const attribute);
__init[2] = (((&raw const ((adreno_attr_ft_long_ib_detect).attr).attr)) as *const attribute);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
    pub static hwsched_ops: adreno_dispatch_ops = unsafe { { let mut __init: adreno_dispatch_ops = core::mem::zeroed();
__init.close = Some(adreno_hwsched_dispatcher_close);
__init.queue_cmds = Some(adreno_hwsched_queue_cmds);
__init.queue_context = Some(adreno_hwsched_queue_context);
__init.create_hw_fence = Some(adreno_hwsched_create_hw_fence);
__init } };
}
use __globals::_context_drawqueue_size;
use __globals::_context_queue_wait;
use __globals::_fault_throttle_time;
use __globals::_fault_throttle_burst;
use __globals::jobs_cache;
use __globals::obj_cache;
use __globals::adreno_attr_preemption;
use __globals::adreno_attr_preempt_count;
use __globals::adreno_attr_ft_long_ib_detect;
use __globals::_hwsched_attr_list;
use __globals::hwsched_ops;

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_context_queue_enabled(mut adreno_dev: *mut adreno_device) -> bool {
    return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
}

// source line 52
unsafe extern "C" fn is_cmdobj(mut drawobj: *mut kgsl_drawobj) -> bool {
    return ((((((*(drawobj)).r#type) as u64)) & ((1 as u64)))) != 0;
}

// source line 57
unsafe extern "C" fn _check_context_queue(mut drawctxt: *mut adreno_context, mut count: u32) -> bool {
    let mut ret: bool = false;
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    if kgsl_context_invalid((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) {
        ret = ((0 as i32)) != 0;
    } else {
        ret = ((if (((((((*(drawctxt)).queued) as u32)).wrapping_add(count))) < (_context_drawqueue_size)) { (1 as i32) } else { (0 as i32) })) != 0;
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return ret;
}

// source line 78
unsafe extern "C" fn _pop_drawobj(mut drawctxt: *mut adreno_context) {
    (*(drawctxt)).drawqueue_head = { let __a: u32 = (((*(drawctxt)).drawqueue_head).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    { let __lp = ((&raw mut (*(drawctxt)).queued)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
}

// source line 85
unsafe extern "C" fn _retire_syncobj(mut adreno_dev: *mut adreno_device, mut syncobj: *mut kgsl_drawobj_sync, mut drawctxt: *mut adreno_context) -> i32 {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    if (!(kgsl_drawobj_events_pending(syncobj))) {
        _pop_drawobj(drawctxt);
        kgsl_drawobj_destroy((((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj));
        return (0 as i32);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((((*(syncobj)).flags) as u64)) & ((2 as u64)))) != 0)) {
        return (1 as i32);
    }
    if (!(((*(syncobj)).timeout_jiffies) != 0)) {
        (*(syncobj)).timeout_jiffies = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((5000 as i32)) as u32))));
        mod_timer((((&raw mut (*(syncobj)).timer)) as *mut timer_list), (*(syncobj)).timeout_jiffies);
    }
    return ((11 as i32)).wrapping_neg();
}

// source line 116
unsafe extern "C" fn _marker_expired(mut markerobj: *mut kgsl_drawobj_cmd) -> bool {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(markerobj)).base)) as *mut kgsl_drawobj);
    return ((((((*(drawobj)).flags) & ((((2 as i32)) as u64)))) != 0) && ((((kgsl_check_timestamp((*(drawobj)).device, (*(drawobj)).context, (*(markerobj)).marker_timestamp)) as i32)) != 0));
}

// source line 126
unsafe extern "C" fn _retire_timestamp_only(mut drawobj: *mut kgsl_drawobj) {
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    let mut device: *mut kgsl_device = (*(context)).device;
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((*(context)).id) as u64)).wrapping_mul((40u64))), (*(drawobj)).timestamp);
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*(context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (*(drawobj)).timestamp);
    msm_perf_events_update((0 as u32), (((3 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
    if ((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0 {
        atomic64_inc((((&raw mut (*((*((*(drawobj)).context)).proc_priv)).frame_count)) as *mut atomic64_t));
        atomic_inc((((&raw mut (*((*((*((*(drawobj)).context)).proc_priv)).period)).frames)) as *mut atomic_t));
    }
    kgsl_process_event_group(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group));
}

// source line 157
unsafe extern "C" fn _retire_timestamp(mut drawobj: *mut kgsl_drawobj) {
    _retire_timestamp_only(drawobj);
    kgsl_drawobj_destroy(drawobj);
}

// source line 164
unsafe extern "C" fn _retire_markerobj(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut drawctxt: *mut adreno_context) -> i32 {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    if _marker_expired(cmdobj) {
        set_bit((((7 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            _retire_timestamp_only((((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj));
            return (1 as i32);
        }
        _pop_drawobj(drawctxt);
        _retire_timestamp((((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj));
        return (0 as i32);
    }
    return (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 { (1 as i32) } else { ((11 as i32)).wrapping_neg() });
}

// source line 198
unsafe extern "C" fn _retire_timelineobj(mut drawobj: *mut kgsl_drawobj, mut drawctxt: *mut adreno_context) -> i32 {
    _pop_drawobj(drawctxt);
    kgsl_drawobj_destroy(drawobj);
    return (0 as i32);
}

// source line 206
unsafe extern "C" fn drawqueue_retire_bindobj(mut drawobj: *mut kgsl_drawobj, mut drawctxt: *mut adreno_context) -> i32 {
    let mut bindobj: *mut kgsl_drawobj_bind = BINDOBJ(drawobj);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(bindobj)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(bindobj)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(bindobj)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        _pop_drawobj(drawctxt);
        _retire_timestamp(drawobj);
        return (0 as i32);
    }
    if (!(test_and_set_bit((0 as i64), (((((&raw mut (*(bindobj)).state)) as *mut u64)) as *mut u64)))) {
        _kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        kref_get((((&raw mut (*(drawobj)).refcount)) as *mut kref));
        kgsl_sharedmem_bind_ranges((*(bindobj)).bind);
    }
    return ((11 as i32)).wrapping_neg();
}

// source line 239
unsafe extern "C" fn _process_drawqueue_get_next_drawobj(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> *mut kgsl_drawobj {
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut i: u32 = (*(drawctxt)).drawqueue_head;
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut ret: i32 = (0 as i32);
    if (((*(drawctxt)).drawqueue_head) == ((*(drawctxt)).drawqueue_tail)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    }
    {
        i = (*(drawctxt)).drawqueue_head;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = { let __a: u32 = ((i).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }; i = __v; __v }; }
            if !(((i) != ((*(drawctxt)).drawqueue_tail))) { break '__kf_loop_1; }
            drawobj = (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize));
            if (!(!(drawobj).is_null())) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
            }
            match (((*(drawobj)).r#type) as i128) {
                1 => '__kf_sw_2: {
                    cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
                    if (((((((*(cmdobj)).numibs) as u64)) > ((82 as u64)))) && (!((*(hwsched)).big_cmdobj).is_null())) {
                        return ((__kforge_err_ptr((((((28 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_drawobj);
                    }
                    return drawobj;
                },
                4 => '__kf_sw_2: {
                    ret = _retire_syncobj(adreno_dev, { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) }, drawctxt);
                    if ((ret) == ((1 as i32))) {
                        return drawobj;
                    }
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    ret = _retire_markerobj(adreno_dev, { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) }, drawctxt);
                    if ((ret) == ((1 as i32))) {
                        return drawobj;
                    }
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    ret = drawqueue_retire_bindobj(drawobj, drawctxt);
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    ret = _retire_timelineobj(drawobj, drawctxt);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
            }
            if (ret) != 0 {
                return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_drawobj);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
}

// source line 308
#[inline(always)]
unsafe extern "C" fn hwsched_dispatcher_requeue_drawobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj) -> i32 {
    let mut prev: u32 = 0 as u32;
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    if kgsl_context_is_bad((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) {
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        kgsl_drawobj_destroy(drawobj);
        return ((2 as i32)).wrapping_neg();
    }
    prev = (if (((*(drawctxt)).drawqueue_head) == ((0 as u32))) { (((127 as i32)) as u32) } else { (((*(drawctxt)).drawqueue_head).wrapping_sub((((1 as i32)) as u32))) });
    { let mut __ret_warn_on: i32 = (((!((!(((prev) == ((*(drawctxt)).drawqueue_tail))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_hwsched_154();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset((prev) as isize)) = drawobj;
    { let __lp = ((&raw mut (*(drawctxt)).queued)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(drawctxt)).drawqueue_head = prev;
    if is_cmdobj(drawobj) {
        let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
        { let __lp = ((&raw mut (*(cmdobj)).requeue_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 355
unsafe extern "C" fn hwsched_queue_context(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut job: *mut adreno_dispatch_job = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatch_job);
    if kgsl_context_detached((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) {
        return (0 as i32);
    }
    if (!((_kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) != 0)) {
        return (0 as i32);
    }
    job = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(jobs_cache, (2080 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(jobs_cache, (2080 as u32));
}
_res } }) as *mut adreno_dispatch_job);
    if (!(!(job).is_null())) {
        kgsl_context_put((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        return ((12 as i32)).wrapping_neg();
    }
    (*(job)).drawctxt = drawctxt;
    trace_dispatch_queue_context(drawctxt);
    llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(hwsched)).jobs)) as *mut llist_head)).wrapping_offset((((*(drawctxt)).base).priority) as isize))) as *mut llist_head));
    return (0 as i32);
}

// source line 385
unsafe extern "C" fn is_marker_skip(mut drawobj: *mut kgsl_drawobj) -> bool {
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    if (((((*(drawobj)).r#type) as u64)) != ((2 as u64))) {
        return ((0 as i32)) != 0;
    }
    cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 400
unsafe extern "C" fn _abort_submission(mut adreno_dev: *mut adreno_device) -> bool {
    {
        {
        }
        core::arch::asm!("dmb ishld", options(nostack));
    }
    if (((atomic_read((((((&raw mut (*(adreno_dev)).halt)) as *mut atomic_t)) as *const atomic_t))) != 0) || ((atomic_read((((((&raw mut (*(adreno_dev)).scheduler_fault)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 418
unsafe extern "C" fn hwsched_sendcmd(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut hwsched: *mut adreno_hwsched = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hwsched);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut ret: i32 = 0 as i32;
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut is_current_rt: i32 = 0 as i32;
    let mut nice: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
        context = (*(drawobj)).context;
        is_current_rt = ((rt_task(get_current())) as i32);
        nice = task_nice(((get_current()) as *const task_struct));
        obj = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(obj_cache, (3264 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(obj_cache, (3264 as u32));
}
_res } }) as *mut cmd_list_obj);
        if (!(!(obj).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if (!((is_current_rt) != 0)) {
            sched_set_fifo(get_current());
        }
        if _abort_submission(adreno_dev) {
            ret = ((16 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        if kgsl_context_detached(context) {
            ret = ((2 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        { let __lp = ((&raw mut (*(hwsched)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((*(hwsched)).inflight) == ((((1 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            ret = adreno_active_count_get(adreno_dev);
            if (ret) != 0 {
                { let __lp = ((&raw mut (*(hwsched)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                break '__lbl_done;
            }
            set_bit((0 as i64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *mut u64));
        }
        ret = (((*((*(hwsched)).hwsched_ops)).submit_drawobj).unwrap_unchecked())(adreno_dev, drawobj);
        if (ret) != 0 {
            if (((*(hwsched)).inflight) == ((((1 as i32)) as u32))) {
                adreno_active_count_put(adreno_dev);
                clear_bit((0 as i64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *mut u64));
            }
            { let __lp = ((&raw mut (*(hwsched)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            break '__lbl_done;
        }
        if (((((*(hwsched)).inflight) == ((((1 as i32)) as u32)))) && ((!(test_and_set_bit((((1 as i32)) as i64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *mut u64)))))) {
            reinit_completion((((&raw mut (*(hwsched)).idle_gate)) as *mut completion));
        }
        if is_cmdobj(drawobj) {
            cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                kmem_cache_free(obj_cache, ((obj) as *mut core::ffi::c_void));
                kgsl_drawobj_destroy(drawobj);
                break '__lbl_done;
            }
            if (((((*(cmdobj)).numibs) as u64)) > ((82 as u64))) {
                (*(hwsched)).big_cmdobj = cmdobj;
                kref_get((((&raw mut (*(drawobj)).refcount)) as *mut kref));
            }
        }
        (*(obj)).drawobj = drawobj;
        list_add_tail((((&raw mut (*(obj)).node)) as *mut list_head), (((&raw mut (*(hwsched)).cmd_list)) as *mut list_head));
    } // label: done
    if (!((is_current_rt) != 0)) {
        sched_set_normal(get_current(), nice);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (ret) != 0 {
        kmem_cache_free(obj_cache, ((obj) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 518
unsafe extern "C" fn hwsched_sendcmds(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut count: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
        let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        drawobj = _process_drawqueue_get_next_drawobj(adreno_dev, drawctxt);
        if IS_ERR_OR_NULL(((drawobj) as *const core::ffi::c_void)) {
            if __kforge_is_err(((drawobj) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((drawobj) as *const core::ffi::c_void))) as i32);
            }
            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
            break '__kf_loop_1;
        }
        _pop_drawobj(drawctxt);
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        if (((((is_cmdobj(drawobj)) as i32)) != 0) || ((((is_marker_skip(drawobj)) as i32)) != 0)) {
            cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
            context = (*(drawobj)).context;
            trace_adreno_cmdbatch_ready((*(context)).id, (*(context)).priority, (*(drawobj)).timestamp, (*(cmdobj)).requeue_cnt);
        }
        ret = hwsched_sendcmd(adreno_dev, drawobj);
        if ((ret) != ((0 as i32))) {
            if ((ret) == (((2 as i32)).wrapping_neg())) {
                kgsl_drawobj_destroy(drawobj);
            } else {
                let mut r: i32 = hwsched_dispatcher_requeue_drawobj(drawctxt, drawobj);
                if (r) != 0 {
                    ret = r;
                }
            }
            break '__kf_loop_1;
        }
        if !(cmdobj).is_null() {
            (*(drawctxt)).submitted_timestamp = (*(drawobj)).timestamp;
        }
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    if _check_context_queue(drawctxt, (0 as u32)) {
        __wake_up((((&raw mut (*(drawctxt)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if (!((ret) != 0)) {
        ret = count;
    }
    return ret;
}

// source line 602
unsafe extern "C" fn hwsched_handle_jobs_list(mut adreno_dev: *mut adreno_device, mut id: i32, mut map: *mut u64, mut list: *mut llist_node) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut job: *mut adreno_dispatch_job = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatch_job);
    let mut next: *mut adreno_dispatch_job = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatch_job);
    if (!(!(list).is_null())) {
        return;
    }
    list = llist_reverse_order(list);
    {
        job = { {
}
(((((((list) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_dispatch_job) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_dispatch_job = next; job = __v; __v }; }
            if !(((((((job) as u64)) != ((0 as u64)))) && (({ { let __v: *mut adreno_dispatch_job = { {
}
(((((((((*(job)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_dispatch_job) }; next = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            let mut ret: i32 = 0 as i32;
            if kgsl_context_is_bad((((&raw mut (*((*(job)).drawctxt)).base)) as *mut kgsl_context)) {
                kgsl_context_put((((&raw mut (*((*(job)).drawctxt)).base)) as *mut kgsl_context));
                kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                continue '__kf_loop_1;
            }
            if test_and_set_bit(((((*((*(job)).drawctxt)).base).id) as i64), ((map) as *mut u64)) {
                kgsl_context_put((((&raw mut (*((*(job)).drawctxt)).base)) as *mut kgsl_context));
                kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                continue '__kf_loop_1;
            }
            ret = hwsched_sendcmds(adreno_dev, (*(job)).drawctxt);
            if (((!((ret) != 0))) || (((ret) == (((2 as i32)).wrapping_neg())))) {
                kgsl_context_put((((&raw mut (*((*(job)).drawctxt)).base)) as *mut kgsl_context));
                kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                continue '__kf_loop_1;
            }
            if ((ret) == (((28 as i32)).wrapping_neg())) {
                llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(hwsched)).requeue)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
            } else {
                llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(hwsched)).jobs)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
            }
        }
    }
}

// source line 662
unsafe extern "C" fn hwsched_handle_jobs(mut adreno_dev: *mut adreno_device, mut id: i32) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut map: [u64; 13] = core::mem::zeroed::<[u64; 13]>();
    let mut requeue: *mut llist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
    let mut jobs: *mut llist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
    memset((((((&raw mut (map))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    requeue = llist_del_all((((((((&raw mut (*(hwsched)).requeue)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
    jobs = llist_del_all((((((((&raw mut (*(hwsched)).jobs)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
    hwsched_handle_jobs_list(adreno_dev, id, (((&raw mut (map))) as *mut u64), requeue);
    hwsched_handle_jobs_list(adreno_dev, id, (((&raw mut (map))) as *mut u64), jobs);
}

// source line 684
unsafe extern "C" fn hwsched_issuecmds(mut adreno_dev: *mut adreno_device) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            hwsched_handle_jobs(adreno_dev, i);
        }
    }
}

// source line 693
#[inline(always)]
unsafe extern "C" fn _decrement_submit_now(mut device: *mut kgsl_device) {
    spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
    { let __lp = ((&raw mut (*(device)).submit_now)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
}

// source line 706
unsafe extern "C" fn adreno_hwsched_issuecmds(mut adreno_dev: *mut adreno_device) {
    let mut hwsched: *mut adreno_hwsched = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hwsched);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    '__lbl_done: {
        hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        if (*(device)).skip_inline_submit {
            spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
            break '__lbl_done;
        }
        { let __lp = ((&raw mut (*(device)).submit_now)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        if (!((mutex_trylock((((&raw mut (*(hwsched)).mutex)) as *mut mutex))) != 0)) {
            _decrement_submit_now(device);
            break '__lbl_done;
        }
        if (!((adreno_gpu_fault(adreno_dev)) != 0)) {
            hwsched_issuecmds(adreno_dev);
        }
        if (((*(hwsched)).inflight) > ((0 as u32))) {
            mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
            mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        }
        mutex_unlock((((&raw mut (*(hwsched)).mutex)) as *mut mutex));
        _decrement_submit_now(device);
        return;
    } // label: done
    adreno_scheduler_queue(adreno_dev);
}

// source line 754
unsafe extern "C" fn get_timestamp(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj, mut timestamp: *mut u32, mut user_ts: u32) -> i32 {
    if (((((*(drawctxt)).base).flags) & ((((128 as i32)) as u32)))) != 0 {
        if ((timestamp_cmp((*(drawctxt)).timestamp, user_ts)) >= ((0 as i32))) {
            return ((34 as i32)).wrapping_neg();
        }
        (*(drawctxt)).timestamp = user_ts;
    } else {
        { let __lp = ((&raw mut (*(drawctxt)).timestamp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*(timestamp)) = (*(drawctxt)).timestamp;
    (*(drawobj)).timestamp = (*(timestamp));
    return (0 as i32);
}

// source line 776
#[inline(always)]
unsafe extern "C" fn _wait_for_room_in_context_queue(mut drawctxt: *mut adreno_context, mut count: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                if (((((((*(drawctxt)).queued) as u32)).wrapping_add(count))) > (((_context_drawqueue_size).wrapping_sub((((1 as i32)) as u32))))) {
                    trace_adreno_drawctxt_sleep(drawctxt);
                    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                    ret = (({ let mut __ret: i64 = ((msecs_to_jiffies(_context_queue_wait)) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = _check_context_queue(drawctxt, count);
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies(_context_queue_wait)) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(drawctxt)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = _check_context_queue(drawctxt, count);
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = _check_context_queue(drawctxt, count);
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(drawctxt)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                    trace_adreno_drawctxt_wake(drawctxt);
                    if ((ret) > ((0 as i32))) {
                        ret = kgsl_check_context_state((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
                    } else {
                        if ((ret) == ((0 as i32))) {
                            ret = ((110 as i32)).wrapping_neg();
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 811
unsafe extern "C" fn _check_context_state_to_queue_cmds(mut drawctxt: *mut adreno_context, mut count: u32) -> u32 {
    let mut ret: i32 = kgsl_check_context_state((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
    if (ret) != 0 {
        return ((ret) as u32);
    }
    return ((_wait_for_room_in_context_queue(drawctxt, count)) as u32);
}

// source line 822
unsafe extern "C" fn _queue_drawobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj) {
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset(((*(drawctxt)).drawqueue_tail) as isize)) = drawobj;
    (*(drawctxt)).drawqueue_tail = { let __a: u32 = (((*(drawctxt)).drawqueue_tail).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    { let __lp = ((&raw mut (*(drawctxt)).queued)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    msm_perf_events_update((0 as u32), (((1 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
    trace_adreno_cmdbatch_queued(drawobj, (((*(drawctxt)).queued) as u32));
}

// source line 839
unsafe extern "C" fn _queue_cmdobj(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut cmdobj: *mut kgsl_drawobj_cmd, mut timestamp: *mut u32, mut user_ts: u32) -> i32 {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut j: u32 = 0 as u32;
    let mut ret: i32 = get_timestamp(drawctxt, drawobj, timestamp, user_ts);
    if (ret) != 0 {
        return ret;
    }
    j = (*(drawctxt)).drawqueue_head;
    '__kf_loop_1: while ((j) != ((*(drawctxt)).drawqueue_tail)) {
        if (((((*((*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset((j) as isize)))).r#type) as u64)) == ((2 as u64))) {
            let mut markerobj: *mut kgsl_drawobj_cmd = { {
}
((((((((*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
            set_bit((0 as i64), (((((&raw mut (*(markerobj)).r#priv)) as *mut u64)) as *mut u64));
        }
        j = { let __a: u32 = ((j).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    }
    (*(drawctxt)).queued_timestamp = (*(timestamp));
    _queue_drawobj(drawctxt, drawobj);
    return (0 as i32);
}

// source line 876
unsafe extern "C" fn _queue_syncobj(mut drawctxt: *mut adreno_context, mut syncobj: *mut kgsl_drawobj_sync, mut timestamp: *mut u32) {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
    (*(timestamp)) = (0 as u32);
    (*(drawobj)).timestamp = (0 as u32);
    _queue_drawobj(drawctxt, drawobj);
}

// source line 887
unsafe extern "C" fn _queue_markerobj(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut markerobj: *mut kgsl_drawobj_cmd, mut timestamp: *mut u32, mut user_ts: u32) -> i32 {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(markerobj)).base)) as *mut kgsl_drawobj);
    let mut ret: i32 = get_timestamp(drawctxt, drawobj, timestamp, user_ts);
    if (ret) != 0 {
        return ret;
    }
    if (((!(((*(drawctxt)).queued) != 0))) && ((((kgsl_check_timestamp((*(drawobj)).device, (*(drawobj)).context, (*(drawctxt)).queued_timestamp)) as i32)) != 0)) {
        _retire_timestamp(drawobj);
        return (1 as i32);
    }
    (*(markerobj)).marker_timestamp = (*(drawctxt)).queued_timestamp;
    (*(drawctxt)).queued_timestamp = (*(timestamp));
    _queue_drawobj(drawctxt, drawobj);
    return (0 as i32);
}

// source line 921
unsafe extern "C" fn _queue_bindobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj, mut timestamp: *mut u32, mut user_ts: u32) -> i32 {
    let mut ret: i32 = get_timestamp(drawctxt, drawobj, timestamp, user_ts);
    if (ret) != 0 {
        return ret;
    }
    (*(drawctxt)).queued_timestamp = (*(timestamp));
    _queue_drawobj(drawctxt, drawobj);
    return (0 as i32);
}

// source line 936
unsafe extern "C" fn _queue_timelineobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj) {
    (*(drawobj)).timestamp = (0 as u32);
    _queue_drawobj(drawctxt, drawobj);
}

// source line 949
unsafe extern "C" fn adreno_hwsched_queue_cmds(mut dev_priv: *mut kgsl_device_private, mut context: *mut kgsl_context, mut drawobj: *mut *mut kgsl_drawobj, mut count: u32, mut timestamp: *mut u32) -> i32 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut job: *mut adreno_dispatch_job = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatch_job);
    let mut ret: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut user_ts: u32 = 0 as u32;
    if (((!((count) != 0))) || (((count) > (((_context_drawqueue_size).wrapping_sub((((1 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
            let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
            if (!(is_cmdobj((*(drawobj).wrapping_offset((i) as isize))))) {
                continue '__kf_loop_1;
            }
            cmdobj = { {
}
((((((((*(drawobj).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
            {
                ib = { {
}
((((((((*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(ib)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; ib = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(ib)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    { let __lp = ((&raw mut (*(cmdobj)).numibs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
            if (((*(cmdobj)).numibs) > ((((2000 as i32)) as u32))) {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    ret = kgsl_check_context_state((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_verify_cmdobj(dev_priv, context, drawobj, count);
    if (ret) != 0 {
        return ret;
    }
    wait_for_completion((((&raw mut (*(device)).halt_gate)) as *mut completion));
    job = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(jobs_cache, (3264 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(jobs_cache, (3264 as u32));
}
_res } }) as *mut adreno_dispatch_job);
    if (!(!(job).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(job)).drawctxt = drawctxt;
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    ret = ((_check_context_state_to_queue_cmds(drawctxt, count)) as i32);
    if (ret) != 0 {
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
        return ret;
    }
    user_ts = (*(timestamp));
    if (((!(((((count) == ((((1 as i32)) as u32)))) && ((((((*((*(drawobj).wrapping_offset(((0 as i32)) as isize)))).r#type) as u64)) == ((4 as u64)))))))) && ((((((*(drawctxt)).base).flags) & ((((128 as i32)) as u32)))) != 0)) {
        if ((timestamp_cmp((*(drawctxt)).timestamp, user_ts)) >= ((0 as i32))) {
            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
            kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
            return ((34 as i32)).wrapping_neg();
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_3; }
            match (((*((*(drawobj).wrapping_offset((i) as isize)))).r#type) as i128) {
                2 => '__kf_sw_4: {
                    ret = _queue_markerobj(adreno_dev, drawctxt, { {
}
((((((((*(drawobj).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) }, timestamp, user_ts);
                    if ((ret) == ((1 as i32))) {
                        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                        kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                        return (0 as i32);
                    } else {
                        if (ret) != 0 {
                            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                            kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                            return ret;
                        }
                    }
                    break '__kf_sw_4;
                },
                1 => '__kf_sw_4: {
                    ret = _queue_cmdobj(adreno_dev, drawctxt, { {
}
((((((((*(drawobj).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) }, timestamp, user_ts);
                    if (ret) != 0 {
                        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                        kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                        return ret;
                    }
                    break '__kf_sw_4;
                },
                4 => '__kf_sw_4: {
                    _queue_syncobj(drawctxt, { {
}
((((((((*(drawobj).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) }, timestamp);
                    break '__kf_sw_4;
                },
                8 => '__kf_sw_4: {
                    ret = _queue_bindobj(drawctxt, (*(drawobj).wrapping_offset((i) as isize)), timestamp, user_ts);
                    if (ret) != 0 {
                        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                        kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                        return ret;
                    }
                    break '__kf_sw_4;
                },
                16 => '__kf_sw_4: {
                    _queue_timelineobj(drawctxt, (*(drawobj).wrapping_offset((i) as isize)));
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                    kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                    return ((22 as i32)).wrapping_neg();
                },
            }
        }
    }
    adreno_track_context(adreno_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatcher_drawqueue), drawctxt);
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    if (_kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) != 0 {
        trace_dispatch_queue_context(drawctxt);
        llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(hwsched)).jobs)) as *mut llist_head)).wrapping_offset((((*(drawctxt)).base).priority) as isize))) as *mut llist_head));
        adreno_hwsched_issuecmds(adreno_dev);
    } else {
        kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
    }
    if test_and_clear_bit((((16 as i32)) as i64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *mut u64)) {
        return ((71 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_retire_cmdobj(mut hwsched: *mut adreno_hwsched, mut cmdobj: *mut kgsl_drawobj_cmd) {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut profile_buffer: *mut kgsl_cmdbatch_profiling_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_cmdbatch_profiling_buffer);
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    msm_perf_events_update((0 as u32), (((3 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
    if ((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0 {
        atomic64_inc((((&raw mut (*((*((*(drawobj)).context)).proc_priv)).frame_count)) as *mut atomic64_t));
        atomic_inc((((&raw mut (*((*((*((*(drawobj)).context)).proc_priv)).period)).frames)) as *mut atomic_t));
    }
    entry = (*(cmdobj)).profiling_buf_entry;
    if !(entry).is_null() {
        profile_buffer = ((kgsl_gpuaddr_to_vaddr((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (*(cmdobj)).profiling_buffer_gpuaddr)) as *mut kgsl_cmdbatch_profiling_buffer);
        if ((profile_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_cmdbatch_profiling_buffer))) {
            return;
        }
        kgsl_memdesc_unmap((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    }
    trace_adreno_cmdbatch_done((*((*(drawobj)).context)).id, (*((*(drawobj)).context)).priority, (*(drawobj)).timestamp);
    if (((*(hwsched)).big_cmdobj) == (cmdobj)) {
        (*(hwsched)).big_cmdobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        kgsl_drawobj_put(drawobj);
    }
    kgsl_drawobj_destroy(drawobj);
}

// source line 1142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_syncobj_kfence_put(mut syncobj: *mut kgsl_drawobj_sync) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(syncobj)).num_hw_fence))) { break '__kf_loop_1; }
            kgsl_context_put(((*((*(syncobj)).hw_fences).wrapping_offset((i) as isize))).context);
            ((*((*(syncobj)).hw_fences).wrapping_offset((i) as isize))).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        }
    }
}

// source line 1152
unsafe extern "C" fn drawobj_retired(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) -> bool {
    let mut drawctxt: *mut adreno_context = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    if (((((((*(drawobj)).r#type) as u64)) & ((4 as u64)))) != ((0 as u64))) {
        let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
        if ((timestamp_cmp((*(drawobj)).timestamp, core::ptr::read_volatile(((&raw mut (*(hdr)).sync_obj_ts)) as *const u32))) > ((0 as i32))) {
            return ((0 as i32)) != 0;
        }
        adreno_hwsched_syncobj_kfence_put({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) });
        kgsl_drawobj_destroy(drawobj);
        return ((1 as i32)) != 0;
    }
    cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
    if (!(kgsl_check_timestamp(device, (*(drawobj)).context, (*(drawobj)).timestamp))) {
        return ((0 as i32)) != 0;
    }
    adreno_hwsched_retire_cmdobj(hwsched, cmdobj);
    return ((1 as i32)) != 0;
}

// source line 1182
unsafe extern "C" fn retire_drawobj_list(mut adreno_dev: *mut adreno_device) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut tmp: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    {
        { { let __v: *mut cmd_list_obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cmd_list_obj = tmp; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut drawobj: *mut kgsl_drawobj = (*(obj)).drawobj;
            if (!(drawobj_retired(adreno_dev, drawobj))) {
                continue '__kf_loop_1;
            }
            list_del_init((((&raw mut (*(obj)).node)) as *mut list_head));
            kmem_cache_free(obj_cache, ((obj) as *mut core::ffi::c_void));
            { let __lp = ((&raw mut (*(hwsched)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
}

// source line 1202
unsafe extern "C" fn hwsched_power_down(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if test_and_clear_bit((((1 as i32)) as i64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *mut u64)) {
        complete_all((((&raw mut (*(hwsched)).idle_gate)) as *mut completion));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        adreno_active_count_put(adreno_dev);
        clear_bit((0 as i64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *mut u64));
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 1220
unsafe extern "C" fn adreno_hwsched_queue_context(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    hwsched_queue_context(adreno_dev, drawctxt);
    adreno_scheduler_queue(adreno_dev);
}

// source line 1227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_start(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    complete_all((((&raw mut (*(device)).halt_gate)) as *mut completion));
    adreno_scheduler_queue(adreno_dev);
}

// source line 1236
unsafe extern "C" fn change_preemption(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    change_bit((((9 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
}

// source line 1241
unsafe extern "C" fn _preemption_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(adreno_preemption_feature_set(adreno_dev)))) || ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle(adreno_dev, Some(change_preemption), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1250
unsafe extern "C" fn _preemption_show(mut adreno_dev: *mut adreno_device) -> bool {
    return adreno_is_preemption_enabled(adreno_dev);
}

// source line 1255
unsafe extern "C" fn _preempt_count_show(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut __loc_hwsched_ops: *const adreno_hwsched_ops = ((*(adreno_dev)).hwsched).hwsched_ops;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut count: u32 = 0 as u32;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    count = (((*(__loc_hwsched_ops)).preempt_count).unwrap_unchecked())(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return count;
}

// source line 1271
unsafe extern "C" fn _ft_long_ib_detect_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).long_ib_detect)) as *mut bool), val);
}

// source line 1277
unsafe extern "C" fn _ft_long_ib_detect_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).long_ib_detect;
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_deregister_hw_fence(mut adreno_dev: *mut adreno_device) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    kgsl_hw_fence_close((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device));
    if !(((*(hwsched)).hw_fence_md).sgt).is_null() {
        sg_free_table(((*(hwsched)).hw_fence_md).sgt);
    }
    memset((((((&raw mut (*(hwsched)).hw_fence_md)) as *mut kgsl_memdesc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
    kmem_cache_destroy((*(hwsched)).hw_fence_cache);
    clear_bit((((4 as i32)) as i64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *mut u64));
}

// source line 1312
unsafe extern "C" fn adreno_hwsched_dispatcher_close(mut adreno_dev: *mut adreno_device) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!(IS_ERR_OR_NULL((((*(adreno_dev)).scheduler_worker) as *const core::ffi::c_void)))) {
        kthread_destroy_worker((*(adreno_dev)).scheduler_worker);
    }
    adreno_set_dispatch_ops(adreno_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_dispatch_ops));
    kmem_cache_destroy(jobs_cache);
    kmem_cache_destroy(obj_cache);
    sysfs_remove_files((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (((((&raw mut (_hwsched_attr_list))) as *mut *const attribute)) as *const *const attribute));
    kfree((((*(hwsched)).ctxt_bad) as *const core::ffi::c_void));
    adreno_hwsched_deregister_hw_fence(adreno_dev);
    if !(((*(hwsched)).global_ctxtq).hostptr).is_null() {
        kgsl_sharedmem_free((((&raw mut (*(hwsched)).global_ctxtq)) as *mut kgsl_memdesc));
    }
}

// source line 1335
unsafe extern "C" fn force_retire_timestamp(mut device: *mut kgsl_device, mut drawobj: *mut kgsl_drawobj) {
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((*((*(drawobj)).context)).id) as u64)).wrapping_mul((40u64))), (*(drawobj)).timestamp);
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*((*(drawobj)).context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (*(drawobj)).timestamp);
}

// source line 1348
unsafe extern "C" fn drawobj_replay(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    if (((((((*(drawobj)).r#type) as u64)) & ((4 as u64)))) != ((0 as u64))) {
        if kgsl_drawobj_events_pending({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) }) {
            return ((1 as i32)) != 0;
        }
        adreno_hwsched_syncobj_kfence_put({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) });
        kgsl_drawobj_destroy(drawobj);
        return ((0 as i32)) != 0;
    }
    cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
    if (((((kgsl_check_timestamp(device, (*(drawobj)).context, (*(drawobj)).timestamp)) as i32)) != 0) || ((((kgsl_context_is_bad((*(drawobj)).context)) as i32)) != 0)) {
        adreno_hwsched_retire_cmdobj(hwsched, cmdobj);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_replay(mut adreno_dev: *mut adreno_device) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut tmp: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut retired: u32 = (0 as u32);
    {
        { { let __v: *mut cmd_list_obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cmd_list_obj = tmp; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut drawobj: *mut kgsl_drawobj = (*(obj)).drawobj;
            if drawobj_replay(adreno_dev, drawobj) {
                (((*((*(hwsched)).hwsched_ops)).submit_drawobj).unwrap_unchecked())(adreno_dev, drawobj);
                continue '__kf_loop_1;
            }
            { let __old = retired; let __nv = (__old).wrapping_add(1); retired = __nv; __old };
            list_del_init((((&raw mut (*(obj)).node)) as *mut list_head));
            kmem_cache_free(obj_cache, ((obj) as *mut core::ffi::c_void));
            { let __lp = ((&raw mut (*(hwsched)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    if !((*(hwsched)).recurring_cmdobj).is_null() {
        let mut event: u32 = 0 as u32;
        if kgsl_context_invalid(((*((*(hwsched)).recurring_cmdobj)).base).context) {
            clear_bit((((5 as i32)) as i64), (((((&raw mut (*((*(hwsched)).recurring_cmdobj)).r#priv)) as *mut u64)) as *mut u64));
            set_bit((((6 as i32)) as i64), (((((&raw mut (*((*(hwsched)).recurring_cmdobj)).r#priv)) as *mut u64)) as *mut u64));
            event = (((4 as i32)) as u32);
        } else {
            event = (((3 as i32)) as u32);
        }
        (((*(gpudev)).send_recurring_cmdobj).unwrap_unchecked())(adreno_dev, (*(hwsched)).recurring_cmdobj);
        srcu_notifier_call_chain((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head), ((event) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if (retired) != 0 {
        kgsl_process_event_groups(device);
    }
}

// source line 1426
unsafe extern "C" fn do_fault_header(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj, mut fault: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut status: u32 = (0 as u32);
    let mut rptr: u32 = (0 as u32);
    let mut wptr: u32 = (0 as u32);
    let mut ib1sz: u32 = (0 as u32);
    let mut ib2sz: u32 = (0 as u32);
    let mut ib1base: u64 = (0 as u64);
    let mut ib2base: u64 = (0 as u64);
    let mut gx_on: bool = adreno_gx_is_on(adreno_dev);
    let mut ctxt_id: u32 = (0 as u32);
    let mut ts: u32 = (0 as u32);
    let mut rb_id: i32 = ((1 as i32)).wrapping_neg();
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Fault id:%d and GX is %s\n\0".as_ptr()) as *const u8), fault, (if (((gx_on) as i32)) != 0 { ((b"ON\0".as_ptr()) as *mut u8) } else { ((b"OFF\0".as_ptr()) as *mut u8) }));
 };
    if (((!(gx_on))) && ((!(!(drawobj).is_null())))) {
        return;
    }
    if ((*(gpudev)).fault_header).is_some() {
        (((*(gpudev)).fault_header).unwrap_unchecked())(adreno_dev, drawobj);
        return;
    }
    if gx_on {
        adreno_readreg(adreno_dev, (((14 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        adreno_readreg(adreno_dev, (((4 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
        adreno_readreg(adreno_dev, (((5 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
        adreno_readreg64(adreno_dev, (((8 as i32)) as u32), (((9 as i32)) as u32), (((&raw mut (ib1base))) as *mut u64));
        adreno_readreg(adreno_dev, (((10 as i32)) as u32), (((&raw mut (ib1sz))) as *mut u32));
        adreno_readreg64(adreno_dev, (((11 as i32)) as u32), (((12 as i32)) as u32), (((&raw mut (ib2base))) as *mut u64));
        adreno_readreg(adreno_dev, (((13 as i32)) as u32), (((&raw mut (ib2sz))) as *mut u32));
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"status %8.8X rb %4.4x/%4.4x ib1 %16.16llX/%4.4x ib2 %16.16llX/%4.4x\n\0".as_ptr()) as *const u8), status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz);
 };
    }
    if !(drawobj).is_null() {
        drawctxt = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        (*((*(drawobj)).context)).last_faulted_cmd_ts = (*(drawobj)).timestamp;
        { let __lp = ((&raw mut (*((*(drawobj)).context)).total_fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ctxt_id = (*((*(drawobj)).context)).id;
        ts = (*(drawobj)).timestamp;
        rb_id = ((adreno_get_level((*(drawobj)).context)) as i32);
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: ctx %u ctx_type %s ts %u policy %lX dispatch_queue=%d\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*((*(drawobj)).context)).id, kgsl_context_type((((*(drawctxt)).r#type) as i32)), (*(drawobj)).timestamp, (*({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) })).fault_recovery, (*((*(drawobj)).context)).gmu_dispatch_queue);
 };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: cmdline: %s\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*(((*(drawctxt)).base).proc_priv)).cmdline);
 };
    }
    trace_adreno_gpu_fault(ctxt_id, ts, status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz, rb_id);
}

// source line 1484
unsafe extern "C" fn get_active_cmdobj_lpac(mut adreno_dev: *mut adreno_device) -> *mut cmd_list_obj {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut tmp: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut active_obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut consumed: u32 = (0 as u32);
    let mut retired: u32 = (0 as u32);
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    {
        { { let __v: *mut cmd_list_obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cmd_list_obj = tmp; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            drawobj = (*(obj)).drawobj;
            if (((!(is_cmdobj(drawobj)))) || ((!(kgsl_context_is_lpac((*(drawobj)).context))))) {
                continue '__kf_loop_1;
            }
            kgsl_readtimestamp(device, (((*(drawobj)).context) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((&raw mut (consumed))) as *mut u32));
            kgsl_readtimestamp(device, (((*(drawobj)).context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (retired))) as *mut u32));
            if (!((consumed) != 0)) {
                continue '__kf_loop_1;
            }
            if ((consumed) == (retired)) {
                continue '__kf_loop_1;
            }
            if (!(!(active_obj).is_null())) {
                active_obj = obj;
            }
        }
    }
    if !(active_obj).is_null() {
        drawobj = (*(active_obj)).drawobj;
        if (kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0 {
            let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
            set_bit((((4 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
            return active_obj;
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
}

// source line 1533
unsafe extern "C" fn get_active_cmdobj(mut adreno_dev: *mut adreno_device) -> *mut cmd_list_obj {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut tmp: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut active_obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut consumed: u32 = (0 as u32);
    let mut retired: u32 = (0 as u32);
    let mut prio: u32 = (!((0 as u32)));
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    {
        { { let __v: *mut cmd_list_obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cmd_list_obj = tmp; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            drawobj = (*(obj)).drawobj;
            if (((!(is_cmdobj(drawobj)))) || ((((kgsl_context_is_lpac((*(drawobj)).context)) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            kgsl_readtimestamp(device, (((*(drawobj)).context) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((&raw mut (consumed))) as *mut u32));
            kgsl_readtimestamp(device, (((*(drawobj)).context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (retired))) as *mut u32));
            if (!((consumed) != 0)) {
                continue '__kf_loop_1;
            }
            if ((consumed) == (retired)) {
                continue '__kf_loop_1;
            }
            if (!(!(active_obj).is_null())) {
                active_obj = obj;
                prio = adreno_get_level((*(drawobj)).context);
                continue '__kf_loop_1;
            }
            if ((adreno_get_level((*(drawobj)).context)) < (prio)) {
                active_obj = obj;
                prio = adreno_get_level((*(drawobj)).context);
            }
        }
    }
    if !(active_obj).is_null() {
        let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        drawobj = (*(active_obj)).drawobj;
        cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
        if (kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0 {
            set_bit((((4 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
            return active_obj;
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
}

// source line 1589
unsafe extern "C" fn get_fault_cmdobj(mut adreno_dev: *mut adreno_device, mut ctxt_id: u32, mut ts: u32) -> *mut cmd_list_obj {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut tmp: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    {
        { { let __v: *mut cmd_list_obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cmd_list_obj = tmp; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut drawobj: *mut kgsl_drawobj = (*(obj)).drawobj;
            if (!(is_cmdobj(drawobj))) {
                continue '__kf_loop_1;
            }
            if ((((ctxt_id) == ((*((*(drawobj)).context)).id))) && (((ts) == ((*(drawobj)).timestamp)))) {
                if (kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0 {
                    let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
                    set_bit((((4 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
                    return obj;
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
}

// source line 1615
unsafe extern "C" fn context_is_throttled(mut device: *mut kgsl_device, mut context: *mut kgsl_context) -> bool {
    if ((ktime_ms_delta(ktime_get(), (*(context)).fault_time)) > (((_fault_throttle_time) as i64))) {
        (*(context)).fault_time = ktime_get();
        (*(context)).fault_count = (((1 as i32)) as u32);
        return ((0 as i32)) != 0;
    }
    { let __lp = ((&raw mut (*(context)).fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((*(context)).fault_count) > (_fault_throttle_burst)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: gpu fault threshold exceeded %d faults in %d msecs\n\0".as_ptr()) as *const u8), (if ((!(context).is_null()) && (!((*(context)).proc_priv).is_null())) { (((&raw mut (*((*(context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*(context)).proc_priv)).pid), _fault_throttle_burst, _fault_throttle_time);
 };
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1637
unsafe extern "C" fn _print_syncobj(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) {
    let mut i: i32 = 0 as i32;
    let mut syncobj: *mut kgsl_drawobj_sync = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(syncobj)).num_hw_fence))) { break '__kf_loop_1; }
            let mut fence: *mut dma_fence = ((*((*(syncobj)).hw_fences).wrapping_offset((i) as isize))).fence;
            let mut kgsl: bool = is_kgsl_fence(fence);
            let mut signaled: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
            let mut value: [u8; 32] = [117u8, 110u8, 107u8, 110u8, 111u8, 119u8, 110u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"dma fence[%d] signaled:%d kgsl:%d ctx:%llu seqno:%llu value:%s\n\0".as_ptr()) as *const u8), i, ((signaled) as i32), ((kgsl) as i32), (*(fence)).context, (*(fence)).seqno, (((&raw mut (value))) as *mut u8));
 };
        }
    }
}

// source line 1656
unsafe extern "C" fn print_fault_syncobj(mut adreno_dev: *mut adreno_device, mut ctxt_id: u32, mut ts: u32) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    {
        obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut drawobj: *mut kgsl_drawobj = (*(obj)).drawobj;
            if (((((*(drawobj)).r#type) as u64)) == ((4 as u64))) {
                if ((((ctxt_id) == ((*((*(drawobj)).context)).id))) && (((ts) == ((*(drawobj)).timestamp)))) {
                    _print_syncobj(adreno_dev, drawobj);
                }
            }
        }
    }
}

// source line 1673
unsafe extern "C" fn adreno_hwsched_reset_and_snapshot_legacy(mut adreno_dev: *mut adreno_device, mut fault: i32) {
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut hwsched: *mut adreno_hwsched = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hwsched);
    let mut cmd: *mut hfi_context_bad_cmd_legacy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_context_bad_cmd_legacy);
    '__lbl_done: {
        drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
        hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
        cmd = (((*(hwsched)).ctxt_bad) as *mut hfi_context_bad_cmd_legacy);
        if (((*(device)).state) != ((((2 as i32)) as u32))) {
            return;
        }
        if !((*(hwsched)).recurring_cmdobj).is_null() {
            srcu_notifier_call_chain((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head), (((2 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        if ((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((630 as i32)) as u32))) {
            print_fault_syncobj(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32));
            gmu_core_fault_snapshot(device, (0 as u32));
            break '__lbl_done;
        }
        obj = get_fault_cmdobj(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32));
        if (((!(!(obj).is_null()))) && ((((((fault) as u64)) & ((8 as u64)))) != 0)) {
            obj = get_active_cmdobj(adreno_dev);
        }
        if !(obj).is_null() {
            drawobj = (*(obj)).drawobj;
            trace_adreno_cmdbatch_fault({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) }, ((fault) as u32));
        } else {
            if ((!((*(hwsched)).recurring_cmdobj).is_null()) && ((((*(((*((*(hwsched)).recurring_cmdobj)).base).context)).id) == (core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32))))) {
                drawobj = (((&raw mut (*((*(hwsched)).recurring_cmdobj)).base)) as *mut kgsl_drawobj);
                trace_adreno_cmdbatch_fault((*(hwsched)).recurring_cmdobj, ((fault) as u32));
                if (!((kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0)) {
                    drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
                }
            }
        }
        if ((!(drawobj).is_null()) && (!((*(drawobj)).context).is_null())) {
            set_bit((((16 as i32)) as i64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *mut u64));
        }
        adreno_gpufault_stats(adreno_dev, drawobj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj), fault);
        if (!(!(drawobj).is_null())) {
            if (((((fault) as u64)) & ((32 as u64)))) != 0 {
                gmu_core_fault_snapshot(device, (0 as u32));
            } else {
                kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
            }
            break '__lbl_done;
        }
        context = (*(drawobj)).context;
        do_fault_header(adreno_dev, drawobj, fault);
        kgsl_device_snapshot(device, context, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
        force_retire_timestamp(device, drawobj);
        if ((((((((((((*(context)).flags) & ((((268435456 as i32)) as u32)))) != 0) || (((((*(context)).flags) & ((((512 as i32)) as u32)))) != 0))) || (((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((603 as i32)) as u32)))))) || (((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((621 as i32)) as u32)))))) || ((((context_is_throttled(device, context)) as i32)) != 0)) {
            adreno_drawctxt_set_guilty(device, context);
        }
        kgsl_drawobj_put(drawobj);
    } // label: done
    memset((*(hwsched)).ctxt_bad, (0 as i32), (((1024 as i32)) as u64));
    (((*(gpudev)).reset).unwrap_unchecked())(adreno_dev);
}

// source line 1756
unsafe extern "C" fn adreno_hwsched_reset_and_snapshot(mut adreno_dev: *mut adreno_device, mut fault: i32) {
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut drawobj_lpac: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut context_lpac: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut obj_lpac: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut hwsched: *mut adreno_hwsched = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hwsched);
    let mut cmd: *mut hfi_context_bad_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_context_bad_cmd);
    '__lbl_done: {
        drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
        drawobj_lpac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        context_lpac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
        hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
        cmd = (((*(hwsched)).ctxt_bad) as *mut hfi_context_bad_cmd);
        if (((*(device)).state) != ((((2 as i32)) as u32))) {
            return;
        }
        if !((*(hwsched)).recurring_cmdobj).is_null() {
            srcu_notifier_call_chain((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head), (((2 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        if ((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((630 as i32)) as u32))) {
            print_fault_syncobj(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ts)) as *const u32));
            gmu_core_fault_snapshot(device, (0 as u32));
            break '__lbl_done;
        }
        obj = get_fault_cmdobj(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ts)) as *const u32));
        obj_lpac = get_fault_cmdobj(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).lpac)) as *mut fault_info)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).lpac)) as *mut fault_info)).ts)) as *const u32));
        if (((!(!(obj).is_null()))) && ((((((fault) as u64)) & ((8 as u64)))) != 0)) {
            obj = get_active_cmdobj(adreno_dev);
        }
        if !(obj).is_null() {
            drawobj = (*(obj)).drawobj;
            (*({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) })).fault_recovery = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).policy)) as *const u32)) as u64);
        } else {
            if ((!((*(hwsched)).recurring_cmdobj).is_null()) && ((((*(((*((*(hwsched)).recurring_cmdobj)).base).context)).id) == (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ctxt_id)) as *const u32))))) {
                drawobj = (((&raw mut (*((*(hwsched)).recurring_cmdobj)).base)) as *mut kgsl_drawobj);
                (*({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) })).fault_recovery = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).policy)) as *const u32)) as u64);
                if (!((kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0)) {
                    drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
                }
            }
        }
        if ((!(drawobj).is_null()) && (!((*(drawobj)).context).is_null())) {
            set_bit((((16 as i32)) as i64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *mut u64));
        }
        do_fault_header(adreno_dev, drawobj, fault);
        if (((!(!(obj_lpac).is_null()))) && ((((((fault) as u64)) & ((8 as u64)))) != 0)) {
            obj_lpac = get_active_cmdobj_lpac(adreno_dev);
        }
        if (((!(!(obj).is_null()))) && ((!(!(obj_lpac).is_null())))) {
            if (((((fault) as u64)) & ((32 as u64)))) != 0 {
                gmu_core_fault_snapshot(device, (0 as u32));
            } else {
                kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
            }
            adreno_gpufault_stats(adreno_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj), fault);
            break '__lbl_done;
        }
        if !(obj).is_null() {
            context = (*(drawobj)).context;
        }
        if !(obj_lpac).is_null() {
            drawobj_lpac = (*(obj_lpac)).drawobj;
            (*({ {
}
(((((((drawobj_lpac) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) })).fault_recovery = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).lpac)) as *mut fault_info)).policy)) as *const u32)) as u64);
            context_lpac = (*(drawobj_lpac)).context;
            if ((*(gpudev)).lpac_fault_header).is_some() {
                (((*(gpudev)).lpac_fault_header).unwrap_unchecked())(adreno_dev, drawobj_lpac);
            }
        }
        if ((!(drawobj_lpac).is_null()) && (!((*(drawobj_lpac)).context).is_null())) {
            set_bit((((16 as i32)) as i64), (((((&raw mut (*((*(drawobj_lpac)).context)).r#priv)) as *mut u64)) as *mut u64));
        }
        kgsl_device_snapshot(device, context, context_lpac, ((0 as i32)) != 0);
        adreno_gpufault_stats(adreno_dev, drawobj, drawobj_lpac, fault);
        if !(drawobj).is_null() {
            force_retire_timestamp(device, drawobj);
            if ((!(context).is_null()) && (((((((((((((*(context)).flags) & ((((268435456 as i32)) as u32)))) != 0) || (((((*(context)).flags) & ((((512 as i32)) as u32)))) != 0))) || (((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((603 as i32)) as u32)))))) || (((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((621 as i32)) as u32)))))) || ((((context_is_throttled(device, context)) as i32)) != 0)))) {
                adreno_drawctxt_set_guilty(device, context);
            }
            kgsl_drawobj_put(drawobj);
        }
        if !(drawobj_lpac).is_null() {
            force_retire_timestamp(device, drawobj_lpac);
            if ((!(context_lpac).is_null()) && (((((((((((((*(context_lpac)).flags) & ((((268435456 as i32)) as u32)))) != 0) || (((((*(context_lpac)).flags) & ((((512 as i32)) as u32)))) != 0))) || (((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((603 as i32)) as u32)))))) || (((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) == ((((621 as i32)) as u32)))))) || ((((context_is_throttled(device, context_lpac)) as i32)) != 0)))) {
                adreno_drawctxt_set_guilty(device, context_lpac);
            }
            kgsl_drawobj_put(drawobj_lpac);
        }
    } // label: done
    memset((*(hwsched)).ctxt_bad, (0 as i32), (((1024 as i32)) as u64));
    (((*(gpudev)).reset).unwrap_unchecked())(adreno_dev);
}

// source line 1874
unsafe extern "C" fn adreno_hwsched_do_fault(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut fault: i32 = ((adreno_gpu_fault(adreno_dev)) as i32);
    if ((fault) == ((0 as i32))) {
        return ((0 as i32)) != 0;
    }
    if (!((mutex_trylock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex))) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (!((wait_for_completion_timeout((((&raw mut (*(adreno_dev)).suspend_recovery_gate)) as *mut completion), msecs_to_jiffies((((5000 as i32)) as u32)))) != 0)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"suspend recovery gate timeout\n\0".as_ptr()) as *const u8));
 };
        adreno_scheduler_queue(adreno_dev);
        mutex_unlock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex));
        return ((1 as i32)) != 0;
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        adreno_hwsched_reset_and_snapshot_legacy(adreno_dev, fault);
    } else {
        adreno_hwsched_reset_and_snapshot(adreno_dev, fault);
    }
    adreno_scheduler_queue(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    mutex_unlock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex));
    return ((1 as i32)) != 0;
}

// source line 1918
unsafe extern "C" fn adreno_hwsched_work(mut work: *mut kthread_work) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((14472 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    mutex_lock((((&raw mut (*(hwsched)).mutex)) as *mut mutex));
    if adreno_hwsched_do_fault(adreno_dev) {
        mutex_unlock((((&raw mut (*(hwsched)).mutex)) as *mut mutex));
        return;
    }
    retire_drawobj_list(adreno_dev);
    kgsl_process_event_groups(device);
    hwsched_issuecmds(adreno_dev);
    if (((*(hwsched)).inflight) == ((0 as u32))) {
        hwsched_power_down(adreno_dev);
    } else {
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        kgsl_pwrscale_update(device);
        kgsl_start_idle_timer(device);
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    }
    mutex_unlock((((&raw mut (*(hwsched)).mutex)) as *mut mutex));
}

// source line 1956
unsafe extern "C" fn adreno_hwsched_create_hw_fence(mut adreno_dev: *mut adreno_device, mut kfence: *mut kgsl_sync_fence) {
    let mut ktimeline: *mut kgsl_sync_timeline = (*(kfence)).parent;
    let mut context: *mut kgsl_context = (*(ktimeline)).context;
    let mut __loc_hwsched_ops: *const adreno_hwsched_ops = ((*(adreno_dev)).hwsched).hwsched_ops;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    if kgsl_context_is_bad(context) {
        return;
    }
    if (!(kgsl_hw_fence_tx_slot_available((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((((&raw mut ((*(adreno_dev)).hwsched).hw_fence_count)) as *mut atomic_t)) as *const atomic_t)))) {
        return;
    }
    (((*(__loc_hwsched_ops)).create_hw_fence).unwrap_unchecked())(adreno_dev, kfence);
}

// source line 1985
unsafe extern "C" fn hwsched_lsr_check(mut work: *mut work_struct) {
    let mut hwsched: *mut adreno_hwsched = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((416 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hwsched) };
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((hwsched) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((13168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kgsl_pwrscale_update_stats(device);
    kgsl_pwrscale_update(device);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    mod_timer((((&raw mut (*(hwsched)).lsr_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((10 as i32)) as u32)))));
}

// source line 2001
unsafe extern "C" fn hwsched_lsr_timer(mut t: *mut timer_list) {
    let mut hwsched: *mut adreno_hwsched = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((376 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hwsched) };
    kgsl_schedule_work((((&raw mut (*(hwsched)).lsr_check_ws)) as *mut work_struct));
}

// source line 2009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_init(mut adreno_dev: *mut adreno_device, mut target_hwsched_ops: *const adreno_hwsched_ops) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut i: i32 = 0 as i32;
    memset(((hwsched) as *mut core::ffi::c_void), (0 as i32), (888u64));
    (*(hwsched)).ctxt_bad = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((1024 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((1024 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!((*(hwsched)).ctxt_bad).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(adreno_dev)).scheduler_worker = kthread_create_worker_on_node((0 as u32), ((1 as i32)).wrapping_neg(), ((b"kgsl_hwsched\0".as_ptr()) as *mut u8));
    if __kforge_is_err((((*(adreno_dev)).scheduler_worker) as *const core::ffi::c_void)) {
        kfree((((*(hwsched)).ctxt_bad) as *const core::ffi::c_void));
        return ((__kforge_ptr_err((((*(adreno_dev)).scheduler_worker) as *const core::ffi::c_void))) as i32);
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(hwsched)).mutex)) as *mut mutex), ((b"&hwsched->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        memset((((((&raw mut (*(adreno_dev)).scheduler_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(adreno_dev)).scheduler_work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(adreno_dev)).scheduler_work)) as *mut kthread_work))).func = Some(adreno_hwsched_work);
    }
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    jobs_cache = __kmem_cache_create_args(((b"adreno_dispatch_job\0".as_ptr()) as *const u8), (((16u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
    let mut __kforge_lcl_1: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    obj_cache = __kmem_cache_create_args(((b"cmd_list_obj\0".as_ptr()) as *const u8), (((24u64)) as u32), { __kforge_lcl_1 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_1))) as *mut kmem_cache_args) }, (0 as u32));
    INIT_LIST_HEAD((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            init_llist_head((((((((&raw mut (*(hwsched)).jobs)) as *mut llist_head)).wrapping_offset((i) as isize))) as *mut llist_head));
            init_llist_head((((((((&raw mut (*(hwsched)).requeue)) as *mut llist_head)).wrapping_offset((i) as isize))) as *mut llist_head));
        }
    }
    sched_set_fifo((*((*(adreno_dev)).scheduler_worker)).task);
    { let mut __ret_warn_on: i32 = (((!((!((sysfs_create_files((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (((((&raw mut (_hwsched_attr_list))) as *mut *const attribute)) as *const *const attribute))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_hwsched_155();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    adreno_set_dispatch_ops(adreno_dev, (((&raw const (hwsched_ops))) as *const adreno_dispatch_ops));
    (*(hwsched)).hwsched_ops = target_hwsched_ops;
    init_completion((((&raw mut (*(hwsched)).idle_gate)) as *mut completion));
    complete_all((((&raw mut (*(hwsched)).idle_gate)) as *mut completion));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0 {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*(hwsched)).lsr_check_ws)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(hwsched)).lsr_check_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(hwsched)).lsr_check_ws)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(hwsched)).lsr_check_ws)) as *mut work_struct))).func = Some(hwsched_lsr_check);
            }
        }
        timer_init_key((((&raw mut (*(hwsched)).lsr_timer)) as *mut timer_list), Some(hwsched_lsr_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 2058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_parse_fault_cmdobj(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut tmp: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    if ((*(adreno_dev)).dev).snapshot_atomic {
        return;
    }
    {
        { { let __v: *mut cmd_list_obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cmd_list_obj = tmp; obj = __v; __v }; { let __v: *mut cmd_list_obj = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut drawobj: *mut kgsl_drawobj = (*(obj)).drawobj;
            let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
            if (!(is_cmdobj(drawobj))) {
                continue '__kf_loop_1;
            }
            cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
                {
                    ib = { {
}
((((((((*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(ib)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; ib = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(ib)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if ((((*((*(drawobj)).context)).flags) & ((((536870912 as i32)) as u32)))) != 0 {
                            adreno_parse_ib_lpac((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), snapshot, (*(snapshot)).process_lpac, (*(ib)).gpuaddr, (((*(ib)).size) >> (((2 as i32)) as u32)));
                        } else {
                            adreno_parse_ib((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), snapshot, (*(snapshot)).process, (*(ib)).gpuaddr, (((*(ib)).size) >> (((2 as i32)) as u32)));
                        }
                    }
                }
                clear_bit((((4 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
            }
        }
    }
}

// source line 2099
unsafe extern "C" fn unregister_context(mut id: i32, mut ptr: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut context: *mut kgsl_context = ((ptr) as *mut kgsl_context);
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    if ((((*(drawctxt)).gmu_context_queue).gmuaddr) != ((0 as u32))) {
        let mut header: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
        core::ptr::write_volatile(((&raw mut (*(header)).read_index)) as *mut u32, core::ptr::read_volatile(((&raw mut (*(header)).write_index)) as *const u32));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
    }
    (*(context)).gmu_registered = ((0 as i32)) != 0;
    (*(drawctxt)).internal_timestamp = (0 as u32);
    return (0 as i32);
}

// source line 2136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_unregister_contexts(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    idr_for_each((((((&raw mut (*(device)).context_idr)) as *mut idr)) as *const idr), Some(unregister_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    if !(((*(hwsched)).global_ctxtq).hostptr).is_null() {
        let mut header: *mut gmu_context_queue_header = ((((*(hwsched)).global_ctxtq).hostptr) as *mut gmu_context_queue_header);
        core::ptr::write_volatile(((&raw mut (*(header)).read_index)) as *mut u32, core::ptr::read_volatile(((&raw mut (*(header)).write_index)) as *const u32));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
    }
    (*(hwsched)).global_ctxt_gmu_registered = ((0 as i32)) != 0;
}

// source line 2156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_gmu_context_queue_read(mut drawctxt: *mut adreno_context, mut output: *mut u32, mut read_idx: u32, mut size_dwords: u32) -> i32 {
    let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
    let mut queue: *mut u32 = (((((((*(drawctxt)).gmu_context_queue).hostptr) as *mut u8).wrapping_offset(((48u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    let mut i: u32 = 0 as u32;
    if ((((size_dwords) > (core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32)))) || (((read_idx) >= (core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset(((output) as *mut core::ffi::c_void), (0 as i32), ((((size_dwords) << (((2 as i32)) as u32))) as u64));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size_dwords))) { break '__kf_loop_1; }
            (*(output).wrapping_offset((i) as isize)) = (*(queue).wrapping_offset((read_idx) as isize));
            read_idx = { let __a: u32 = ((read_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
    return (0 as i32);
}

// source line 2177
unsafe extern "C" fn hwsched_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut ret: i32 = 0 as i32;
    adreno_get_gpu_halt(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kthread_flush_worker((*(adreno_dev)).scheduler_worker);
    if (adreno_gpu_fault(adreno_dev)) != 0 {
        ret = ((35 as i32)).wrapping_neg();
    } else {
        ret = ((wait_for_completion_timeout((((&raw mut (*(hwsched)).idle_gate)) as *mut completion), msecs_to_jiffies((((20000 as i32)) as u32)))) as i32);
        if ((ret) == ((0 as i32))) {
            ret = ((110 as i32)).wrapping_neg();
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"hwsched halt timeout\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_hwsched_156();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        } else {
            if ((ret) < ((0 as i32))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"hwsched halt failed %d\n\0".as_ptr()) as *const u8), ret);
 };
            } else {
                ret = (0 as i32);
            }
        }
        if (adreno_gpu_fault(adreno_dev)) != 0 {
            ret = ((35 as i32)).wrapping_neg();
        }
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    adreno_put_gpu_halt(adreno_dev);
    return ret;
}

// source line 2225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut wait: u64 = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((20000 as i32)) as u32))));
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ret: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_hwsched_157();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((35 as i32)).wrapping_neg();
    }
    if (!(kgsl_state_is_awake(device))) {
        return (0 as i32);
    }
    ret = hwsched_idle(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (adreno_gpu_fault(adreno_dev)) != 0 {
                return ((35 as i32)).wrapping_neg();
            }
            if (((*(gpudev)).hw_isidle).unwrap_unchecked())(adreno_dev) {
                return (0 as i32);
            }
        }
        if !(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub(wait))) as i64)) < ((0 as i64)))))) { break '__kf_loop_1; }
    }
    if (adreno_gpu_fault(adreno_dev)) != 0 {
        return ((35 as i32)).wrapping_neg();
    }
    if (((*(gpudev)).hw_isidle).unwrap_unchecked())(adreno_dev) {
        return (0 as i32);
    }
    return ((110 as i32)).wrapping_neg();
}

// source line 2264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_register_hw_fence(mut adreno_dev: *mut adreno_device) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((65536 as u64)))) != 0)) {
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if (kgsl_hw_fence_init(device)) != 0 {
        return;
    }
    kgsl_memdesc_init(device, (((&raw mut (*(hwsched)).hw_fence_md)) as *mut kgsl_memdesc), (0 as u64));
    kgsl_hw_fence_populate_md(device, (((&raw mut (*(hwsched)).hw_fence_md)) as *mut kgsl_memdesc));
    ret = kgsl_memdesc_sg_dma((((&raw mut (*(hwsched)).hw_fence_md)) as *mut kgsl_memdesc), ((*(hwsched)).hw_fence_md).physaddr, ((*(hwsched)).hw_fence_md).size);
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to setup HW fences memdesc: %d\n\0".as_ptr()) as *const u8), ret);
 };
        kgsl_hw_fence_close(device);
        memset((((((&raw mut (*(hwsched)).hw_fence_md)) as *mut kgsl_memdesc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
        return;
    }
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    (*(hwsched)).hw_fence_cache = __kmem_cache_create_args(((b"adreno_hw_fence_entry\0".as_ptr()) as *const u8), (((96u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
    set_bit((((4 as i32)) as i64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *mut u64));
}

// source line 2301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_wait_ack_completion(mut adreno_dev: *mut adreno_device, mut dev: *mut device, mut ack: *mut pending_cmd, mut process_msgq: Option<unsafe extern "C" fn(*mut adreno_device)>) -> i32 {
    let mut rc: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    static mut unprocessed: u32 = 0 as u32;
    static mut processed: u32 = 0 as u32;
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut start: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    start = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    rc = ((wait_for_completion_timeout((((&raw mut (*(ack)).complete)) as *mut completion), msecs_to_jiffies((((1000 as i32)) as u32)))) as i32);
    if (rc) != 0 {
        if (unprocessed) != 0 {
            { let __old = processed; let __nv = (__old).wrapping_add(1); processed = __nv; __old };
        }
        return (0 as i32);
    }
    ((process_msgq).unwrap_unchecked())(adreno_dev);
    end = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    if completion_done((((&raw mut (*(ack)).complete)) as *mut completion)) {
        { let __old = unprocessed; let __nv = (__old).wrapping_add(1); unprocessed = __nv; __old };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_wait_ack_completion\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Ack unprocessed for id:%d sequence=%d count=%d/%d ticks=0x%llx/0x%llx\n\0".as_ptr()) as *const u8), (((*(ack)).sent_hdr) & ((((255 as i32)) as u32))), (((((*(ack)).sent_hdr) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))), unprocessed, processed, start, end);
 };
        }
        return (0 as i32);
    }
    { {
}
_dev_err(((dev) as *const device), ((b"Ack timeout for id:%d sequence=%d ticks=0x%llx/0x%llx\n\0".as_ptr()) as *const u8), (((*(ack)).sent_hdr) & ((((255 as i32)) as u32))), (((((*(ack)).sent_hdr) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))), start, end);
 };
    gmu_core_fault_snapshot((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((9 as i32)) as u32));
    return ((110 as i32)).wrapping_neg();
}

// source line 2351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_ctxt_unregister_wait_completion(mut adreno_dev: *mut adreno_device, mut dev: *mut device, mut ack: *mut pending_cmd, mut process_msgq: Option<unsafe extern "C" fn(*mut adreno_device)>, mut cmd: *mut hfi_unregister_ctxt_cmd) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ret: i32 = 0 as i32;
    let mut start: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    start = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    ret = ((wait_for_completion_timeout((((&raw mut (*(ack)).complete)) as *mut completion), msecs_to_jiffies((((30000 as i32)) as u32)))) as i32);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (ret) != 0 {
        return (0 as i32);
    }
    ((process_msgq).unwrap_unchecked())(adreno_dev);
    end = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    if completion_done((((&raw mut (*(ack)).complete)) as *mut completion)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_ctxt_unregister_wait_completion\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"Ack unprocessed for context unregister seq: %d ctx: %u ts: %u ticks=0x%llx/0x%llx\n\0".as_ptr()) as *const u8), (((((*(ack)).sent_hdr) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))), core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32), start, end);
 };
            }
        }
        return (0 as i32);
    }
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_ctxt_unregister_wait_completion\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Ack timeout for context unregister seq: %d ctx: %u ts: %u ticks=0x%llx/0x%llx\n\0".as_ptr()) as *const u8), (((((*(ack)).sent_hdr) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))), core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32), start, end);
 };
        }
    }
    return ((110 as i32)).wrapping_neg();
}

// source line 2393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_parse_payload(mut payload: *mut payload_section, mut key: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
            if !(((i) < (((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(payload)).data)) as *mut u32)).wrapping_offset((i) as isize))) == (key)) {
                return (*((((&raw mut (*(payload)).data)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize));
            }
        }
    }
    return (0 as u32);
}

// source line 2406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_log_destroy_pending_hw_fences(mut adreno_dev: *mut adreno_device, mut dev: *mut device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut entries: [adreno_hw_fence_entry; 5] = core::mem::zeroed::<[adreno_hw_fence_entry; 5]>();
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut next: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut id: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut count: u32 = (0 as u32);
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_1; }
            let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
            spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
            {
                { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut adreno_hw_fence_entry = next; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((((count) as u64)) < ((5 as u64))) {
                        memcpy((((((((((&raw mut (entries))) as *mut adreno_hw_fence_entry)).wrapping_offset((count) as isize))) as *mut adreno_hw_fence_entry)) as *mut core::ffi::c_void), ((entry) as *const core::ffi::c_void), (96u64));
                    }
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    kgsl_hw_fence_destroy((*(entry)).kfence);
                    adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
                }
            }
            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    if (!((count) != 0)) {
        return;
    }
    { {
}
_dev_err(((dev) as *const device), ((b"%d hw fences may not be signaled. %s are:\n\0".as_ptr()) as *const u8), count, (if ((count) > ((((5 as i32)) as u32))) { ((b"First 5\0".as_ptr()) as *mut u8) } else { ((b"They\0".as_ptr()) as *mut u8) }));
 };
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (count))) && (((((i) as u64)) < ((5 as u64)))))) { break '__kf_loop_3; }
            { {
}
_dev_err(((dev) as *const device), ((b"%d: ctx=%llu seqno=%llu\n\0".as_ptr()) as *const u8), i, core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (entries))) as *mut adreno_hw_fence_entry)).wrapping_offset((i) as isize))).cmd).ctxt_id)) as *const u64), core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (entries))) as *mut adreno_hw_fence_entry)).wrapping_offset((i) as isize))).cmd).ts)) as *const u64));
 };
        }
    }
}

// source line 2445
unsafe extern "C" fn adreno_hwsched_lookup_key_value(mut adreno_dev: *mut adreno_device, mut r#type: u32, mut key: u32, mut ptr: *mut u32, mut num_values: u32) {
    let mut cmd: *mut hfi_context_bad_cmd = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd);
    let mut i: u32 = (0 as u32);
    let mut payload_bytes: u32 = 0 as u32;
    let mut start: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) != 0)) {
        return;
    }
    payload_bytes = ((((((((((((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64)).wrapping_sub((36 as u64)))) as u32);
    start = (((((((((&raw mut (*(cmd)).payload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void);
    '__kf_loop_1: while ((i) < (payload_bytes)) {
        let mut payload: *mut payload_section = (((((start) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *mut payload_section);
        if ((((((core::ptr::read_unaligned(((&raw mut (*(payload)).r#type)) as *const u16)) as u32)) == (r#type))) && ((((*((((&raw mut (*(payload)).data)) as *mut u32)).wrapping_offset((i) as isize))) == (key)))) {
            let mut j: u32 = (((1 as i32)) as u32);
            '__kf_loop_2: while ({ let __old = num_values; let __nv = (__old).wrapping_sub(1); num_values = __nv; __old }) != 0 {
                (*(ptr).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (*((((&raw mut (*(payload)).data)) as *mut u32)).wrapping_offset((((i).wrapping_add(j))) as isize));
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
            break '__kf_loop_1;
        }
        { let __old = i; let __nv = __old.wrapping_add(((size_add((4u64), size_mul(((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as u64), (4u64)))) as u32)); i = __nv; __nv };
    }
}

// source line 2478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_log_nonfatal_gpu_fault(mut adreno_dev: *mut adreno_device, mut dev: *mut device, mut error: u32) -> bool {
    let mut non_fatal: bool = ((1 as i32)) != 0;
    match ((error) as i128) {
        650 => '__kf_sw_1: {
            {
                let mut err_details: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
                adreno_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((30 as i32)) as u32), (((&raw mut (err_details))) as *mut u32), (((2 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_log_nonfatal_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((dev) as *const device), ((b"CP: AHB bus error, CP_RL_ERROR_DETAILS_0:0x%x CP_RL_ERROR_DETAILS_1:0x%x\n\0".as_ptr()) as *const u8), (*((((&raw mut (err_details))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (err_details))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        651 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_log_nonfatal_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"RBBM: ATB ASYNC overflow\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        652 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_log_nonfatal_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"RBBM: ATB bus overflow\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        653 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_log_nonfatal_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"UCHE: Out of bounds access\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        654 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_log_nonfatal_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"UCHE: Trap interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        655 => '__kf_sw_1: {
            {
                let mut addr: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
                adreno_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((31 as i32)) as u32), (((&raw mut (addr))) as *mut u32), (((2 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_log_nonfatal_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((dev) as *const device), ((b"TSB: Write error interrupt: Address: 0x%lx MID: %lu\n\0".as_ptr()) as *const u8), (((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((*((((&raw mut (addr))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((131071 as u64))) } }) << (((32 as i32)) as u32))) | ((((*((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64))), { {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((((*((((&raw mut (addr))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((4286578688 as u64)))) >> (((23 as i32)) as u32)) } });
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            non_fatal = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return non_fatal;
}

// source line 2524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_poll_msg_queue_write_index(mut hfi_mem: *mut kgsl_memdesc) -> i32 {
    let mut tbl: *mut hfi_queue_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut timeout: u64 = 0 as u64;
    '__lbl_done: {
        tbl = (((*(hfi_mem)).hostptr) as *mut hfi_queue_table);
        hdr = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset(((1 as i32)) as isize))) as *mut hfi_queue_header);
        timeout = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((1000 as i32)) as u32))));
        '__kf_loop_1: while ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub(timeout))) as i64)) < ((0 as i64))))) {
            if ((core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32)) != (core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32))) {
                break '__lbl_done;
            }
            usleep_range((((26 as i32)) as u64), (((100 as i32)) as u64));
            cpu_relax();
        }
        if ((core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32)) == (core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32))) {
            return ((110 as i32)).wrapping_neg();
        }
    } // label: done
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    return (0 as i32);
    0 as i32
}

// source line 2554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_remove_hw_fence_entry(mut adreno_dev: *mut adreno_device, mut entry: *mut adreno_hw_fence_entry) {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut drawctxt: *mut adreno_context = (*(entry)).drawctxt;
    atomic_dec((((&raw mut (*(hwsched)).hw_fence_count)) as *mut atomic_t));
    { let __lp = ((&raw mut (*(drawctxt)).hw_fence_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    dma_fence_put((((&raw mut (*((*(entry)).kfence)).fence)) as *mut dma_fence));
    list_del_init((((&raw mut (*(entry)).node)) as *mut list_head));
    kmem_cache_free((*(hwsched)).hw_fence_cache, ((entry) as *mut core::ffi::c_void));
    kgsl_context_put_deferred((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
}

// source line 2569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_add_profile_events(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut time: *mut adreno_submit_time) {
    let mut flags: u64 = 0 as u64;
    let mut time_in_s: u64 = 0 as u64;
    let mut time_in_ns: u64 = 0 as u64;
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    let mut info: submission_info = { let mut __init: submission_info = core::mem::zeroed();
__init.inflight = (0 as i32);
__init };
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if (!(!(time).is_null())) {
        return;
    }
    {
        {
            (1 as i32);
            flags = arch_local_irq_save();
        }
    }
    (*(time)).ticks = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    trace_adreno_cmdbatch_sync((*(context)).id, (*(context)).priority, (*(drawobj)).timestamp, (*(time)).ticks);
    (*(time)).ktime = local_clock();
    ktime_get_real_ts64((((&raw mut (*(time)).utime)) as *mut timespec64));
    {
        {
            (1 as i32);
            {
            }
            arch_local_irq_restore(flags);
        }
    }
    time_in_s = (*(time)).ktime;
    time_in_ns = (({ let mut __base: u32 = (((1000000000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = time_in_s; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
time_in_s = { let __a: u64 = time_in_s; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
    (info).inflight = (((*(hwsched)).inflight) as i32);
    (info).rb_id = adreno_get_level(context);
    (info).gmu_dispatch_queue = (*(context)).gmu_dispatch_queue;
    (*(cmdobj)).submit_ticks = (*(time)).ticks;
    msm_perf_events_update((0 as u32), (((2 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
    trace_adreno_cmdbatch_submitted(drawobj, (((&raw mut (info))) as *mut submission_info), (*(time)).ticks, time_in_s, { let __a: u64 = time_in_ns; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (0 as i32));
    log_kgsl_cmdbatch_submitted_event((*(context)).id, (*(drawobj)).timestamp, (*(context)).priority, (*(drawobj)).flags);
}

// source line 2632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_gmu_context_queue_write(mut adreno_dev: *mut adreno_device, mut gmu_context_queue: *mut kgsl_memdesc, mut msg: *mut u32, mut size_bytes: u32, mut drawobj: *mut kgsl_drawobj, mut time: *mut adreno_submit_time) -> i32 {
    let mut hdr: *mut gmu_context_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_context_queue_header);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut empty_space: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut read_idx: u32 = 0 as u32;
    let mut size_dwords: u32 = 0 as u32;
    let mut align_size: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut syncobj: *mut kgsl_drawobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync);
    '__lbl_done: {
        hdr = (((*(gmu_context_queue)).hostptr) as *mut gmu_context_queue_header);
        gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
        queue = ((((((*(gmu_context_queue)).hostptr) as *mut u8).wrapping_offset(((48u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
        write_idx = core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32);
        read_idx = core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32);
        size_dwords = ((size_bytes) >> (((2 as i32)) as u32));
        align_size = ((((size_dwords).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
        id = (((*(msg))) & ((((255 as i32)) as u32)));
        cmdobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        empty_space = (if ((write_idx) >= (read_idx)) { ((core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32)).wrapping_sub(((write_idx).wrapping_sub(read_idx)))) } else { ((read_idx).wrapping_sub(write_idx)) });
        if ((empty_space) <= (align_size)) {
            return ((28 as i32)).wrapping_neg();
        }
        if (!(((((size_bytes) & ((3 as u32)))) == ((0 as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size_dwords))) { break '__kf_loop_1; }
                (*(queue).wrapping_offset((write_idx) as isize)) = (*(msg).wrapping_offset((i) as isize));
                write_idx = { let __a: u32 = ((write_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            }
        }
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (align_size))) { break '__kf_loop_2; }
                (*(queue).wrapping_offset((write_idx) as isize)) = (4210752250 as u32);
                write_idx = { let __a: u32 = ((write_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            }
        }
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (!(!(drawobj).is_null())) {
            break '__lbl_done;
        }
        if ((((((*(drawobj)).r#type) as u64)) & ((4 as u64)))) != 0 {
            syncobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
            trace_adreno_syncobj_submitted((*((*(drawobj)).context)).id, (*(drawobj)).timestamp, (*(syncobj)).num_hw_fence, (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev));
            break '__lbl_done;
        }
        cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
        adreno_hwsched_add_profile_events(adreno_dev, cmdobj, time);
        adreno_profile_submit_time(time);
    } // label: done
    trace_kgsl_hfi_send(id, size_dwords, (((((*(msg))) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
    hfi_update_write_idx((((&raw mut (*(hdr)).write_index)) as *mut u32), write_idx);
    return (0 as i32);
    0 as i32
}

