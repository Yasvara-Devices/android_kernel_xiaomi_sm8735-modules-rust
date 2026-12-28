// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_events
// Source: qcom/opensource/graphics-kernel/kgsl_events.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t3_trace_kgsl_fire_event"]
    fn trace_kgsl_fire_event(id: u32, ts: u32, r#type: u32, age: u32, func: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_kgsl_t3_trace_kgsl_register_event"]
    fn trace_kgsl_register_event(id: u32, timestamp: u32, func: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut events_cache: *mut kmem_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
    pub static events_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(events_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
}
use __globals::events_cache;
use __globals::events_fops;

// source line 21
#[inline(always)]
unsafe extern "C" fn signal_event(mut device: *mut kgsl_device, mut event: *mut kgsl_event, mut result: i32) {
    list_del((((&raw mut (*(event)).node)) as *mut list_head));
    (*(event)).result = result;
    kthread_queue_work((*(device)).events_worker, (((&raw mut (*(event)).work)) as *mut kthread_work));
}

// source line 36
unsafe extern "C" fn _kgsl_event_worker(mut work: *mut kthread_work) {
    let mut event: *mut kgsl_event = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) };
    let mut id: i32 = (((if (((*(event)).context) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) { (*((*(event)).context)).id } else { (0 as u32) })) as i32);
    trace_kgsl_fire_event(((id) as u32), (*(event)).timestamp, (((*(event)).result) as u32), ((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((((*(event)).created) as u64)))) as u32), ((match ((*(event)).func) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void));
    log_kgsl_fire_event(((id) as u32), (*(event)).timestamp, (((*(event)).result) as u32), ((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((((*(event)).created) as u64)))) as u32));
    (((*(event)).func).unwrap_unchecked())((*(event)).device, (*(event)).group, (*(event)).r#priv, (*(event)).result);
    kgsl_context_put((*(event)).context);
    kmem_cache_free(events_cache, ((event) as *mut core::ffi::c_void));
}

// source line 54
unsafe extern "C" fn _do_process_group(mut processed: u32, mut cur: u32) -> bool {
    if ((processed) == (cur)) {
        return ((0 as i32)) != 0;
    }
    if ((((cur) < (processed))) && (((((processed).wrapping_sub(cur))) < ((2147483648 as u32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 70
unsafe extern "C" fn _process_event_group(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut flush: bool) {
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut tmp: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut timestamp: u32 = 0 as u32;
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_out: {
        if ((group) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event_group))) {
            return;
        }
        context = (*(group)).context;
        if ({ let mut __ret_warn_on: i32 = (((!((!(((((context) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) && ((!((_kgsl_context_get(context)) != 0))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_events_7();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            return;
        }
        spin_lock((((&raw mut (*(group)).lock)) as *mut spinlock));
        (((*(group)).readtimestamp).unwrap_unchecked())(device, (*(group)).r#priv, (((2 as i32)) as u32), (((&raw mut (timestamp))) as *mut u32));
        if (((!(flush))) && ((!(_do_process_group((*(group)).processed, timestamp))))) {
            break '__lbl_out;
        }
        {
            { { let __v: *mut kgsl_event = { {
}
((((((((*((((&raw mut (*(group)).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_event = tmp; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((timestamp_cmp((*(event)).timestamp, timestamp)) <= ((0 as i32))) {
                    signal_event(device, event, (1 as i32));
                } else {
                    if flush {
                        signal_event(device, event, (2 as i32));
                    }
                }
            }
        }
        (*(group)).processed = timestamp;
    } // label: out
    spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
    kgsl_context_put(context);
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_process_event_group(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group) {
    _process_event_group(device, group, ((0 as i32)) != 0);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_flush_event_group(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group) {
    _process_event_group(device, group, ((1 as i32)) != 0);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_cancel_events_timestamp(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut timestamp: u32) {
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut tmp: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    spin_lock((((&raw mut (*(group)).lock)) as *mut spinlock));
    {
        { { let __v: *mut kgsl_event = { {
}
((((((((*((((&raw mut (*(group)).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_event = tmp; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((timestamp_cmp(timestamp, (*(event)).timestamp)) == ((0 as i32))) {
                signal_event(device, event, (2 as i32));
            }
        }
    }
    spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_cancel_events(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group) {
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut tmp: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    spin_lock((((&raw mut (*(group)).lock)) as *mut spinlock));
    {
        { { let __v: *mut kgsl_event = { {
}
((((((((*((((&raw mut (*(group)).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_event = tmp; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            signal_event(device, event, (2 as i32));
        }
    }
    spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_cancel_event(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut timestamp: u32, mut func: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_event_group, *mut core::ffi::c_void, i32)>, mut r#priv: *mut core::ffi::c_void) {
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut tmp: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    spin_lock((((&raw mut (*(group)).lock)) as *mut spinlock));
    {
        { { let __v: *mut kgsl_event = { {
}
((((((((*((((&raw mut (*(group)).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_event = tmp; event = __v; __v }; { let __v: *mut kgsl_event = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((timestamp) == ((*(event)).timestamp))) && (((((match (func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match ((*(event)).func) { Some(__f) => __f as usize, None => 0usize }) as u64)))))) && ((((*(event)).r#priv) == (r#priv)))) {
                signal_event(device, event, (2 as i32));
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_event_pending(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut timestamp: u32, mut func: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_event_group, *mut core::ffi::c_void, i32)>, mut r#priv: *mut core::ffi::c_void) -> bool {
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut result: bool = ((0 as i32)) != 0;
    spin_lock((((&raw mut (*(group)).lock)) as *mut spinlock));
    {
        event = { {
}
((((((((*((((&raw mut (*(group)).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; event = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((timestamp) == ((*(event)).timestamp))) && (((((match (func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match ((*(event)).func) { Some(__f) => __f as usize, None => 0usize }) as u64)))))) && ((((*(event)).r#priv) == (r#priv)))) {
                result = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
    return result;
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_add_event(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut timestamp: u32, mut func: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_event_group, *mut core::ffi::c_void, i32)>, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut queued: u32 = 0 as u32;
    let mut context: *mut kgsl_context = (*(group)).context;
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut retired: u32 = 0 as u32;
    if (!((func).is_some())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(context).is_null()))) || ((!(((((*(context)).flags) & ((((128 as i32)) as u32)))) != 0)))) {
        (((*(group)).readtimestamp).unwrap_unchecked())(device, (*(group)).r#priv, (((3 as i32)) as u32), (((&raw mut (queued))) as *mut u32));
        if ((timestamp_cmp(timestamp, queued)) > ((0 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    event = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(events_cache, (3264 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(events_cache, (3264 as u32));
}
_res } }) as *mut kgsl_event);
    if ((event) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event))) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((((context) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) && ((!((_kgsl_context_get(context)) != 0)))) {
        kmem_cache_free(events_cache, ((event) as *mut core::ffi::c_void));
        return ((2 as i32)).wrapping_neg();
    }
    (*(event)).device = device;
    (*(event)).context = context;
    (*(event)).timestamp = timestamp;
    (*(event)).r#priv = r#priv;
    (*(event)).func = func;
    (*(event)).created = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)) as u32);
    (*(event)).group = group;
    {
        memset((((((&raw mut (*(event)).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(event)).work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(event)).work)) as *mut kthread_work))).func = Some(_kgsl_event_worker);
    }
    trace_kgsl_register_event((if ((context) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) { (*(context)).id } else { (0 as u32) }), timestamp, ((match (func) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void));
    spin_lock((((&raw mut (*(group)).lock)) as *mut spinlock));
    (((*(group)).readtimestamp).unwrap_unchecked())(device, (*(group)).r#priv, (((2 as i32)) as u32), (((&raw mut (retired))) as *mut u32));
    if ((timestamp_cmp(retired, timestamp)) >= ((0 as i32))) {
        (*(event)).result = (1 as i32);
        kthread_queue_work((*(device)).events_worker, (((&raw mut (*(event)).work)) as *mut kthread_work));
        spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
        return (0 as i32);
    }
    list_add_tail((((&raw mut (*(event)).node)) as *mut list_head), (((&raw mut (*(group)).events)) as *mut list_head));
    spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_process_event_groups(mut device: *mut kgsl_device) {
    let mut group: *mut kgsl_event_group = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event_group);
    _raw_read_lock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
    {
        group = { {
}
((((((((*((((&raw mut (*(device)).event_groups)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event_group) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_event_group = { {
}
(((((((((*(group)).group).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event_group) }; group = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(group)).group)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).event_groups)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            _process_event_group(device, group, ((0 as i32)) != 0);
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_del_event_group(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group) {
    if (!(!((*(group)).context).is_null())) {
        return;
    }
    { let mut __ret_warn_on: i32 = (((!((!((!((list_empty((((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_events_8();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    _raw_write_lock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
    list_del((((&raw mut (*(group)).group)) as *mut list_head));
    _raw_write_unlock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_add_event_group(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut context: *mut kgsl_context, mut readtimestamp: Option<unsafe extern "C" fn(*mut kgsl_device, *mut core::ffi::c_void, u32, *mut u32) -> i32>, mut r#priv: *mut core::ffi::c_void, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let mut __ret_warn_on: i32 = (((!((!(((((match (readtimestamp) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_events_9();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        spinlock_check((((&raw mut (*(group)).lock)) as *mut spinlock));
        (*((((&raw mut (*(group)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(group)).events)) as *mut list_head));
    (*(group)).context = context;
    (*(group)).readtimestamp = readtimestamp;
    (*(group)).r#priv = r#priv;
    if !(fmt).is_null() {
        { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
        vsnprintf((((&raw mut (*(group)).name)) as *mut u8), (64u64), fmt, args);
        ();
    }
    _raw_write_lock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
    list_add_tail((((&raw mut (*(group)).group)) as *mut list_head), (((&raw mut (*(device)).event_groups)) as *mut list_head));
    _raw_write_unlock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
}

// source line 358
unsafe extern "C" fn events_debugfs_print_group(mut s: *mut seq_file, mut group: *mut kgsl_event_group) {
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut retired: u32 = 0 as u32;
    spin_lock((((&raw mut (*(group)).lock)) as *mut spinlock));
    seq_printf(s, ((b"%s: last=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(group)).name)) as *mut u8), (*(group)).processed);
    {
        event = { {
}
((((((((*((((&raw mut (*(group)).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; event = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (((*(group)).readtimestamp).unwrap_unchecked())((*(event)).device, (*(group)).r#priv, (((2 as i32)) as u32), (((&raw mut (retired))) as *mut u32));
            seq_printf(s, ((b"\t%u:%u age=%lu func=%ps [retired=%u]\n\0".as_ptr()) as *const u8), (if !((*(group)).context).is_null() { (*((*(group)).context)).id } else { (0 as u32) }), (*(event)).timestamp, ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((((*(event)).created) as u64))), (*(event)).func, retired);
        }
    }
    spin_unlock((((&raw mut (*(group)).lock)) as *mut spinlock));
}

// source line 382
unsafe extern "C" fn events_show(mut s: *mut seq_file, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = (((*(s)).private) as *mut kgsl_device);
    let mut group: *mut kgsl_event_group = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event_group);
    seq_puts(s, ((b"event groups:\n\0".as_ptr()) as *const u8));
    seq_puts(s, ((b"--------------\n\0".as_ptr()) as *const u8));
    _raw_read_lock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
    {
        group = { {
}
((((((((*((((&raw mut (*(device)).event_groups)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event_group) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_event_group = { {
}
(((((((((*(group)).group).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event_group) }; group = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(group)).group)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).event_groups)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            events_debugfs_print_group(s, group);
            seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
    return (0 as i32);
}

// source line 42
unsafe extern "C" fn events_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(events_show), (*(inode)).i_private);
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_events_remove(mut device: *mut kgsl_device) {
    let mut group: *mut kgsl_event_group = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event_group);
    let mut tmp: *mut kgsl_event_group = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event_group);
    _raw_write_lock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
    {
        { { let __v: *mut kgsl_event_group = { {
}
((((((((*((((&raw mut (*(device)).event_groups)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event_group) }; group = __v; __v }; { let __v: *mut kgsl_event_group = { {
}
(((((((((*(group)).group).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event_group) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_event_group = tmp; group = __v; __v }; { let __v: *mut kgsl_event_group = { {
}
(((((((((*(tmp)).group).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event_group) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(group)).group)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).event_groups)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let mut __ret_warn_on: i32 = (((!((!((!((list_empty((((((&raw mut (*(group)).events)) as *mut list_head)) as *const list_head))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_events_10();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            list_del((((&raw mut (*(group)).group)) as *mut list_head));
        }
    }
    _raw_write_unlock((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock));
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_events_probe(mut device: *mut kgsl_device) {
    INIT_LIST_HEAD((((&raw mut (*(device)).event_groups)) as *mut list_head));
    {
        (*((((&raw mut (*(device)).event_groups_lock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
    }
    debugfs_create_file_full(((b"events\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (events_fops))) as *const file_operations));
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_events_exit() {
    kmem_cache_destroy(events_cache);
}

// source line 434
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn kgsl_events_init() {
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    events_cache = __kmem_cache_create_args(((b"kgsl_event\0".as_ptr()) as *const u8), (((120u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
}

