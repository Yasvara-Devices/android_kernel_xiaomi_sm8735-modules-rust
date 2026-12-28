// ===========================================================================
// LAYER 1: Module Core Logic — adreno_perfcounter
// Source: qcom/opensource/graphics-kernel/adreno_perfcounter.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
#[inline(always)]
unsafe extern "C" fn active_countable(mut countable: u32) -> i32 {
    return ((((((countable) != ((4294967295 as u32)))) && (((countable) != ((4294967294 as u32)))))) as i32);
}

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_restore(mut adreno_dev: *mut adreno_device) {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut counter: u32 = 0 as u32;
    let mut groupid: u32 = 0 as u32;
    if ((((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters)))) || ((!((*(adreno_dev)).perfcounter)))) {
        return;
    }
    {
        groupid = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = groupid; let __nv = (__old).wrapping_add(1); groupid = __nv; __old }; }
            if !(((groupid) < ((*(counters)).group_count))) { break '__kf_loop_1; }
            group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
            if (!(((*(group)).load).is_some())) {
                continue '__kf_loop_1;
            }
            {
                counter = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old }; }
                    if !(((counter) < ((*(group)).reg_count))) { break '__kf_loop_2; }
                    if (!((active_countable(((*((*(group)).regs).wrapping_offset((counter) as isize))).countable)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    (((*(group)).load).unwrap_unchecked())(adreno_dev, (((((*(group)).regs).wrapping_offset((counter) as isize))) as *mut adreno_perfcount_register));
                }
            }
        }
    }
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_save(mut adreno_dev: *mut adreno_device) {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut counter: u32 = 0 as u32;
    let mut groupid: u32 = 0 as u32;
    if ((((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters)))) || ((!((*(adreno_dev)).perfcounter)))) {
        return;
    }
    {
        groupid = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = groupid; let __nv = (__old).wrapping_add(1); groupid = __nv; __old }; }
            if !(((groupid) < ((*(counters)).group_count))) { break '__kf_loop_1; }
            group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
            {
                counter = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old }; }
                    if !(((counter) < ((*(group)).reg_count))) { break '__kf_loop_2; }
                    if (!((active_countable(((*((*(group)).regs).wrapping_offset((counter) as isize))).countable)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    if ((((*((*(group)).regs).wrapping_offset((counter) as isize))).load_bit) >= ((0 as i32))) {
                        ((*((*(group)).regs).wrapping_offset((counter) as isize))).value = (0 as u64);
                    }
                    ((*((*(group)).regs).wrapping_offset((counter) as isize))).value = ((((*((*(group)).regs).wrapping_offset((counter) as isize))).value).wrapping_add(adreno_perfcounter_read(adreno_dev, groupid, counter)));
                }
            }
        }
    }
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_start(mut adreno_dev: *mut adreno_device) {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    if ((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(counters)).group_count))) { break '__kf_loop_1; }
            group = (((((*(counters)).groups).wrapping_offset((i) as isize))) as *const adreno_perfcount_group);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(group)).reg_count))) { break '__kf_loop_2; }
                    if (!((active_countable(((*((*(group)).regs).wrapping_offset((j) as isize))).countable)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    adreno_perfcounter_enable(adreno_dev, i, j, ((*((*(group)).regs).wrapping_offset((j) as isize))).countable);
                }
            }
        }
    }
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_read_group(mut adreno_dev: *mut adreno_device, mut reads: *mut kgsl_perfcounter_read_group, mut count: u32) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut counters: *const adreno_perfcounters = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters);
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut list: *mut kgsl_perfcounter_read_group = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_perfcounter_read_group);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut irq_flags: u64 = 0 as u64;
    let mut ret__1: bool = false;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        counters = (*((*(adreno_dev)).gpucore)).perfcounters;
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_perfcounter_read_group);
        ret = (0 as i32);
        if ((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters))) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((reads) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_perfcounter_read_group)))) || (((count) == ((0 as u32)))))) || (((count) > ((((100 as i32)) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_perfcounter_read_group);
        if (!(!(list).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (copy_from_user(((list) as *mut core::ffi::c_void), ((reads) as *const core::ffi::c_void), (((16u64)).wrapping_mul(((count) as u64))))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        ret = adreno_perfcntr_active_oob_get(adreno_dev);
        if (ret) != 0 {
            mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
            break '__lbl_done;
        }
        {
            j = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < (count))) { break '__kf_loop_1; }
                ((*(list).wrapping_offset((j) as isize))).value = (0 as u64);
                if ((((*(list).wrapping_offset((j) as isize))).groupid) >= ((*(counters)).group_count)) {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                group = (((((*(counters)).groups).wrapping_offset((((*(list).wrapping_offset((j) as isize))).groupid) as isize))) as *const adreno_perfcount_group);
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(group)).reg_count))) { break '__kf_loop_2; }
                        if ((((*((*(group)).regs).wrapping_offset((i) as isize))).countable) == (((*(list).wrapping_offset((j) as isize))).countable)) {
                            if (!({ let mut ret__1: bool = ((1 as i32)) != 0;
if ((*((*((*(adreno_dev)).gpucore)).gpudev)).acquire_cp_semaphore).is_some() {
    {
        {
            (1 as i32);
            irq_flags = arch_local_irq_save();
        }
    }
    {
        __preempt_count_add((1 as i32));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
    ret__1 = (((*((*((*(adreno_dev)).gpucore)).gpudev)).acquire_cp_semaphore).unwrap_unchecked())(adreno_dev);
    if (!(ret__1)) {
        {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            if core::hint::unlikely(__preempt_count_dec_and_test()) {
                preempt_schedule();
            }
        }
        {
            {
                (1 as i32);
                {
                }
                arch_local_irq_restore(irq_flags);
            }
        }
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_perfcounter_read_group\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"Timed out waiting to acquire CP semaphore: status=0x%08x\n\0".as_ptr()) as *const u8), ((ret__1) as i32));
 };
            }
        }
    }
}
ret__1 })) {
                                ret = ((11 as i32)).wrapping_neg();
                                break '__kf_loop_2;
                            }
                            ((*(list).wrapping_offset((j) as isize))).value = adreno_perfcounter_read(adreno_dev, ((*(list).wrapping_offset((j) as isize))).groupid, i);
                            { {
    if ((*((*((*(adreno_dev)).gpucore)).gpudev)).release_cp_semaphore).is_some() {
        (((*((*((*(adreno_dev)).gpucore)).gpudev)).release_cp_semaphore).unwrap_unchecked())(adreno_dev);
        {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            if core::hint::unlikely(__preempt_count_dec_and_test()) {
                preempt_schedule();
            }
        }
        {
            {
                (1 as i32);
                {
                }
                arch_local_irq_restore(irq_flags);
            }
        }
    }
}
 };
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
        adreno_perfcntr_active_oob_put(adreno_dev);
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if ((ret) == ((0 as i32))) {
            if (copy_to_user(((reads) as *mut core::ffi::c_void), ((list) as *const core::ffi::c_void), (((16u64)).wrapping_mul(((count) as u64))))) != 0 {
                ret = ((14 as i32)).wrapping_neg();
            }
        }
    } // label: done
    kfree(((list) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_get_groupid(mut adreno_dev: *mut adreno_device, mut name: *const u8) -> i32 {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut i: i32 = 0 as i32;
    if ((((name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))) || (((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(counters)).group_count))) { break '__kf_loop_1; }
            group = (((((*(counters)).groups).wrapping_offset((i) as isize))) as *const adreno_perfcount_group);
            if (((*(group)).name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                continue '__kf_loop_1;
            }
            if ((((strlen(name)) == (strlen((*(group)).name)))) && (((strcmp((*(group)).name, name)) == ((0 as i32))))) {
                return i;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_get_name(mut adreno_dev: *mut adreno_device, mut groupid: u32) -> *const u8 {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    if ((((counters) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters)))) && (((groupid) < ((*(counters)).group_count)))) {
        return ((*((*(counters)).groups).wrapping_offset((groupid) as isize))).name;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_query_group(mut adreno_dev: *mut adreno_device, mut groupid: u32, mut countables: *mut u32, mut count: u32, mut max_counters: *mut u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut i: u32 = 0 as u32;
    let mut t: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    let mut buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(max_counters)) = (0 as u32);
    if ((((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters)))) || (((groupid) >= ((*(counters)).group_count)))) {
        return ((22 as i32)).wrapping_neg();
    }
    group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
    (*(max_counters)) = (*(group)).reg_count;
    if ((((countables) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) || (((count) == ((0 as u32))))) {
        return (0 as i32);
    }
    t = { let mut __UNIQUE_ID_x__758: u32 = (*(group)).reg_count;
let mut __UNIQUE_ID_y__759: u32 = count;
(if ((__UNIQUE_ID_x__758) < (__UNIQUE_ID_y__759)) { __UNIQUE_ID_x__758 } else { __UNIQUE_ID_y__759 }) };
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((t) as u64), (4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((t) as u64), (4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        return ((12 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (t))) { break '__kf_loop_1; }
            (*(buf).wrapping_offset((i) as isize)) = ((*((*(group)).regs).wrapping_offset((i) as isize))).countable;
        }
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (copy_to_user(((countables) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), (((4u64)).wrapping_mul(((t) as u64))))) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ret;
}

// source line 344
#[inline(always)]
unsafe extern "C" fn refcount_group(mut group: *const adreno_perfcount_group, mut reg: u32, mut flags: u32, mut lo: *mut u32, mut hi: *mut u32) {
    if (((flags) & ((((1 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut ((*((*(group)).regs).wrapping_offset((reg) as isize))).kernelcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut ((*((*(group)).regs).wrapping_offset((reg) as isize))).usercount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if !(lo).is_null() {
        (*(lo)) = ((*((*(group)).regs).wrapping_offset((reg) as isize))).offset;
    }
    if !(hi).is_null() {
        (*(hi)) = ((*((*(group)).regs).wrapping_offset((reg) as isize))).offset_hi;
    }
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_get(mut adreno_dev: *mut adreno_device, mut groupid: u32, mut countable: u32, mut offset: *mut u32, mut offset_hi: *mut u32, mut flags: u32) -> i32 {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut empty: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    let mut ret: i32 = (0 as i32);
    if !(offset).is_null() {
        (*(offset)) = (0 as u32);
    }
    if !(offset_hi).is_null() {
        (*(offset_hi)) = (0 as u32);
    }
    if ((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((groupid) >= ((*(counters)).group_count)) {
        return ((22 as i32)).wrapping_neg();
    }
    group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
    if ((((*(group)).flags) & ((1 as u64)))) != 0 {
        if ((countable) >= ((*(group)).reg_count)) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*((*(group)).regs).wrapping_offset((countable) as isize))).kernelcount) != ((0 as u32)))) || (((((*((*(group)).regs).wrapping_offset((countable) as isize))).usercount) != ((0 as u32))))) {
            refcount_group(group, countable, flags, offset, offset_hi);
            return (0 as i32);
        }
        empty = countable;
    } else {
        let mut i: u32 = 0 as u32;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(group)).reg_count))) { break '__kf_loop_1; }
                if ((((*((*(group)).regs).wrapping_offset((i) as isize))).countable) == (countable)) {
                    refcount_group(group, i, flags, offset, offset_hi);
                    return (0 as i32);
                } else {
                    if ((((*((*(group)).regs).wrapping_offset((i) as isize))).countable) == ((4294967295 as u32))) {
                        empty = i;
                    }
                }
            }
        }
    }
    if ((empty) == (((((1 as i32)).wrapping_neg()) as u32))) {
        return ((16 as i32)).wrapping_neg();
    }
    ((*((*(group)).regs).wrapping_offset((empty) as isize))).countable = countable;
    ret = adreno_perfcounter_enable(adreno_dev, groupid, empty, countable);
    if (ret) != 0 {
        if (!(((((*(group)).flags) & ((1 as u64)))) != 0)) {
            ((*((*(group)).regs).wrapping_offset((empty) as isize))).countable = (4294967295 as u32);
        }
        return ret;
    }
    if (!(((((*(group)).flags) & ((2 as u64)))) != 0)) {
        { let __lp = ((&raw mut (*(adreno_dev)).no_restore_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((flags) & ((((1 as i32)) as u32)))) != 0 {
        ((*((*(group)).regs).wrapping_offset((empty) as isize))).kernelcount = (((1 as i32)) as u32);
        ((*((*(group)).regs).wrapping_offset((empty) as isize))).usercount = (0 as u32);
    } else {
        ((*((*(group)).regs).wrapping_offset((empty) as isize))).kernelcount = (0 as u32);
        ((*((*(group)).regs).wrapping_offset((empty) as isize))).usercount = (((1 as i32)) as u32);
    }
    if !(offset).is_null() {
        (*(offset)) = ((*((*(group)).regs).wrapping_offset((empty) as isize))).offset;
    }
    if !(offset_hi).is_null() {
        (*(offset_hi)) = ((*((*(group)).regs).wrapping_offset((empty) as isize))).offset_hi;
    }
    return ret;
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_put(mut adreno_dev: *mut adreno_device, mut groupid: u32, mut countable: u32, mut flags: u32) -> i32 {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    if ((((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters)))) || (((groupid) >= ((*(counters)).group_count)))) {
        return ((22 as i32)).wrapping_neg();
    }
    group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(group)).reg_count))) { break '__kf_loop_1; }
            if ((((*((*(group)).regs).wrapping_offset((i) as isize))).countable) == (countable)) {
                if (((((flags) & ((((1 as i32)) as u32)))) != 0) && (((((*((*(group)).regs).wrapping_offset((i) as isize))).kernelcount) > ((0 as u32))))) {
                    { let __lp = ((&raw mut ((*((*(group)).regs).wrapping_offset((i) as isize))).kernelcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                } else {
                    if ((((*((*(group)).regs).wrapping_offset((i) as isize))).usercount) > ((0 as u32))) {
                        { let __lp = ((&raw mut ((*((*(group)).regs).wrapping_offset((i) as isize))).usercount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    } else {
                        break '__kf_loop_1;
                    }
                }
                if ((((((*((*(group)).regs).wrapping_offset((i) as isize))).kernelcount) == ((0 as u32)))) && (((((*((*(group)).regs).wrapping_offset((i) as isize))).usercount) == ((0 as u32))))) {
                    if (!(((((*(group)).flags) & ((2 as u64)))) != 0)) {
                        { let __lp = ((&raw mut (*(adreno_dev)).no_restore_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                    if ((*(gpudev)).perfcounter_remove).is_some() {
                        ret = (((*(gpudev)).perfcounter_remove).unwrap_unchecked())(adreno_dev, (((((*(group)).regs).wrapping_offset((i) as isize))) as *mut adreno_perfcount_register), groupid);
                    }
                    if (!((ret) != 0)) {
                        ((*((*(group)).regs).wrapping_offset((i) as isize))).countable = (4294967295 as u32);
                    }
                }
                return ret;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 549
unsafe extern "C" fn adreno_perfcounter_enable(mut adreno_dev: *mut adreno_device, mut groupid: u32, mut counter: u32, mut countable: u32) -> i32 {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    if ((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((groupid) >= ((*(counters)).group_count)) {
        return ((22 as i32)).wrapping_neg();
    }
    group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
    if ((counter) >= ((*(group)).reg_count)) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(group)).enable).unwrap_unchecked())(adreno_dev, group, counter, countable);
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_perfcounter_read(mut adreno_dev: *mut adreno_device, mut groupid: u32, mut counter: u32) -> u64 {
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    if ((counters) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters))) {
        return (0 as u64);
    }
    if ((groupid) >= ((*(counters)).group_count)) {
        return (0 as u64);
    }
    group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
    if ((counter) >= ((*(group)).reg_count)) {
        return (0 as u64);
    }
    return (((*(group)).read).unwrap_unchecked())(adreno_dev, group, counter);
}

