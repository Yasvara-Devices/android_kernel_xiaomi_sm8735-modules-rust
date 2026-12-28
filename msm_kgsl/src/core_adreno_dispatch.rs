// ===========================================================================
// LAYER 1: Module Core Logic — adreno_dispatch
// Source: qcom/opensource/graphics-kernel/adreno_dispatch.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t39_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_done"]
    fn trace_adreno_cmdbatch_done(ctx_id: u32, ctx_prio: u32, timestamp: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_fault"]
    fn trace_adreno_cmdbatch_fault(cmdobj: *mut kgsl_drawobj_cmd, fault: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_queued"]
    fn trace_adreno_cmdbatch_queued(drawobj: *mut kgsl_drawobj, queued: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_ready"]
    fn trace_adreno_cmdbatch_ready(ctx_id: u32, ctx_prio: u32, timestamp: u32, requeue_cnt: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_recovery"]
    fn trace_adreno_cmdbatch_recovery(cmdobj: *mut kgsl_drawobj_cmd, action: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_retired"]
    fn trace_adreno_cmdbatch_retired(context: *mut kgsl_context, info: *mut retire_info, flags: u32, q_inflight: i32, fault_recovery: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_cmdbatch_submitted"]
    fn trace_adreno_cmdbatch_submitted(drawobj: *mut kgsl_drawobj, info: *mut submission_info, ticks: u64, secs: u64, usecs: u64, q_inflight: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_drawctxt_sleep"]
    fn trace_adreno_drawctxt_sleep(drawctxt: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_drawctxt_wake"]
    fn trace_adreno_drawctxt_wake(drawctxt: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_adreno_gpu_fault"]
    fn trace_adreno_gpu_fault(ctx: u32, ts: u32, status: u32, rptr: u32, wptr: u32, ib1base: u64, ib1size: u32, ib2base: u64, ib2size: u32, rb_id: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t39_trace_dispatch_queue_context"]
    fn trace_dispatch_queue_context(drawctxt: *mut adreno_context);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut _context_drawqueue_size: u32 = (((50 as i32)) as u32);
    pub static mut _context_queue_wait: u32 = (((10000 as i32)) as u32);
    pub static mut _context_drawobj_burst: u32 = (((5 as i32)) as u32);
    pub static mut _fault_throttle_time: u32 = (((3000 as i32)) as u32);
    pub static mut _fault_throttle_burst: u32 = (((3 as i32)) as u32);
    pub static mut _dispatcher_q_inflight_hi: u32 = (((15 as i32)) as u32);
    pub static mut _dispatcher_q_inflight_lo: u32 = (((4 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut adreno_drawobj_timeout: u32 = (((2000 as i32)) as u32);
    pub static mut _fault_timer_interval: u32 = (((200 as i32)) as u32);
    pub static mut jobs_cache: *mut kmem_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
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
    pub static mut _dispatch_attr_list: [*const attribute; 4] = unsafe { { let mut __init: [*const attribute; 4] = core::mem::zeroed();
__init[0] = (((&raw const ((adreno_attr_preemption).attr).attr)) as *const attribute);
__init[1] = (((&raw const ((adreno_attr_preempt_count).attr).attr)) as *const attribute);
__init[2] = (((&raw const ((adreno_attr_ft_long_ib_detect).attr).attr)) as *const attribute);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
    pub static mut dispatcher_attr_inflight: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"inflight\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (((128 as i32)) as u32);
__init.value = (((&raw mut (_dispatcher_q_inflight_hi))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_inflight_low_latency: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"inflight_low_latency\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (((128 as i32)) as u32);
__init.value = (((&raw mut (_dispatcher_q_inflight_lo))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_context_drawqueue_size: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"context_drawqueue_size\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (((127 as i32)) as u32);
__init.value = (((&raw mut (_context_drawqueue_size))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_context_burst_count: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"context_burst_count\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (0 as u32);
__init.value = (((&raw mut (_context_drawobj_burst))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_drawobj_timeout: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"drawobj_timeout\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (0 as u32);
__init.value = (((&raw mut (adreno_drawobj_timeout))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_context_queue_wait: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"context_queue_wait\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (0 as u32);
__init.value = (((&raw mut (_context_queue_wait))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_fault_detect_interval: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"fault_detect_interval\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (0 as u32);
__init.value = (((&raw mut (_fault_timer_interval))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_fault_throttle_time: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"fault_throttle_time\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (0 as u32);
__init.value = (((&raw mut (_fault_throttle_time))) as *mut u32);
__init } };
    pub static mut dispatcher_attr_fault_throttle_burst: dispatcher_attribute = unsafe { { let mut __init: dispatcher_attribute = core::mem::zeroed();
__init.attr.name = ((b"fault_throttle_burst\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_show_uint);
__init.store = Some(_store_uint);
__init.max = (0 as u32);
__init.value = (((&raw mut (_fault_throttle_burst))) as *mut u32);
__init } };
    pub static mut dispatcher_attrs: [*mut attribute; 10] = unsafe { { let mut __init: [*mut attribute; 10] = core::mem::zeroed();
__init[0] = (((&raw mut (dispatcher_attr_inflight).attr)) as *mut attribute);
__init[1] = (((&raw mut (dispatcher_attr_inflight_low_latency).attr)) as *mut attribute);
__init[2] = (((&raw mut (dispatcher_attr_context_drawqueue_size).attr)) as *mut attribute);
__init[3] = (((&raw mut (dispatcher_attr_context_burst_count).attr)) as *mut attribute);
__init[4] = (((&raw mut (dispatcher_attr_drawobj_timeout).attr)) as *mut attribute);
__init[5] = (((&raw mut (dispatcher_attr_context_queue_wait).attr)) as *mut attribute);
__init[6] = (((&raw mut (dispatcher_attr_fault_detect_interval).attr)) as *mut attribute);
__init[7] = (((&raw mut (dispatcher_attr_fault_throttle_time).attr)) as *mut attribute);
__init[8] = (((&raw mut (dispatcher_attr_fault_throttle_burst).attr)) as *mut attribute);
__init[9] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static dispatcher_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (dispatcher_attrs))) as *mut *mut attribute);
__init } };
    pub static mut dispatcher_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (dispatcher_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
    pub static dispatcher_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(dispatcher_sysfs_show);
__init.store = Some(dispatcher_sysfs_store);
__init } };
    pub static mut ktype_dispatcher: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (dispatcher_sysfs_ops))) as *const sysfs_ops);
__init.default_groups = (((&raw mut (dispatcher_groups))) as *mut *const attribute_group);
__init } };
    pub static swsched_ops: adreno_dispatch_ops = unsafe { { let mut __init: adreno_dispatch_ops = core::mem::zeroed();
__init.close = Some(adreno_dispatcher_close);
__init.queue_cmds = Some(adreno_dispatcher_queue_cmds);
__init.setup_context = Some(adreno_dispatcher_setup_context);
__init.queue_context = Some(adreno_dispatcher_queue_context);
__init } };
}
use __globals::_context_drawqueue_size;
use __globals::_context_queue_wait;
use __globals::_context_drawobj_burst;
use __globals::_fault_throttle_time;
use __globals::_fault_throttle_burst;
use __globals::_dispatcher_q_inflight_hi;
use __globals::_dispatcher_q_inflight_lo;
pub use __globals::adreno_drawobj_timeout;
use __globals::_fault_timer_interval;
use __globals::jobs_cache;
use __globals::adreno_attr_preemption;
use __globals::adreno_attr_preempt_count;
use __globals::adreno_attr_ft_long_ib_detect;
use __globals::_dispatch_attr_list;
use __globals::dispatcher_attr_inflight;
use __globals::dispatcher_attr_inflight_low_latency;
use __globals::dispatcher_attr_context_drawqueue_size;
use __globals::dispatcher_attr_context_burst_count;
use __globals::dispatcher_attr_drawobj_timeout;
use __globals::dispatcher_attr_context_queue_wait;
use __globals::dispatcher_attr_fault_detect_interval;
use __globals::dispatcher_attr_fault_throttle_time;
use __globals::dispatcher_attr_fault_throttle_burst;
use __globals::dispatcher_attrs;
use __globals::dispatcher_group;
use __globals::dispatcher_groups;
use __globals::dispatcher_sysfs_ops;
use __globals::ktype_dispatcher;
use __globals::swsched_ops;

// source line 66
unsafe extern "C" fn adreno_drawqueue_is_empty(mut drawqueue: *mut adreno_dispatcher_drawqueue) -> bool {
    return ((!(drawqueue).is_null()) && ((((*(drawqueue)).head) == ((*(drawqueue)).tail))));
}

// source line 74
#[inline(always)]
unsafe extern "C" fn drawqueue_is_current(mut drawqueue: *mut adreno_dispatcher_drawqueue) -> bool {
    let mut rb: *mut adreno_ringbuffer = { {
}
(((((((drawqueue) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_ringbuffer) };
    let mut adreno_dev: *mut adreno_device = (((((((rb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((6776 as u64)).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((1320u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device);
    return (((*(adreno_dev)).cur_rb) == (rb));
}

// source line 91
#[inline(always)]
unsafe extern "C" fn _drawqueue_inflight(mut drawqueue: *mut adreno_dispatcher_drawqueue) -> i32 {
    return (((if (((*(drawqueue)).active_context_count) > ((1 as i32))) { _dispatcher_q_inflight_lo } else { _dispatcher_q_inflight_hi })) as i32);
}

// source line 107
unsafe extern "C" fn _retire_timestamp(mut drawobj: *mut kgsl_drawobj) {
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut device: *mut kgsl_device = (*(context)).device;
    let mut rb: *mut adreno_ringbuffer = (*(drawctxt)).rb;
    let mut info: retire_info = { let mut __init: retire_info = core::mem::zeroed();
__init.inflight = (0 as i32);
__init };
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((*(context)).id) as u64)).wrapping_mul((40u64))), (*(drawobj)).timestamp);
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*(context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (*(drawobj)).timestamp);
    (*(drawctxt)).submitted_timestamp = (*(drawobj)).timestamp;
    kgsl_process_event_group(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group));
    (info).inflight = ((1 as i32)).wrapping_neg();
    (info).rb_id = (*(rb)).id;
    (info).wptr = (*(rb)).wptr;
    (info).timestamp = (*(drawobj)).timestamp;
    msm_perf_events_update((0 as u32), (((3 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
    if ((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0 {
        atomic64_inc((((&raw mut (*((*(context)).proc_priv)).frame_count)) as *mut atomic64_t));
        atomic_inc((((&raw mut (*((*((*(context)).proc_priv)).period)).frames)) as *mut atomic_t));
    }
    (info).rptr = adreno_get_rptr(rb);
    trace_adreno_cmdbatch_retired(context, (((&raw mut (info))) as *mut retire_info), (((*(drawobj)).flags) as u32), ((((*(rb)).dispatch_q).inflight) as i32), (0 as u64));
    log_kgsl_cmdbatch_retired_event((*(context)).id, (*(drawobj)).timestamp, (*(context)).priority, (*(drawobj)).flags, (0 as u64), (0 as u64));
    kgsl_drawobj_destroy(drawobj);
}

// source line 158
unsafe extern "C" fn _check_context_queue(mut drawctxt: *mut adreno_context, mut count: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    if kgsl_context_invalid((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) {
        ret = (1 as i32);
    } else {
        ret = (if (((((((*(drawctxt)).queued) as u32)).wrapping_add(count))) < (_context_drawqueue_size)) { (1 as i32) } else { (0 as i32) });
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return ret;
}

// source line 183
unsafe extern "C" fn _marker_expired(mut markerobj: *mut kgsl_drawobj_cmd) -> bool {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(markerobj)).base)) as *mut kgsl_drawobj);
    return ((((((*(drawobj)).flags) & ((((2 as i32)) as u64)))) != 0) && ((((kgsl_check_timestamp((*(drawobj)).device, (*(drawobj)).context, (*(markerobj)).marker_timestamp)) as i32)) != 0));
}

// source line 192
#[inline(always)]
unsafe extern "C" fn _pop_drawobj(mut drawctxt: *mut adreno_context) {
    (*(drawctxt)).drawqueue_head = { let __a: u32 = (((*(drawctxt)).drawqueue_head).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    { let __lp = ((&raw mut (*(drawctxt)).queued)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
}

// source line 199
unsafe extern "C" fn dispatch_retire_markerobj(mut drawobj: *mut kgsl_drawobj, mut drawctxt: *mut adreno_context) -> i32 {
    let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
    if _marker_expired(cmdobj) {
        _pop_drawobj(drawctxt);
        _retire_timestamp(drawobj);
        return (0 as i32);
    }
    return (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 { (1 as i32) } else { ((11 as i32)).wrapping_neg() });
}

// source line 222
unsafe extern "C" fn dispatch_retire_syncobj(mut drawobj: *mut kgsl_drawobj, mut drawctxt: *mut adreno_context) -> i32 {
    let mut syncobj: *mut kgsl_drawobj_sync = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
    if (!(kgsl_drawobj_events_pending(syncobj))) {
        _pop_drawobj(drawctxt);
        kgsl_drawobj_destroy(drawobj);
        return (0 as i32);
    }
    if (!(((*(syncobj)).timeout_jiffies) != 0)) {
        (*(syncobj)).timeout_jiffies = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((5000 as i32)) as u32))));
        mod_timer((((&raw mut (*(syncobj)).timer)) as *mut timer_list), (*(syncobj)).timeout_jiffies);
    }
    return ((11 as i32)).wrapping_neg();
}

// source line 245
unsafe extern "C" fn drawqueue_retire_timelineobj(mut drawobj: *mut kgsl_drawobj, mut drawctxt: *mut adreno_context) -> i32 {
    _pop_drawobj(drawctxt);
    kgsl_drawobj_destroy(drawobj);
    return (0 as i32);
}

// source line 253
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

// source line 286
unsafe extern "C" fn _process_drawqueue_get_next_drawobj(mut drawctxt: *mut adreno_context) -> *mut kgsl_drawobj {
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut i: u32 = (*(drawctxt)).drawqueue_head;
    if (((*(drawctxt)).drawqueue_head) == ((*(drawctxt)).drawqueue_tail)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    }
    {
        i = (*(drawctxt)).drawqueue_head;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = { let __a: u32 = ((i).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }; i = __v; __v }; }
            if !(((i) != ((*(drawctxt)).drawqueue_tail))) { break '__kf_loop_1; }
            let mut ret: i32 = (0 as i32);
            drawobj = (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize));
            if (!(!(drawobj).is_null())) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
            }
            match (((*(drawobj)).r#type) as i128) {
                1 => '__kf_sw_2: {
                    return drawobj;
                },
                2 => '__kf_sw_2: {
                    ret = dispatch_retire_markerobj(drawobj, drawctxt);
                    if ((ret) == ((1 as i32))) {
                        return drawobj;
                    }
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    ret = dispatch_retire_syncobj(drawobj, drawctxt);
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    ret = drawqueue_retire_bindobj(drawobj, drawctxt);
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    ret = drawqueue_retire_timelineobj(drawobj, drawctxt);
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

// source line 343
#[inline(always)]
unsafe extern "C" fn adreno_dispatcher_requeue_cmdobj(mut drawctxt: *mut adreno_context, mut cmdobj: *mut kgsl_drawobj_cmd) -> i32 {
    let mut prev: u32 = 0 as u32;
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    if kgsl_context_is_bad((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) {
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        kgsl_drawobj_destroy(drawobj);
        return ((2 as i32)).wrapping_neg();
    }
    prev = (if (((*(drawctxt)).drawqueue_head) == ((0 as u32))) { (((127 as i32)) as u32) } else { (((*(drawctxt)).drawqueue_head).wrapping_sub((((1 as i32)) as u32))) });
    { let mut __ret_warn_on: i32 = (((!((!(((prev) == ((*(drawctxt)).drawqueue_tail))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_dispatch_106();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset((prev) as isize)) = drawobj;
    { let __lp = ((&raw mut (*(drawctxt)).queued)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(drawctxt)).drawqueue_head = prev;
    { let __lp = ((&raw mut (*(cmdobj)).requeue_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 387
unsafe extern "C" fn dispatcher_queue_context(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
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
    llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(dispatcher)).jobs)) as *mut llist_head)).wrapping_offset((((*(drawctxt)).base).priority) as isize))) as *mut llist_head));
    return (0 as i32);
}

// source line 421
unsafe extern "C" fn process_rt_bus_hint(mut device: *mut kgsl_device, mut on: bool) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut drawqueue: *mut adreno_dispatcher_drawqueue = (((&raw mut (*((((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer))).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
    if (((!(adreno_is_preemption_enabled(adreno_dev)))) || ((!((((*(device)).pwrctrl).rt_bus_hint) != 0)))) {
        return;
    }
    if ((((((*(device)).pwrctrl).rt_bus_hint_active) as i32)) == (((on) as i32))) {
        return;
    }
    if (((((on) as i32)) != 0) && ((((*(drawqueue)).inflight) == ((((1 as i32)) as u32))))) {
        kgsl_bus_update(device, (((4 as i32)) as u32));
    }
    if (((!(on))) && ((((*(drawqueue)).inflight) == ((0 as u32))))) {
        kgsl_bus_update(device, (((3 as i32)) as u32));
    }
}

// source line 451
unsafe extern "C" fn sendcmd(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut dispatcher: *mut adreno_dispatcher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatcher);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut dispatch_q: *mut adreno_dispatcher_drawqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatcher_drawqueue);
    let mut time: adreno_submit_time = core::mem::zeroed::<adreno_submit_time>();
    let mut secs: u64 = 0 as u64;
    let mut nsecs: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut info: submission_info = core::mem::zeroed::<submission_info>();
    let mut is_current_rt: i32 = 0 as i32;
    let mut nice: i32 = 0 as i32;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
        gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
        dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
        drawctxt = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        context = (*(drawobj)).context;
        dispatch_q = (((&raw mut (*((*(drawctxt)).rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
        secs = (0 as u64);
        nsecs = (0 as u64);
        info = { let mut __init: submission_info = core::mem::zeroed();
__init.inflight = (0 as i32);
__init };
        is_current_rt = ((rt_task(get_current())) as i32);
        nice = task_nice(((get_current()) as *const task_struct));
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if (!((is_current_rt) != 0)) {
            sched_set_fifo(get_current());
        }
        if ((adreno_gpu_halt(adreno_dev)) != ((0 as i32))) {
            ret = ((16 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        memset((((((&raw mut (time))) as *mut adreno_submit_time)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        { let __lp = ((&raw mut (*(dispatcher)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (*(dispatch_q)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((*(dispatcher)).inflight) == ((((1 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            ret = adreno_active_count_get(adreno_dev);
            if (ret) != 0 {
                { let __lp = ((&raw mut (*(dispatcher)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut (*(dispatch_q)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                break '__lbl_err;
            }
            set_bit((0 as i64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *mut u64));
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            set_bit((((3 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
            (*(cmdobj)).profile_index = (*(adreno_dev)).profile_index;
            (*(adreno_dev)).profile_index = (({ let __a: u64 = (((((*(adreno_dev)).profile_index).wrapping_add((((1 as i32)) as u32)))) as u64); let __b: u64 = (128 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
        }
        process_rt_bus_hint(device, ((1 as i32)) != 0);
        ret = adreno_ringbuffer_submitcmd(adreno_dev, cmdobj, (((&raw mut (time))) as *mut adreno_submit_time));
        if (((*(dispatcher)).inflight) == ((((1 as i32)) as u32))) {
            if ((ret) == ((0 as i32))) {
                if (!(test_and_set_bit((((1 as i32)) as i64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *mut u64)))) {
                    reinit_completion((((&raw mut (*(dispatcher)).idle_gate)) as *mut completion));
                }
            } else {
                adreno_active_count_put(adreno_dev);
                clear_bit((0 as i64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *mut u64));
            }
        }
        if (ret) != 0 {
            { let __lp = ((&raw mut (*(dispatcher)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(dispatch_q)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            process_rt_bus_hint(device, ((0 as i32)) != 0);
            if ((((((ret) != (((2 as i32)).wrapping_neg()))) && (((ret) != (((28 as i32)).wrapping_neg()))))) && (((ret) != (((71 as i32)).wrapping_neg())))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to submit command to the ringbuffer %d\n\0".as_ptr()) as *const u8), ret);
 };
            }
            break '__lbl_err;
        }
        secs = (time).ktime;
        nsecs = (({ let mut __base: u32 = (((1000000000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = secs; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
secs = { let __a: u64 = secs; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
        if (((*(dispatch_q)).inflight) == ((((1 as i32)) as u32))) {
            (*(dispatch_q)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_drawobj_timeout)));
        }
        (info).inflight = (((*(dispatcher)).inflight) as i32);
        (info).rb_id = (((*((*(drawctxt)).rb)).id) as u32);
        (info).rptr = adreno_get_rptr((*(drawctxt)).rb);
        (info).wptr = (*((*(drawctxt)).rb)).wptr;
        (info).gmu_dispatch_queue = ((((1 as i32)).wrapping_neg()) as u32);
        msm_perf_events_update((0 as u32), (((2 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
        trace_adreno_cmdbatch_submitted(drawobj, (((&raw mut (info))) as *mut submission_info), (time).ticks, secs, { let __a: u64 = nsecs; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((*(dispatch_q)).inflight) as i32));
        log_kgsl_cmdbatch_submitted_event((*(context)).id, (*(drawobj)).timestamp, (*(context)).priority, (*(drawobj)).flags);
        if (!((is_current_rt) != 0)) {
            sched_set_normal(get_current(), nice);
        }
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        (*(cmdobj)).submit_ticks = (time).ticks;
        (*((((&raw mut (*(dispatch_q)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset(((*(dispatch_q)).tail) as isize)) = cmdobj;
        (*(dispatch_q)).tail = { let __a: u32 = (((*(dispatch_q)).tail).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if adreno_in_preempt_state(adreno_dev, (0 as u32)) {
            if drawqueue_is_current(dispatch_q) {
                mod_timer((((&raw mut (*(dispatcher)).timer)) as *mut timer_list), (*(dispatch_q)).expires);
            }
        }
        if ((*(gpudev)).preemption_schedule).is_some() {
            (((*(gpudev)).preemption_schedule).unwrap_unchecked())(adreno_dev);
        }
        return (0 as i32);
    } // label: err
    if (!((is_current_rt) != 0)) {
        sched_set_normal(get_current(), nice);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 626
unsafe extern "C" fn dispatcher_context_sendcmds(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut dispatch_q: *mut adreno_dispatcher_drawqueue = (((&raw mut (*((*(drawctxt)).rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
    let mut count: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut inflight: i32 = _drawqueue_inflight(dispatch_q);
    let mut timestamp: u32 = 0 as u32;
    if (((*(dispatch_q)).inflight) >= (((inflight) as u32))) {
        spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        _process_drawqueue_get_next_drawobj(drawctxt);
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        return ((16 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while ((((((count) as u32)) < (_context_drawobj_burst))) && ((((*(dispatch_q)).inflight) < (((inflight) as u32))))) {
        let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
        let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        if ((adreno_gpu_fault(adreno_dev)) != ((0 as u32))) {
            break '__kf_loop_1;
        }
        spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        drawobj = _process_drawqueue_get_next_drawobj(drawctxt);
        if IS_ERR_OR_NULL(((drawobj) as *const core::ffi::c_void)) {
            if __kforge_is_err(((drawobj) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((drawobj) as *const core::ffi::c_void))) as i32);
            }
            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
            break '__kf_loop_1;
        }
        _pop_drawobj(drawctxt);
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        timestamp = (*(drawobj)).timestamp;
        cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
        context = (*(drawobj)).context;
        trace_adreno_cmdbatch_ready((*(context)).id, (*(context)).priority, (*(drawobj)).timestamp, (*(cmdobj)).requeue_cnt);
        ret = sendcmd(adreno_dev, cmdobj);
        if ((ret) != ((0 as i32))) {
            if ((ret) == (((2 as i32)).wrapping_neg())) {
                kgsl_drawobj_destroy(drawobj);
            } else {
                let mut r: i32 = adreno_dispatcher_requeue_cmdobj(drawctxt, cmdobj);
                if (r) != 0 {
                    ret = r;
                }
            }
            break '__kf_loop_1;
        }
        (*(drawctxt)).submitted_timestamp = timestamp;
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    if (_check_context_queue(drawctxt, (0 as u32))) != 0 {
        __wake_up((((&raw mut (*(drawctxt)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if (!((ret) != 0)) {
        ret = count;
    }
    return ret;
}

// source line 724
unsafe extern "C" fn adreno_gpu_stopped(mut adreno_dev: *mut adreno_device) -> bool {
    return (((adreno_gpu_fault(adreno_dev)) != 0) || ((adreno_gpu_halt(adreno_dev)) != 0));
}

// source line 729
unsafe extern "C" fn dispatcher_handle_jobs_list(mut adreno_dev: *mut adreno_device, mut id: i32, mut map: *mut u64, mut list: *mut llist_node) {
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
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
            if adreno_gpu_stopped(adreno_dev) {
                llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(dispatcher)).jobs)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
                continue '__kf_loop_1;
            }
            ret = dispatcher_context_sendcmds(adreno_dev, (*(job)).drawctxt);
            if (((!((ret) != 0))) || (((ret) == (((2 as i32)).wrapping_neg())))) {
                kgsl_context_put((((&raw mut (*((*(job)).drawctxt)).base)) as *mut kgsl_context));
                kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                continue '__kf_loop_1;
            }
            if ((ret) == (((16 as i32)).wrapping_neg())) {
                llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(dispatcher)).requeue)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
            } else {
                llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut (*(dispatcher)).jobs)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
            }
        }
    }
}

// source line 799
unsafe extern "C" fn dispatcher_handle_jobs(mut adreno_dev: *mut adreno_device, mut id: i32) {
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut map: [u64; 13] = core::mem::zeroed::<[u64; 13]>();
    let mut requeue: *mut llist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
    let mut jobs: *mut llist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
    memset((((((&raw mut (map))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    requeue = llist_del_all((((((((&raw mut (*(dispatcher)).requeue)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
    jobs = llist_del_all((((((((&raw mut (*(dispatcher)).jobs)) as *mut llist_head)).wrapping_offset((id) as isize))) as *mut llist_head));
    dispatcher_handle_jobs_list(adreno_dev, id, (((&raw mut (map))) as *mut u64), requeue);
    dispatcher_handle_jobs_list(adreno_dev, id, (((&raw mut (map))) as *mut u64), jobs);
}

// source line 821
unsafe extern "C" fn _adreno_dispatcher_issuecmds(mut adreno_dev: *mut adreno_device) {
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut i: i32 = 0 as i32;
    if ((adreno_gpu_fault(adreno_dev)) != ((0 as u32))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            dispatcher_handle_jobs(adreno_dev, i);
        }
    }
}

// source line 835
unsafe extern "C" fn _dispatcher_update_timers(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kgsl_pwrscale_update(device);
    process_rt_bus_hint(device, ((0 as i32)) != 0);
    kgsl_start_idle_timer(device);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if adreno_in_preempt_state(adreno_dev, (0 as u32)) {
        let mut drawqueue: *mut adreno_dispatcher_drawqueue = (((&raw mut (*((*(adreno_dev)).cur_rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
        if (!(adreno_drawqueue_is_empty(drawqueue))) {
            mod_timer((((&raw mut (*(dispatcher)).timer)) as *mut timer_list), (*(drawqueue)).expires);
        }
    }
}

// source line 857
#[inline(always)]
unsafe extern "C" fn _decrement_submit_now(mut device: *mut kgsl_device) {
    spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
    { let __lp = ((&raw mut (*(device)).submit_now)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
}

// source line 870
unsafe extern "C" fn adreno_dispatcher_issuecmds(mut adreno_dev: *mut adreno_device) {
    let mut dispatcher: *mut adreno_dispatcher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatcher);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    '__lbl_done: {
        dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        if (*(device)).skip_inline_submit {
            spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
            break '__lbl_done;
        }
        { let __lp = ((&raw mut (*(device)).submit_now)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        if (!((mutex_trylock((((&raw mut (*(dispatcher)).mutex)) as *mut mutex))) != 0)) {
            _decrement_submit_now(device);
            break '__lbl_done;
        }
        _adreno_dispatcher_issuecmds(adreno_dev);
        if ((*(dispatcher)).inflight) != 0 {
            _dispatcher_update_timers(adreno_dev);
        }
        mutex_unlock((((&raw mut (*(dispatcher)).mutex)) as *mut mutex));
        _decrement_submit_now(device);
        return;
    } // label: done
    adreno_scheduler_queue(adreno_dev);
}

// source line 912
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

// source line 934
unsafe extern "C" fn _set_ft_policy(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut cmdobj: *mut kgsl_drawobj_cmd) {
    if (((((*(drawctxt)).base).flags) & ((((512 as i32)) as u32)))) != 0 {
        set_bit((((4 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64));
    } else {
        if (((((*(drawctxt)).base).flags) & ((((268435456 as i32)) as u32)))) != 0 {
            set_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64));
        } else {
            (*(cmdobj)).fault_policy = (*(adreno_dev)).ft_policy;
        }
    }
}

// source line 955
unsafe extern "C" fn _cmdobj_set_flags(mut drawctxt: *mut adreno_context, mut cmdobj: *mut kgsl_drawobj_cmd) {
    if test_and_clear_bit((((20 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64)) {
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
    }
    if (((((((*(drawctxt)).base).flags) & ((((8 as i32)) as u32)))) != 0) || ((((((*(cmdobj)).base).flags) & ((((8 as i32)) as u64)))) != 0)) {
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
    }
    if (((((*(drawctxt)).base).flags) & ((((65536 as i32)) as u32)))) != 0 {
        set_bit((0 as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        set_bit((0 as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
        if (((((*(cmdobj)).base).flags) & ((((256 as i32)) as u64)))) != 0 {
            clear_bit((((19 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64));
            set_bit((((20 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64));
        }
    }
}

// source line 1006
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
if (!(({ let mut __cond: bool = (_check_context_queue(drawctxt, count)) != 0;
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
        if ({ let mut __cond__2: bool = (_check_context_queue(drawctxt, count)) != 0;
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
        if ({ let mut __cond__3: bool = (_check_context_queue(drawctxt, count)) != 0;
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

// source line 1041
unsafe extern "C" fn _check_context_state_to_queue_cmds(mut drawctxt: *mut adreno_context, mut count: u32) -> u32 {
    let mut ret: i32 = kgsl_check_context_state((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
    if (ret) != 0 {
        return ((ret) as u32);
    }
    return ((_wait_for_room_in_context_queue(drawctxt, count)) as u32);
}

// source line 1052
unsafe extern "C" fn _queue_drawobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj) {
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset(((*(drawctxt)).drawqueue_tail) as isize)) = drawobj;
    (*(drawctxt)).drawqueue_tail = { let __a: u32 = (((*(drawctxt)).drawqueue_tail).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    { let __lp = ((&raw mut (*(drawctxt)).queued)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    msm_perf_events_update((0 as u32), (((1 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
    trace_adreno_cmdbatch_queued(drawobj, (((*(drawctxt)).queued) as u32));
}

// source line 1069
unsafe extern "C" fn drawctxt_queue_bindobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj, mut timestamp: *mut u32, mut user_ts: u32) -> i32 {
    let mut ret: i32 = get_timestamp(drawctxt, drawobj, timestamp, user_ts);
    if (ret) != 0 {
        return ret;
    }
    (*(drawctxt)).queued_timestamp = (*(timestamp));
    _queue_drawobj(drawctxt, drawobj);
    return (0 as i32);
}

// source line 1084
unsafe extern "C" fn drawctxt_queue_timelineobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj) {
    (*(drawobj)).timestamp = (0 as u32);
    _queue_drawobj(drawctxt, drawobj);
}

// source line 1097
unsafe extern "C" fn drawctxt_queue_markerobj(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj, mut timestamp: *mut u32, mut user_ts: u32) -> i32 {
    let mut markerobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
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
    _set_ft_policy(adreno_dev, drawctxt, markerobj);
    _cmdobj_set_flags(drawctxt, markerobj);
    _queue_drawobj(drawctxt, drawobj);
    return (0 as i32);
}

// source line 1134
unsafe extern "C" fn drawctxt_queue_cmdobj(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj, mut timestamp: *mut u32, mut user_ts: u32) -> i32 {
    let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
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
    _set_ft_policy(adreno_dev, drawctxt, cmdobj);
    _cmdobj_set_flags(drawctxt, cmdobj);
    _queue_drawobj(drawctxt, drawobj);
    return (0 as i32);
}

// source line 1172
unsafe extern "C" fn drawctxt_queue_syncobj(mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj, mut timestamp: *mut u32) {
    (*(timestamp)) = (0 as u32);
    (*(drawobj)).timestamp = (0 as u32);
    _queue_drawobj(drawctxt, drawobj);
}

// source line 1185
unsafe extern "C" fn adreno_dispatcher_queue_cmds(mut dev_priv: *mut kgsl_device_private, mut context: *mut kgsl_context, mut drawobj: *mut *mut kgsl_drawobj, mut count: u32, mut timestamp: *mut u32) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut dispatch_q: *mut adreno_dispatcher_drawqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatcher_drawqueue);
    let mut job: *mut adreno_dispatch_job = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatch_job);
    let mut ret: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut user_ts: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        device = (*(dev_priv)).device;
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        if (((!((count) != 0))) || (((count) > (((_context_drawqueue_size).wrapping_sub((((1 as i32)) as u32))))))) {
            return ((22 as i32)).wrapping_neg();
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
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                match (((*((*(drawobj).wrapping_offset((i) as isize)))).r#type) as i128) {
                    2 => '__kf_sw_2: {
                        ret = drawctxt_queue_markerobj(adreno_dev, drawctxt, (*(drawobj).wrapping_offset((i) as isize)), timestamp, user_ts);
                        if (ret) != 0 {
                            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                            kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                        }
                        if ((ret) == ((1 as i32))) {
                            break '__lbl_done;
                        } else {
                            if (ret) != 0 {
                                return ret;
                            }
                        }
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        ret = drawctxt_queue_cmdobj(adreno_dev, drawctxt, (*(drawobj).wrapping_offset((i) as isize)), timestamp, user_ts);
                        if (ret) != 0 {
                            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                            kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                            return ret;
                        }
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        drawctxt_queue_syncobj(drawctxt, (*(drawobj).wrapping_offset((i) as isize)), timestamp);
                        break '__kf_sw_2;
                    },
                    8 => '__kf_sw_2: {
                        ret = drawctxt_queue_bindobj(drawctxt, (*(drawobj).wrapping_offset((i) as isize)), timestamp, user_ts);
                        if (ret) != 0 {
                            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                            kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                            return ret;
                        }
                        break '__kf_sw_2;
                    },
                    16 => '__kf_sw_2: {
                        drawctxt_queue_timelineobj(drawctxt, (*(drawobj).wrapping_offset((i) as isize)));
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                        kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
                        return ((22 as i32)).wrapping_neg();
                    },
                }
            }
        }
        dispatch_q = (((&raw mut (*((*({ {
}
((((((((*((*(drawobj).wrapping_offset(((0 as i32)) as isize)))).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) })).rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
        adreno_track_context(adreno_dev, dispatch_q, drawctxt);
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        if (_kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) != 0 {
            trace_dispatch_queue_context(drawctxt);
            llist_add((((&raw mut (*(job)).node)) as *mut llist_node), (((((((&raw mut ((*(adreno_dev)).dispatcher).jobs)) as *mut llist_head)).wrapping_offset((((*(drawctxt)).base).priority) as isize))) as *mut llist_head));
        } else {
            kmem_cache_free(jobs_cache, ((job) as *mut core::ffi::c_void));
            break '__lbl_done;
        }
        if (((*(dispatch_q)).inflight) < (_context_drawobj_burst)) {
            adreno_dispatcher_issuecmds(adreno_dev);
        }
    } // label: done
    if test_and_clear_bit((((16 as i32)) as i64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *mut u64)) {
        return ((71 as i32)).wrapping_neg();
    }
    return (0 as i32);
    0 as i32
}

// source line 1339
unsafe extern "C" fn _skip_ib(mut cmdobj: *mut kgsl_drawobj_cmd, mut base: u64) {
    let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    {
        ib = { {
}
((((((((*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(ib)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; ib = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ib)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(ib)).gpuaddr) == (base)) {
                { let __lp = ((&raw mut (*(ib)).r#priv)) as *mut u64; let __old = *__lp; let __nv = (__old | ((2 as u64))); *__lp = __nv; __nv };
                if (base) != 0 {
                    return;
                }
            }
        }
    }
}

// source line 1352
unsafe extern "C" fn _skip_cmd(mut cmdobj: *mut kgsl_drawobj_cmd, mut replay: *mut *mut kgsl_drawobj_cmd, mut count: i32) {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut drawctxt: *mut adreno_context = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut i: i32 = 0 as i32;
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            if (((*((*((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).base)) as *mut kgsl_drawobj))).context)).id) == ((*((*(drawobj)).context)).id)) {
                (*((*(replay).wrapping_offset((i) as isize)))).fault_policy = (*((*(replay).wrapping_offset(((0 as i32)) as isize)))).fault_policy;
                set_bit((((1 as i32)) as i64), (((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).r#priv)) as *mut u64)) as *mut u64));
                set_bit((((7 as i32)) as i64), (((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).fault_recovery)) as *mut u64)) as *mut u64));
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) == (count))) && (!(drawctxt).is_null())) {
        set_bit((((21 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64));
        (*(drawctxt)).fault_policy = (((*((*(replay).wrapping_offset(((0 as i32)) as isize)))).fault_policy) as u32);
    }
    set_bit((0 as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
    (*(cmdobj)).fault_recovery = (0 as u64);
}

// source line 1395
unsafe extern "C" fn _skip_frame(mut cmdobj: *mut kgsl_drawobj_cmd, mut replay: *mut *mut kgsl_drawobj_cmd, mut count: i32) {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut drawctxt: *mut adreno_context = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut skip: i32 = (1 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut replay_obj: *mut kgsl_drawobj = (((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).base)) as *mut kgsl_drawobj);
            if (((*((*(replay_obj)).context)).id) != ((*((*(drawobj)).context)).id)) {
                continue '__kf_loop_1;
            }
            if (skip) != 0 {
                set_bit((0 as i64), (((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).r#priv)) as *mut u64)) as *mut u64));
                if ((((*(replay_obj)).flags) & ((((256 as i32)) as u64)))) != 0 {
                    skip = (0 as i32);
                }
            } else {
                set_bit((((1 as i32)) as i64), (((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).r#priv)) as *mut u64)) as *mut u64));
                return;
            }
        }
    }
    if (((skip) != 0) && (!(drawctxt).is_null())) {
        set_bit((((19 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64));
    }
    if (((!((skip) != 0))) && (!(drawctxt).is_null())) {
        set_bit((((20 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64));
    }
}

// source line 1449
unsafe extern "C" fn remove_invalidated_cmdobjs(mut device: *mut kgsl_device, mut replay: *mut *mut kgsl_drawobj_cmd, mut count: i32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut cmdobj: *mut kgsl_drawobj_cmd = (*(replay).wrapping_offset((i) as isize));
            let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
            if ((cmdobj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd))) {
                continue '__kf_loop_1;
            }
            if kgsl_context_is_bad((*(drawobj)).context) {
                (*(replay).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
                mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
                kgsl_cancel_events_timestamp(device, (((&raw mut (*((*(drawobj)).context)).events)) as *mut kgsl_event_group), (*(drawobj)).timestamp);
                mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                kgsl_drawobj_destroy(drawobj);
            }
        }
    }
}

// source line 1477
unsafe extern "C" fn adreno_fault_header(mut device: *mut kgsl_device, mut rb: *mut adreno_ringbuffer, mut cmdobj: *mut kgsl_drawobj_cmd, mut fault: i32) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut drawctxt: *mut adreno_context = (if !(drawobj).is_null() { { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context) });
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut status: u32 = 0 as u32;
    let mut rptr: u32 = 0 as u32;
    let mut wptr: u32 = 0 as u32;
    let mut ib1sz: u32 = 0 as u32;
    let mut ib2sz: u32 = 0 as u32;
    let mut ib1base: u64 = 0 as u64;
    let mut ib2base: u64 = 0 as u64;
    let mut gx_on: bool = adreno_gx_is_on(adreno_dev);
    let mut id: i32 = (if ((rb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer))) { (*(rb)).id } else { ((1 as i32)).wrapping_neg() });
    let mut r#type: *const u8 = (((if (((((fault) as u64)) & ((32 as u64)))) != 0 { ((b"gmu\0".as_ptr()) as *mut u8) } else { ((b"gpu\0".as_ptr()) as *mut u8) })) as *const u8);
    if (!(gx_on)) {
        if ((drawobj) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: %s fault ctx %u ctx_type %s ts %u and GX is OFF\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), r#type, (*((*(drawobj)).context)).id, kgsl_context_type((((*(drawctxt)).r#type) as i32)), (*(drawobj)).timestamp);
 };
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: cmdline: %s\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*(((*(drawctxt)).base).proc_priv)).cmdline);
 };
        } else {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"RB[%d] : %s fault and GX is OFF\n\0".as_ptr()) as *const u8), id, r#type);
 };
        }
        return;
    }
    if ((*(gpudev)).fault_header).is_some() {
        (((*(gpudev)).fault_header).unwrap_unchecked())(adreno_dev, drawobj);
        return;
    }
    adreno_readreg(adreno_dev, (((14 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    adreno_readreg(adreno_dev, (((4 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
    adreno_readreg(adreno_dev, (((5 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
    adreno_readreg64(adreno_dev, (((8 as i32)) as u32), (((9 as i32)) as u32), (((&raw mut (ib1base))) as *mut u64));
    adreno_readreg(adreno_dev, (((10 as i32)) as u32), (((&raw mut (ib1sz))) as *mut u32));
    adreno_readreg64(adreno_dev, (((11 as i32)) as u32), (((12 as i32)) as u32), (((&raw mut (ib2base))) as *mut u64));
    adreno_readreg(adreno_dev, (((13 as i32)) as u32), (((&raw mut (ib2sz))) as *mut u32));
    if ((drawobj) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj))) {
        { let __lp = ((&raw mut ((*(drawctxt)).base).total_fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(drawctxt)).base).last_faulted_cmd_ts = (*(drawobj)).timestamp;
        trace_adreno_gpu_fault((*((*(drawobj)).context)).id, (*(drawobj)).timestamp, status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz, (*((*(drawctxt)).rb)).id);
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: %s fault ctx %u ctx_type %s ts %u status %8.8X rb %4.4x/%4.4x ib1 %16.16llX/%4.4x ib2 %16.16llX/%4.4x\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), r#type, (*((*(drawobj)).context)).id, kgsl_context_type((((*(drawctxt)).r#type) as i32)), (*(drawobj)).timestamp, status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz);
 };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: cmdline: %s\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*(((*(drawctxt)).base).proc_priv)).cmdline);
 };
        if ((rb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: %s fault rb %d rb sw r/w %4.4x/%4.4x\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), r#type, (*(rb)).id, rptr, (*(rb)).wptr);
 };
        }
    } else {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"RB[%d] : %s fault status %8.8X rb %4.4x/%4.4x ib1 %16.16llX/%4.4x ib2 %16.16llX/%4.4x\n\0".as_ptr()) as *const u8), id, r#type, status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz);
 };
        if ((rb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"RB[%d] : %s fault rb sw r/w %4.4x/%4.4x\n\0".as_ptr()) as *const u8), (*(rb)).id, r#type, rptr, (*(rb)).wptr);
 };
        }
    }
}

// source line 1556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_fault_skipcmd_detached(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut drawobj: *mut kgsl_drawobj) {
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((kgsl_context_detached((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) as i32)) != 0)) {
        { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"%s[%d]: gpu detached context %d\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*((*(drawobj)).context)).id);
 };
        clear_bit((((21 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64));
    }
}

// source line 1579
unsafe extern "C" fn process_cmdobj_fault(mut device: *mut kgsl_device, mut replay: *mut *mut kgsl_drawobj_cmd, mut count: i32, mut base: u32, mut fault: i32) {
    let mut cmdobj: *mut kgsl_drawobj_cmd = (*(replay).wrapping_offset(((0 as i32)) as isize));
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut i: i32 = 0 as i32;
    let mut state: *mut u8 = ((b"failed\0".as_ptr()) as *mut u8);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((ktime_ms_delta(ktime_get(), (*((*(drawobj)).context)).fault_time)) > (((_fault_throttle_time) as i64))) {
            (*((*(drawobj)).context)).fault_time = ktime_get();
            (*((*(drawobj)).context)).fault_count = (((1 as i32)) as u32);
        } else {
            { let __lp = ((&raw mut (*((*(drawobj)).context)).fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*((*(drawobj)).context)).fault_count) > (_fault_throttle_burst)) {
                set_bit((((4 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64));
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: gpu fault threshold exceeded %d faults in %d msecs\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), _fault_throttle_burst, _fault_throttle_time);
 };
            }
        }
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        state = ((b"skipped\0".as_ptr()) as *mut u8);
        bitmap_zero((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64), (((64 as i32)) as u32));
    }
    if kgsl_context_detached((*(drawobj)).context) {
        state = ((b"detached\0".as_ptr()) as *mut u8);
        bitmap_zero((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64), (((64 as i32)) as u32));
    }
    set_bit((((31 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64));
    if (((((fault) as u64)) & ((2 as u64)))) != 0 {
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64));
    }
    if (((((((fault) as u64)) & ((4 as u64)))) != 0) || ((((((fault) as u64)) & ((64 as u64)))) != 0)) {
        bitmap_zero((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64), (((64 as i32)) as u32));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64));
        clear_bit((((3 as i32)) as i64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *mut u64));
    }
    if test_and_clear_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64)) {
        trace_adreno_cmdbatch_recovery(cmdobj, (((2 as u64)) as u32));
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_recovery)) as *mut u64)) as *mut u64));
        return;
    }
    if test_and_clear_bit((((2 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64)) {
        trace_adreno_cmdbatch_recovery(cmdobj, (((4 as u64)) as u32));
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_recovery)) as *mut u64)) as *mut u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                if (((((*(replay).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd)))) && ((((*((*((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).base)) as *mut kgsl_drawobj))).context)).id) == ((*((*(drawobj)).context)).id)))) {
                    _skip_ib((*(replay).wrapping_offset((i) as isize)), ((base) as u64));
                }
            }
        }
        return;
    }
    if test_and_clear_bit((((7 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64)) {
        trace_adreno_cmdbatch_recovery(cmdobj, (((128 as u64)) as u32));
        _skip_cmd(cmdobj, replay, count);
        return;
    }
    if test_and_clear_bit((((3 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *mut u64)) {
        trace_adreno_cmdbatch_recovery(cmdobj, (((8 as u64)) as u32));
        set_bit((((3 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_recovery)) as *mut u64)) as *mut u64));
        _skip_frame(cmdobj, replay, count);
        return;
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: gpu %s ctx %d ts %u\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), state, (*((*(drawobj)).context)).id, (*(drawobj)).timestamp);
 };
    adreno_drawctxt_set_guilty(device, (*(drawobj)).context);
}

// source line 1751
unsafe extern "C" fn recover_dispatch_q(mut device: *mut kgsl_device, mut dispatch_q: *mut adreno_dispatcher_drawqueue, mut fault: i32, mut base: u32) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut replay: *mut *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_drawobj_cmd);
    let mut ptr: u32 = 0 as u32;
    let mut first: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ptr__1: u32 = 0 as u32;
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut ret: i32 = 0 as i32;
    '__lbl_replay: {
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        first = (0 as i32);
        count = (0 as i32);
        replay = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(dispatch_q)).inflight) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(dispatch_q)).inflight) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut kgsl_drawobj_cmd);
        if ((replay) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_drawobj_cmd))) {
            ptr__1 = (*(dispatch_q)).head;
            '__kf_loop_1: while ((ptr__1) != ((*(dispatch_q)).tail)) {
                cmdobj = (*((((&raw mut (*(dispatch_q)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset((ptr__1) as isize));
                drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
                adreno_drawctxt_set_guilty(device, (*(drawobj)).context);
                kgsl_drawobj_destroy(drawobj);
                ptr__1 = { let __a: u32 = ((ptr__1).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            }
            count = (0 as i32);
            break '__lbl_replay;
        }
        ptr = (*(dispatch_q)).head;
        '__kf_loop_2: while ((ptr) != ((*(dispatch_q)).tail)) {
            (*(replay).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (*((((&raw mut (*(dispatch_q)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset((ptr) as isize));
            ptr = { let __a: u32 = ((ptr).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
        if (((fault) != 0) && ((count) != 0)) {
            process_cmdobj_fault(device, replay, count, base, fault);
        }
    } // label: replay
    (*(dispatch_q)).inflight = (0 as u32);
    (*(dispatch_q)).head = { let __lp = ((&raw mut (*(dispatch_q)).tail)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
    remove_invalidated_cmdobjs(device, replay, count);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_3; }
            if (((*(replay).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd))) {
                continue '__kf_loop_3;
            }
            if ((first) == ((0 as i32))) {
                set_bit((((1 as i32)) as i64), (((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).r#priv)) as *mut u64)) as *mut u64));
                first = (1 as i32);
            }
            set_bit((((2 as i32)) as i64), (((((&raw mut (*((*(replay).wrapping_offset((i) as isize)))).r#priv)) as *mut u64)) as *mut u64));
            ret = sendcmd(adreno_dev, (*(replay).wrapping_offset((i) as isize)));
            if (ret) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: gpu reset failed ctx %u ts %u\n\0".as_ptr()) as *const u8), (if ((!(((*((*(replay).wrapping_offset((i) as isize)))).base).context).is_null()) && (!((*(((*((*(replay).wrapping_offset((i) as isize)))).base).context)).proc_priv).is_null())) { (((&raw mut (*((*(((*((*(replay).wrapping_offset((i) as isize)))).base).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*(((*((*(replay).wrapping_offset((i) as isize)))).base).context)).proc_priv)).pid), (*(((*((*(replay).wrapping_offset((i) as isize)))).base).context)).id, ((*((*(replay).wrapping_offset((i) as isize)))).base).timestamp);
 };
                adreno_drawctxt_set_guilty(device, ((*((*(replay).wrapping_offset((i) as isize)))).base).context);
                remove_invalidated_cmdobjs(device, ((((replay).wrapping_offset((i) as isize))) as *mut *mut kgsl_drawobj_cmd), ((count).wrapping_sub(i)));
            }
        }
    }
    clear_bit((((6 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    kfree(((replay) as *const core::ffi::c_void));
}

// source line 1859
unsafe extern "C" fn do_header_and_snapshot(mut device: *mut kgsl_device, mut fault: i32, mut rb: *mut adreno_ringbuffer, mut cmdobj: *mut kgsl_drawobj_cmd) {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    if ((cmdobj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd))) {
        adreno_fault_header(device, rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd), fault);
        if (((((fault) as u64)) & ((32 as u64)))) != 0 {
            gmu_core_fault_snapshot(device, (0 as u32));
        } else {
            kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
        }
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(cmdobj)).fault_policy)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    adreno_fault_header(device, rb, cmdobj, fault);
    if (!(((((*((*(drawobj)).context)).flags) & ((((262144 as i32)) as u32)))) != 0)) {
        kgsl_device_snapshot(device, (*(drawobj)).context, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (((((fault) as u64)) & ((32 as u64)))) != 0);
    }
}

// source line 1888
unsafe extern "C" fn dispatcher_do_fault(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut dispatch_q: *mut adreno_dispatcher_drawqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatcher_drawqueue);
    let mut dispatch_q_temp: *mut adreno_dispatcher_drawqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_dispatcher_drawqueue);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut hung_rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut reg: u32 = 0 as u32;
    let mut base: u64 = (0 as u64);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fault: i32 = 0 as i32;
    let mut halt: i32 = 0 as i32;
    let mut gx_on: bool = false;
    fault = ((adreno_gpu_fault(adreno_dev)) as i32);
    if ((fault) == ((0 as i32))) {
        return (0 as i32);
    }
    if (!((mutex_trylock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex))) != 0)) {
        return (1 as i32);
    }
    if (!((wait_for_completion_timeout((((&raw mut (*(adreno_dev)).suspend_recovery_gate)) as *mut completion), msecs_to_jiffies((((5000 as i32)) as u32)))) != 0)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"suspend recovery gate timeout\n\0".as_ptr()) as *const u8));
 };
        adreno_scheduler_queue(adreno_dev);
        mutex_unlock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex));
        return (1 as i32);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (!(kgsl_state_is_awake(device))) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        mutex_unlock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex));
        return (0 as i32);
    }
    if gmu_core_isenabled(device) {
        adreno_write_gmureg(adreno_dev, (((18 as i32)) as u32), (4294967295 as u32));
        adreno_write_gmureg(adreno_dev, (((19 as i32)) as u32), (4294967295 as u32));
    }
    gx_on = adreno_gx_is_on(adreno_dev);
    if (((!((((((fault) as u64)) & ((8 as u64)))) != 0))) && ((((gx_on) as i32)) != 0)) {
        if adreno_smmu_is_stalled(adreno_dev) {
            mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
            mutex_unlock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex));
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"SMMU is stalled without a pagefault\n\0".as_ptr()) as *const u8));
 };
            return ((16 as i32)).wrapping_neg();
        }
    }
    timer_delete_sync((((&raw mut (*(dispatcher)).timer)) as *mut timer_list));
    if adreno_is_preemption_enabled(adreno_dev) {
        timer_delete_sync((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    }
    if gx_on {
        adreno_readreg64(adreno_dev, (0 as u32), (((1 as i32)) as u32), (((&raw mut (base))) as *mut u64));
    }
    if (((!((((((fault) as u64)) & ((2 as u64)))) != 0))) && ((((gx_on) as i32)) != 0)) {
        adreno_readreg(adreno_dev, (((6 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        if (((adreno_is_a5xx(adreno_dev)) != 0) || ((adreno_is_a6xx(adreno_dev)) != 0)) {
            { let __old = reg; let __nv = (__old | ((((3 as i32)) as u32))); reg = __nv; __nv };
        } else {
            reg = (0 as u32);
        }
        adreno_writereg(adreno_dev, (((6 as i32)) as u32), reg);
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            adreno_dispatch_retire_drawqueue(adreno_dev, (((&raw mut (*(rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue));
            if ((base) == ((*((*(rb)).buffer_desc)).gpuaddr)) {
                dispatch_q = (((&raw mut (*(rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
                hung_rb = rb;
                if (((*(adreno_dev)).cur_rb) != (hung_rb)) {
                    (*(adreno_dev)).prev_rb = (*(adreno_dev)).cur_rb;
                    (*(adreno_dev)).cur_rb = hung_rb;
                }
            }
        }
    }
    if ((!(dispatch_q).is_null()) && ((!(adreno_drawqueue_is_empty(dispatch_q))))) {
        cmdobj = (*((((&raw mut (*(dispatch_q)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset(((*(dispatch_q)).head) as isize));
        trace_adreno_cmdbatch_fault(cmdobj, ((fault) as u32));
    }
    if gx_on {
        adreno_readreg64(adreno_dev, (((8 as i32)) as u32), (((9 as i32)) as u32), (((&raw mut (base))) as *mut u64));
    }
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((((*(adreno_dev)).cooperative_reset) as i32)) != 0)) {
        gmu_core_dev_cooperative_reset(device);
    }
    if (!((((((fault) as u64)) & ((128 as u64)))) != 0)) {
        do_header_and_snapshot(device, fault, hung_rb, cmdobj);
    }
    adreno_gpufault_stats(adreno_dev, (if !(cmdobj).is_null() { (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj) }), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj), fault);
    if ((((*(gpudev)).gpu_keepalive).is_some()) && ((((((fault) as u64)) & ((2 as u64)))) != 0)) {
        (((*(gpudev)).gpu_keepalive).unwrap_unchecked())(adreno_dev, ((0 as i32)) != 0);
    }
    if (((((fault) as u64)) & ((8 as u64)))) != 0 {
        kgsl_mmu_pagefault_resume((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((1 as i32)) != 0);
    }
    (*(dispatcher)).inflight = (0 as u32);
    ((*(device)).pwrctrl).rt_bus_hint_active = ((0 as i32)) != 0;
    halt = adreno_gpu_halt(adreno_dev);
    adreno_clear_gpu_halt(adreno_dev);
    if ((hung_rb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer))) {
        kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*(hung_rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64))), (*(hung_rb)).timestamp);
        kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((((*(hung_rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (*(hung_rb)).timestamp);
        kgsl_process_event_group(device, (((&raw mut (*(hung_rb)).events)) as *mut kgsl_event_group));
    }
    ret = adreno_reset(device, fault);
    {
        if core::hint::unlikely((ret) != 0) {
            __kabi_asm_msm_kgsl_adreno_dispatch_107();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    adreno_clear_gpu_fault(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    mutex_unlock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex));
    if !(dispatch_q).is_null() {
        recover_dispatch_q(device, dispatch_q, fault, ((base) as u32));
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_2; }
            dispatch_q_temp = (((&raw mut (*(rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
            if ((dispatch_q_temp) != (dispatch_q)) {
                recover_dispatch_q(device, dispatch_q_temp, (0 as i32), ((base) as u32));
            }
        }
    }
    atomic_add(halt, (((&raw mut (*(adreno_dev)).halt)) as *mut atomic_t));
    return (1 as i32);
}

// source line 2099
unsafe extern "C" fn _ft_type(mut nr: u32) -> *const u8 {
    if ((nr) == ((0 as u32))) {
        return ((b"off\0".as_ptr()) as *const u8);
    } else {
        if ((nr) == ((((1 as i32)) as u32))) {
            return ((b"replay\0".as_ptr()) as *const u8);
        } else {
            if ((nr) == ((((2 as i32)) as u32))) {
                return ((b"skipib\0".as_ptr()) as *const u8);
            } else {
                if ((nr) == ((((3 as i32)) as u32))) {
                    return ((b"skipfame\0".as_ptr()) as *const u8);
                } else {
                    if ((nr) == ((((4 as i32)) as u32))) {
                        return ((b"disable\0".as_ptr()) as *const u8);
                    } else {
                        if ((nr) == ((((5 as i32)) as u32))) {
                            return ((b"temp\0".as_ptr()) as *const u8);
                        } else {
                            if ((nr) == ((((6 as i32)) as u32))) {
                                return ((b"throttle\0".as_ptr()) as *const u8);
                            } else {
                                if ((nr) == ((((7 as i32)) as u32))) {
                                    return ((b"skipcmd\0".as_ptr()) as *const u8);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return ((b"\0".as_ptr()) as *const u8);
}

// source line 2121
unsafe extern "C" fn _print_recovery(mut device: *mut kgsl_device, mut cmdobj: *mut kgsl_drawobj_cmd) {
    let mut nr: i32 = ((find_first_bit((((((&raw mut (*(cmdobj)).fault_recovery)) as *mut u64)) as *const u64), (((64 as i32)) as u64))) as i32);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: gpu %s ctx %u ts %u policy %lX\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), _ft_type(((nr) as u32)), (*((*(drawobj)).context)).id, (*(drawobj)).timestamp, (*(cmdobj)).fault_recovery);
 };
}

// source line 2133
unsafe extern "C" fn cmdobj_profile_ticks(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut start: *mut u64, mut retire: *mut u64, mut active: *mut u64) {
    let mut ptr: *mut core::ffi::c_void = (*((*(adreno_dev)).profile_buffer)).hostptr;
    let mut entry: *mut adreno_drawobj_profile_entry = (((((ptr) as *mut u8).wrapping_offset(((((((*(cmdobj)).profile_index) as u64)).wrapping_mul((32u64)))) as isize) as *mut core::ffi::c_void)) as *mut adreno_drawobj_profile_entry);
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    (*(start)) = (*(entry)).started;
    (*(retire)) = (*(entry)).retired;
    if (((*((*(adreno_dev)).gpucore)).gpurev) < ((((600 as i32)) as u32))) {
        (*(active)) = (((*(entry)).retired).wrapping_sub((*(entry)).started));
    } else {
        (*(active)) = (((*(entry)).ctx_end).wrapping_sub((*(entry)).ctx_start));
    }
}

// source line 2153
unsafe extern "C" fn retire_cmdobj(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd) {
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut drawctxt: *mut adreno_context = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut rb: *mut adreno_ringbuffer = (*(drawctxt)).rb;
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    let mut start: u64 = (0 as u64);
    let mut end: u64 = (0 as u64);
    let mut active: u64 = (0 as u64);
    let mut info: retire_info = { let mut __init: retire_info = core::mem::zeroed();
__init.inflight = (0 as i32);
__init };
    if (((*(cmdobj)).fault_recovery) != ((0 as u64))) {
        set_bit((((16 as i32)) as i64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *mut u64));
        _print_recovery((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), cmdobj);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cmdobj_profile_ticks(adreno_dev, cmdobj, (((&raw mut (start))) as *mut u64), (((&raw mut (end))) as *mut u64), (((&raw mut (active))) as *mut u64));
    }
    (info).inflight = (((*(dispatcher)).inflight) as i32);
    (info).rb_id = (*(rb)).id;
    (info).wptr = (*(rb)).wptr;
    (info).timestamp = (*(drawobj)).timestamp;
    (info).sop = start;
    (info).eop = end;
    (info).active = active;
    if (!(((((*(context)).flags) & ((((131072 as i32)) as u32)))) != 0)) {
        kgsl_work_period_update((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (*((*(context)).proc_priv)).period, active);
    }
    msm_perf_events_update((0 as u32), (((3 as i32)) as u32), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(drawobj)).timestamp, (!((!(((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0)))));
    if ((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0 {
        atomic64_inc((((&raw mut (*((*(context)).proc_priv)).frame_count)) as *mut atomic64_t));
        atomic_inc((((&raw mut (*((*((*(context)).proc_priv)).period)).frames)) as *mut atomic_t));
    }
    (info).rptr = adreno_get_rptr(rb);
    trace_adreno_cmdbatch_retired((*(drawobj)).context, (((&raw mut (info))) as *mut retire_info), (((*(drawobj)).flags) as u32), ((((*(rb)).dispatch_q).inflight) as i32), (*(cmdobj)).fault_recovery);
    log_kgsl_cmdbatch_retired_event((*(context)).id, (*(drawobj)).timestamp, (*(context)).priority, (*(drawobj)).flags, start, end);
    (*((((&raw mut (*(drawctxt)).submit_retire_ticks)) as *mut u64)).wrapping_offset(((*(drawctxt)).ticks_index) as isize)) = ((end).wrapping_sub((*(cmdobj)).submit_ticks));
    (*(drawctxt)).ticks_index = { let __a: i32 = (((*(drawctxt)).ticks_index).wrapping_add((1 as i32))); let __b: i32 = (7 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    trace_adreno_cmdbatch_done((*((*(drawobj)).context)).id, (*((*(drawobj)).context)).priority, (*(drawobj)).timestamp);
    kgsl_drawobj_destroy(drawobj);
}

// source line 2214
unsafe extern "C" fn adreno_dispatch_retire_drawqueue(mut adreno_dev: *mut adreno_device, mut drawqueue: *mut adreno_dispatcher_drawqueue) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut count: i32 = (0 as i32);
    '__kf_loop_1: while (!(adreno_drawqueue_is_empty(drawqueue))) {
        let mut cmdobj: *mut kgsl_drawobj_cmd = (*((((&raw mut (*(drawqueue)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset(((*(drawqueue)).head) as isize));
        let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
        if (!(kgsl_check_timestamp(device, (*(drawobj)).context, (*(drawobj)).timestamp))) {
            break '__kf_loop_1;
        }
        retire_cmdobj(adreno_dev, cmdobj);
        { let __lp = ((&raw mut (*(dispatcher)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (*(drawqueue)).inflight)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        (*((((&raw mut (*(drawqueue)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset(((*(drawqueue)).head) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        (*(drawqueue)).head = { let __a: u32 = (((*(drawqueue)).head).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    return count;
}

// source line 2246
unsafe extern "C" fn _adreno_dispatch_check_timeout(mut adreno_dev: *mut adreno_device, mut drawqueue: *mut adreno_dispatcher_drawqueue) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*((*((((&raw mut (*(drawqueue)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset(((*(drawqueue)).head) as isize)))).base)) as *mut kgsl_drawobj);
    if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((*(drawqueue)).expires))) as i64)) < ((0 as i64))))) {
        return;
    }
    if (!(adreno_long_ib_detect(adreno_dev))) {
        return;
    }
    if ((((*((*(drawobj)).context)).flags) & ((((512 as i32)) as u32)))) != 0 {
        return;
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: gpu timeout ctx %u ts %u\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*((*(drawobj)).context)).id, (*(drawobj)).timestamp);
 };
    adreno_set_gpu_fault(adreno_dev, (((4 as u64)) as i32));
    (*(drawqueue)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_drawobj_timeout)));
}

// source line 2277
unsafe extern "C" fn adreno_dispatch_process_drawqueue(mut adreno_dev: *mut adreno_device, mut drawqueue: *mut adreno_dispatcher_drawqueue) -> i32 {
    let mut count: i32 = adreno_dispatch_retire_drawqueue(adreno_dev, drawqueue);
    if adreno_drawqueue_is_empty(drawqueue) {
        return count;
    }
    if (!(drawqueue_is_current(drawqueue))) {
        return count;
    }
    if (count) != 0 {
        (*(drawqueue)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_drawobj_timeout)));
        return count;
    }
    _adreno_dispatch_check_timeout(adreno_dev, drawqueue);
    return (0 as i32);
}

// source line 2311
unsafe extern "C" fn _dispatcher_power_down(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if test_and_clear_bit((((1 as i32)) as i64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *mut u64)) {
        complete_all((((&raw mut (*(dispatcher)).idle_gate)) as *mut completion));
    }
    process_rt_bus_hint(device, ((0 as i32)) != 0);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        adreno_active_count_put(adreno_dev);
        clear_bit((0 as i64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *mut u64));
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 2331
unsafe extern "C" fn adreno_dispatcher_work(mut work: *mut kthread_work) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((14472 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut count: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    mutex_lock((((&raw mut (*(dispatcher)).mutex)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(adreno_dev)).num_ringbuffers) as u32)))) { break '__kf_loop_1; }
            let mut drawqueue: *mut adreno_dispatcher_drawqueue = (((&raw mut (*((((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset((i) as isize))) as *mut adreno_ringbuffer))).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
            { let __old = count; let __nv = __old.wrapping_add(adreno_dispatch_process_drawqueue(adreno_dev, drawqueue)); count = __nv; __nv };
            if (((*(dispatcher)).inflight) == ((0 as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    kgsl_process_event_groups(device);
    if ((dispatcher_do_fault(adreno_dev)) == ((0 as i32))) {
        if ((*(gpudev)).preemption_schedule).is_some() {
            (((*(gpudev)).preemption_schedule).unwrap_unchecked())(adreno_dev);
        }
        _adreno_dispatcher_issuecmds(adreno_dev);
    }
    if (((*(dispatcher)).inflight) > ((0 as u32))) {
        _dispatcher_update_timers(adreno_dev);
    } else {
        _dispatcher_power_down(adreno_dev);
    }
    mutex_unlock((((&raw mut (*(dispatcher)).mutex)) as *mut mutex));
}

// source line 2390
unsafe extern "C" fn adreno_dispatcher_queue_context(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    dispatcher_queue_context(adreno_dev, drawctxt);
    adreno_scheduler_queue(adreno_dev);
}

// source line 2401
unsafe extern "C" fn adreno_dispatcher_timer(mut t: *mut timer_list) {
    let mut dispatcher: *mut adreno_dispatcher = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_dispatcher) };
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((dispatcher) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((12184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    adreno_scheduler_queue(adreno_dev);
}

// source line 2415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_dispatcher_start(mut device: *mut kgsl_device) {
    complete_all((((&raw mut (*(device)).halt_gate)) as *mut completion));
    adreno_scheduler_queue({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
}

// source line 2429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_dispatcher_stop(mut adreno_dev: *mut adreno_device) {
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    timer_delete_sync((((&raw mut (*(dispatcher)).timer)) as *mut timer_list));
}

// source line 2437
unsafe extern "C" fn dispatch_get_rb(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> *mut adreno_ringbuffer {
    let mut level: i32 = 0 as i32;
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer);
    }
    level = { let mut __UNIQUE_ID_x__834: i32 = (({ let __a: u32 = ((*(drawctxt)).base).priority; let __b: u32 = (((*(adreno_dev)).num_ringbuffers) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut __UNIQUE_ID_y__835: i32 = (((*(adreno_dev)).num_ringbuffers).wrapping_sub((1 as i32)));
(if ((__UNIQUE_ID_x__834) < (__UNIQUE_ID_y__835)) { __UNIQUE_ID_x__834 } else { __UNIQUE_ID_y__835 }) };
    return (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset((level) as isize))) as *mut adreno_ringbuffer);
}

// source line 2456
unsafe extern "C" fn adreno_dispatcher_setup_context(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    (*(drawctxt)).rb = dispatch_get_rb(adreno_dev, drawctxt);
}

// source line 2462
unsafe extern "C" fn change_preemption(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut id: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            ret = adreno_ringbuffer_waittimestamp(rb, (*(rb)).timestamp, (((2000 as i32)) as u32));
            if (ret) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Cannot disable preemption because couldn't idle ringbuffer[%d] ret: %d\n\0".as_ptr()) as *const u8), (*(rb)).id, ret);
 };
                return;
            }
        }
    }
    change_bit((((9 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    (*(adreno_dev)).cur_rb = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer);
    (*(adreno_dev)).next_rb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    (*(adreno_dev)).prev_rb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    _raw_write_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        id = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_2; }
            drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
            (*(drawctxt)).rb = dispatch_get_rb(adreno_dev, drawctxt);
            adreno_rb_readtimestamp(adreno_dev, (((*(drawctxt)).rb) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (*(drawctxt)).internal_timestamp)) as *mut u32));
        }
    }
    _raw_write_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
}

// source line 2503
unsafe extern "C" fn _preemption_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(adreno_preemption_feature_set(adreno_dev)))) || ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle(adreno_dev, Some(change_preemption), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2512
unsafe extern "C" fn _preemption_show(mut adreno_dev: *mut adreno_device) -> bool {
    return adreno_is_preemption_enabled(adreno_dev);
}

// source line 2517
unsafe extern "C" fn _preempt_count_show(mut adreno_dev: *mut adreno_device) -> u32 {
    return ((*(adreno_dev)).preempt).count;
}

// source line 2522
unsafe extern "C" fn _ft_long_ib_detect_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    (*(adreno_dev)).long_ib_detect = ((if (((val) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return (0 as i32);
}

// source line 2528
unsafe extern "C" fn _ft_long_ib_detect_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).long_ib_detect;
}

// source line 2544
unsafe extern "C" fn adreno_dispatcher_close(mut adreno_dev: *mut adreno_device) {
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut i: i32 = 0 as i32;
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    mutex_lock((((&raw mut (*(dispatcher)).mutex)) as *mut mutex));
    timer_delete_sync((((&raw mut (*(dispatcher)).timer)) as *mut timer_list));
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            let mut dispatch_q: *mut adreno_dispatcher_drawqueue = (((&raw mut (*(rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue);
            '__kf_loop_2: while (!(adreno_drawqueue_is_empty(dispatch_q))) {
                kgsl_drawobj_destroy((((&raw mut (*((*((((&raw mut (*(dispatch_q)).cmd_q)) as *mut *mut kgsl_drawobj_cmd)).wrapping_offset(((*(dispatch_q)).head) as isize)))).base)) as *mut kgsl_drawobj));
                (*(dispatch_q)).head = { let __a: u32 = (((*(dispatch_q)).head).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            }
        }
    }
    mutex_unlock((((&raw mut (*(dispatcher)).mutex)) as *mut mutex));
    kthread_destroy_worker((*(adreno_dev)).scheduler_worker);
    adreno_set_dispatch_ops(adreno_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_dispatch_ops));
    kobject_put((((&raw mut (*(dispatcher)).kobj)) as *mut kobject));
    kmem_cache_destroy(jobs_cache);
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *mut u64));
}

// source line 2601
unsafe extern "C" fn _store_uint(mut dispatcher: *mut adreno_dispatcher, mut attr: *mut dispatcher_attribute, mut buf: *const u8, mut size: u64) -> i64 {
    let mut val: u32 = (0 as u32);
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (((!((val) != 0))) || (((((*(attr)).max) != 0) && (((val) > ((*(attr)).max)))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((*(attr)).value)) = val;
    return ((size) as i64);
}

// source line 2619
unsafe extern "C" fn _show_uint(mut dispatcher: *mut adreno_dispatcher, mut attr: *mut dispatcher_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%u\n\0".as_ptr()) as *const u8), (*((*(attr)).value)))) as i64);
}

// source line 2667
unsafe extern "C" fn dispatcher_sysfs_show(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *mut u8) -> i64 {
    let mut dispatcher: *mut adreno_dispatcher = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((376 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_dispatcher) };
    let mut pattr: *mut dispatcher_attribute = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dispatcher_attribute) };
    let mut ret: i64 = ((((5 as i32)).wrapping_neg()) as i64);
    if ((*(pattr)).show).is_some() {
        ret = (((*(pattr)).show).unwrap_unchecked())(dispatcher, pattr, buf);
    }
    return ret;
}

// source line 2680
unsafe extern "C" fn dispatcher_sysfs_store(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut dispatcher: *mut adreno_dispatcher = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((376 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_dispatcher) };
    let mut pattr: *mut dispatcher_attribute = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dispatcher_attribute) };
    let mut ret: i64 = ((((5 as i32)).wrapping_neg()) as i64);
    if ((*(pattr)).store).is_some() {
        ret = (((*(pattr)).store).unwrap_unchecked())(dispatcher, pattr, buf, count);
    }
    return ret;
}

// source line 2717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_dispatcher_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    ret = kobject_init_and_add((((&raw mut (*(dispatcher)).kobj)) as *mut kobject), (((((&raw mut (ktype_dispatcher))) as *mut kobj_type)) as *const kobj_type), (((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), ((b"dispatch\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    (*(adreno_dev)).scheduler_worker = kthread_create_worker_on_node((0 as u32), ((1 as i32)).wrapping_neg(), ((b"kgsl_dispatcher\0".as_ptr()) as *mut u8));
    if __kforge_is_err((((*(adreno_dev)).scheduler_worker) as *const core::ffi::c_void)) {
        kobject_put((((&raw mut (*(dispatcher)).kobj)) as *mut kobject));
        return ((__kforge_ptr_err((((*(adreno_dev)).scheduler_worker) as *const core::ffi::c_void))) as i32);
    }
    { let mut __ret_warn_on: i32 = (((!((!((sysfs_create_files((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (((((&raw mut (_dispatch_attr_list))) as *mut *const attribute)) as *const *const attribute))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_dispatch_108();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(dispatcher)).mutex)) as *mut mutex), ((b"&dispatcher->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    timer_init_key((((&raw mut (*(dispatcher)).timer)) as *mut timer_list), Some(adreno_dispatcher_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    {
        memset((((((&raw mut (*(adreno_dev)).scheduler_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(adreno_dev)).scheduler_work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(adreno_dev)).scheduler_work)) as *mut kthread_work))).func = Some(adreno_dispatcher_work);
    }
    init_completion((((&raw mut (*(dispatcher)).idle_gate)) as *mut completion));
    complete_all((((&raw mut (*(dispatcher)).idle_gate)) as *mut completion));
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    jobs_cache = __kmem_cache_create_args(((b"adreno_dispatch_job\0".as_ptr()) as *const u8), (((16u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            init_llist_head((((((((&raw mut (*(dispatcher)).jobs)) as *mut llist_head)).wrapping_offset((i) as isize))) as *mut llist_head));
            init_llist_head((((((((&raw mut (*(dispatcher)).requeue)) as *mut llist_head)).wrapping_offset((i) as isize))) as *mut llist_head));
        }
    }
    adreno_set_dispatch_ops(adreno_dev, (((&raw const (swsched_ops))) as *const adreno_dispatch_ops));
    sched_set_fifo((*((*(adreno_dev)).scheduler_worker)).task);
    set_bit((((2 as i32)) as i64), (((((&raw mut (*(dispatcher)).r#priv)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 2773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_dispatcher_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut dispatcher: *mut adreno_dispatcher = (((&raw mut (*(adreno_dev)).dispatcher)) as *mut adreno_dispatcher);
    let mut ret: i32 = 0 as i32;
    if (((*(device)).state) != ((((2 as i32)) as u32))) {
        return (0 as i32);
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(mutex_is_locked((((&raw mut (*(dispatcher)).mutex)) as *mut mutex))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_dispatch_109();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((35 as i32)).wrapping_neg();
    }
    adreno_get_gpu_halt(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kthread_flush_worker((*(adreno_dev)).scheduler_worker);
    if ((adreno_gpu_fault(adreno_dev)) != ((0 as u32))) {
        ret = ((35 as i32)).wrapping_neg();
    } else {
        ret = ((wait_for_completion_timeout((((&raw mut (*(dispatcher)).idle_gate)) as *mut completion), msecs_to_jiffies((((20000 as i32)) as u32)))) as i32);
        if ((ret) == ((0 as i32))) {
            ret = ((110 as i32)).wrapping_neg();
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Dispatcher halt timeout\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_dispatch_110();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        } else {
            if ((ret) < ((0 as i32))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Dispatcher halt failed %d\n\0".as_ptr()) as *const u8), ret);
 };
            } else {
                ret = (0 as i32);
            }
        }
        if ((adreno_gpu_fault(adreno_dev)) != ((0 as u32))) {
            ret = ((35 as i32)).wrapping_neg();
        }
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    adreno_put_gpu_halt(adreno_dev);
    adreno_scheduler_queue(adreno_dev);
    return ret;
}

