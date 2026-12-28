// ===========================================================================
// LAYER 1: Module Core Logic — adreno_drawctxt
// Source: qcom/opensource/graphics-kernel/adreno_drawctxt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t40_trace_adreno_drawctxt_invalidate"]
    fn trace_adreno_drawctxt_invalidate(drawctxt: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t40_trace_adreno_drawctxt_wait_done"]
    fn trace_adreno_drawctxt_wait_done(rb_id: u32, ctx_id: u32, ts: u32, status: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t40_trace_adreno_drawctxt_wait_start"]
    fn trace_adreno_drawctxt_wait_start(rb_id: u32, ctx_id: u32, ts: u32);
}

// source line 13
unsafe extern "C" fn wait_callback(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut r#priv: *mut core::ffi::c_void, mut result: i32) {
    let mut drawctxt: *mut adreno_context = ((r#priv) as *mut adreno_context);
    __wake_up((((&raw mut (*(drawctxt)).waiting)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 21
unsafe extern "C" fn _check_context_timestamp(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut timestamp: u32) -> i32 {
    if kgsl_context_is_bad(context) {
        return (1 as i32);
    }
    return ((kgsl_check_timestamp(device, context, timestamp)) as i32);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawctxt_dump(mut device: *mut kgsl_device, mut context: *mut kgsl_context) {
    let mut queue: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut retire: u32 = 0 as u32;
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut index: i32 = 0 as i32;
    let mut pos: i32 = 0 as i32;
    let mut buf: [u8; 120] = core::mem::zeroed::<[u8; 120]>();
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut syncobj: *mut kgsl_drawobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync);
    let mut msecs: u64 = 0 as u64;
    let mut usecs: u32 = 0 as u32;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    '__lbl_stats: {
        drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((3 as i32)) as u32), (((&raw mut (queue))) as *mut u32));
        kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((&raw mut (start))) as *mut u32));
        kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (retire))) as *mut u32));
        if (!((spin_trylock_bh((((&raw mut (*(drawctxt)).lock)) as *mut spinlock))) != 0)) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"  context[%u]: could not get lock\n\0".as_ptr()) as *const u8), (*(context)).id);
 };
            return;
        }
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"  context[%u]: queue=%u, submit=%u, start=%u, retire=%u\n\0".as_ptr()) as *const u8), (*(context)).id, queue, (*(drawctxt)).submitted_timestamp, start, retire);
 };
        if (((*(drawctxt)).drawqueue_head) != ((*(drawctxt)).drawqueue_tail)) {
            drawobj = (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset(((*(drawctxt)).drawqueue_head) as isize));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(context)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"  possible deadlock. Context %u might be blocked for itself\n\0".as_ptr()) as *const u8), (*(context)).id);
 };
                break '__lbl_stats;
            }
            if (!((kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0)) {
                break '__lbl_stats;
            }
            if (((((*(drawobj)).r#type) as u64)) == ((4 as u64))) {
                syncobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
                if kgsl_drawobj_events_pending(syncobj) {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"  context[%u] (ts=%u) Active sync points:\n\0".as_ptr()) as *const u8), (*(context)).id, (*(drawobj)).timestamp);
 };
                    kgsl_dump_syncpoints(device, syncobj);
                }
            }
            kgsl_drawobj_put(drawobj);
        }
    } // label: stats
    memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (120u64));
    pos = (0 as i32);
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((7 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(drawctxt)).submit_retire_ticks)) as *mut u64)).wrapping_offset((index) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            msecs = (((*((((&raw mut (*(drawctxt)).submit_retire_ticks)) as *mut u64)).wrapping_offset((index) as isize))).wrapping_mul((((10 as i32)) as u64)));
            usecs = { let mut __base: u32 = (((192 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = msecs; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
msecs = { let __a: u64 = msecs; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            usecs = { let mut __base__1: u32 = (((1000 as i32)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = msecs; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
msecs = { let __a: u64 = msecs; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 };
            { let __old = pos; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((pos) as isize), (((120u64)).wrapping_sub(((pos) as u64))), ((b"%u.%0u \0".as_ptr()) as *const u8), ((msecs) as u32), usecs)); pos = __nv; __nv };
        }
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"  context[%u]: submit times: %s\n\0".as_ptr()) as *const u8), (*(context)).id, (((&raw mut (buf))) as *mut u8));
 };
    spin_unlock_bh((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawctxt_wait(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context, mut timestamp: u32, mut timeout: u32) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut ret: i32 = 0 as i32;
    let mut ret_temp: i64 = 0 as i64;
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
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
                if kgsl_context_detached(context) {
                    return ((2 as i32)).wrapping_neg();
                }
                if kgsl_context_invalid(context) {
                    return ((35 as i32)).wrapping_neg();
                }
                trace_adreno_drawctxt_wait_start(((((1 as i32)).wrapping_neg()) as u32), (*(context)).id, timestamp);
                ret = kgsl_add_event(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), timestamp, Some(wait_callback), ((drawctxt) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if ((timeout) == ((0 as u32))) {
                    timeout = (!((0 as u32)));
                }
                ret_temp = { let mut __ret: i64 = ((msecs_to_jiffies(timeout)) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (_check_context_timestamp(device, context, timestamp)) != 0;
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
__ret__1 = ((msecs_to_jiffies(timeout)) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(drawctxt)).waiting)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (_check_context_timestamp(device, context, timestamp)) != 0;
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
        if ({ let mut __cond__3: bool = (_check_context_timestamp(device, context, timestamp)) != 0;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(drawctxt)).waiting)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret };
                if ((ret_temp) <= ((0 as i64))) {
                    kgsl_cancel_event(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), timestamp, Some(wait_callback), ((drawctxt) as *mut core::ffi::c_void));
                    ret = (if (ret_temp) != 0 { ((ret_temp) as i32) } else { ((110 as i32)).wrapping_neg() });
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                ret = (0 as i32);
                if kgsl_context_invalid(context) {
                    ret = ((35 as i32)).wrapping_neg();
                }
                if kgsl_context_detached(context) {
                    ret = ((2 as i32)).wrapping_neg();
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: done
            1 => {
                trace_adreno_drawctxt_wait_done(((((1 as i32)).wrapping_neg()) as u32), (*(context)).id, timestamp, ret);
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 204
unsafe extern "C" fn adreno_drawctxt_wait_rb(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context, mut timestamp: u32, mut timeout: u32) -> i32 {
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        ret = (0 as i32);
        if (((((kgsl_context_invalid(context)) as i32)) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(context)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            break '__lbl_done;
        }
        trace_adreno_drawctxt_wait_start((((*((*(drawctxt)).rb)).id) as u32), (*(context)).id, timestamp);
        ret = adreno_ringbuffer_waittimestamp((*(drawctxt)).rb, timestamp, timeout);
    } // label: done
    trace_adreno_drawctxt_wait_done((((*((*(drawctxt)).rb)).id) as u32), (*(context)).id, timestamp, ret);
    return ret;
    0 as i32
}

// source line 230
unsafe extern "C" fn drawctxt_detach_drawobjs(mut drawctxt: *mut adreno_context, mut list: *mut *mut kgsl_drawobj) -> i32 {
    let mut count: i32 = (0 as i32);
    '__kf_loop_1: while (((*(drawctxt)).drawqueue_head) != ((*(drawctxt)).drawqueue_tail)) {
        let mut drawobj: *mut kgsl_drawobj = (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset(((*(drawctxt)).drawqueue_head) as isize));
        (*(drawctxt)).drawqueue_head = { let __a: u32 = (((*(drawctxt)).drawqueue_head).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        (*(list).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = drawobj;
    }
    return count;
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawctxt_invalidate(mut device: *mut kgsl_device, mut context: *mut kgsl_context) {
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut list: [*mut kgsl_drawobj; 128] = core::mem::zeroed::<[*mut kgsl_drawobj; 128]>();
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    trace_adreno_drawctxt_invalidate(drawctxt);
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    set_bit((((2 as i32)) as i64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *mut u64));
    if (!((list_empty((((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0)) {
        set_bit((((17 as i32)) as i64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *mut u64));
    }
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((*(context)).id) as u64)).wrapping_mul((40u64))), (*(drawctxt)).timestamp);
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*(context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (*(drawctxt)).timestamp);
    count = drawctxt_detach_drawobjs(drawctxt, (((&raw mut (list))) as *mut *mut kgsl_drawobj));
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            kgsl_cancel_events_timestamp(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), (*((*((((&raw mut (list))) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize)))).timestamp);
            kgsl_drawobj_destroy((*((((&raw mut (list))) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize)));
        }
    }
    kgsl_flush_event_group(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group));
    __wake_up((((&raw mut (*(drawctxt)).waiting)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    __wake_up((((&raw mut (*(drawctxt)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    __wake_up((((&raw mut (*(drawctxt)).timeout)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawctxt_set_guilty(mut device: *mut kgsl_device, mut context: *mut kgsl_context) {
    if (!(!(context).is_null())) {
        return;
    }
    (*(context)).reset_status = (((1 as i32)) as u32);
    adreno_drawctxt_invalidate(device, context);
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_prepare_preib_preempt_scratch(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut cmds: *mut u32) -> u32 {
    let mut rb: *mut adreno_ringbuffer = (*(drawctxt)).rb;
    let mut cmds_orig: *mut u32 = cmds;
    let mut gpuaddr: u64 = 0 as u64;
    let mut dest: u64 = 0 as u64;
    if (!(!(((*(drawctxt)).base).user_ctxt_record).is_null())) {
        return (0 as u32);
    }
    dest = (((*(((*(adreno_dev)).preempt).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((8u64)))));
    gpuaddr = ((*(((*(drawctxt)).base).user_ctxt_record)).memdesc).gpuaddr;
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_mem_packet(adreno_dev, (61 as i32), (((2 as i32)) as u32), (((2 as i32)) as u32));
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, dest)) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    return ((((((((cmds) as usize as isize).wrapping_sub((cmds_orig) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_prepare_preib_postamble_scratch(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32) -> u32 {
    let mut cmds_orig: *mut u32 = cmds;
    let mut kmd_postamble_addr: u64 = 0 as u64;
    if (!((((*(adreno_dev)).preempt).postamble_len) != 0)) {
        return (0 as u32);
    }
    kmd_postamble_addr = (((*((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).scratch)).gpuaddr).wrapping_add((800 as u64)));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((85 as i32)) as u32), (((3 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((kmd_postamble_addr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((((kmd_postamble_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((((3145728 as u64)) | ({ {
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
((((((*(adreno_dev)).preempt).postamble_len) as u64)) & ((1048575 as u64))) } }))) as u32);
    return ((((((((cmds) as usize as isize).wrapping_sub((cmds_orig) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
}

// source line 353
unsafe extern "C" fn drawctxt_preemption_init(mut context: *mut kgsl_context) -> i32 {
    let mut device: *mut kgsl_device = (*(context)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut flags: u64 = (0 as u64);
    if (((((!(adreno_preemption_feature_set(adreno_dev)))) || ((((*((*(adreno_dev)).gpucore)).gpurev) < ((((600 as i32)) as u32)))))) || (((adreno_get_level(context)) == ((0 as u32))))) {
        return (0 as i32);
    }
    if ((((*(context)).flags) & ((((131072 as i32)) as u32)))) != 0 {
        { let __old = flags; let __nv = (__old | ((8 as u64))); flags = __nv; __nv };
    }
    (*(context)).user_ctxt_record = gpumem_alloc_entry((*(context)).dev_priv, (((196608 as i32)) as u64), flags);
    if __kforge_is_err((((*(context)).user_ctxt_record) as *const core::ffi::c_void)) {
        let mut ret: i32 = ((__kforge_ptr_err((((*(context)).user_ctxt_record) as *const core::ffi::c_void))) as i32);
        (*(context)).user_ctxt_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
        return ret;
    }
    return (0 as i32);
}

// source line 400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawctxt_create(mut dev_priv: *mut kgsl_device_private, mut flags: *mut u32) -> *mut kgsl_context {
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ret: i32 = 0 as i32;
    let mut local: u32 = (((*(flags))) & ((((2146958042 as i32)) as u32)));
    if (!(adreno_preemption_feature_set(adreno_dev))) {
        { let __old = local; let __nv = (__old & ((((!((234881024 as i32)))) as u32))); local = __nv; __nv };
    }
    if ((((((local) & ((((16 as i32)) as u32)))) == ((0 as u32)))) || (((((local) & ((((2 as i32)) as u32)))) == ((0 as u32))))) {
        {
            #[unsafe(link_section = ".data..read_mostly")]
            #[used(compiler)]
            static mut __print_once: bool = false;
            if (!(__print_once)) {
                __print_once = ((1 as i32)) != 0;
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"legacy context switch not supported\n\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_context);
    }
    if (((!(kgsl_mmu_is_secured((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))))) && ((((local) & ((((131072 as i32)) as u32)))) != 0)) {
        {
            #[unsafe(link_section = ".data..read_mostly")]
            #[used(compiler)]
            static mut __print_once: bool = false;
            if (!(__print_once)) {
                __print_once = ((1 as i32)) != 0;
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Secure context not supported\n\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_context);
    }
    if (((((local) & ((((536870912 as i32)) as u32)))) != 0) && ((!((*(adreno_dev)).lpac_enabled)))) {
        {
            #[unsafe(link_section = ".data..read_mostly")]
            #[used(compiler)]
            static mut __print_once: bool = false;
            if (!(__print_once)) {
                __print_once = ((1 as i32)) != 0;
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"LPAC context not supported\n\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_context);
    }
    if (((((local) & ((((536870912 as i32)) as u32)))) != 0) && ((((local) & ((((131072 as i32)) as u32)))) != 0)) {
        {
            #[unsafe(link_section = ".data..read_mostly")]
            #[used(compiler)]
            static mut __print_once: bool = false;
            if (!(__print_once)) {
                __print_once = ((1 as i32)) != 0;
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"LPAC secure context not supported\n\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_context);
    }
    drawctxt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2080u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2080u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut adreno_context);
    if ((drawctxt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context))) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_context);
    }
    (*(drawctxt)).timestamp = (0 as u32);
    ((*(drawctxt)).base).flags = local;
    { let __lp = ((&raw mut ((*(drawctxt)).base).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    (*(drawctxt)).r#type = ((((((*(drawctxt)).base).flags) & ((((32505856 as i32)) as u32)))) >> (((20 as i32)) as u32));
    {
        spinlock_check((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        (*((((&raw mut (*(drawctxt)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(drawctxt)).wq)) as *mut wait_queue_head), ((b"&drawctxt->wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(drawctxt)).waiting)) as *mut wait_queue_head), ((b"&drawctxt->waiting\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(drawctxt)).timeout)) as *mut wait_queue_head), ((b"&drawctxt->timeout\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    if ((((((*(drawctxt)).base).flags) & ((((61440 as i32)) as u32)))) == ((0 as u32))) {
        { let __lp = ((&raw mut ((*(drawctxt)).base).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u32))); *__lp = __nv; __nv };
    }
    ((*(drawctxt)).base).priority = ((((((*(drawctxt)).base).flags) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32));
    ret = kgsl_context_init(dev_priv, (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
    if ((ret) != ((0 as i32))) {
        kfree(((drawctxt) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_context);
    }
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), ((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64))), (0 as u32));
    kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), ((((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (0 as u32));
    adreno_context_debugfs_init({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, drawctxt);
    INIT_LIST_HEAD((((&raw mut (*(drawctxt)).active_node)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head));
    if ((!((*(adreno_dev)).dispatch_ops).is_null()) && (((*((*(adreno_dev)).dispatch_ops)).setup_context).is_some())) {
        (((*((*(adreno_dev)).dispatch_ops)).setup_context).unwrap_unchecked())(adreno_dev, drawctxt);
    }
    ret = drawctxt_preemption_init((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
    if (ret) != 0 {
        kgsl_context_detach((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_context);
    }
    (*(flags)) = ((*(drawctxt)).base).flags;
    return (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context);
}

// source line 527
unsafe extern "C" fn wait_for_timestamp_rb(mut device: *mut kgsl_device, mut drawctxt: *mut adreno_context) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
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
                adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
                context = (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context);
                mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
                ret = adreno_drawctxt_wait_rb(adreno_dev, (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context), (*(drawctxt)).internal_timestamp, (((30000 as i32)) as u32));
                if (((ret) != 0) && (((ret) != (((11 as i32)).wrapping_neg())))) {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Wait for global ctx=%u ts=%u type=%d error=%d\n\0".as_ptr()) as *const u8), ((*(drawctxt)).base).id, (*(drawctxt)).internal_timestamp, (*(drawctxt)).r#type, ret);
 };
                    adreno_set_gpu_fault(adreno_dev, (((64 as u64)) as i32));
                    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                    adreno_scheduler_queue(adreno_dev);
                    { let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = kgsl_context_invalid((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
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
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(drawctxt)).timeout)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = kgsl_context_invalid((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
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
        if ({ let mut __cond__3: bool = kgsl_context_invalid((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(drawctxt)).timeout)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret };
                    return;
                }
                kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((*(context)).id) as u64)).wrapping_mul((40u64))), (*(drawctxt)).timestamp);
                kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*(context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (*(drawctxt)).timestamp);
                adreno_profile_process_results(adreno_dev);
                mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawctxt_detach(mut context: *mut kgsl_context) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut list: [*mut kgsl_drawobj; 128] = core::mem::zeroed::<[*mut kgsl_drawobj; 128]>();
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return;
    }
    device = (*(context)).device;
    adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    spin_lock((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock));
    list_del_init((((&raw mut (*(drawctxt)).active_node)) as *mut list_head));
    spin_unlock((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock));
    count = drawctxt_detach_drawobjs(drawctxt, (((&raw mut (list))) as *mut *mut kgsl_drawobj));
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            adreno_fault_skipcmd_detached(adreno_dev, drawctxt, (*((((&raw mut (list))) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize)));
            kgsl_drawobj_destroy((*((((&raw mut (list))) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize)));
        }
    }
    debugfs_remove((*(drawctxt)).debug_root);
    if !((*(drawctxt)).debug_root).is_null() {
        kgsl_context_put(context);
    }
    if ((*(gpudev)).context_detach).is_some() {
        (((*(gpudev)).context_detach).unwrap_unchecked())(drawctxt);
    } else {
        wait_for_timestamp_rb(device, drawctxt);
    }
    if !((*(context)).user_ctxt_record).is_null() {
        gpumem_free_entry((*(context)).user_ctxt_record);
        kgsl_mem_entry_put((*(context)).user_ctxt_record);
    }
    __wake_up((((&raw mut (*(drawctxt)).waiting)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    __wake_up((((&raw mut (*(drawctxt)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawctxt_destroy(mut context: *mut kgsl_context) {
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return;
    }
    drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    adreno_dev = { {
}
((((((((*(context)).device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if ((*(gpudev)).context_destroy).is_some() {
        (((*(gpudev)).context_destroy).unwrap_unchecked())(adreno_dev, drawctxt);
    }
    kfree(((drawctxt) as *const core::ffi::c_void));
}

// source line 669
unsafe extern "C" fn _drawctxt_switch_wait_callback(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut r#priv: *mut core::ffi::c_void, mut result: i32) {
    let mut drawctxt: *mut adreno_context = ((r#priv) as *mut adreno_context);
    kgsl_context_put((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_put_drawctxt_on_timestamp(mut device: *mut kgsl_device, mut drawctxt: *mut adreno_context, mut rb: *mut adreno_ringbuffer, mut timestamp: u32) {
    if (!(!(drawctxt).is_null())) {
        return;
    }
    if (kgsl_add_event(device, (((&raw mut (*(rb)).events)) as *mut kgsl_event_group), timestamp, Some(_drawctxt_switch_wait_callback), ((drawctxt) as *mut core::ffi::c_void))) != 0 {
        kgsl_context_put((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
    }
}

// source line 690
unsafe extern "C" fn _add_context(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    list_del_init((((&raw mut (*(drawctxt)).active_node)) as *mut list_head));
    (*(drawctxt)).active_time = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    list_add((((&raw mut (*(drawctxt)).active_node)) as *mut list_head), (((&raw mut (*(adreno_dev)).active_list)) as *mut list_head));
}

// source line 701
unsafe extern "C" fn __count_context(mut drawctxt: *mut adreno_context, mut data: *mut core::ffi::c_void) -> i32 {
    let mut expires: u64 = (((*(drawctxt)).active_time).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
    return (if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((expires).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))) { (0 as i32) } else { (1 as i32) });
}

// source line 708
unsafe extern "C" fn __count_drawqueue_context(mut drawctxt: *mut adreno_context, mut data: *mut core::ffi::c_void) -> i32 {
    let mut expires: u64 = (((*(drawctxt)).active_time).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
    if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((expires).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))) {
        return (0 as i32);
    }
    return (if (((((&raw mut (*((*(drawctxt)).rb)).dispatch_q)) as *mut adreno_dispatcher_drawqueue)) == (((data) as *mut adreno_dispatcher_drawqueue))) { (1 as i32) } else { (0 as i32) });
}

// source line 720
unsafe extern "C" fn _adreno_count_active_contexts(mut adreno_dev: *mut adreno_device, mut func: Option<unsafe extern "C" fn(*mut adreno_context, *mut core::ffi::c_void) -> i32>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut count: i32 = (0 as i32);
    {
        ctxt = { {
}
((((((((*((((&raw mut (*(adreno_dev)).active_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_context = { {
}
(((((((((*(ctxt)).active_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) }; ctxt = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctxt)).active_node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(adreno_dev)).active_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((func).unwrap_unchecked())(ctxt, data)) == ((0 as i32))) {
                return count;
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
    }
    return count;
}

// source line 736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_track_context(mut adreno_dev: *mut adreno_device, mut drawqueue: *mut adreno_dispatcher_drawqueue, mut drawctxt: *mut adreno_context) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    spin_lock((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock));
    _add_context(adreno_dev, drawctxt);
    (*(device)).active_context_count = _adreno_count_active_contexts(adreno_dev, Some(__count_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if !(drawqueue).is_null() {
        (*(drawqueue)).active_context_count = _adreno_count_active_contexts(adreno_dev, Some(__count_drawqueue_context), ((drawqueue) as *mut core::ffi::c_void));
    }
    spin_unlock((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock));
}

