// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen8_ringbuffer
// Source: qcom/opensource/graphics-kernel/adreno_gen8_ringbuffer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t60_trace_adreno_drawctxt_switch"]
    fn trace_adreno_drawctxt_switch(rb: *mut adreno_ringbuffer, newctx: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t60_trace_kgsl_issueibcmds"]
    fn trace_kgsl_issueibcmds(device: *mut kgsl_device, drawctxt_id: i32, numibs: u32, timestamp: i32, flags: i32, result: i32, r#type: u32);
}

// source line 14
unsafe extern "C" fn is_concurrent_binning(mut drawctxt: *mut adreno_context) -> bool {
    if (!(!(drawctxt).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (!((((((*(drawctxt)).base).flags) & ((((131072 as i32)) as u32)))) != 0));
}

// source line 22
unsafe extern "C" fn gen8_rb_pagetable_switch(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context, mut pagetable: *mut kgsl_pagetable, mut cmds: *mut u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ttbr0: u64 = kgsl_mmu_pagetable_get_ttbr0(pagetable);
    let mut count: i32 = (0 as i32);
    let mut id: u32 = (if !(drawctxt).is_null() { ((*(drawctxt)).base).id } else { (0 as u32) });
    if ((pagetable) == (((*(device)).mmu).defaultpagetable)) {
        return (0 as i32);
    }
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((83 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((((ttbr0) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((((((ttbr0) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = id;
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((5 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((*((*(device)).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((16 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((((*((*(device)).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((16 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((((ttbr0) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((((((ttbr0) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = id;
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((2147483649 as u64)) as u32);
    return count;
}

// source line 60
unsafe extern "C" fn gen8_rb_context_switch(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context) -> i32 {
    let mut pagetable: *mut kgsl_pagetable = adreno_drawctxt_get_pagetable(drawctxt);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut count: i32 = (0 as i32);
    let mut cmds: [u32; 63] = core::mem::zeroed::<[u32; 63]>();
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((2147483651 as u64)) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((31 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((15 as u64)) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((2147483649 as u64)) as u32);
    if ((adreno_drawctxt_get_pagetable((*(rb)).drawctxt_active)) != (pagetable)) {
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((3 as u64)) as u32);
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((1 as i32)) as u32));
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((38 as i32)) as u32);
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((2147483649 as u64)) as u32);
        if (!((*(adreno_dev)).perfcounter)) {
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type4_packet((((1097 as i32)) as u32), (((1 as i32)) as u32));
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type4_packet((((1512 as i32)) as u32), (((1 as i32)) as u32));
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
        }
        { let __old = count; let __nv = __old.wrapping_add(gen8_rb_pagetable_switch(adreno_dev, rb, drawctxt, pagetable, (((((((&raw mut (cmds))) as *mut u32)).wrapping_offset((count) as isize))) as *mut u32))); count = __nv; __nv };
        if (!((*(adreno_dev)).perfcounter)) {
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((60 as i32)) as u32), (((6 as i32)) as u32));
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((3 as i32)) as u32);
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((415 as i32)) as u32);
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (0 as u32);
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((1 as i32)) as u32);
            (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (0 as u32);
        }
    } else {
        let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
        let mut offset: u32 = (((((((163840 as i32)) as u32)).wrapping_add((((*(iommu)).cb0_offset) >> (((2 as i32)) as u32))))).wrapping_add((((13 as i32)) as u32)));
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type4_packet(offset, (((1 as i32)) as u32));
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((*(drawctxt)).base).id;
    }
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((783138543 as i32)) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((3 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((32 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((32 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((*(drawctxt)).base).id;
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((3 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((32 as u64)))) & ((((4294967295 as u32)) as u64)))) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((32 as u64)))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((*(drawctxt)).base).id;
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((49 as i32)) as u32);
    if (((((adreno_is_preemption_enabled(adreno_dev)) as i32)) != 0) && (!(((*(drawctxt)).base).user_ctxt_record).is_null())) {
        let mut gpuaddr: u64 = ((*(((*(drawctxt)).base).user_ctxt_record)).memdesc).gpuaddr;
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((86 as i32)) as u32), (((3 as i32)) as u32));
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((3 as i32)) as u32);
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    }
    return gen8_ringbuffer_addcmds(adreno_dev, rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context), (((1 as u64)) as u32), (((&raw mut (cmds))) as *mut u32), ((count) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_ringbuffer_submit(mut rb: *mut adreno_ringbuffer, mut time: *mut adreno_submit_time) -> i32 {
    let mut adreno_dev: *mut adreno_device = (((((((rb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((6776 as u64)).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((1320u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    adreno_get_submit_time(adreno_dev, rb, time);
    adreno_profile_submit_time(time);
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
    if adreno_in_preempt_state(adreno_dev, (0 as u32)) {
        if (((*(adreno_dev)).cur_rb) == (rb)) {
            ret = gen8_fenced_write(adreno_dev, (((2055 as i32)) as u32), (*(rb))._wptr, (((1 as i32)) as u32));
            (*(rb)).skip_inline_wptr = ((0 as i32)) != 0;
        }
    } else {
        if (((*(adreno_dev)).cur_rb) == (rb)) {
            (*(rb)).skip_inline_wptr = ((1 as i32)) != 0;
        }
    }
    (*(rb)).wptr = (*(rb))._wptr;
    spin_unlock_irqrestore((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock), flags);
    if (ret) != 0 {
        gmu_core_fault_snapshot(device, (0 as u32));
        adreno_scheduler_fault(adreno_dev, (((128 as u64)) as u32));
    }
    return ret;
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_ringbuffer_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    ret = adreno_allocate_global(device, (((&raw mut (*(device)).scratch)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (0 as u64), (((320 as u64)) as u32), ((b"scratch\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    (*(adreno_dev)).cur_rb = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer);
    if (!(adreno_preemption_feature_set(adreno_dev))) {
        (*(adreno_dev)).num_ringbuffers = (1 as i32);
        return adreno_ringbuffer_setup(adreno_dev, (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer), (0 as i32));
    }
    (*(adreno_dev)).num_ringbuffers = (((4 as u64)) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            let mut ret: i32 = adreno_ringbuffer_setup(adreno_dev, (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset((i) as isize))) as *mut adreno_ringbuffer), i);
            if (ret) != 0 {
                return ret;
            }
        }
    }
    timer_init_key((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list), Some(adreno_preemption_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    gen8_preemption_init(adreno_dev);
    return (0 as i32);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_ringbuffer_addcmds(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context, mut flags: u32, mut r#in: *mut u32, mut dwords: u32, mut timestamp: u32, mut time: *mut adreno_submit_time) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut size: u32 = (((((104 as i32)) as u32)).wrapping_add(dwords));
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut index: u32 = (0 as u32);
    let mut profile_gpuaddr: u64 = 0 as u64;
    let mut profile_dwords: u32 = 0 as u32;
    if adreno_drawctxt_detached(drawctxt) {
        return ((2 as i32)).wrapping_neg();
    }
    if ((adreno_gpu_fault(adreno_dev)) != ((0 as u32))) {
        return ((71 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(rb)).timestamp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if !(drawctxt).is_null() {
        (*(drawctxt)).internal_timestamp = (*(rb)).timestamp;
    }
    { let __old = flags; let __nv = (__old & ((((!((1 as u64)))) as u32))); flags = __nv; __nv };
    cmds = adreno_ringbuffer_allocspace(rb, size);
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((if !(drawctxt).is_null() { (787348174 as i32) } else { (787337229 as i32) })) as u32);
    { let __old = index; let __nv = __old.wrapping_add(gen8_preemption_pre_ibsubmit(adreno_dev, rb, drawctxt, ((((cmds).wrapping_offset((index) as isize))) as *mut u32))); index = __nv; __nv };
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((3 as u64)) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((101 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((257 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as u64)) as u32);
    profile_gpuaddr = adreno_profile_preib_processing(adreno_dev, drawctxt, (((&raw mut (profile_dwords))) as *mut u32));
    if (profile_gpuaddr) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((63 as i32)) as u32), (((3 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((profile_gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((profile_gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = profile_dwords;
    }
    if !(drawctxt).is_null() {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((3 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add(((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add(((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = timestamp;
    }
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(rb)).timestamp;
    if (((((flags) as u64)) & ((8 as u64)))) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((2281701376 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((102 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    }
    memcpy(((((((cmds).wrapping_offset((index) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((r#in) as *const core::ffi::c_void), ((((dwords) << (((2 as i32)) as u32))) as u64));
    { let __old = index; let __nv = __old.wrapping_add(dwords); index = __nv; __nv };
    profile_gpuaddr = adreno_profile_postib_processing(adreno_dev, drawctxt, (((&raw mut (dwords))) as *mut u32));
    if (profile_gpuaddr) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((63 as i32)) as u32), (((3 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((profile_gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((profile_gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = profile_dwords;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((18 as i32)) as u32), (0 as u32));
    }
    if is_concurrent_binning(drawctxt) {
        let mut addr: u64 = (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((8 as u64)))));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((2 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((134217777 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((addr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(rb)).timestamp;
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((20 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((addr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(rb)).timestamp;
    }
    if (!(!(drawctxt).is_null())) {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((2281701425 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(rb)).timestamp;
    } else {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((2281701425 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add(((((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add(((((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = timestamp;
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((134217777 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(rb)).timestamp;
    }
    if (((((flags) as u64)) & ((2 as u64)))) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((38 as i32)) as u32), (0 as u32));
    }
    if (((((flags) as u64)) & ((8 as u64)))) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((134217728 as u64)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((102 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((2147483648 as u64)) as u32);
    }
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((3 as u64)) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((101 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((256 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as u64)) as u32);
    { let __old = index; let __nv = __old.wrapping_add(gen8_preemption_post_ibsubmit(adreno_dev, ((((cmds).wrapping_offset((index) as isize))) as *mut u32))); index = __nv; __nv };
    { let __lp = ((&raw mut (*(rb))._wptr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((size).wrapping_sub(index))); *__lp = __nv; __nv };
    return gen8_ringbuffer_submit(rb, time);
}

// source line 434
unsafe extern "C" fn gen8_get_alwayson_counter(mut cmds: *mut u32, mut gpuaddr: u64) -> u32 {
    (*(cmds).wrapping_offset(((0 as i32)) as isize)) = cp_type7_packet((((62 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(((1 as i32)) as isize)) = (((1074268391 as i32)) as u32);
    (*(cmds).wrapping_offset(((2 as i32)) as isize)) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((3 as i32)) as isize)) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    return (((4 as i32)) as u32);
}

// source line 444
unsafe extern "C" fn gen8_get_alwayson_context(mut cmds: *mut u32, mut gpuaddr: u64) -> u32 {
    (*(cmds).wrapping_offset(((0 as i32)) as isize)) = cp_type7_packet((((62 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(((1 as i32)) as isize)) = (((1074268393 as i32)) as u32);
    (*(cmds).wrapping_offset(((2 as i32)) as isize)) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((3 as i32)) as isize)) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    return (((4 as i32)) as u32);
}

// source line 457
unsafe extern "C" fn gen8_get_user_profiling_ib(mut rb: *mut adreno_ringbuffer, mut cmdobj: *mut kgsl_drawobj_cmd, mut target_offset: u32, mut cmds: *mut u32) -> u64 {
    let mut offset: u32 = 0 as u32;
    let mut ib: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dwords: u32 = 0 as u32;
    if __kforge_is_err((((*(rb)).profile_desc) as *const core::ffi::c_void)) {
        return (0 as u64);
    }
    offset = (((*(rb)).profile_index).wrapping_mul((((16 as i32)) as u32)));
    ib = ((((((*((*(rb)).profile_desc)).hostptr) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    dwords = gen8_get_alwayson_counter(ib, (((*(cmdobj)).profiling_buffer_gpuaddr).wrapping_add(((target_offset) as u64))));
    (*(cmds).wrapping_offset(((0 as i32)) as isize)) = cp_type7_packet((((63 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(((1 as i32)) as isize)) = (((((((*((*(rb)).profile_desc)).gpuaddr).wrapping_add(((offset) as u64)))) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((*(rb)).profile_desc)).gpuaddr).wrapping_add(((offset) as u64)))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(((3 as i32)) as isize)) = dwords;
    (*(rb)).profile_index = (({ let __a: u64 = (((((*(rb)).profile_index).wrapping_add((((1 as i32)) as u32)))) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    return (((4 as i32)) as u64);
}

// source line 480
unsafe extern "C" fn gen8_drawctxt_switch(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if (((*(rb)).drawctxt_active) == (drawctxt)) {
        return (0 as i32);
    }
    if kgsl_context_detached((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) {
        return ((2 as i32)).wrapping_neg();
    }
    if (!((_kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) != 0)) {
        return ((2 as i32)).wrapping_neg();
    }
    ret = gen8_rb_context_switch(adreno_dev, rb, drawctxt);
    if (ret) != 0 {
        kgsl_context_put((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        return ret;
    }
    trace_adreno_drawctxt_switch(rb, drawctxt);
    adreno_put_drawctxt_on_timestamp(device, (*(rb)).drawctxt_active, rb, (*(rb)).timestamp);
    (*(rb)).drawctxt_active = drawctxt;
    return (0 as i32);
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_ringbuffer_submitcmd(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut flags: u32, mut time: *mut adreno_submit_time) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut ret: i32 = 0 as i32;
    let mut numibs: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
        drawctxt = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        rb = (*(drawctxt)).rb;
        ret = (0 as i32);
        numibs = (0 as i32);
        index = (0 as i32);
        if (!((((((flags) as u64)) & ((16 as u64)))) != 0)) {
            {
                tmp = (*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next;
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(tmp)).next; tmp = __v; __v }; }
                    if !((!((list_is_head(((tmp) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    { let __old = numibs; let __nv = (__old).wrapping_add(1); numibs = __nv; __old };
                }
            }
        }
        cmds = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((((((60 as i32)).wrapping_add(((numibs).wrapping_mul((5 as i32)))))) << (((2 as i32)) as u32))) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((((((60 as i32)).wrapping_add(((numibs).wrapping_mul((5 as i32)))))) << (((2 as i32)) as u32))) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        if (!(!(cmds).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((783149758 as i32)) as u32);
        if (((((flags) as u64)) & ((64 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((gen8_get_alwayson_counter(((((cmds).wrapping_offset((index) as isize))) as *mut u32), (((*((*(adreno_dev)).profile_buffer)).gpuaddr).wrapping_add((((((*(cmdobj)).profile_index) as u64)).wrapping_mul((32u64))))))) as i32)); index = __nv; __nv };
            { let __old = index; let __nv = __old.wrapping_add(((gen8_get_alwayson_context(((((cmds).wrapping_offset((index) as isize))) as *mut u32), (((*((*(adreno_dev)).profile_buffer)).gpuaddr).wrapping_add((((((((*(cmdobj)).profile_index) as u64)).wrapping_mul((32u64)))).wrapping_add((16 as u64))))))) as i32)); index = __nv; __nv };
        }
        if (((((flags) as u64)) & ((32 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((gen8_get_user_profiling_ib(rb, cmdobj, (((24 as u64)) as u32), ((((cmds).wrapping_offset((index) as isize))) as *mut u32))) as i32)); index = __nv; __nv };
        }
        if is_concurrent_binning(drawctxt) {
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((3 as u64)) as u32);
        }
        if (numibs) != 0 {
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((101 as i32)) as u32), (((1 as i32)) as u32));
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((13 as i32)) as u32);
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
                    if ((((((*(ib)).r#priv) & ((2 as u64)))) != 0) || (((((((*(ib)).flags) & ((((2 as u32)) as u64)))) != 0) && ((!((((((flags) as u64)) & ((128 as u64)))) != 0)))))) {
                        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((4 as i32)) as u32));
                    }
                    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((63 as i32)) as u32), (((3 as i32)) as u32));
                    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((*(ib)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
                    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*(ib)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
                    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*(ib)).size) >> (((2 as i32)) as u32))) & ((((1048575 as i32)) as u64)))) as u32);
                }
            }
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((101 as i32)) as u32), (((1 as i32)) as u32));
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((14 as i32)) as u32);
        }
        if is_concurrent_binning(drawctxt) {
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
            (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as u64)) as u32);
        }
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((24 as i32)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((25 as i32)) as u32);
        if (((((flags) as u64)) & ((64 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((gen8_get_alwayson_counter(((((cmds).wrapping_offset((index) as isize))) as *mut u32), (((*((*(adreno_dev)).profile_buffer)).gpuaddr).wrapping_add((((((((*(cmdobj)).profile_index) as u64)).wrapping_mul((32u64)))).wrapping_add((8 as u64))))))) as i32)); index = __nv; __nv };
            { let __old = index; let __nv = __old.wrapping_add(((gen8_get_alwayson_context(((((cmds).wrapping_offset((index) as isize))) as *mut u32), (((*((*(adreno_dev)).profile_buffer)).gpuaddr).wrapping_add((((((((*(cmdobj)).profile_index) as u64)).wrapping_mul((32u64)))).wrapping_add((24 as u64))))))) as i32)); index = __nv; __nv };
        }
        if (((((flags) as u64)) & ((32 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((gen8_get_user_profiling_ib(rb, cmdobj, (((32 as u64)) as u32), ((((cmds).wrapping_offset((index) as isize))) as *mut u32))) as i32)); index = __nv; __nv };
        }
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((717151917 as i32)) as u32);
        ret = gen8_drawctxt_switch(adreno_dev, rb, drawctxt);
        if (ret) != 0 {
            if ((((ret) != (((28 as i32)).wrapping_neg()))) && (((ret) != (((2 as i32)).wrapping_neg())))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to switch draw context: %d\n\0".as_ptr()) as *const u8), ret);
 };
            }
            break '__lbl_done;
        }
        adreno_drawobj_set_constraint(device, drawobj);
        ret = gen8_ringbuffer_addcmds(adreno_dev, (*(drawctxt)).rb, drawctxt, flags, cmds, ((index) as u32), (*(drawobj)).timestamp, time);
    } // label: done
    trace_kgsl_issueibcmds(device, ((((*(drawctxt)).base).id) as i32), ((numibs) as u32), (((*(drawobj)).timestamp) as i32), (((*(drawobj)).flags) as i32), ret, (*(drawctxt)).r#type);
    kvfree(((cmds) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

