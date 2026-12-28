// ===========================================================================
// LAYER 1: Module Core Logic — adreno_ioctl
// Source: qcom/opensource/graphics-kernel/adreno_ioctl.c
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
    pub static mut adreno_ioctl_funcs: [kgsl_ioctl; 6] = unsafe { { let mut __init: [kgsl_ioctl; 6] = core::mem::zeroed();
__init[0].cmd = (((3222538552 as u64)) as u32);
__init[0].func = Some(adreno_ioctl_perfcounter_get);
__init[1].cmd = (((1074792761 as u64)) as u32);
__init[1].func = Some(adreno_ioctl_perfcounter_put);
__init[2].cmd = (((3223324986 as u64)) as u32);
__init[2].func = Some(adreno_ioctl_perfcounter_query);
__init[3].cmd = (((3222800699 as u64)) as u32);
__init[3].func = Some(adreno_ioctl_perfcounter_read);
__init[4].cmd = (((3222800715 as u64)) as u32);
__init[4].func = Some(adreno_ioctl_preemption_counters_query);
__init[5].cmd = (((3223325024 as u64)) as u32);
__init[5].func = Some(adreno_ioctl_read_calibrated_ts);
__init } };
}
use __globals::adreno_ioctl_funcs;

// source line 16
unsafe extern "C" fn adreno_process_perfcounter_add(mut dev_priv: *mut kgsl_device_private, mut groupid: u32, mut countable: u32) -> i32 {
    let mut adreno_priv: *mut adreno_device_private = { {
}
(((((((dev_priv) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device_private) };
    let mut perfctr: *mut adreno_perfcounter_list_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_perfcounter_list_node);
    perfctr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut adreno_perfcounter_list_node);
    if (!(!(perfctr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(perfctr)).groupid = groupid;
    (*(perfctr)).countable = countable;
    list_add((((&raw mut (*(perfctr)).node)) as *mut list_head), (((&raw mut (*(adreno_priv)).perfcounter_list)) as *mut list_head));
    return (0 as i32);
}

// source line 39
unsafe extern "C" fn adreno_process_perfcounter_del(mut dev_priv: *mut kgsl_device_private, mut groupid: u32, mut countable: u32) -> i32 {
    let mut adreno_priv: *mut adreno_device_private = { {
}
(((((((dev_priv) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device_private) };
    let mut p: *mut adreno_perfcounter_list_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_perfcounter_list_node);
    {
        p = { {
}
((((((((*((((&raw mut (*(adreno_priv)).perfcounter_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_perfcounter_list_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_perfcounter_list_node = { {
}
(((((((((*(p)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_perfcounter_list_node) }; p = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(p)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(adreno_priv)).perfcounter_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(p)).groupid) == (groupid))) && ((((*(p)).countable) == (countable)))) {
                list_del((((&raw mut (*(p)).node)) as *mut list_head));
                kfree(((p) as *const core::ffi::c_void));
                return (0 as i32);
            }
        }
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ioctl_perfcounter_get(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut get: *mut kgsl_perfcounter_get = ((data) as *mut kgsl_perfcounter_get);
    let mut result: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    result = adreno_perfcntr_active_oob_get(adreno_dev);
    if (result) != 0 {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ((result) as i64);
    }
    result = adreno_perfcounter_get(adreno_dev, (*(get)).groupid, (*(get)).countable, (((&raw mut (*(get)).offset)) as *mut u32), (((&raw mut (*(get)).offset_hi)) as *mut u32), (0 as u32));
    if (!((result) != 0)) {
        result = adreno_process_perfcounter_add(dev_priv, (*(get)).groupid, (*(get)).countable);
        if (result) != 0 {
            adreno_perfcounter_put(adreno_dev, (*(get)).groupid, (*(get)).countable, (0 as u32));
        }
    }
    adreno_perfcntr_active_oob_put(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((result) as i64);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ioctl_perfcounter_put(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut put: *mut kgsl_perfcounter_put = ((data) as *mut kgsl_perfcounter_put);
    let mut result: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    result = adreno_process_perfcounter_del(dev_priv, (*(put)).groupid, (*(put)).countable);
    if (!((result) != 0)) {
        adreno_perfcounter_put(adreno_dev, (*(put)).groupid, (*(put)).countable, (0 as u32));
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((result) as i64);
}

// source line 121
unsafe extern "C" fn adreno_ioctl_perfcounter_query(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut adreno_dev: *mut adreno_device = { {
}
((((((((*(dev_priv)).device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut query: *mut kgsl_perfcounter_query = ((data) as *mut kgsl_perfcounter_query);
    return ((adreno_perfcounter_query_group(adreno_dev, (*(query)).groupid, (*(query)).countables, (*(query)).count, (((&raw mut (*(query)).max_counters)) as *mut u32))) as i64);
}

// source line 131
unsafe extern "C" fn adreno_ioctl_perfcounter_read(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut adreno_dev: *mut adreno_device = { {
}
((((((((*(dev_priv)).device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut read: *mut kgsl_perfcounter_read = ((data) as *mut kgsl_perfcounter_read);
    if (!((*(adreno_dev)).perfcounter)) {
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    return ((adreno_perfcounter_read_group(adreno_dev, (*(read)).reads, (*(read)).count)) as i64);
}

// source line 149
unsafe extern "C" fn adreno_ioctl_preemption_counters_query(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut adreno_dev: *mut adreno_device = { {
}
((((((((*(dev_priv)).device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut read: *mut kgsl_preemption_counters_query = ((data) as *mut kgsl_preemption_counters_query);
    let mut size_level: i32 = (64 as i32);
    let mut levels_to_copy: i32 = 0 as i32;
    if (((!((adreno_is_a5xx(adreno_dev)) != 0))) || ((!(adreno_is_preemption_enabled(adreno_dev))))) {
        return ((((95 as i32)).wrapping_neg()) as i64);
    }
    if (((*(read)).size_user) < (((size_level) as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    levels_to_copy = (({ let __a: u32 = (*(read)).size_user; let __b: u32 = ((size_level) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    levels_to_copy = { let mut __UNIQUE_ID_x__758: i32 = levels_to_copy;
let mut __UNIQUE_ID_y__759: i32 = (((4 as u64)) as i32);
(if ((__UNIQUE_ID_x__758) < (__UNIQUE_ID_y__759)) { __UNIQUE_ID_x__758 } else { __UNIQUE_ID_y__759 }) };
    if (copy_to_user({ (1 as i32);
(((*(read)).counters) as *mut core::ffi::c_void) }, (((*(((*(adreno_dev)).preempt).scratch)).hostptr) as *const core::ffi::c_void), ((((levels_to_copy).wrapping_mul(size_level))) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*(read)).max_priority_level = ((levels_to_copy) as u32);
    (*(read)).size_priority_level = ((size_level) as u32);
    return (0 as i64);
}

// source line 182
unsafe extern "C" fn adreno_ioctl_read_calibrated_ts(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut reads: *mut kgsl_read_calibrated_timestamps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_read_calibrated_timestamps);
    let mut flags: u64 = 0 as u64;
    let mut sources: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ts: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut start: u64 = 0 as u64;
    let mut samples: [u64; 3] = core::mem::zeroed::<[u64; 3]>();
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        adreno_dev = { {
}
((((((((*(dev_priv)).device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        reads = ((data) as *mut kgsl_read_calibrated_timestamps);
        sources = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        samples = { let mut __init: [u64; 3] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return ((((95 as i32)).wrapping_neg()) as i64);
        }
        if (((!(((*(reads)).count) != 0))) || ((((*(reads)).count) > ((((6 as i32)) as u32))))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        sources = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((*(reads)).count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((*(reads)).count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(sources).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((sources) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(reads)).sources) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((((*(reads)).count) as u64)).wrapping_mul((4u64))))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(reads)).count))) { break '__kf_loop_1; }
                if (((*(sources).wrapping_offset((i) as isize))) >= ((((3 as i32)) as u32))) {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
            }
        }
        ts = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((*(reads)).count) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((*(reads)).count) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u64);
        if (!(!(ts).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        {
            {
                (1 as i32);
                flags = arch_local_irq_save();
            }
        }
        start = ((ktime_to_ns(ktime_get_raw())) as u64);
        (*((((&raw mut (samples))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = adreno_read_cx_timer(adreno_dev);
        (*((((&raw mut (samples))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((ktime_to_ns(ktime_get())) as u64);
        (*((((&raw mut (samples))) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((ktime_to_ns(ktime_get_raw())) as u64);
        {
            {
                (1 as i32);
                {
                }
                arch_local_irq_restore(flags);
            }
        }
        (*(reads)).deviation = (((*((((&raw mut (samples))) as *mut u64)).wrapping_offset(((2 as i32)) as isize))).wrapping_sub(start));
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(reads)).count))) { break '__kf_loop_2; }
                (*(ts).wrapping_offset((i) as isize)) = (*((((&raw mut (samples))) as *mut u64)).wrapping_offset(((*(sources).wrapping_offset((i) as isize))) as isize));
            }
        }
        if (copy_to_user({ (1 as i32);
(((*(reads)).ts) as *mut core::ffi::c_void) }, ((ts) as *const core::ffi::c_void), (((((*(reads)).count) as u64)).wrapping_mul((8u64))))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
        }
    } // label: done
    kvfree(((ts) as *const core::ffi::c_void));
    kvfree(((sources) as *const core::ffi::c_void));
    return ((ret) as i64);
    0 as i64
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ioctl_helper(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut arg: u64, mut cmds: *const kgsl_ioctl, mut len: i32) -> i64 {
    let mut data: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            if ((((cmd) & ((((255 as i32)) as u32)))) == (((((*(cmds).wrapping_offset((i) as isize))).cmd) & ((((255 as i32)) as u32))))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (len)) {
        return ((((515 as i32)).wrapping_neg()) as i64);
    }
    if (((((((((((((*(cmds).wrapping_offset((i) as isize))).cmd) as u64)) > ((128u64)))) as i32)) >> (((16 as i32)) as u32))) & ((16383 as i32)))) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_ioctl_helper\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*((*(dev_priv)).device)).dev) as *const device), ((b"data too big for ioctl 0x%08x: %d/%zu\n\0".as_ptr()) as *const u8), cmd, ((((((*(cmds).wrapping_offset((i) as isize))).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32))), (128u64));
 };
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((((*(cmds).wrapping_offset((i) as isize))).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) != 0 {
        ret = kgsl_ioctl_copy_in(((*(cmds).wrapping_offset((i) as isize))).cmd, cmd, arg, (((&raw mut (data))) as *mut u8));
        if (ret) != 0 {
            return ret;
        }
    } else {
        memset((((((&raw mut (data))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    }
    ret = ((((*(cmds).wrapping_offset((i) as isize))).func).unwrap_unchecked())(dev_priv, cmd, (((((&raw mut (data))) as *mut u8)) as *mut core::ffi::c_void));
    if ((((ret) == ((0 as i64)))) && ((((((((*(cmds).wrapping_offset((i) as isize))).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) != 0)) {
        ret = kgsl_ioctl_copy_out(((*(cmds).wrapping_offset((i) as isize))).cmd, cmd, arg, (((&raw mut (data))) as *mut u8));
    }
    return ret;
}

// source line 308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ioctl(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut arg: u64) -> i64 {
    return adreno_ioctl_helper(dev_priv, cmd, arg, (((((&raw mut (adreno_ioctl_funcs))) as *mut kgsl_ioctl)) as *const kgsl_ioctl), (((6 as u64)) as i32));
}

