// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen8_preempt
// Source: qcom/opensource/graphics-kernel/adreno_gen8_preempt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t59_trace_adreno_preempt_done"]
    fn trace_adreno_preempt_done(cur_rb_id: u32, next_rb_id: u32, level: u32, gmu_ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t59_trace_adreno_preempt_trigger"]
    fn trace_adreno_preempt_trigger(cur_rb_id: u32, next_rb_id: u32, cntl: u32, gmu_ticks: u64);
}

// source line 18
unsafe extern "C" fn _update_wptr(mut adreno_dev: *mut adreno_device, mut reset_timer: bool, mut atomic: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(atomic)) {
        if (*(rb)).skip_inline_wptr {
            ret = gen8_fenced_write(adreno_dev, (((2055 as i32)) as u32), (*(rb)).wptr, (((1 as i32)) as u32));
            reset_timer = ((1 as i32)) != 0;
            (*(rb)).skip_inline_wptr = ((0 as i32)) != 0;
        }
    } else {
        let mut wptr: u32 = 0 as u32;
        kgsl_regread(device, (((2055 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
        if ((wptr) != ((*(rb)).wptr)) {
            kgsl_regwrite(device, (((2055 as i32)) as u32), (*(rb)).wptr);
            reset_timer = ((1 as i32)) != 0;
        }
    }
    if reset_timer {
        ((*(rb)).dispatch_q).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_drawobj_timeout)));
    }
    spin_unlock_irqrestore((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock), flags);
    if (!(atomic)) {
        if (ret) != 0 {
            gmu_core_fault_snapshot(device, (0 as u32));
            adreno_scheduler_fault(adreno_dev, (((128 as u64)) as u32));
        }
    }
}

// source line 68
unsafe extern "C" fn _power_collapse_set(mut adreno_dev: *mut adreno_device, mut val: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gmu_core_regwrite(device, (((128997 as i32)) as u32), (((if (((val) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
}

// source line 76
unsafe extern "C" fn _gen8_preemption_done(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    if (!(kgsl_state_is_awake(device))) {
        return;
    }
    kgsl_regread(device, (((2240 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if (((status) & ((((1 as i32)) as u32)))) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Preemption not complete: status=%X cur=%d R/W=%X/%X next=%d R/W=%X/%X\n\0".as_ptr()) as *const u8), status, (*((*(adreno_dev)).cur_rb)).id, adreno_get_rptr((*(adreno_dev)).cur_rb), (*((*(adreno_dev)).cur_rb)).wptr, (*((*(adreno_dev)).next_rb)).id, adreno_get_rptr((*(adreno_dev)).next_rb), (*((*(adreno_dev)).next_rb)).wptr);
 };
        adreno_scheduler_fault(adreno_dev, (((16 as u64)) as u32));
        return;
    }
    { let __lp = ((&raw mut ((*(adreno_dev)).preempt).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    timer_delete_sync((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    kgsl_regread(device, (((2251 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    trace_adreno_preempt_done((((*((*(adreno_dev)).cur_rb)).id) as u32), (((*((*(adreno_dev)).next_rb)).id) as u32), status, (0 as u64));
    (*(adreno_dev)).prev_rb = (*(adreno_dev)).cur_rb;
    (*(adreno_dev)).cur_rb = (*(adreno_dev)).next_rb;
    (*(adreno_dev)).next_rb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    _update_wptr(adreno_dev, ((1 as i32)) != 0, ((0 as i32)) != 0);
    mod_timer((((&raw mut ((*(adreno_dev)).dispatcher).timer)) as *mut timer_list), ((*((*(adreno_dev)).cur_rb)).dispatch_q).expires);
    adreno_set_preempt_state(adreno_dev, (0 as u32));
}

// source line 132
unsafe extern "C" fn _gen8_preemption_fault(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    if kgsl_state_is_awake(device) {
        kgsl_regread(device, (((2240 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        if (!((((status) & ((((1 as i32)) as u32)))) != 0)) {
            adreno_set_preempt_state(adreno_dev, (((5 as i32)) as u32));
            adreno_scheduler_queue(adreno_dev);
            return;
        }
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Preemption Fault: cur=%d R/W=0x%x/0x%x, next=%d R/W=0x%x/0x%x\n\0".as_ptr()) as *const u8), (*((*(adreno_dev)).cur_rb)).id, adreno_get_rptr((*(adreno_dev)).cur_rb), (*((*(adreno_dev)).cur_rb)).wptr, (*((*(adreno_dev)).next_rb)).id, adreno_get_rptr((*(adreno_dev)).next_rb), (*((*(adreno_dev)).next_rb)).wptr);
 };
    adreno_scheduler_fault(adreno_dev, (((16 as u64)) as u32));
}

// source line 165
unsafe extern "C" fn _gen8_preemption_worker(mut work: *mut work_struct) {
    let mut preempt: *mut adreno_preemption = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_preemption) };
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((preempt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((12856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if adreno_in_preempt_state(adreno_dev, (((3 as i32)) as u32)) {
        _gen8_preemption_fault(adreno_dev);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 183
unsafe extern "C" fn gen8_next_ringbuffer(mut adreno_dev: *mut adreno_device) -> *mut adreno_ringbuffer {
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut flags: u64 = 0 as u64;
    let mut i: u32 = 0 as u32;
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((((*(adreno_dev)).num_ringbuffers) as u32)))) { break '__kf_loop_1; }
            let mut empty: bool = false;
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            empty = adreno_rb_empty(rb);
            spin_unlock_irqrestore((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock), flags);
            if (!(empty)) {
                return rb;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_trigger(mut adreno_dev: *mut adreno_device, mut atomic: bool) {
    let mut gen8_core: *const adreno_gen8_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gen8_core);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu);
    let mut next: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut ttbr0: u64 = 0 as u64;
    let mut gpuaddr: u64 = 0 as u64;
    let mut contextidr: u32 = 0 as u32;
    let mut cntl: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut preempt: *mut adreno_preemption = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_preemption);
    '__lbl_err: {
        gen8_core = to_gen8_core(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
        preempt = (((&raw mut (*(adreno_dev)).preempt)) as *mut adreno_preemption);
        if (!(adreno_move_preempt_state(adreno_dev, (0 as u32), (((1 as i32)) as u32)))) {
            return;
        }
        next = gen8_next_ringbuffer(adreno_dev);
        if ((((next) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer)))) || (((next) == ((*(adreno_dev)).cur_rb)))) {
            if ((next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer))) {
                _update_wptr(adreno_dev, ((0 as i32)) != 0, atomic);
                mod_timer((((&raw mut ((*(adreno_dev)).dispatcher).timer)) as *mut timer_list), ((*((*(adreno_dev)).cur_rb)).dispatch_q).expires);
            }
            adreno_set_preempt_state(adreno_dev, (0 as u32));
            return;
        }
        timer_delete((((&raw mut ((*(adreno_dev)).dispatcher).timer)) as *mut timer_list));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(next)).preempt_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        kgsl_sharedmem_readq((((*(device)).scratch) as *const kgsl_memdesc), (((&raw mut (ttbr0))) as *mut u64), (((((((*(next)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((16 as u64))));
        kgsl_sharedmem_readl((((*(device)).scratch) as *const kgsl_memdesc), (((&raw mut (contextidr))) as *mut u32), (((((((*(next)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((24 as u64))));
        kgsl_sharedmem_writel((((*(next)).preemption_desc) as *const kgsl_memdesc), (24 as u64), (*(next)).wptr);
        spin_unlock_irqrestore((((&raw mut (*(next)).preempt_lock)) as *mut spinlock), flags);
        if kgsl_mmu_is_perprocess((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu)) {
            kgsl_sharedmem_writeq((((*(iommu)).smmu_info) as *const kgsl_memdesc), (8 as u64), ttbr0);
            kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (20 as u64), contextidr);
        }
        kgsl_sharedmem_readq((((*(preempt)).scratch) as *const kgsl_memdesc), (((&raw mut (gpuaddr))) as *mut u64), (((((*(next)).id) as u64)).wrapping_mul((8u64))));
        _power_collapse_set(adreno_dev, ((1 as i32)) != 0);
        if (gen8_fenced_write(adreno_dev, (((2243 as i32)) as u32), (((((*((*(next)).preemption_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32), (((2 as i32)) as u32))) != 0 {
            break '__lbl_err;
        }
        if (((!(atomic))) && ((gmu_core_dev_wait_for_active_transition(device)) != 0)) {
            break '__lbl_err;
        }
        if (gen8_fenced_write(adreno_dev, (((2244 as i32)) as u32), (((((((*((*(next)).preemption_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32), (((2 as i32)) as u32))) != 0 {
            break '__lbl_err;
        }
        if (gen8_fenced_write(adreno_dev, (((2245 as i32)) as u32), (((((*((*(next)).secure_preemption_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32), (((2 as i32)) as u32))) != 0 {
            break '__lbl_err;
        }
        if (gen8_fenced_write(adreno_dev, (((2246 as i32)) as u32), (((((((*((*(next)).secure_preemption_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32), (((2 as i32)) as u32))) != 0 {
            break '__lbl_err;
        }
        if (gen8_fenced_write(adreno_dev, (((2247 as i32)) as u32), ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32), (((2 as i32)) as u32))) != 0 {
            break '__lbl_err;
        }
        if (gen8_fenced_write(adreno_dev, (((2248 as i32)) as u32), ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32), (((2 as i32)) as u32))) != 0 {
            break '__lbl_err;
        }
        (*(adreno_dev)).next_rb = next;
        mod_timer((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((10000 as i32)) as u32)))));
        cntl = (((((*(preempt)).preempt_level) << (((6 as i32)) as u32))) | ((((1 as i32)) as u32)));
        if (*(preempt)).skipsaverestore {
            { let __old = cntl; let __nv = (__old | ((((512 as i32)) as u32))); cntl = __nv; __nv };
        }
        if (*(preempt)).usesgmem {
            { let __old = cntl; let __nv = (__old | ((((256 as i32)) as u32))); cntl = __nv; __nv };
        }
        trace_adreno_preempt_trigger((((*((*(adreno_dev)).cur_rb)).id) as u32), (((*((*(adreno_dev)).next_rb)).id) as u32), cntl, (0 as u64));
        adreno_set_preempt_state(adreno_dev, (((2 as i32)) as u32));
        if !((*(gen8_core)).qos_value).is_null() {
            kgsl_sharedmem_writel((((*(preempt)).scratch) as *const kgsl_memdesc), (32 as u64), (*((*(gen8_core)).qos_value).wrapping_offset(((*(next)).id) as isize)));
        }
        if (gen8_fenced_write(adreno_dev, (((2240 as i32)) as u32), cntl, (((2 as i32)) as u32))) != 0 {
            (*(adreno_dev)).next_rb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
            timer_delete((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
            break '__lbl_err;
        }
        return;
    } // label: err
    if (!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0)) {
        gmu_core_fault_snapshot(device, (0 as u32));
        adreno_scheduler_fault(adreno_dev, (((128 as u64)) as u32));
    } else {
        adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
    }
    adreno_set_preempt_state(adreno_dev, (0 as u32));
    _power_collapse_set(adreno_dev, ((0 as i32)) != 0);
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    if (!(adreno_move_preempt_state(adreno_dev, (((2 as i32)) as u32), (((4 as i32)) as u32)))) {
        return;
    }
    kgsl_regread(device, (((2240 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if (((status) & ((((1 as i32)) as u32)))) != 0 {
        { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"preempt interrupt with non-zero status: %X\n\0".as_ptr()) as *const u8), status);
 };
        adreno_set_preempt_state(adreno_dev, (((5 as i32)) as u32));
        adreno_scheduler_queue(adreno_dev);
        return;
    }
    { let __lp = ((&raw mut ((*(adreno_dev)).preempt).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    _power_collapse_set(adreno_dev, ((0 as i32)) != 0);
    timer_delete((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    kgsl_regread(device, (((2251 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    trace_adreno_preempt_done((((*((*(adreno_dev)).cur_rb)).id) as u32), (((*((*(adreno_dev)).next_rb)).id) as u32), status, (0 as u64));
    (*(adreno_dev)).prev_rb = (*(adreno_dev)).cur_rb;
    (*(adreno_dev)).cur_rb = (*(adreno_dev)).next_rb;
    (*(adreno_dev)).next_rb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    _update_wptr(adreno_dev, ((1 as i32)) != 0, ((1 as i32)) != 0);
    mod_timer((((&raw mut ((*(adreno_dev)).dispatcher).timer)) as *mut timer_list), ((*((*(adreno_dev)).cur_rb)).dispatch_q).expires);
    adreno_set_preempt_state(adreno_dev, (0 as u32));
    gen8_preemption_trigger(adreno_dev, ((1 as i32)) != 0);
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_prepare_postamble(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut preempt: *mut adreno_preemption = (((&raw mut (*(adreno_dev)).preempt)) as *mut adreno_preemption);
    let mut postamble: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut count: u32 = (0 as u32);
    postamble = ((((((*((*(device)).scratch)).hostptr) as *mut u8).wrapping_offset(((800 as u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    if !((*(gen8_core)).qos_value).is_null() {
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((66 as i32)) as u32), (((3 as i32)) as u32));
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((8 as i32)) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((*(((*(adreno_dev)).preempt).scratch)).gpuaddr).wrapping_add((32 as u64)))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((((*(((*(adreno_dev)).preempt).scratch)).gpuaddr).wrapping_add((32 as u64)))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    }
    (*(preempt)).postamble_bootup_len = count;
    if (!((*(adreno_dev)).perfcounter)) {
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type4_packet((((1097 as i32)) as u32), (((1 as i32)) as u32));
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type4_packet((((1512 as i32)) as u32), (((1 as i32)) as u32));
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((60 as i32)) as u32), (((6 as i32)) as u32));
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((3 as i32)) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((415 as i32)) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (0 as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
        (*(postamble).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (0 as u32);
    }
    (*(preempt)).postamble_len = count;
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_schedule(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return;
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if adreno_in_preempt_state(adreno_dev, (((5 as i32)) as u32)) {
        _gen8_preemption_done(adreno_dev);
    }
    gen8_preemption_trigger(adreno_dev, ((0 as i32)) != 0);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_pre_ibsubmit(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context, mut cmds: *mut u32) -> u32 {
    let mut cmds_orig: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_done: {
        cmds_orig = cmds;
        if (!(adreno_is_preemption_enabled(adreno_dev))) {
            return (0 as u32);
        }
        if test_and_set_bit((0 as i64), (((((&raw mut (*(rb)).flags)) as *mut u64)) as *mut u64)) {
            break '__lbl_done;
        }
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as u64)) as u32);
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((86 as i32)) as u32), (((12 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
        { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (0 as u64))) as isize); cmds = __nv; __nv };
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as i32)) as u32);
        { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (*((*(rb)).preemption_desc)).gpuaddr)) as isize); cmds = __nv; __nv };
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((2 as i32)) as u32);
        { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (*((*(rb)).secure_preemption_desc)).gpuaddr)) as isize); cmds = __nv; __nv };
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((4 as i32)) as u32);
        { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (*((*(rb)).perfcounter_save_restore_desc)).gpuaddr)) as isize); cmds = __nv; __nv };
    } // label: done
    if !(drawctxt).is_null() {
        { let __old = cmds; let __nv = __old.wrapping_offset((adreno_prepare_preib_preempt_scratch(adreno_dev, drawctxt, cmds)) as isize); cmds = __nv; __nv };
        { let __old = cmds; let __nv = __old.wrapping_offset((adreno_prepare_preib_postamble_scratch(adreno_dev, cmds)) as isize); cmds = __nv; __nv };
    }
    return ((((((((cmds) as usize as isize).wrapping_sub((cmds_orig) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
    0 as u32
}

// source line 569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_post_ibsubmit(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32) -> u32 {
    let mut index: u32 = (0 as u32);
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (0 as u32);
    }
    if !((*(adreno_dev)).cur_rb).is_null() {
        let mut dest: u64 = (((*(((*(adreno_dev)).preempt).scratch)).gpuaddr).wrapping_add((((((*((*(adreno_dev)).cur_rb)).id) as u64)).wrapping_mul((8u64)))));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((dest) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((dest) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
    }
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((3 as u64)) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((107 as i32)) as u32), (((4 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
    return index;
}

// source line 598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_start(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut i: u32 = 0 as u32;
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return;
    }
    adreno_set_preempt_state(adreno_dev, (0 as u32));
    if kgsl_mmu_is_perprocess((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu)) {
        kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (0 as u64), (((605245653 as u64)) as u32));
        kgsl_sharedmem_writeq((((*(iommu)).smmu_info) as *const kgsl_memdesc), (8 as u64), kgsl_mmu_pagetable_get_ttbr0(((*(device)).mmu).defaultpagetable));
        kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (16 as u64), (3737844653 as u32));
        kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (20 as u64), (0 as u32));
        kgsl_regwrite(device, (((2241 as i32)) as u32), (((((*((*(iommu)).smmu_info)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
        kgsl_regwrite(device, (((2242 as i32)) as u32), (((((((*((*(iommu)).smmu_info)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((((*(adreno_dev)).num_ringbuffers) as u32)))) { break '__kf_loop_1; }
            kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (20 as u64), (0 as u32));
            kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (24 as u64), (0 as u32));
            adreno_ringbuffer_set_pagetable(device, rb, ((*(device)).mmu).defaultpagetable);
            clear_bit((0 as i64), (((((&raw mut (*(rb)).flags)) as *mut u64)) as *mut u64));
        }
    }
}

// source line 644
unsafe extern "C" fn reset_rb_preempt_record(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer) {
    memset((*((*(rb)).preemption_desc)).hostptr, (0 as i32), (*((*(rb)).preemption_desc)).size);
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (0 as u64), (((2923011438 as u64)) as u32));
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (16 as u64), (((({ {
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
(12 as u64) } }) | ({ {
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
(512 as u64) } }))) as u32));
    kgsl_sharedmem_writeq((((*(rb)).preemption_desc) as *const kgsl_memdesc), (32 as u64), (((*((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64))))));
    kgsl_sharedmem_writeq((((*(rb)).preemption_desc) as *const kgsl_memdesc), (40 as u64), (*((*(rb)).buffer_desc)).gpuaddr);
    kgsl_sharedmem_writeq((((*(rb)).preemption_desc) as *const kgsl_memdesc), (56 as u64), (((*((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((4 as u64))))));
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_reset_preempt_records(mut adreno_dev: *mut adreno_device) {
    let mut i: i32 = 0 as i32;
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return;
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            reset_rb_preempt_record(adreno_dev, rb);
        }
    }
}

// source line 676
unsafe extern "C" fn gen8_preemption_ringbuffer_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut ctxt_record_size: u64 = (((13860864 as i32)) as u64);
    let mut ret: i32 = 0 as i32;
    if ((*(gen8_core)).ctxt_record_size) != 0 {
        ctxt_record_size = (*(gen8_core)).ctxt_record_size;
    }
    if (((*(rb)).id) == ((0 as i32))) {
        { let __old = ctxt_record_size; let __nv = __old.wrapping_sub((*((*(adreno_dev)).gpucore)).gmem_size); ctxt_record_size = __nv; __nv };
    }
    ret = adreno_allocate_global(device, (((&raw mut (*(rb)).preemption_desc)) as *mut *mut kgsl_memdesc), ctxt_record_size, (((16384 as i32)) as u32), (0 as u64), (((64 as u64)) as u32), ((b"preemption_desc\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_allocate_global(device, (((&raw mut (*(rb)).secure_preemption_desc)) as *mut *mut kgsl_memdesc), ctxt_record_size, (0 as u32), (8 as u64), (((64 as u64)) as u32), ((b"secure_preemption_desc\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_allocate_global(device, (((&raw mut (*(rb)).perfcounter_save_restore_desc)) as *mut *mut kgsl_memdesc), (((4096 as i32)) as u64), (0 as u32), (0 as u64), (((64 as u64)) as u32), ((b"perfcounter_save_restore_desc\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    reset_rb_preempt_record(adreno_dev, rb);
    return (0 as i32);
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_preemption_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut flags: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu);
    let mut preempt: *mut adreno_preemption = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_preemption);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut ret: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_done: {
        flags = (((if ((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0 { (64 as u64) } else { (0 as u64) })) as u32);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
        preempt = (((&raw mut (*(adreno_dev)).preempt)) as *mut adreno_preemption);
        if ((kgsl_mmu_get_mmutype(device)) != ((0 as u32))) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        {
            {
                __init_work((((&raw mut (*(preempt)).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(preempt)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(preempt)).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(preempt)).work)) as *mut work_struct))).func = Some(_gen8_preemption_worker);
            }
        }
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
                if !(((i) < ((((*(adreno_dev)).num_ringbuffers) as u32)))) { break '__kf_loop_1; }
                ret = gen8_preemption_ringbuffer_init(adreno_dev, rb);
                if (ret) != 0 {
                    break '__lbl_done;
                }
            }
        }
        ret = adreno_allocate_global(device, (((&raw mut (*(preempt)).scratch)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (0 as u64), flags, ((b"preempt_scratch\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            break '__lbl_done;
        }
        if kgsl_mmu_is_perprocess((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu)) {
            ret = adreno_allocate_global(device, (((&raw mut (*(iommu)).smmu_info)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (16777216 as u64), (((64 as u64)) as u32), ((b"smmu_info\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                break '__lbl_done;
            }
        }
        return (0 as i32);
    } // label: done
    clear_bit((((9 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    return ret;
    0 as i32
}

