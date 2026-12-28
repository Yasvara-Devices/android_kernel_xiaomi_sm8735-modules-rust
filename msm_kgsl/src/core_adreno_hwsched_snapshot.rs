// ===========================================================================
// LAYER 1: Module Core Logic — adreno_hwsched_snapshot
// Source: qcom/opensource/graphics-kernel/adreno_hwsched_snapshot.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 10
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_snapshot_rb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_rb_v2 = ((buf) as *mut kgsl_snapshot_rb_v2);
    let mut data: *mut u32 = (((buf).wrapping_offset(((44u64)) as isize)) as *mut u32);
    let mut rb: *mut kgsl_memdesc = ((r#priv) as *mut kgsl_memdesc);
    if ((remain) < ((((*(rb)).size).wrapping_add((44u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_snapshot_rb\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"RB\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).start)) as *mut i32, (0 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).end)) as *mut i32, (((((*(rb)).size) >> (((2 as i32)) as u32))) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).rptr)) as *mut i32, (0 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).rbsize)) as *mut i32, (((((*(rb)).size) >> (((2 as i32)) as u32))) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, (((((*(rb)).size) >> (((2 as i32)) as u32))) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).timestamp_queued)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).timestamp_retired)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (*(rb)).gpuaddr);
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut u32, (0 as u32));
    memcpy(((data) as *mut core::ffi::c_void), (((*(rb)).hostptr) as *const core::ffi::c_void), (*(rb)).size);
    return (((*(rb)).size).wrapping_add((44u64)));
}

// source line 37
unsafe extern "C" fn copy_gpu_global(mut out: *mut core::ffi::c_void, mut r#in: *mut core::ffi::c_void, mut size: u32) -> u32 {
    if ((!(out).is_null()) && (!(r#in).is_null())) {
        memcpy(out, ((r#in) as *const core::ffi::c_void), ((size) as u64));
        return size;
    }
    return (0 as u32);
}

// source line 47
unsafe extern "C" fn adreno_hwsched_snapshot_rb_payload(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot, mut payload: *mut payload_section) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut section_header: *mut kgsl_snapshot_section_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_section_header);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut header: *mut kgsl_snapshot_rb_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_rb_v2);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut size: u32 = 0 as u32;
    let mut hwsched_ops: *const adreno_hwsched_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_hwsched_ops);
    let mut lo: u64 = 0 as u64;
    let mut hi: u64 = 0 as u64;
    let mut gpuaddr: u64 = 0 as u64;
    let mut rb_hostptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut str: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut rbaddr: u64 = 0 as u64;
    let mut lpac_rbaddr: u64 = 0 as u64;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        section_header = (((*(snapshot)).ptr) as *mut kgsl_snapshot_section_header);
        buf = ((*(snapshot)).ptr).wrapping_offset(((8u64)) as isize);
        header = ((buf) as *mut kgsl_snapshot_rb_v2);
        data = (((buf).wrapping_offset(((44u64)) as isize)) as *mut u32);
        size = ((adreno_hwsched_parse_payload(payload, (((4 as i32)) as u32))) << (((2 as i32)) as u32));
        hwsched_ops = ((*(adreno_dev)).hwsched).hwsched_ops;
        rb_hostptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        lo = ((adreno_hwsched_parse_payload(payload, (((7 as i32)) as u32))) as u64);
        hi = ((adreno_hwsched_parse_payload(payload, (((8 as i32)) as u32))) as u64);
        gpuaddr = ((((hi) << (((32 as i32)) as u32))) | (lo));
        if (((*(snapshot)).remain) < ((8u64))) {
            break '__lbl_err;
        }
        if ((*(hwsched_ops)).get_rb_hostptr).is_some() {
            rb_hostptr = (((*(hwsched_ops)).get_rb_hostptr).unwrap_unchecked())(adreno_dev, gpuaddr, size);
        }
        if ((rb_hostptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            break '__lbl_err;
        }
        if (((((((*(snapshot)).remain).wrapping_sub((8u64)))) < (((((size) as u64)).wrapping_add((44u64)))))) || ((!((copy_gpu_global(((data) as *mut core::ffi::c_void), rb_hostptr, size)) != 0)))) {
            break '__lbl_err;
        }
        if (*(device)).dump_all_ibs {
            adreno_readreg64(adreno_dev, (0 as u32), (((1 as i32)) as u32), (((&raw mut (rbaddr))) as *mut u64));
            adreno_readreg64(adreno_dev, (((2 as i32)) as u32), (((3 as i32)) as u32), (((&raw mut (lpac_rbaddr))) as *mut u64));
            if ((((rbaddr) == (gpuaddr))) || (((lpac_rbaddr) == (gpuaddr)))) {
                adreno_snapshot_dump_all_ibs(device, ((rb_hostptr) as *mut u32), snapshot);
            }
        }
        core::ptr::write_unaligned(((&raw mut (*(header)).start)) as *mut i32, (0 as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).end)) as *mut i32, ((((size) >> (((2 as i32)) as u32))) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).rptr)) as *mut i32, ((adreno_hwsched_parse_payload(payload, (((2 as i32)) as u32))) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).wptr)) as *mut i32, ((adreno_hwsched_parse_payload(payload, (((3 as i32)) as u32))) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).rbsize)) as *mut i32, ((((size) >> (((2 as i32)) as u32))) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, ((((size) >> (((2 as i32)) as u32))) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).timestamp_queued)) as *mut u32, adreno_hwsched_parse_payload(payload, (((5 as i32)) as u32)));
        core::ptr::write_unaligned(((&raw mut (*(header)).timestamp_retired)) as *mut u32, adreno_hwsched_parse_payload(payload, (((6 as i32)) as u32)));
        core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, gpuaddr);
        core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut u32, adreno_hwsched_parse_payload(payload, (((1 as i32)) as u32)));
        core::ptr::write_unaligned(((&raw mut (*(section_header)).magic)) as *mut u16, (((43981 as i32)) as u16));
        core::ptr::write_unaligned(((&raw mut (*(section_header)).id)) as *mut u16, (((770 as i32)) as u16));
        core::ptr::write_unaligned(((&raw mut (*(section_header)).size)) as *mut u32, ((((((((size) as u64)).wrapping_add((44u64)))).wrapping_add((8u64)))) as u32));
        { let __lp = ((&raw mut (*(snapshot)).ptr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(section_header)).size)) as *const u32)) as isize); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(snapshot)).remain)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(section_header)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(snapshot)).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(section_header)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
        return;
    } // label: err
    snprintf((((&raw mut (str))) as *mut u8), (16u64), ((b"RB addr:0x%llx\0".as_ptr()) as *const u8), gpuaddr);
    {
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_snapshot_rb_payload\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), (((&raw mut (str))) as *mut u8));
 };
        }
    }
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_parse_payload_rb_legacy(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) -> bool {
    let mut cmd: *mut hfi_context_bad_cmd_legacy = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd_legacy);
    let mut i: u32 = (0 as u32);
    let mut payload_bytes: u32 = 0 as u32;
    let mut start: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: bool = ((0 as i32)) != 0;
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    payload_bytes = ((((((((((((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64)).wrapping_sub((20 as u64)))) as u32);
    start = (((((((((&raw mut (*(cmd)).payload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void);
    '__kf_loop_1: while ((i) < (payload_bytes)) {
        let mut payload: *mut payload_section = (((((start) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *mut payload_section);
        if ((((core::ptr::read_unaligned(((&raw mut (*(payload)).r#type)) as *const u16)) as i32)) == ((2 as i32))) {
            adreno_hwsched_snapshot_rb_payload(adreno_dev, snapshot, payload);
            ret = ((1 as i32)) != 0;
        }
        { let __old = i; let __nv = __old.wrapping_add((((((4u64)).wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as i32)) << (((2 as i32)) as u32))) as u64)))) as u32)); i = __nv; __nv };
    }
    return ret;
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_parse_payload_rb(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) -> bool {
    let mut cmd: *mut hfi_context_bad_cmd = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd);
    let mut i: u32 = (0 as u32);
    let mut payload_bytes: u32 = 0 as u32;
    let mut start: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: bool = ((0 as i32)) != 0;
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    payload_bytes = ((((((((((((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64)).wrapping_sub((36 as u64)))) as u32);
    start = (((((((((&raw mut (*(cmd)).payload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void);
    '__kf_loop_1: while ((i) < (payload_bytes)) {
        let mut payload: *mut payload_section = (((((start) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *mut payload_section);
        if ((((core::ptr::read_unaligned(((&raw mut (*(payload)).r#type)) as *const u16)) as i32)) == ((2 as i32))) {
            adreno_hwsched_snapshot_rb_payload(adreno_dev, snapshot, payload);
            ret = ((1 as i32)) != 0;
        }
        { let __old = i; let __nv = __old.wrapping_add((((((4u64)).wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as i32)) << (((2 as i32)) as u32))) as u64)))) as u32)); i = __nv; __nv };
    }
    return ret;
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_snapshot_aqe_buffer(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut memdesc: *mut kgsl_memdesc = ((r#priv) as *mut kgsl_memdesc);
    let mut header: *mut kgsl_snapshot_gpu_object_v2 = ((buf) as *mut kgsl_snapshot_gpu_object_v2);
    let mut ptr: *mut u8 = (buf).wrapping_offset(((28u64)) as isize);
    if (((((IS_ERR_OR_NULL(((memdesc) as *const core::ffi::c_void))) as i32)) != 0) || ((((*(memdesc)).size) == ((0 as u64))))) {
        return (0 as u64);
    }
    if ((remain) < ((((*(memdesc)).size).wrapping_add((28u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_snapshot_aqe_buffer\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"AQE BUFFER\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u64, (((*(memdesc)).size) >> (((2 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (*(memdesc)).gpuaddr);
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_pagetable_get_ttbr0(((*(device)).mmu).defaultpagetable));
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (5 as i32));
    memcpy(((ptr) as *mut core::ffi::c_void), (((*(memdesc)).hostptr) as *const core::ffi::c_void), (*(memdesc)).size);
    return (((*(memdesc)).size).wrapping_add((28u64)));
}

// source line 213
unsafe extern "C" fn snapshot_context_queue(mut id: i32, mut ptr: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut snapshot: *mut kgsl_snapshot = ((data) as *mut kgsl_snapshot);
    let mut context: *mut kgsl_context = ((ptr) as *mut kgsl_context);
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut desc: gmu_mem_type_desc = core::mem::zeroed::<gmu_mem_type_desc>();
    if (!((*(context)).gmu_registered)) {
        return (0 as i32);
    }
    (desc).memdesc = (((&raw mut (*(drawctxt)).gmu_context_queue)) as *mut kgsl_memdesc);
    (desc).r#type = (((6 as i32)) as u32);
    kgsl_snapshot_add_section((*(context)).device, (((5889 as i32)) as u16), snapshot, Some(adreno_snapshot_gmu_mem), (((((&raw mut (desc))) as *mut gmu_mem_type_desc)) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_snapshot_context_queue(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    if (!(adreno_hwsched_context_queue_enabled({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }))) {
        return;
    }
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    idr_for_each((((((&raw mut (*(device)).context_idr)) as *mut idr)) as *const idr), Some(snapshot_context_queue), ((snapshot) as *mut core::ffi::c_void));
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hwsched_snapshot_preemption_record(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut md: *mut kgsl_memdesc, mut offset: u64, mut size: u64) {
    let mut section_header: *mut kgsl_snapshot_section_header = (((*(snapshot)).ptr) as *mut kgsl_snapshot_section_header);
    let mut dest: *mut u8 = ((*(snapshot)).ptr).wrapping_offset(((8u64)) as isize);
    let mut header: *mut kgsl_snapshot_gpu_object_v2 = ((dest) as *mut kgsl_snapshot_gpu_object_v2);
    let mut ctxt_record_size: u64 = { let mut __UNIQUE_ID_x__758: u64 = (*(device)).snapshot_ctxt_record_size;
let mut __UNIQUE_ID_y__759: u64 = size;
(if ((__UNIQUE_ID_x__758) < (__UNIQUE_ID_y__759)) { __UNIQUE_ID_x__758 } else { __UNIQUE_ID_y__759 }) };
    let mut section_size: u64 = 0 as u64;
    if ({ static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
let mut rtn: i32 = (((!((!(((((ctxt_record_size) > ((*(md)).size))) || (((offset) > ((((*(md)).size).wrapping_sub(ctxt_record_size))))))))))) as i32);
if core::hint::unlikely((((rtn) != 0) && ((___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_snapshot_preemption_record\0".as_ptr()) as *const u8))) != 0))) {
    { let mut __ret_warn_on: i32 = (((!((!((rtn) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Invalid preemption context record size: md_size: 0x%llx, ctxt_record_size: 0x%llx\n\0".as_ptr()) as *const u8), (*(md)).size, ctxt_record_size);
    __kabi_asm_msm_kgsl_adreno_hwsched_snapshot_158();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
rtn }) != 0 {
        return;
    }
    section_size = (((36 as u64)).wrapping_add(ctxt_record_size));
    if (((*(snapshot)).remain) < (section_size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hwsched_snapshot_preemption_record\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"PREEMPTION RECORD\0".as_ptr()) as *mut u8));
 };
            }
        }
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(section_header)).magic)) as *mut u16, (((43981 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(section_header)).id)) as *mut u16, (((2818 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(section_header)).size)) as *mut u32, ((section_size) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u64, ((ctxt_record_size) >> (((2 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (((*(md)).gpuaddr).wrapping_add(offset)));
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_pagetable_get_ttbr0(((*(device)).mmu).defaultpagetable));
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (5 as i32));
    { let __old = dest; let __nv = __old.wrapping_offset(((28u64)) as isize); dest = __nv; __nv };
    memcpy(((dest) as *mut core::ffi::c_void), ((((((*(md)).hostptr) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ctxt_record_size);
    { let __lp = ((&raw mut (*(snapshot)).ptr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(section_header)).size)) as *const u32)) as isize); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).remain)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(section_header)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(section_header)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
}

