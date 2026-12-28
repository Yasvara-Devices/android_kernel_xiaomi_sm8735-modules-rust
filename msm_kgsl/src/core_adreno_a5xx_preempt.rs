// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a5xx_preempt
// Source: qcom/opensource/graphics-kernel/adreno_a5xx_preempt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t23_trace_adreno_preempt_done"]
    fn trace_adreno_preempt_done(cur_rb_id: u32, next_rb_id: u32, level: u32, gmu_ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t23_trace_adreno_preempt_trigger"]
    fn trace_adreno_preempt_trigger(cur_rb_id: u32, next_rb_id: u32, cntl: u32, gmu_ticks: u64);
}

// source line 18
unsafe extern "C" fn _update_wptr(mut adreno_dev: *mut adreno_device, mut reset_timer: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    let mut wptr: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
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
    kgsl_regread(device, (((2055 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
    if ((wptr) != ((*(rb)).wptr)) {
        kgsl_regwrite(device, (((2055 as i32)) as u32), (*(rb)).wptr);
        reset_timer = ((1 as i32)) != 0;
    }
    if reset_timer {
        ((*(rb)).dispatch_q).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_drawobj_timeout)));
    }
    spin_unlock_irqrestore((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock), flags);
}

// source line 45
unsafe extern "C" fn _a5xx_preemption_done(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    if (!(kgsl_state_is_awake(device))) {
        return;
    }
    kgsl_regread(device, (((2107 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if ((status) != ((0 as u32))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Preemption not complete: status=%X cur=%d R/W=%X/%X next=%d R/W=%X/%X\n\0".as_ptr()) as *const u8), status, (*((*(adreno_dev)).cur_rb)).id, adreno_get_rptr((*(adreno_dev)).cur_rb), (*((*(adreno_dev)).cur_rb)).wptr, (*((*(adreno_dev)).next_rb)).id, adreno_get_rptr((*(adreno_dev)).next_rb), (*((*(adreno_dev)).next_rb)).wptr);
 };
        adreno_scheduler_fault(adreno_dev, (((16 as u64)) as u32));
        return;
    }
    timer_delete_sync((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    trace_adreno_preempt_done((((*((*(adreno_dev)).cur_rb)).id) as u32), (((*((*(adreno_dev)).next_rb)).id) as u32), (0 as u32), (0 as u64));
    (*(adreno_dev)).prev_rb = (*(adreno_dev)).cur_rb;
    (*(adreno_dev)).cur_rb = (*(adreno_dev)).next_rb;
    (*(adreno_dev)).next_rb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    _update_wptr(adreno_dev, ((1 as i32)) != 0);
    mod_timer((((&raw mut ((*(adreno_dev)).dispatcher).timer)) as *mut timer_list), ((*((*(adreno_dev)).cur_rb)).dispatch_q).expires);
    adreno_set_preempt_state(adreno_dev, (0 as u32));
}

// source line 96
unsafe extern "C" fn _a5xx_preemption_fault(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    if kgsl_state_is_awake(device) {
        kgsl_regread(device, (((2107 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        if ((status) == ((0 as u32))) {
            adreno_set_preempt_state(adreno_dev, (((5 as i32)) as u32));
            adreno_scheduler_queue(adreno_dev);
            return;
        }
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Preemption timed out: cur=%d R/W=%X/%X, next=%d R/W=%X/%X\n\0".as_ptr()) as *const u8), (*((*(adreno_dev)).cur_rb)).id, adreno_get_rptr((*(adreno_dev)).cur_rb), (*((*(adreno_dev)).cur_rb)).wptr, (*((*(adreno_dev)).next_rb)).id, adreno_get_rptr((*(adreno_dev)).next_rb), (*((*(adreno_dev)).next_rb)).wptr);
 };
    adreno_scheduler_fault(adreno_dev, (((16 as u64)) as u32));
}

// source line 129
unsafe extern "C" fn _a5xx_preemption_worker(mut work: *mut work_struct) {
    let mut preempt: *mut adreno_preemption = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_preemption) };
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((preempt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((12856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if adreno_in_preempt_state(adreno_dev, (((3 as i32)) as u32)) {
        _a5xx_preemption_fault(adreno_dev);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 147
unsafe extern "C" fn a5xx_next_ringbuffer(mut adreno_dev: *mut adreno_device) -> *mut adreno_ringbuffer {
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

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_preemption_trigger(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    let mut next: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut ttbr0: u64 = 0 as u64;
    let mut contextidr: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    if (!(adreno_move_preempt_state(adreno_dev, (0 as u32), (((1 as i32)) as u32)))) {
        return;
    }
    next = a5xx_next_ringbuffer(adreno_dev);
    if ((((next) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer)))) || (((next) == ((*(adreno_dev)).cur_rb)))) {
        if ((next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer))) {
            _update_wptr(adreno_dev, ((0 as i32)) != 0);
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
    kgsl_sharedmem_writel((((*(next)).preemption_desc) as *const kgsl_memdesc), (20 as u64), (*(next)).wptr);
    spin_unlock_irqrestore((((&raw mut (*(next)).preempt_lock)) as *mut spinlock), flags);
    if kgsl_mmu_is_perprocess((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu)) {
        kgsl_sharedmem_writeq((((*(iommu)).smmu_info) as *const kgsl_memdesc), (8 as u64), ttbr0);
        kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (20 as u64), contextidr);
    }
    kgsl_regwrite(device, (((2108 as i32)) as u32), (((((*((*(next)).preemption_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2109 as i32)) as u32), (((((((*((*(next)).preemption_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    (*(adreno_dev)).next_rb = next;
    mod_timer((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((10000 as i32)) as u32)))));
    trace_adreno_preempt_trigger((((*((*(adreno_dev)).cur_rb)).id) as u32), (((*((*(adreno_dev)).next_rb)).id) as u32), (((1 as i32)) as u32), (0 as u64));
    adreno_set_preempt_state(adreno_dev, (((2 as i32)) as u32));
    kgsl_regwrite(device, (((2107 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_preempt_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    if (!(adreno_move_preempt_state(adreno_dev, (((2 as i32)) as u32), (((4 as i32)) as u32)))) {
        return;
    }
    kgsl_regread(device, (((2107 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if ((status) != ((0 as u32))) {
        { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"preempt interrupt with non-zero status: %X\n\0".as_ptr()) as *const u8), status);
 };
        adreno_set_preempt_state(adreno_dev, (((5 as i32)) as u32));
        adreno_scheduler_queue(adreno_dev);
        return;
    }
    timer_delete((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    trace_adreno_preempt_done((((*((*(adreno_dev)).cur_rb)).id) as u32), (((*((*(adreno_dev)).next_rb)).id) as u32), (0 as u32), (0 as u64));
    (*(adreno_dev)).prev_rb = (*(adreno_dev)).cur_rb;
    (*(adreno_dev)).cur_rb = (*(adreno_dev)).next_rb;
    (*(adreno_dev)).next_rb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    _update_wptr(adreno_dev, ((1 as i32)) != 0);
    mod_timer((((&raw mut ((*(adreno_dev)).dispatcher).timer)) as *mut timer_list), ((*((*(adreno_dev)).cur_rb)).dispatch_q).expires);
    adreno_set_preempt_state(adreno_dev, (0 as u32));
    a5xx_preemption_trigger(adreno_dev);
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_preemption_schedule(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return;
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if adreno_in_preempt_state(adreno_dev, (((5 as i32)) as u32)) {
        _a5xx_preemption_done(adreno_dev);
    }
    a5xx_preemption_trigger(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_preemption_pre_ibsubmit(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context, mut cmds: *mut u32) -> u32 {
    let mut cmds_orig: *mut u32 = cmds;
    let mut gpuaddr: u64 = (*((*(rb)).preemption_desc)).gpuaddr;
    let mut preempt_style: u32 = (0 as u32);
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (0 as u32);
    }
    if !(drawctxt).is_null() {
        if (((((*(drawctxt)).base).flags) & ((((131072 as i32)) as u32)))) != 0 {
            preempt_style = (((1 as i32)) as u32);
        } else {
            preempt_style = (({ {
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
((((((((*(drawctxt)).base).flags) & ((((234881024 as i32)) as u32)))) >> (((25 as i32)) as u32))) as i32) } }) as u32);
        }
    }
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((105 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((if ((preempt_style) == ((((2 as i32)) as u32))) { (2 as i32) } else { (0 as i32) })) as u32);
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (0 as i32))) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type4_packet((((2110 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type4_packet((((2111 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (1 as i32))) as isize); cmds = __nv; __nv };
    if ((preempt_style) == ((((2 as i32)) as u32))) {
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((106 as i32)) as u32), (((1 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as i32)) as u32);
    } else {
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((106 as i32)) as u32), (((1 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    }
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((28 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((2 as i32)) as u32);
    return ((((((((cmds) as usize as isize).wrapping_sub((cmds_orig) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_preemption_post_ibsubmit(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32) -> u32 {
    let mut dwords: i32 = (0 as i32);
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (0 as u32);
    }
    (*(cmds).wrapping_offset(({ let __old = dwords; let __nv = (__old).wrapping_add(1); dwords = __nv; __old }) as isize)) = cp_type7_packet((((107 as i32)) as u32), (((4 as i32)) as u32));
    { let __old = dwords; let __nv = __old.wrapping_add(((cp_gpuaddr(adreno_dev, ((((cmds).wrapping_offset((dwords) as isize))) as *mut u32), (0 as u64))) as i32)); dwords = __nv; __nv };
    (*(cmds).wrapping_offset(({ let __old = dwords; let __nv = (__old).wrapping_add(1); dwords = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = dwords; let __nv = (__old).wrapping_add(1); dwords = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    return ((dwords) as u32);
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_preemption_start(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut i: u32 = 0 as u32;
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return;
    }
    adreno_set_preempt_state(adreno_dev, (0 as u32));
    if kgsl_mmu_is_perprocess((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu)) {
        kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (0 as u64), (((907595171 as u64)) as u32));
        kgsl_sharedmem_writeq((((*(iommu)).smmu_info) as *const kgsl_memdesc), (8 as u64), kgsl_mmu_pagetable_get_ttbr0(((*(device)).mmu).defaultpagetable));
        kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (16 as u64), (3737844653 as u32));
        kgsl_sharedmem_writel((((*(iommu)).smmu_info) as *const kgsl_memdesc), (20 as u64), (0 as u32));
        kgsl_regwrite(device, (((2112 as i32)) as u32), (((((*((*(iommu)).smmu_info)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
        kgsl_regwrite(device, (((2113 as i32)) as u32), (((((((*((*(iommu)).smmu_info)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((((*(adreno_dev)).num_ringbuffers) as u32)))) { break '__kf_loop_1; }
            kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (16 as u64), (0 as u32));
            kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (20 as u64), (0 as u32));
            adreno_ringbuffer_set_pagetable(device, rb, ((*(device)).mmu).defaultpagetable);
        }
    }
}

// source line 463
unsafe extern "C" fn a5xx_preemption_ringbuffer_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut counteraddr: u64) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if IS_ERR_OR_NULL((((*(rb)).preemption_desc) as *const core::ffi::c_void)) {
        (*(rb)).preemption_desc = kgsl_allocate_global(device, (((65536 as i32)) as u64), (((16384 as i32)) as u32), (0 as u64), (((64 as u64)) as u32), ((b"preemption_desc\0".as_ptr()) as *const u8));
    }
    if __kforge_is_err((((*(rb)).preemption_desc) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*(rb)).preemption_desc) as *const core::ffi::c_void))) as i32);
    }
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (0 as u64), (((667204348 as u64)) as u32));
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (4 as u64), (0 as u32));
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (8 as u64), (0 as u32));
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (12 as u64), (((134218252 as i32)) as u32));
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (16 as u64), (0 as u32));
    kgsl_sharedmem_writel((((*(rb)).preemption_desc) as *const kgsl_memdesc), (20 as u64), (0 as u32));
    kgsl_sharedmem_writeq((((*(rb)).preemption_desc) as *const kgsl_memdesc), (24 as u64), (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64))))));
    kgsl_sharedmem_writeq((((*(rb)).preemption_desc) as *const kgsl_memdesc), (32 as u64), (*((*(rb)).buffer_desc)).gpuaddr);
    kgsl_sharedmem_writeq((((*(rb)).preemption_desc) as *const kgsl_memdesc), (40 as u64), counteraddr);
    return (0 as i32);
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_preemption_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    let mut preempt: *mut adreno_preemption = (((&raw mut (*(adreno_dev)).preempt)) as *mut adreno_preemption);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut ret: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut addr: u64 = 0 as u64;
    if ((kgsl_mmu_get_mmutype(device)) != ((0 as u32))) {
        return ((19 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(preempt)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(preempt)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(preempt)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(preempt)).work)) as *mut work_struct))).func = Some(_a5xx_preemption_worker);
        }
    }
    if IS_ERR_OR_NULL((((*(preempt)).scratch) as *const core::ffi::c_void)) {
        (*(preempt)).scratch = kgsl_allocate_global(device, (((((*(adreno_dev)).num_ringbuffers).wrapping_mul((64 as i32)))) as u64), (0 as u32), (0 as u64), (0 as u32), ((b"preemption_counters\0".as_ptr()) as *const u8));
    }
    ret = PTR_ERR_OR_ZERO((((*(preempt)).scratch) as *const core::ffi::c_void));
    if (ret) != 0 {
        return ret;
    }
    addr = (*((*(preempt)).scratch)).gpuaddr;
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((((*(adreno_dev)).num_ringbuffers) as u32)))) { break '__kf_loop_1; }
            ret = a5xx_preemption_ringbuffer_init(adreno_dev, rb, addr);
            if (ret) != 0 {
                return ret;
            }
            { let __old = addr; let __nv = __old.wrapping_add((((64 as i32)) as u64)); addr = __nv; __nv };
        }
    }
    if (((((kgsl_mmu_is_perprocess((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))) as i32)) != 0) && ((((IS_ERR_OR_NULL((((*(iommu)).smmu_info) as *const core::ffi::c_void))) as i32)) != 0)) {
        (*(iommu)).smmu_info = kgsl_allocate_global(device, (4096 as u64), (0 as u32), (16777216 as u64), (((64 as u64)) as u32), ((b"smmu_info\0".as_ptr()) as *const u8));
    }
    if __kforge_is_err((((*(iommu)).smmu_info) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*(iommu)).smmu_info) as *const core::ffi::c_void))) as i32);
    }
    set_bit((((9 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

