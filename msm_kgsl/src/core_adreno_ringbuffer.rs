// ===========================================================================
// LAYER 1: Module Core Logic — adreno_ringbuffer
// Source: qcom/opensource/graphics-kernel/adreno_ringbuffer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t68_trace_adreno_cmdbatch_sync"]
    fn trace_adreno_cmdbatch_sync(ctx_id: u32, ctx_prio: u32, timestamp: u32, ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t68_trace_kgsl_constraint"]
    fn trace_kgsl_constraint(device: *mut kgsl_device, r#type: u32, value: u32, on: u32);
}

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_get_submit_time(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut time: *mut adreno_submit_time) {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut flags: u64 = 0 as u64;
    let mut drawctxt: *mut adreno_context = (*(rb)).drawctxt_active;
    let mut context: *mut kgsl_context = (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context);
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
    trace_adreno_cmdbatch_sync((*(context)).id, (*(context)).priority, (*(drawctxt)).timestamp, (*(time)).ticks);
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
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ringbuffer_allocspace(mut rb: *mut adreno_ringbuffer, mut dwords: u32) -> *mut u32 {
    let mut adreno_dev: *mut adreno_device = (((((((rb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((6776 as u64)).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((1320u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device);
    let mut rptr: u32 = adreno_get_rptr(rb);
    let mut ret: u32 = 0 as u32;
    if ((rptr) <= ((*(rb))._wptr)) {
        let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        if (((((*(rb))._wptr).wrapping_add(dwords))) <= ((((8190 as i32)) as u32))) {
            ret = (*(rb))._wptr;
            (*(rb))._wptr = { let __a: u32 = (((*(rb))._wptr).wrapping_add(dwords)); let __b: u32 = (((8192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            return ((((((*((*(rb)).buffer_desc)).hostptr) as *mut u8).wrapping_offset((((((ret) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
        }
        if ((dwords) < (rptr)) {
            cmds = ((((((*((*(rb)).buffer_desc)).hostptr) as *mut u8).wrapping_offset(((((((*(rb))._wptr) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
            (*(cmds)) = cp_packet(adreno_dev, (16 as i32), (((((((8192 as i32)) as u32)).wrapping_sub((*(rb))._wptr))).wrapping_sub((((1 as i32)) as u32))));
            (*(rb))._wptr = dwords;
            return ((((((*((*(rb)).buffer_desc)).hostptr) as *mut u8).wrapping_offset(((0 as u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
        }
    }
    if (((((*(rb))._wptr).wrapping_add(dwords))) < (rptr)) {
        ret = (*(rb))._wptr;
        (*(rb))._wptr = { let __a: u32 = (((*(rb))._wptr).wrapping_add(dwords)); let __b: u32 = (((8192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        return ((((((*((*(rb)).buffer_desc)).hostptr) as *mut u8).wrapping_offset((((((ret) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
    }
    return ((__kforge_err_ptr((((((28 as i32)).wrapping_neg()) as i64)) as i64)) as *mut u32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ringbuffer_stop(mut adreno_dev: *mut adreno_device) {
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut i: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            kgsl_cancel_events((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((&raw mut (*(rb)).events)) as *mut kgsl_event_group));
        }
    }
}

// source line 116
unsafe extern "C" fn _rb_readtimestamp(mut device: *mut kgsl_device, mut r#priv: *mut core::ffi::c_void, mut r#type: u32, mut timestamp: *mut u32) -> i32 {
    return adreno_rb_readtimestamp({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, r#priv, r#type, timestamp);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ringbuffer_setup(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut id: i32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut r#priv: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    adreno_allocate_global(device, (((&raw mut (*(rb)).profile_desc)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (16777216 as u64), (0 as u32), ((b"profile_desc\0".as_ptr()) as *const u8));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0 {
        { let __old = r#priv; let __nv = (__old | ((((64 as u64)) as u32))); r#priv = __nv; __nv };
    }
    ret = adreno_allocate_global(device, (((&raw mut (*(rb)).buffer_desc)) as *mut *mut kgsl_memdesc), (((32768 as i32)) as u64), (((4096 as i32)) as u32), (16777216 as u64), r#priv, ((b"ringbuffer\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (!((list_empty((((((&raw mut ((*(rb)).events).group)) as *mut list_head)) as *const list_head))) != 0)) {
        return (0 as i32);
    }
    (*(rb)).id = id;
    kgsl_add_event_group(device, (((&raw mut (*(rb)).events)) as *mut kgsl_event_group), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), Some(_rb_readtimestamp), ((rb) as *mut core::ffi::c_void), ((b"rb_events-%d\0".as_ptr()) as *const u8), id);
    (*(rb)).timestamp = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(rb)).ts_expire_waitq)) as *mut wait_queue_head), ((b"&rb->ts_expire_waitq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock));
        (*((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    return (0 as i32);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_preemption_timer(mut t: *mut timer_list) {
    let mut preempt: *mut adreno_preemption = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_preemption) };
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((preempt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((12856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if (!(adreno_move_preempt_state(adreno_dev, (((2 as i32)) as u32), (((3 as i32)) as u32)))) {
        return;
    }
    queue_work(system_unbound_wq, (((&raw mut ((*(adreno_dev)).preempt).work)) as *mut work_struct));
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_drawobj_set_constraint(mut device: *mut kgsl_device, mut drawobj: *mut kgsl_drawobj) {
    let mut context: *mut kgsl_context = (*(drawobj)).context;
    let mut flags: u64 = (*(drawobj)).flags;
    if (((((*(context)).pwr_constraint).r#type) != 0) && (((((((*(context)).flags) & ((((2048 as i32)) as u32)))) != 0) || (((((*(drawobj)).flags) & ((((2048 as i32)) as u64)))) != 0)))) {
        kgsl_pwrctrl_set_constraint(device, (((&raw mut (*(context)).pwr_constraint)) as *mut kgsl_pwr_constraint), (*(context)).id, (*(drawobj)).timestamp);
    }
    if (((((*(context)).l3_pwr_constraint).r#type) != 0) && (((((((*(context)).flags) & ((((2048 as i32)) as u32)))) != 0) || ((((flags) & ((((2048 as i32)) as u64)))) != 0)))) {
        if (!(((*(device)).num_l3_pwrlevels) != 0)) {
            {
                #[unsafe(link_section = ".data..read_mostly")]
                #[used(compiler)]
                static mut __print_once: bool = false;
                if (!(__print_once)) {
                    __print_once = ((1 as i32)) != 0;
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"l3 voting not available\n\0".as_ptr()) as *const u8));
 };
                }
            }
            return;
        }
        match ((((*(context)).l3_pwr_constraint).r#type) as i128) {
            3 => '__kf_sw_1: {
                {
                    let mut sub_type: u32 = 0 as u32;
                    let mut new_l3: u32 = 0 as u32;
                    let mut ret: i32 = (0 as i32);
                    let mut freq: dcvs_freq = { let mut __init: dcvs_freq = core::mem::zeroed();
__init.ib = (0 as u32);
__init };
                    if (!((*(device)).l3_vote)) {
                        return;
                    }
                    sub_type = ((*(context)).l3_pwr_constraint).sub_type;
                    new_l3 = { let mut __UNIQUE_ID_x__964: u32 = ((sub_type).wrapping_add((((1 as i32)) as u32)));
let mut __UNIQUE_ID_y__965: u32 = (*(device)).cur_l3_pwrlevel;
(if ((__UNIQUE_ID_x__964) > (__UNIQUE_ID_y__965)) { __UNIQUE_ID_x__964 } else { __UNIQUE_ID_y__965 }) };
                    new_l3 = { let mut __UNIQUE_ID_x__966: u32 = new_l3;
let mut __UNIQUE_ID_y__967: u32 = (((*(device)).num_l3_pwrlevels).wrapping_sub((((1 as i32)) as u32)));
(if ((__UNIQUE_ID_x__966) < (__UNIQUE_ID_y__967)) { __UNIQUE_ID_x__966 } else { __UNIQUE_ID_y__967 }) };
                    if (((*(device)).cur_l3_pwrlevel) == (new_l3)) {
                        return;
                    }
                    (freq).ib = (*((((&raw mut (*(device)).l3_freq)) as *mut u32)).wrapping_offset((new_l3) as isize));
                    (freq).hw_type = (((2 as i32)) as u32);
                    ret = qcom_dcvs_update_votes(((b"kgsl-l3\0".as_ptr()) as *const u8), (((&raw mut (freq))) as *mut dcvs_freq), (((1 as i32)) as u32), (0 as u32));
                    if (!((ret) != 0)) {
                        trace_kgsl_constraint(device, (((3 as i32)) as u32), new_l3, (((1 as i32)) as u32));
                        (*(device)).cur_l3_pwrlevel = new_l3;
                    } else {
                        {
                            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_drawobj_set_constraint\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Could not set l3_vote: %d\n\0".as_ptr()) as *const u8), ret);
 };
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            },
            _ => {}
        }
    }
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ringbuffer_submitcmd(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut time: *mut adreno_submit_time) -> i32 {
    let mut local: adreno_submit_time = { let mut __init: adreno_submit_time = core::mem::zeroed();
__init.ticks = (0 as u64);
__init };
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut drawctxt: *mut adreno_context = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut rb: *mut adreno_ringbuffer = (*(drawctxt)).rb;
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut flags: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        set_bit((((7 as i32)) as i64), (((((&raw mut (*(cmdobj)).fault_recovery)) as *mut u64)) as *mut u64));
        (*(cmdobj)).fault_policy = (((*(drawctxt)).fault_policy) as u64);
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
        adreno_fault_skipcmd_detached(adreno_dev, drawctxt, drawobj);
        clear_bit((((21 as i32)) as i64), (((((&raw mut ((*(drawctxt)).base).r#priv)) as *mut u64)) as *mut u64));
        (*(drawctxt)).fault_policy = (0 as u32);
    }
    if ((((((*(drawobj)).flags) & ((((16 as i32)) as u64)))) != 0) && (!((*(cmdobj)).profiling_buf_entry).is_null())) {
        { let __old = flags; let __nv = (__old | ((((32 as u64)) as u32))); flags = __nv; __nv };
        if (!(!(time).is_null())) {
            time = (((&raw mut (local))) as *mut adreno_submit_time);
        }
        (*(time)).drawobj = drawobj;
    }
    { let __old = flags; let __nv = (__old | ((((128 as u64)) as u32))); flags = __nv; __nv };
    if (((((((((*(drawctxt)).base).flags) & ((((16 as i32)) as u32)))) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0))))) && ((((*(rb)).drawctxt_active) == (drawctxt)))) {
        { let __old = flags; let __nv = (__old & ((((!((128 as u64)))) as u32))); flags = __nv; __nv };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        { let __old = flags; let __nv = (__old & ((((!((128 as u64)))) as u32))); flags = __nv; __nv };
        { let __old = flags; let __nv = (__old | ((((16 as u64)) as u32))); flags = __nv; __nv };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        { let __old = flags; let __nv = (__old | ((((64 as u64)) as u32))); flags = __nv; __nv };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        { let __old = flags; let __nv = (__old | ((((2 as u64)) as u32))); flags = __nv; __nv };
    }
    if (((((test_and_clear_bit((0 as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64))) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        { let __old = flags; let __nv = (__old | ((((4 as u64)) as u32))); flags = __nv; __nv };
    }
    if ((((*((*(drawobj)).context)).flags) & ((((131072 as i32)) as u32)))) != 0 {
        { let __old = flags; let __nv = (__old | ((((8 as u64)) as u32))); flags = __nv; __nv };
    }
    adreno_profile_process_results(adreno_dev);
    ret = (((*(gpudev)).ringbuffer_submitcmd).unwrap_unchecked())(adreno_dev, cmdobj, flags, time);
    if (!((ret) != 0)) {
        set_bit((0 as i64), (((((&raw mut (*((*(drawobj)).context)).r#priv)) as *mut u64)) as *mut u64));
        (*(cmdobj)).global_ts = (*(drawctxt)).internal_timestamp;
    }
    return ret;
}

// source line 360
unsafe extern "C" fn adreno_ringbuffer_wait_callback(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut r#priv: *mut core::ffi::c_void, mut result: i32) {
    let mut rb: *mut adreno_ringbuffer = (((*(group)).r#priv) as *mut adreno_ringbuffer);
    __wake_up((((&raw mut (*(rb)).ts_expire_waitq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 370
#[inline(always)]
unsafe extern "C" fn adreno_ringbuffer_check_timestamp(mut rb: *mut adreno_ringbuffer, mut timestamp: u32, mut r#type: i32) -> i32 {
    let mut adreno_dev: *mut adreno_device = (((((((rb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((6776 as u64)).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((1320u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device);
    let mut ts: u32 = 0 as u32;
    adreno_rb_readtimestamp(adreno_dev, ((rb) as *mut core::ffi::c_void), ((r#type) as u32), (((&raw mut (ts))) as *mut u32));
    return ((((timestamp_cmp(ts, timestamp)) >= ((0 as i32)))) as i32);
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ringbuffer_waittimestamp(mut rb: *mut adreno_ringbuffer, mut timestamp: u32, mut msecs: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut wait_time: u64 = 0 as u64;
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
                adreno_dev = (((((((rb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((6776 as u64)).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((1320u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device);
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                if ((msecs) == ((0 as u32))) {
                    return (if (adreno_ringbuffer_check_timestamp(rb, timestamp, (2 as i32))) != 0 { (0 as i32) } else { ((16 as i32)).wrapping_neg() });
                }
                ret = kgsl_add_event(device, (((&raw mut (*(rb)).events)) as *mut kgsl_event_group), timestamp, Some(adreno_ringbuffer_wait_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (ret) != 0 {
                    return ret;
                }
                mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                wait_time = msecs_to_jiffies(msecs);
                if (({ let mut __ret: i64 = ((wait_time) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (!(kgsl_event_pending(device, (((&raw mut (*(rb)).events)) as *mut kgsl_event_group), timestamp, Some(adreno_ringbuffer_wait_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))));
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
__ret__1 = ((wait_time) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(rb)).ts_expire_waitq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (!(kgsl_event_pending(device, (((&raw mut (*(rb)).events)) as *mut kgsl_event_group), timestamp, Some(adreno_ringbuffer_wait_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (!(kgsl_event_pending(device, (((&raw mut (*(rb)).events)) as *mut kgsl_event_group), timestamp, Some(adreno_ringbuffer_wait_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(rb)).ts_expire_waitq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) == ((0 as i64))) {
                    ret = ((110 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
                if (((!((ret) != 0))) && ((!((adreno_ringbuffer_check_timestamp(rb, timestamp, (2 as i32))) != 0)))) {
                    ret = ((11 as i32)).wrapping_neg();
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

