// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a5xx_ringbuffer
// Source: qcom/opensource/graphics-kernel/adreno_a5xx_ringbuffer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t24_trace_adreno_drawctxt_switch"]
    fn trace_adreno_drawctxt_switch(rb: *mut adreno_ringbuffer, newctx: *mut adreno_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t24_trace_kgsl_issueibcmds"]
    fn trace_kgsl_issueibcmds(device: *mut kgsl_device, drawctxt_id: i32, numibs: u32, timestamp: i32, flags: i32, result: i32, r#type: u32);
}

// source line 14
unsafe extern "C" fn a5xx_rb_pagetable_switch(mut device: *mut kgsl_device, mut drawctxt: *mut adreno_context, mut rb: *mut adreno_ringbuffer, mut pagetable: *mut kgsl_pagetable, mut cmds: *mut u32) -> i32 {
    let mut ttbr0: u64 = kgsl_mmu_pagetable_get_ttbr0(pagetable);
    let mut id: u32 = (if !(drawctxt).is_null() { ((*(drawctxt)).base).id } else { (0 as u32) });
    if ((pagetable) == (((*(device)).mmu).defaultpagetable)) {
        return (0 as i32);
    }
    (*(cmds).wrapping_offset(((0 as i32)) as isize)) = cp_type7_packet((((83 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(((1 as i32)) as isize)) = ((((ttbr0) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((2 as i32)) as isize)) = ((((((ttbr0) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(((3 as i32)) as isize)) = id;
    (*(cmds).wrapping_offset(((4 as i32)) as isize)) = cp_type7_packet((((38 as i32)) as u32), (0 as u32));
    (*(cmds).wrapping_offset(((5 as i32)) as isize)) = cp_type7_packet((((19 as i32)) as u32), (0 as u32));
    (*(cmds).wrapping_offset(((6 as i32)) as isize)) = cp_type4_packet((((2097 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(((7 as i32)) as isize)) = (((1 as i32)) as u32);
    (*(cmds).wrapping_offset(((8 as i32)) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((5 as i32)) as u32));
    (*(cmds).wrapping_offset(((9 as i32)) as isize)) = (((((((*((*(device)).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((16 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((10 as i32)) as isize)) = (((((((((*((*(device)).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((16 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(((11 as i32)) as isize)) = ((((ttbr0) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((12 as i32)) as isize)) = ((((((ttbr0) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(((13 as i32)) as isize)) = id;
    (*(cmds).wrapping_offset(((14 as i32)) as isize)) = cp_type7_packet((((38 as i32)) as u32), (0 as u32));
    (*(cmds).wrapping_offset(((15 as i32)) as isize)) = cp_type7_packet((((19 as i32)) as u32), (0 as u32));
    (*(cmds).wrapping_offset(((16 as i32)) as isize)) = cp_type4_packet((((2097 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(((17 as i32)) as isize)) = (0 as u32);
    return (18 as i32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_ringbuffer_submit(mut rb: *mut adreno_ringbuffer, mut time: *mut adreno_submit_time, mut sync: bool) -> i32 {
    let mut adreno_dev: *mut adreno_device = (((((((rb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((6776 as u64)).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((1320u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut flags: u64 = 0 as u64;
    adreno_get_submit_time(adreno_dev, rb, time);
    adreno_profile_submit_time(time);
    if sync {
        let mut cmds: *mut u32 = adreno_ringbuffer_allocspace(rb, (((3 as i32)) as u32));
        if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
        }
        (*(cmds).wrapping_offset(((0 as i32)) as isize)) = cp_type7_packet((((98 as i32)) as u32), (((2 as i32)) as u32));
        (*(cmds).wrapping_offset(((1 as i32)) as isize)) = (((((((*((*(device)).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((*(device)).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    }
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
            kgsl_regwrite(device, (((2055 as i32)) as u32), (*(rb))._wptr);
        }
    }
    (*(rb)).wptr = (*(rb))._wptr;
    spin_unlock_irqrestore((((&raw mut (*(rb)).preempt_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_ringbuffer_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut i: i32 = 0 as i32;
    if IS_ERR_OR_NULL((((*(device)).scratch) as *const core::ffi::c_void)) {
        (*(device)).scratch = kgsl_allocate_global(device, (4096 as u64), (0 as u32), (0 as u64), (((320 as u64)) as u32), ((b"scratch\0".as_ptr()) as *const u8));
    }
    if __kforge_is_err((((*(device)).scratch) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*(device)).scratch) as *const core::ffi::c_void))) as i32);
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
    a5xx_preemption_init(adreno_dev);
    return (0 as i32);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_ringbuffer_addcmds(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context, mut flags: u32, mut r#in: *mut u32, mut dwords: u32, mut timestamp: u32, mut time: *mut adreno_submit_time) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    static mut sequence: u32 = 0 as u32;
    let mut size: u32 = (((((64 as i32)) as u32)).wrapping_add(dwords));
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
    cmds = adreno_ringbuffer_allocspace(rb, size);
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((if !(drawctxt).is_null() { (787348174 as i32) } else { (787337229 as i32) })) as u32);
    { let __old = index; let __nv = __old.wrapping_add(a5xx_preemption_pre_ibsubmit(adreno_dev, rb, drawctxt, ((((cmds).wrapping_offset((index) as isize))) as *mut u32))); index = __nv; __nv };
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
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((102 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    }
    if (((((flags) as u64)) & ((1 as u64)))) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((95 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
    }
    memcpy(((((((cmds).wrapping_offset((index) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((r#in) as *const core::ffi::c_void), ((((dwords) << (((2 as i32)) as u32))) as u64));
    { let __old = index; let __nv = __old.wrapping_add(dwords); index = __nv; __nv };
    if (((((flags) as u64)) & ((1 as u64)))) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((95 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    }
    profile_gpuaddr = adreno_profile_postib_processing(adreno_dev, drawctxt, (((&raw mut (profile_dwords))) as *mut u32));
    if (profile_gpuaddr) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((63 as i32)) as u32), (((3 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((profile_gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((profile_gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = profile_dwords;
    }
    if (((!((adreno_is_a510(adreno_dev)) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(device)).mmu).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((18 as i32)) as u32), (0 as u32));
    }
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((61 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((24 as u64)))) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((24 as u64)))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = { let __old = sequence; let __nv = (__old).wrapping_add(1); sequence = __nv; __nv };
    if (!(!(drawctxt).is_null())) {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((-2147483644i128) as i32)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(rb)).timestamp;
    } else {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((-2147483644i128) as i32)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add(((((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add(((((((((*(drawctxt)).base).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = timestamp;
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((70 as i32)) as u32), (((4 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((4 as i32)) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))).wrapping_mul((40u64)))).wrapping_add((8 as u64)))))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(rb)).timestamp;
    }
    if (((((flags) as u64)) & ((2 as u64)))) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((38 as i32)) as u32), (0 as u32));
    }
    if (((((flags) as u64)) & ((8 as u64)))) != 0 {
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((102 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
    }
    { let __old = index; let __nv = __old.wrapping_add(a5xx_preemption_post_ibsubmit(adreno_dev, ((((cmds).wrapping_offset((index) as isize))) as *mut u32))); index = __nv; __nv };
    { let __lp = ((&raw mut (*(rb))._wptr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((size).wrapping_sub(index))); *__lp = __nv; __nv };
    a5xx_ringbuffer_submit(rb, time, (!(adreno_is_preemption_enabled(adreno_dev))));
    return (0 as i32);
}

// source line 287
unsafe extern "C" fn a5xx_get_alwayson_counter(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32, mut gpuaddr: u64) -> u32 {
    (*(cmds).wrapping_offset(((0 as i32)) as isize)) = cp_type7_packet((((62 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(((1 as i32)) as isize)) = (((1234 as i32)) as u32);
    if (((*((*(adreno_dev)).gpucore)).gpurev) > ((((530 as i32)) as u32))) {
        { let __lp = (((cmds).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1074266112 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*(cmds).wrapping_offset(((2 as i32)) as isize)) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((3 as i32)) as isize)) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    return (((4 as i32)) as u32);
}

// source line 307
unsafe extern "C" fn a5xx_get_user_profiling_ib(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut cmdobj: *mut kgsl_drawobj_cmd, mut target_offset: u32, mut cmds: *mut u32) -> u64 {
    let mut offset: u32 = 0 as u32;
    let mut ib: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dwords: u32 = 0 as u32;
    let mut gpuaddr: u64 = 0 as u64;
    if __kforge_is_err((((*(rb)).profile_desc) as *const core::ffi::c_void)) {
        return (0 as u64);
    }
    offset = (((*(rb)).profile_index).wrapping_mul((((16 as i32)) as u32)));
    ib = ((((((*((*(rb)).profile_desc)).hostptr) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    gpuaddr = (((*((*(rb)).profile_desc)).gpuaddr).wrapping_add(((offset) as u64)));
    dwords = a5xx_get_alwayson_counter(adreno_dev, ib, (((*(cmdobj)).profiling_buffer_gpuaddr).wrapping_add(((target_offset) as u64))));
    (*(cmds).wrapping_offset(((0 as i32)) as isize)) = cp_type7_packet((((63 as i32)) as u32), (((3 as i32)) as u32));
    (*(cmds).wrapping_offset(((1 as i32)) as isize)) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(((2 as i32)) as isize)) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(((3 as i32)) as isize)) = dwords;
    (*(rb)).profile_index = (({ let __a: u64 = (((((*(rb)).profile_index).wrapping_add((((1 as i32)) as u32)))) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    return (((4 as i32)) as u64);
}

// source line 333
unsafe extern "C" fn a5xx_rb_context_switch(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context) -> i32 {
    let mut pagetable: *mut kgsl_pagetable = adreno_drawctxt_get_pagetable(drawctxt);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut count: i32 = (0 as i32);
    let mut cmds: [u32; 32] = core::mem::zeroed::<[u32; 32]>();
    if ((adreno_drawctxt_get_pagetable((*(rb)).drawctxt_active)) != (pagetable)) {
        { let __old = count; let __nv = __old.wrapping_add(a5xx_rb_pagetable_switch(device, drawctxt, rb, pagetable, (((&raw mut (cmds))) as *mut u32))); count = __nv; __nv };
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
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type4_packet((((3733 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((18 as i32)) as u32);
    return a5xx_ringbuffer_addcmds(adreno_dev, rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context), (((1 as u64)) as u32), (((&raw mut (cmds))) as *mut u32), ((count) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
}

// source line 371
unsafe extern "C" fn a5xx_drawctxt_switch(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut drawctxt: *mut adreno_context) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (((*(rb)).drawctxt_active) == (drawctxt)) {
        return (0 as i32);
    }
    if kgsl_context_detached((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) {
        return ((2 as i32)).wrapping_neg();
    }
    if (!((_kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) != 0)) {
        return ((2 as i32)).wrapping_neg();
    }
    trace_adreno_drawctxt_switch(rb, drawctxt);
    a5xx_rb_context_switch(adreno_dev, rb, drawctxt);
    adreno_put_drawctxt_on_timestamp(device, (*(rb)).drawctxt_active, rb, (*(rb)).timestamp);
    (*(rb)).drawctxt_active = drawctxt;
    return (0 as i32);
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_ringbuffer_submitcmd(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd, mut flags: u32, mut time: *mut adreno_submit_time) -> i32 {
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
    _res = _kmalloc_noprof((((((((32 as i32)).wrapping_add(((numibs).wrapping_mul((5 as i32)))))) << (((2 as i32)) as u32))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((((((32 as i32)).wrapping_add(((numibs).wrapping_mul((5 as i32)))))) << (((2 as i32)) as u32))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(cmds).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((783149758 as i32)) as u32);
        if (((((flags) as u64)) & ((64 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((a5xx_get_alwayson_counter(adreno_dev, ((((cmds).wrapping_offset((index) as isize))) as *mut u32), (((*((*(adreno_dev)).profile_buffer)).gpuaddr).wrapping_add((((((*(cmdobj)).profile_index) as u64)).wrapping_mul((32u64))))))) as i32)); index = __nv; __nv };
        }
        if (((((flags) as u64)) & ((32 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((a5xx_get_user_profiling_ib(adreno_dev, rb, cmdobj, (((24 as u64)) as u32), ((((cmds).wrapping_offset((index) as isize))) as *mut u32))) as i32)); index = __nv; __nv };
        }
        if (numibs) != 0 {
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
        }
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((108 as i32)) as u32), (((5 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((28 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((1 as i32)) as u32);
        if (((((flags) as u64)) & ((64 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((a5xx_get_alwayson_counter(adreno_dev, ((((cmds).wrapping_offset((index) as isize))) as *mut u32), (((*((*(adreno_dev)).profile_buffer)).gpuaddr).wrapping_add((((((((*(cmdobj)).profile_index) as u64)).wrapping_mul((32u64)))).wrapping_add((8 as u64))))))) as i32)); index = __nv; __nv };
        }
        if (((((flags) as u64)) & ((32 as u64)))) != 0 {
            { let __old = index; let __nv = __old.wrapping_add(((a5xx_get_user_profiling_ib(adreno_dev, rb, cmdobj, (((32 as u64)) as u32), ((((cmds).wrapping_offset((index) as isize))) as *mut u32))) as i32)); index = __nv; __nv };
        }
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = cp_type7_packet((((16 as i32)) as u32), (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((717151917 as i32)) as u32);
        ret = a5xx_drawctxt_switch(adreno_dev, rb, drawctxt);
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
        ret = a5xx_ringbuffer_addcmds(adreno_dev, (*(drawctxt)).rb, drawctxt, flags, cmds, ((index) as u32), (*(drawobj)).timestamp, time);
    } // label: done
    trace_kgsl_issueibcmds(device, ((((*(drawctxt)).base).id) as i32), ((numibs) as u32), (((*(drawobj)).timestamp) as i32), (((*(drawobj)).flags) as i32), ret, (*(drawctxt)).r#type);
    kfree(((cmds) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

