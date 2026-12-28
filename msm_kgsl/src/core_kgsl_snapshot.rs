// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_snapshot
// Source: qcom/opensource/graphics-kernel/kgsl_snapshot.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t12_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut snapshot_attr: bin_attribute = unsafe { { let mut __init: bin_attribute = core::mem::zeroed();
__init.attr.name = ((b"dump\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.size = (0 as u64);
__init.read = Some(snapshot_show);
__init } };
    pub static mut attr_timestamp: kgsl_snapshot_attribute = unsafe { { let mut __init: kgsl_snapshot_attribute = core::mem::zeroed();
__init.attr.name = ((b"timestamp\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(timestamp_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>::None);
__init } };
    pub static mut attr_faultcount: kgsl_snapshot_attribute = unsafe { { let mut __init: kgsl_snapshot_attribute = core::mem::zeroed();
__init.attr.name = ((b"faultcount\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(faultcount_show);
__init.store = Some(faultcount_store);
__init } };
    pub static mut attr_force_panic: kgsl_snapshot_attribute = unsafe { { let mut __init: kgsl_snapshot_attribute = core::mem::zeroed();
__init.attr.name = ((b"force_panic\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(force_panic_show);
__init.store = Some(force_panic_store);
__init } };
    pub static mut attr_prioritize_unrecoverable: kgsl_snapshot_attribute = unsafe { { let mut __init: kgsl_snapshot_attribute = core::mem::zeroed();
__init.attr.name = ((b"prioritize_unrecoverable\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(prioritize_unrecoverable_show);
__init.store = Some(prioritize_unrecoverable_store);
__init } };
    pub static mut attr_snapshot_crashdumper: kgsl_snapshot_attribute = unsafe { { let mut __init: kgsl_snapshot_attribute = core::mem::zeroed();
__init.attr.name = ((b"snapshot_crashdumper\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(snapshot_crashdumper_show);
__init.store = Some(snapshot_crashdumper_store);
__init } };
    pub static mut attr_snapshot_legacy: kgsl_snapshot_attribute = unsafe { { let mut __init: kgsl_snapshot_attribute = core::mem::zeroed();
__init.attr.name = ((b"snapshot_legacy\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(snapshot_legacy_show);
__init.store = Some(snapshot_legacy_store);
__init } };
    pub static mut attr_skip_ib_capture: kgsl_snapshot_attribute = unsafe { { let mut __init: kgsl_snapshot_attribute = core::mem::zeroed();
__init.attr.name = ((b"skip_ib_capture\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(skip_ib_capture_show);
__init.store = Some(skip_ib_capture_store);
__init } };
    pub static snapshot_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(snapshot_sysfs_show);
__init.store = Some(snapshot_sysfs_store);
__init } };
    pub static mut ktype_snapshot: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (snapshot_sysfs_ops))) as *const sysfs_ops);
__init } };
    pub static mut snapshot_attrs: [*const attribute; 8] = unsafe { { let mut __init: [*const attribute; 8] = core::mem::zeroed();
__init[0] = (((((&raw mut (attr_timestamp).attr)) as *mut attribute)) as *const attribute);
__init[1] = (((((&raw mut (attr_faultcount).attr)) as *mut attribute)) as *const attribute);
__init[2] = (((((&raw mut (attr_force_panic).attr)) as *mut attribute)) as *const attribute);
__init[3] = (((((&raw mut (attr_prioritize_unrecoverable).attr)) as *mut attribute)) as *const attribute);
__init[4] = (((((&raw mut (attr_snapshot_crashdumper).attr)) as *mut attribute)) as *const attribute);
__init[5] = (((((&raw mut (attr_snapshot_legacy).attr)) as *mut attribute)) as *const attribute);
__init[6] = (((((&raw mut (attr_skip_ib_capture).attr)) as *mut attribute)) as *const attribute);
__init[7] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
}
use __globals::snapshot_attr;
use __globals::attr_timestamp;
use __globals::attr_faultcount;
use __globals::attr_force_panic;
use __globals::attr_prioritize_unrecoverable;
use __globals::attr_snapshot_crashdumper;
use __globals::attr_snapshot_legacy;
use __globals::attr_skip_ib_capture;
use __globals::snapshot_sysfs_ops;
use __globals::ktype_snapshot;
use __globals::snapshot_attrs;

// source line 36
#[inline(always)]
unsafe extern "C" fn snapshot_phy_addr(mut device: *mut kgsl_device) -> u64 {
    return (if (((*(device)).snapshot_memory).dma_handle) != 0 { ((*(device)).snapshot_memory).dma_handle } else { { let mut __x: u64 = ((((*(device)).snapshot_memory).ptr) as u64);
(if ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))) < ((274877906944 as u64))) { ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))).wrapping_add((({ (8u64);
memstart_addr }) as u64))) } else { ((__x).wrapping_sub(kimage_voffset)) }) } });
}

// source line 42
#[inline(always)]
unsafe extern "C" fn atomic_snapshot_phy_addr(mut device: *mut kgsl_device) -> u64 {
    return (if ((((*(device)).snapshot_memory_atomic).ptr) == (((*(device)).snapshot_memory).ptr)) { snapshot_phy_addr(device) } else { { let mut __x: u64 = ((((*(device)).snapshot_memory_atomic).ptr) as u64);
(if ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))) < ((274877906944 as u64))) { ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))).wrapping_add((({ (8u64);
memstart_addr }) as u64))) } else { ((__x).wrapping_sub(kimage_voffset)) }) } });
}

// source line 48
unsafe extern "C" fn obj_itr_init(mut itr: *mut snapshot_obj_itr, mut buf: *mut u8, mut offset: i64, mut remain: u64) {
    (*(itr)).buf = buf;
    (*(itr)).offset = offset;
    (*(itr)).remain = remain;
    (*(itr)).pos = (0 as i32);
    (*(itr)).write = (0 as u64);
}

// source line 58
unsafe extern "C" fn obj_itr_out(mut itr: *mut snapshot_obj_itr, mut src: *mut core::ffi::c_void, mut size: i32) -> i32 {
    '__lbl_done: {
        if (((*(itr)).remain) == ((0 as u64))) {
            return (0 as i32);
        }
        if (((((((*(itr)).pos).wrapping_add(size))) as i64)) <= ((*(itr)).offset)) {
            break '__lbl_done;
        }
        if (((*(itr)).offset) > ((((*(itr)).pos) as i64))) {
            { let __old = src; let __nv = (((__old) as *mut u8).wrapping_offset(((((*(itr)).offset).wrapping_sub((((*(itr)).pos) as i64)))) as isize) as *mut core::ffi::c_void); src = __nv; __nv };
            { let __old = size; let __nv = __old.wrapping_sub((((((*(itr)).offset).wrapping_sub((((*(itr)).pos) as i64)))) as i32)); size = __nv; __nv };
            (*(itr)).pos = (((*(itr)).offset) as i32);
        }
        if ((((size) as u64)) > ((*(itr)).remain)) {
            size = (((*(itr)).remain) as i32);
        }
        memcpy((((*(itr)).buf) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((size) as u64));
        { let __lp = ((&raw mut (*(itr)).buf)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((size) as isize); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(itr)).write)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((size) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(itr)).remain)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((size) as u64)); *__lp = __nv; __nv };
    } // label: done
    { let __lp = ((&raw mut (*(itr)).pos)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(size); *__lp = __nv; __nv };
    return size;
    0 as i32
}

// source line 90
unsafe extern "C" fn kgsl_snapshot_put_object(mut obj: *mut kgsl_snapshot_object) {
    list_del((((&raw mut (*(obj)).node)) as *mut list_head));
    atomic_and((!((((4100 as u64)) as i32))), (((&raw mut ((*((*(obj)).entry)).memdesc).r#priv)) as *mut atomic_t));
    kgsl_mem_entry_put((*(obj)).entry);
    kfree(((obj) as *const core::ffi::c_void));
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_have_object(mut snapshot: *mut kgsl_snapshot, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut size: u64) -> i32 {
    let mut obj: *mut kgsl_snapshot_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object);
    let mut obj_cp: *mut kgsl_snapshot_cp_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_cp_obj);
    let mut ib_obj: *mut adreno_ib_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object);
    let mut i: i32 = 0 as i32;
    {
        obj_cp = { {
}
((((((((*((((&raw mut (*(snapshot)).cp_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_cp_obj) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_snapshot_cp_obj = { {
}
(((((((((*(obj_cp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_cp_obj) }; obj_cp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(obj_cp)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(snapshot)).cp_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(obj_cp)).ib_obj_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list)))) || ((((*((*(obj_cp)).ib_obj_list)).num_objs) == ((0 as i32))))) {
                continue '__kf_loop_1;
            }
            ib_obj = (((((*((*(obj_cp)).ib_obj_list)).obj_list).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ib_object);
            if (((((*(ib_obj)).entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)))) || ((((*((*(ib_obj)).entry)).r#priv) != (process)))) {
                continue '__kf_loop_1;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*((*(obj_cp)).ib_obj_list)).num_objs))) { break '__kf_loop_2; }
                    ib_obj = (((((*((*(obj_cp)).ib_obj_list)).obj_list).wrapping_offset((i) as isize))) as *mut adreno_ib_object);
                    if ((((gpuaddr) >= ((*(ib_obj)).gpuaddr))) && (((((gpuaddr).wrapping_add(size))) <= ((((*(ib_obj)).gpuaddr).wrapping_add((*(ib_obj)).size)))))) {
                        return (1 as i32);
                    }
                }
            }
        }
    }
    {
        obj = { {
}
((((((((*((((&raw mut (*(snapshot)).obj_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut kgsl_snapshot_object = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; obj = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(snapshot)).obj_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if (((((*(obj)).entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)))) || ((((*((*(obj)).entry)).r#priv) != (process)))) {
                continue '__kf_loop_3;
            }
            if ((((gpuaddr) >= ((*(obj)).gpuaddr))) && (((((gpuaddr).wrapping_add(size))) <= ((((*(obj)).gpuaddr).wrapping_add((*(obj)).size)))))) {
                return (1 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_get_object(mut snapshot: *mut kgsl_snapshot, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut size: u64, mut r#type: u32) -> i32 {
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut obj: *mut kgsl_snapshot_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object);
    let mut offset: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut mem_type: u32 = 0 as u32;
    let mut end1: u64 = 0 as u64;
    let mut end2: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_put: {
        ret = ((22 as i32)).wrapping_neg();
        if (!((gpuaddr) != 0)) {
            return (0 as i32);
        }
        entry = kgsl_sharedmem_find(process, gpuaddr);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(entry)).memdesc).flags) & ((((224 as i32)) as u64)))) != 0 {
            break '__lbl_err_put;
        }
        mem_type = kgsl_memdesc_get_memtype((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc));
        if ((((((((mem_type) == ((((6 as i32)) as u32)))) || (((mem_type) == ((((8 as i32)) as u32)))))) || (((mem_type) == ((((7 as i32)) as u32)))))) || (((mem_type) == ((((18 as i32)) as u32))))) {
            ret = (0 as i32);
            break '__lbl_err_put;
        }
        if ((size) == ((0 as u64))) {
            size = ((*(entry)).memdesc).size;
            offset = (0 as u64);
            gpuaddr = ((*(entry)).memdesc).gpuaddr;
        } else {
            offset = ((gpuaddr).wrapping_sub(((*(entry)).memdesc).gpuaddr));
        }
        if ((((size).wrapping_add(offset))) > (((*(entry)).memdesc).size)) {
            { {
}
_dev_err((((*((*(snapshot)).device)).dev) as *const device), ((b"snapshot: invalid size for GPU buffer 0x%016llx\n\0".as_ptr()) as *const u8), gpuaddr);
 };
            break '__lbl_err_put;
        }
        {
            obj = { {
}
((((((((*((((&raw mut (*(snapshot)).obj_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_snapshot_object = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; obj = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(snapshot)).obj_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((((*((*(obj)).entry)).r#priv) == (process))) && ((((((*(obj)).r#type) as u32)) == (r#type))))) && ((((kgsl_addr_range_overlap((*(obj)).gpuaddr, (*(obj)).size, gpuaddr, size)) as i32)) != 0)) {
                    end1 = (((*(obj)).gpuaddr).wrapping_add((*(obj)).size));
                    end2 = ((gpuaddr).wrapping_add(size));
                    if (((*(obj)).gpuaddr) > (gpuaddr)) {
                        (*(obj)).gpuaddr = gpuaddr;
                    }
                    if ((end1) > (end2)) {
                        (*(obj)).size = ((end1).wrapping_sub((*(obj)).gpuaddr));
                    } else {
                        (*(obj)).size = ((end2).wrapping_sub((*(obj)).gpuaddr));
                    }
                    (*(obj)).offset = (((*(obj)).gpuaddr).wrapping_sub(((*(entry)).memdesc).gpuaddr));
                    ret = (0 as i32);
                    break '__lbl_err_put;
                }
            }
        }
        obj = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_snapshot_object);
        if ((obj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object))) {
            break '__lbl_err_put;
        }
        (*(obj)).r#type = ((r#type) as i32);
        (*(obj)).entry = entry;
        (*(obj)).gpuaddr = gpuaddr;
        (*(obj)).size = size;
        (*(obj)).offset = offset;
        list_add((((&raw mut (*(obj)).node)) as *mut list_head), (((&raw mut (*(snapshot)).obj_list)) as *mut list_head));
        ret = (((if ((((((atomic_read((((((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((4 as u64)))) != ((0 as u64))) { (0 as u64) } else { ((*(entry)).memdesc).size })) as i32);
        atomic_or((((4 as u64)) as i32), (((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t));
        return ret;
    } // label: err_put
    atomic_and((!((((4096 as u64)) as i32))), (((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t));
    kgsl_mem_entry_put(entry);
    return ret;
    0 as i32
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_dump_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_regs = ((buf) as *mut kgsl_snapshot_regs);
    let mut regs: *mut kgsl_snapshot_registers = ((r#priv) as *mut kgsl_snapshot_registers);
    let mut data: *mut u32 = (((buf).wrapping_offset(((4u64)) as isize)) as *mut u32);
    let mut count: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
            let mut start: i32 = (((*((*(regs)).regs).wrapping_offset((((j).wrapping_mul((2 as i32)))) as isize))) as i32);
            let mut end: i32 = (((*((*(regs)).regs).wrapping_offset((((((j).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as i32);
            { let __old = count; let __nv = __old.wrapping_add(((((end).wrapping_sub(start))).wrapping_add((1 as i32)))); count = __nv; __nv };
        }
    }
    if ((remain) < (((((((count).wrapping_mul((8 as i32)))) as u64)).wrapping_add((4u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_snapshot_dump_registers\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(regs)).count))) { break '__kf_loop_2; }
            let mut start: u32 = (*((*(regs)).regs).wrapping_offset((((j).wrapping_mul((2 as i32)))) as isize));
            let mut end: u32 = (*((*(regs)).regs).wrapping_offset((((((j).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize));
            {
                k = ((start) as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as u32)) <= (end))) { break '__kf_loop_3; }
                    let mut val: u32 = 0 as u32;
                    kgsl_regread(device, ((k) as u32), (((&raw mut (val))) as *mut u32));
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((k) as u32);
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = val;
                }
            }
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, ((count) as u32));
    return ((((((count).wrapping_mul((8 as i32)))) as u64)).wrapping_add((4u64)));
}

// source line 336
unsafe extern "C" fn kgsl_snapshot_dump_indexed_regs(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut iregs: *mut kgsl_snapshot_indexed_registers = ((r#priv) as *mut kgsl_snapshot_indexed_registers);
    let mut header: *mut kgsl_snapshot_indexed_regs = ((buf) as *mut kgsl_snapshot_indexed_regs);
    let mut data: *mut u32 = (((buf).wrapping_offset(((16u64)) as isize)) as *mut u32);
    if ((remain) < ((((((((*(iregs)).count).wrapping_mul((((4 as i32)) as u32)))) as u64)).wrapping_add((16u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_snapshot_dump_indexed_regs\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"INDEXED REGS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).index_reg)) as *mut u32, (*(iregs)).index);
    core::ptr::write_unaligned(((&raw mut (*(header)).data_reg)) as *mut u32, (*(iregs)).data);
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, (((*(iregs)).count) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).start)) as *mut i32, (((*(iregs)).start) as i32));
    kgsl_regmap_read_indexed_interleaved((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(iregs)).index, (*(iregs)).data, data, (*(iregs)).start, (((*(iregs)).count) as i32));
    return (((((((*(iregs)).count).wrapping_mul((((4 as i32)) as u32)))) as u64)).wrapping_add((16u64)));
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_indexed_registers(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut index: u32, mut data: u32, mut start: u32, mut count: u32) {
    let mut iregs: kgsl_snapshot_indexed_registers = core::mem::zeroed::<kgsl_snapshot_indexed_registers>();
    (iregs).index = index;
    (iregs).data = data;
    (iregs).start = start;
    (iregs).count = count;
    kgsl_snapshot_add_section(device, (((1281 as i32)) as u16), snapshot, Some(kgsl_snapshot_dump_indexed_regs), (((((&raw mut (iregs))) as *mut kgsl_snapshot_indexed_registers)) as *mut core::ffi::c_void));
}

// source line 398
unsafe extern "C" fn kgsl_snapshot_dump_indexed_regs_v2(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut iregs: *mut kgsl_snapshot_indexed_registers_v2 = ((r#priv) as *mut kgsl_snapshot_indexed_registers_v2);
    let mut header: *mut kgsl_snapshot_indexed_regs_v2 = ((buf) as *mut kgsl_snapshot_indexed_regs_v2);
    let mut data: *mut u32 = (((buf).wrapping_offset(((24u64)) as isize)) as *mut u32);
    if ((remain) < ((((((((*(iregs)).count).wrapping_mul((((4 as i32)) as u32)))) as u64)).wrapping_add((24u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_snapshot_dump_indexed_regs_v2\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"INDEXED REGS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).index_reg)) as *mut u32, (*(iregs)).index);
    core::ptr::write_unaligned(((&raw mut (*(header)).data_reg)) as *mut u32, (*(iregs)).data);
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, (*(iregs)).count);
    core::ptr::write_unaligned(((&raw mut (*(header)).start)) as *mut u32, (*(iregs)).start);
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (*(iregs)).pipe_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (*(iregs)).slice_id);
    kgsl_regmap_read_indexed_interleaved((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(iregs)).index, (*(iregs)).data, data, (*(iregs)).start, (((*(iregs)).count) as i32));
    return (((((((*(iregs)).count).wrapping_mul((((4 as i32)) as u32)))) as u64)).wrapping_add((24u64)));
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_indexed_registers_v2(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut index: u32, mut data: u32, mut start: u32, mut count: u32, mut pipe_id: u32, mut slice_id: u32) {
    let mut iregs: kgsl_snapshot_indexed_registers_v2 = core::mem::zeroed::<kgsl_snapshot_indexed_registers_v2>();
    (iregs).index = index;
    (iregs).data = data;
    (iregs).start = start;
    (iregs).count = count;
    (iregs).pipe_id = pipe_id;
    (iregs).slice_id = slice_id;
    kgsl_snapshot_add_section(device, (((1282 as i32)) as u16), snapshot, Some(kgsl_snapshot_dump_indexed_regs_v2), (((((&raw mut (iregs))) as *mut kgsl_snapshot_indexed_registers_v2)) as *mut core::ffi::c_void));
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_add_section(mut device: *mut kgsl_device, mut id: u16, mut snapshot: *mut kgsl_snapshot, mut func: Option<unsafe extern "C" fn(*mut kgsl_device, *mut u8, u64, *mut core::ffi::c_void) -> u64>, mut r#priv: *mut core::ffi::c_void) {
    let mut header: *mut kgsl_snapshot_section_header = (((*(snapshot)).ptr) as *mut kgsl_snapshot_section_header);
    let mut data: *mut u8 = ((*(snapshot)).ptr).wrapping_offset(((8u64)) as isize);
    let mut ret: u64 = (0 as u64);
    if (((*(snapshot)).remain) < ((8u64))) {
        return;
    }
    if (func).is_some() {
        ret = ((func).unwrap_unchecked())(device, data, (((*(snapshot)).remain).wrapping_sub((8u64))), r#priv);
        if ((ret) == ((0 as u64))) {
            return;
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).magic)) as *mut u16, (((43981 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut u16, id);
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u32, ((((ret).wrapping_add((8u64)))) as u32));
    { let __lp = ((&raw mut (*(snapshot)).ptr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(header)).size)) as *const u32)) as isize); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).remain)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(header)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(header)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
}

// source line 496
unsafe extern "C" fn kgsl_free_snapshot(mut snapshot: *mut kgsl_snapshot) {
    let mut obj: *mut kgsl_snapshot_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object);
    let mut tmp: *mut kgsl_snapshot_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object);
    let mut device: *mut kgsl_device = (*(snapshot)).device;
    wait_for_completion((((&raw mut (*(snapshot)).dump_gate)) as *mut completion));
    {
        { { let __v: *mut kgsl_snapshot_object = { {
}
((((((((*((((&raw mut (*(snapshot)).obj_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; obj = __v; __v }; { let __v: *mut kgsl_snapshot_object = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_snapshot_object = tmp; obj = __v; __v }; { let __v: *mut kgsl_snapshot_object = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(snapshot)).obj_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            kgsl_snapshot_put_object(obj);
        }
    }
    if !((*(snapshot)).mempool).is_null() {
        vfree((((*(snapshot)).mempool) as *const core::ffi::c_void));
    }
    kfree(((snapshot) as *const core::ffi::c_void));
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: objects released\n\0".as_ptr()) as *const u8));
 };
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn isdb_write(mut base: *mut core::ffi::c_void, mut offset: u32) {
    __raw_writel((((2049 as i32)) as u32), ((((((((base) as *mut u8).wrapping_offset(((262164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __raw_writel((((3 as i32)) as u32), ((((((((base) as *mut u8).wrapping_offset(((262148 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __raw_writel((((1 as i32)) as u32), ((((((((base) as *mut u8).wrapping_offset(((262156 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 540
unsafe extern "C" fn kgsl_device_snapshot_atomic(mut device: *mut kgsl_device) {
    let mut snapshot: *mut kgsl_snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
    let mut boot: timespec64 = core::mem::zeroed::<timespec64>();
    if ((!((*(device)).snapshot).is_null()) && (((((*(device)).force_panic) as i32)) != 0)) {
        return;
    }
    if (!((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: device is powered off\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    ((*(device)).snapshot_memory_atomic).size = ((*(device)).snapshot_memory).size;
    if (!(((*(device)).snapshot_faultcount) != 0)) {
        ((*(device)).snapshot_memory_atomic).ptr = ((*(device)).snapshot_memory).ptr;
    } else {
        if ((((*(device)).snapshot_memory_atomic).size) > ((((3145728 as i32)) as u32))) {
            ((*(device)).snapshot_memory_atomic).size = (((3145728 as i32)) as u32);
        }
        ((*(device)).snapshot_memory_atomic).ptr = devm_kzalloc((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((((*(device)).snapshot_memory_atomic).size) as u64), (2080 as u32));
        if ({ let mut __ret_warn_on: i32 = (((!((!((((!(!(((*(device)).snapshot_memory_atomic).ptr).is_null()))) && (((((*(device)).snapshot_memory_atomic).size) > ((((1048576 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_snapshot_55();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            ((*(device)).snapshot_memory_atomic).size = (((1048576 as i32)) as u32);
            ((*(device)).snapshot_memory_atomic).ptr = devm_kzalloc((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((((*(device)).snapshot_memory_atomic).size) as u64), (2080 as u32));
        }
        if (!(!(((*(device)).snapshot_memory_atomic).ptr).is_null())) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to allocate memory for atomic snapshot\n\0".as_ptr()) as *const u8));
 };
            return;
        }
    }
    snapshot = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((256u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((256u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_snapshot);
    if ((snapshot) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot))) {
        return;
    }
    (*(device)).snapshot_atomic = ((1 as i32)) != 0;
    INIT_LIST_HEAD((((&raw mut (*(snapshot)).obj_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(snapshot)).cp_list)) as *mut list_head));
    (*(snapshot)).start = ((((*(device)).snapshot_memory_atomic).ptr) as *mut u8);
    (*(snapshot)).ptr = ((((*(device)).snapshot_memory_atomic).ptr) as *mut u8);
    (*(snapshot)).remain = ((((*(device)).snapshot_memory_atomic).size) as u64);
    if ((*((*(device)).ftbl)).snapshot).is_some() {
        (((*((*(device)).ftbl)).snapshot).unwrap_unchecked())(device, snapshot, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context));
    }
    kgsl_snapshot_add_section(device, (((6657 as i32)) as u16), snapshot, Some(kgsl_snapshot_eventlog_buffer), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    getboottime64((((&raw mut (boot))) as *mut timespec64));
    (*(snapshot)).timestamp = ((((ktime_get_real_seconds()).wrapping_sub((boot).tv_sec))) as u64);
    kgsl_add_to_minidump(((b"ATOMIC_GPU_SNAPSHOT\0".as_ptr()) as *mut u8), ((((*(device)).snapshot_memory_atomic).ptr) as u64), atomic_snapshot_phy_addr(device), ((((*(device)).snapshot_memory_atomic).size) as u64));
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Atomic GPU snapshot created at pa %llx++0x%zx\n\0".as_ptr()) as *const u8), atomic_snapshot_phy_addr(device), (*(snapshot)).size);
 };
}

// source line 629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_snapshot(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut context_lpac: *mut kgsl_context, mut gmu_fault: bool) {
    let mut snapshot: *mut kgsl_snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
    let mut boot: timespec64 = core::mem::zeroed::<timespec64>();
    if ((*((*(device)).ftbl)).set_isdb_breakpoint_registers).is_some() {
        (((*((*(device)).ftbl)).set_isdb_breakpoint_registers).unwrap_unchecked())(device);
    }
    if ((((*(device)).snapshot_memory).ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: no snapshot memory available\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(kgsl_state_is_awake(device)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"snapshot: device is powered off\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_snapshot_56();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    { let __lp = ((&raw mut (*(device)).snapshot_faultcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(device)).gmu_fault = gmu_fault;
    if (((*(device)).snapshot) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot))) {
        if (((((!((*(device)).prioritize_unrecoverable))) || ((!((*((*(device)).snapshot)).recovered))))) || ((!(gmu_fault)))) {
            return;
        }
        if (!(((*((*(device)).snapshot)).sysfs_read) != 0)) {
            kgsl_free_snapshot((*(device)).snapshot);
        }
        (*(device)).snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
    }
    snapshot = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_snapshot);
    if ((snapshot) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot))) {
        return;
    }
    init_completion((((&raw mut (*(snapshot)).dump_gate)) as *mut completion));
    INIT_LIST_HEAD((((&raw mut (*(snapshot)).obj_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(snapshot)).cp_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(snapshot)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(snapshot)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(snapshot)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(snapshot)).work)) as *mut work_struct))).func = Some(kgsl_snapshot_save_frozen_objs);
        }
    }
    (*(snapshot)).start = ((((*(device)).snapshot_memory).ptr) as *mut u8);
    (*(snapshot)).ptr = ((((*(device)).snapshot_memory).ptr) as *mut u8);
    (*(snapshot)).remain = ((((*(device)).snapshot_memory).size) as u64);
    (*(snapshot)).recovered = ((0 as i32)) != 0;
    (*(snapshot)).first_read = ((1 as i32)) != 0;
    (*(snapshot)).sysfs_read = (0 as u32);
    (((*((*(device)).ftbl)).snapshot).unwrap_unchecked())(device, snapshot, context, context_lpac);
    kgsl_snapshot_add_section(device, (((6657 as i32)) as u16), snapshot, Some(kgsl_snapshot_eventlog_buffer), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    getboottime64((((&raw mut (boot))) as *mut timespec64));
    (*(snapshot)).timestamp = ((((ktime_get_real_seconds()).wrapping_sub((boot).tv_sec))) as u64);
    (*(device)).snapshot = snapshot;
    (*(snapshot)).device = device;
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s snapshot created at pa %llx++0x%zx\n\0".as_ptr()) as *const u8), (if (((gmu_fault) as i32)) != 0 { ((b"GMU\0".as_ptr()) as *mut u8) } else { ((b"GPU\0".as_ptr()) as *mut u8) }), snapshot_phy_addr(device), (*(snapshot)).size);
 };
    kgsl_add_to_minidump(((b"GPU_SNAPSHOT\0".as_ptr()) as *mut u8), ((((*(device)).snapshot_memory).ptr) as u64), snapshot_phy_addr(device), ((((*(device)).snapshot_memory).size) as u64));
    if (*(device)).skip_ib_capture {
        if core::hint::unlikely((*(device)).force_panic) {
            __kabi_asm_msm_kgsl_kgsl_snapshot_57();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    sysfs_notify((((&raw mut (*(device)).snapshot_kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"timestamp\0".as_ptr()) as *const u8));
    if (*(device)).force_panic {
        kgsl_snapshot_save_frozen_objs((((&raw mut (*(snapshot)).work)) as *mut work_struct));
    } else {
        kgsl_schedule_work((((&raw mut (*(snapshot)).work)) as *mut work_struct));
    }
}

// source line 751
unsafe extern "C" fn kgsl_snapshot_process_ib_obj_list(mut snapshot: *mut kgsl_snapshot) {
    let mut obj: *mut kgsl_snapshot_cp_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_cp_obj);
    let mut obj_temp: *mut kgsl_snapshot_cp_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_cp_obj);
    let mut ib_obj: *mut adreno_ib_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object);
    let mut i: i32 = 0 as i32;
    {
        { { let __v: *mut kgsl_snapshot_cp_obj = { {
}
((((((((*((((&raw mut (*(snapshot)).cp_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_cp_obj) }; obj = __v; __v }; { let __v: *mut kgsl_snapshot_cp_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_cp_obj) }; obj_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_snapshot_cp_obj = obj_temp; obj = __v; __v }; { let __v: *mut kgsl_snapshot_cp_obj = { {
}
(((((((((*(obj_temp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_cp_obj) }; obj_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(snapshot)).cp_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*((*(obj)).ib_obj_list)).num_objs))) { break '__kf_loop_2; }
                    ib_obj = (((((*((*(obj)).ib_obj_list)).obj_list).wrapping_offset((i) as isize))) as *mut adreno_ib_object);
                    kgsl_snapshot_get_object(snapshot, (*((*(ib_obj)).entry)).r#priv, (*(ib_obj)).gpuaddr, (*(ib_obj)).size, (((*(ib_obj)).snapshot_obj_type) as u32));
                }
            }
            list_del((((&raw mut (*(obj)).node)) as *mut list_head));
            adreno_ib_destroy_obj_list((*(obj)).ib_obj_list);
            kfree(((obj) as *const core::ffi::c_void));
        }
    }
}

// source line 777
unsafe extern "C" fn snapshot_release(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) -> i32 {
    let mut snapshot_free: bool = ((0 as i32)) != 0;
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    { let __lp = ((&raw mut (*(snapshot)).sysfs_read)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((*(device)).snapshot) != (snapshot)) {
        ret = ((5 as i32)).wrapping_neg();
        if (!(((*(snapshot)).sysfs_read) != 0)) {
            snapshot_free = ((1 as i32)) != 0;
        }
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if snapshot_free {
        kgsl_free_snapshot(snapshot);
    }
    return ret;
}

// source line 802
unsafe extern "C" fn snapshot_show(mut filep: *mut file, mut kobj: *mut kobject, mut attr: *const bin_attribute, mut buf: *mut u8, mut off: i64, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut snapshot: *mut kgsl_snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
    let mut head: kgsl_snapshot_section_header = core::mem::zeroed::<kgsl_snapshot_section_header>();
    let mut itr: snapshot_obj_itr = core::mem::zeroed::<snapshot_obj_itr>();
    let mut ret: i32 = 0 as i32;
    let mut snapshot_free: bool = false;
    '__lbl_done: {
        device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        snapshot = (*(device)).snapshot;
        if ((snapshot) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot))) {
            if (*(snapshot)).first_read {
                if (off) != 0 {
                    ret = ((5 as i32)).wrapping_neg();
                } else {
                    (*(snapshot)).first_read = ((0 as i32)) != 0;
                }
            }
            if (!((ret) != 0)) {
                { let __lp = ((&raw mut (*(snapshot)).sysfs_read)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if (ret) != 0 {
            return ((ret) as i64);
        }
        if ((snapshot) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot))) {
            return (0 as i64);
        }
        ret = wait_for_completion_interruptible((((&raw mut (*(snapshot)).dump_gate)) as *mut completion));
        if (ret) != 0 {
            snapshot_release(device, snapshot);
            return ((ret) as i64);
        }
        obj_itr_init((((&raw mut (itr))) as *mut snapshot_obj_itr), buf, off, count);
        ret = obj_itr_out((((&raw mut (itr))) as *mut snapshot_obj_itr), (((*(snapshot)).start) as *mut core::ffi::c_void), (((*(snapshot)).size) as i32));
        if ((ret) == ((0 as i32))) {
            break '__lbl_done;
        }
        if !((*(snapshot)).mempool).is_null() {
            ret = obj_itr_out((((&raw mut (itr))) as *mut snapshot_obj_itr), (((*(snapshot)).mempool) as *mut core::ffi::c_void), (((*(snapshot)).mempool_size) as i32));
            if ((ret) == ((0 as i32))) {
                break '__lbl_done;
            }
        }
        {
            core::ptr::write_unaligned(((&raw mut (head).magic)) as *mut u16, (((43981 as i32)) as u16));
            core::ptr::write_unaligned(((&raw mut (head).id)) as *mut u16, (((65535 as i32)) as u16));
            core::ptr::write_unaligned(((&raw mut (head).size)) as *mut u32, (((8u64)) as u32));
            obj_itr_out((((&raw mut (itr))) as *mut snapshot_obj_itr), (((((&raw mut (head))) as *mut kgsl_snapshot_section_header)) as *mut core::ffi::c_void), (((8u64)) as i32));
        }
        if (((itr).write) == ((0 as u64))) {
            snapshot_free = ((0 as i32)) != 0;
            mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
            if (({ let __lp = ((&raw mut (*(snapshot)).sysfs_read)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as u32))) {
                if (((*(device)).snapshot) == (snapshot)) {
                    (*(device)).snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
                }
                snapshot_free = ((1 as i32)) != 0;
            }
            mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
            if snapshot_free {
                kgsl_free_snapshot(snapshot);
            }
            return (0 as i64);
        }
    } // label: done
    ret = snapshot_release(device, snapshot);
    return (((if ((ret) < ((0 as i32))) { ((ret) as u64) } else { (itr).write })) as i64);
    0 as i64
}

// source line 899
unsafe extern "C" fn faultcount_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (*(device)).snapshot_faultcount)) as i64);
}

// source line 905
unsafe extern "C" fn faultcount_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    if (count) != 0 {
        (*(device)).snapshot_faultcount = (0 as u32);
    }
    return ((count) as i64);
}

// source line 915
unsafe extern "C" fn force_panic_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(device)).force_panic) as i32))) as i64);
}

// source line 921
unsafe extern "C" fn force_panic_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (*(device)).force_panic)) as *mut bool));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 931
unsafe extern "C" fn skip_ib_capture_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(device)).skip_ib_capture) as i32))) as i64);
}

// source line 937
unsafe extern "C" fn skip_ib_capture_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (*(device)).skip_ib_capture)) as *mut bool));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 947
unsafe extern "C" fn prioritize_unrecoverable_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(device)).prioritize_unrecoverable) as i32))) as i64);
}

// source line 955
unsafe extern "C" fn prioritize_unrecoverable_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (*(device)).prioritize_unrecoverable)) as *mut bool));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 965
unsafe extern "C" fn snapshot_crashdumper_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(device)).snapshot_crashdumper) as i32))) as i64);
}

// source line 972
unsafe extern "C" fn snapshot_crashdumper_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (*(device)).snapshot_crashdumper)) as *mut bool));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 982
unsafe extern "C" fn timestamp_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    let mut timestamp: u64 = 0 as u64;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    timestamp = (if !((*(device)).snapshot).is_null() { (*((*(device)).snapshot)).timestamp } else { (0 as u64) });
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((scnprintf(buf, (4096 as u64), ((b"%lu\n\0".as_ptr()) as *const u8), timestamp)) as i64);
}

// source line 992
unsafe extern "C" fn snapshot_legacy_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(device)).snapshot_legacy) as i32))) as i64);
}

// source line 997
unsafe extern "C" fn snapshot_legacy_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (*(device)).snapshot_legacy)) as *mut bool));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 1032
unsafe extern "C" fn snapshot_sysfs_show(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *mut u8) -> i64 {
    let mut pattr: *mut kgsl_snapshot_attribute = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_attribute) };
    let mut device: *mut kgsl_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut ret: i64 = 0 as i64;
    if ((!(device).is_null()) && (((*(pattr)).show).is_some())) {
        ret = (((*(pattr)).show).unwrap_unchecked())(device, buf);
    } else {
        ret = ((((5 as i32)).wrapping_neg()) as i64);
    }
    return ret;
}

// source line 1047
unsafe extern "C" fn snapshot_sysfs_store(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut pattr: *mut kgsl_snapshot_attribute = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_attribute) };
    let mut device: *mut kgsl_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut ret: i64 = ((((5 as i32)).wrapping_neg()) as i64);
    if ((*(pattr)).store).is_some() {
        ret = (((*(pattr)).store).unwrap_unchecked())(device, buf, count);
    }
    return ret;
}

// source line 1080
unsafe extern "C" fn kgsl_panic_notifier_callback(mut nb: *mut notifier_block, mut action: u64, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((3960 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    (*(device)).gmu_fault = ((1 as i32)) != 0;
    kgsl_device_snapshot_atomic(device);
    return (1 as i32);
}

// source line 1093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_snapshot_probe(mut device: *mut kgsl_device, mut size: u32) {
    ((*(device)).snapshot_memory).size = size;
    ((*(device)).snapshot_memory).ptr = dma_alloc_coherent((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((((*(device)).snapshot_memory).size) as u64), (((&raw mut ((*(device)).snapshot_memory).dma_handle)) as *mut u64), (3264 as u32));
    if ({ let mut __ret_warn_on: i32 = (((!((!((((!(!(((*(device)).snapshot_memory).ptr).is_null()))) && (((size) > ((((1048576 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_snapshot_58();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        ((*(device)).snapshot_memory).size = (((1048576 as i32)) as u32);
        ((*(device)).snapshot_memory).ptr = devm_kzalloc((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((((*(device)).snapshot_memory).size) as u64), (3264 as u32));
    }
    if (!(!(((*(device)).snapshot_memory).ptr).is_null())) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"KGSL failed to allocate memory for snapshot\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    (*(device)).snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
    (*(device)).snapshot_faultcount = (0 as u32);
    (*(device)).force_panic = ((0 as i32)) != 0;
    (*(device)).snapshot_crashdumper = ((1 as i32)) != 0;
    (*(device)).snapshot_legacy = ((0 as i32)) != 0;
    (*(device)).snapshot_atomic = ((0 as i32)) != 0;
    ((*(device)).panic_nb).notifier_call = Some(kgsl_panic_notifier_callback);
    ((*(device)).panic_nb).priority = (1 as i32);
    (*(device)).snapshot_ctxt_record_size = (((65536 as i32)) as u64);
    (*(device)).prioritize_unrecoverable = ((0 as i32)) != 0;
    if (kobject_init_and_add((((&raw mut (*(device)).snapshot_kobj)) as *mut kobject), (((((&raw mut (ktype_snapshot))) as *mut kobj_type)) as *const kobj_type), (((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), ((b"snapshot\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    { let mut __ret_warn_on: i32 = (((!((!((sysfs_create_bin_file((((&raw mut (*(device)).snapshot_kobj)) as *mut kobject), (((((&raw mut (snapshot_attr))) as *mut bin_attribute)) as *const bin_attribute))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_snapshot_59();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    { let mut __ret_warn_on: i32 = (((!((!((sysfs_create_files((((&raw mut (*(device)).snapshot_kobj)) as *mut kobject), (((((&raw mut (snapshot_attrs))) as *mut *const attribute)) as *const *const attribute))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_snapshot_60();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    atomic_notifier_chain_register((((&raw mut (panic_notifier_list))) as *mut atomic_notifier_head), (((&raw mut (*(device)).panic_nb)) as *mut notifier_block));
}

// source line 1151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_snapshot_close(mut device: *mut kgsl_device) {
    if ((((*(device)).snapshot_memory).ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return;
    }
    kgsl_remove_from_minidump(((b"GPU_SNAPSHOT\0".as_ptr()) as *mut u8), ((((*(device)).snapshot_memory).ptr) as u64), snapshot_phy_addr(device), ((((*(device)).snapshot_memory).size) as u64));
    atomic_notifier_chain_unregister((((&raw mut (panic_notifier_list))) as *mut atomic_notifier_head), (((&raw mut (*(device)).panic_nb)) as *mut notifier_block));
    sysfs_remove_bin_file((((&raw mut (*(device)).snapshot_kobj)) as *mut kobject), (((((&raw mut (snapshot_attr))) as *mut bin_attribute)) as *const bin_attribute));
    sysfs_remove_files((((&raw mut (*(device)).snapshot_kobj)) as *mut kobject), (((((&raw mut (snapshot_attrs))) as *mut *const attribute)) as *const *const attribute));
    kobject_put((((&raw mut (*(device)).snapshot_kobj)) as *mut kobject));
    if (((*(device)).snapshot_memory).dma_handle) != 0 {
        dma_free_coherent((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((((*(device)).snapshot_memory).size) as u64), ((*(device)).snapshot_memory).ptr, ((*(device)).snapshot_memory).dma_handle);
    }
}

// source line 1183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_add_ib_obj_list(mut snapshot: *mut kgsl_snapshot, mut ib_obj_list: *mut adreno_ib_object_list) -> i32 {
    let mut obj: *mut kgsl_snapshot_cp_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_cp_obj);
    obj = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_snapshot_cp_obj);
    if (!(!(obj).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(obj)).ib_obj_list = ib_obj_list;
    list_add((((&raw mut (*(obj)).node)) as *mut list_head), (((&raw mut (*(snapshot)).cp_list)) as *mut list_head));
    return (0 as i32);
}

// source line 1196
unsafe extern "C" fn _mempool_add_object(mut snapshot: *mut kgsl_snapshot, mut data: *mut u8, mut obj: *mut kgsl_snapshot_object) -> u64 {
    let mut section: *mut kgsl_snapshot_section_header = ((data) as *mut kgsl_snapshot_section_header);
    let mut header: *mut kgsl_snapshot_gpu_object_v2 = (((data).wrapping_offset(((8u64)) as isize)) as *mut kgsl_snapshot_gpu_object_v2);
    let mut dest: *mut u8 = ((data).wrapping_offset(((8u64)) as isize)).wrapping_offset(((28u64)) as isize);
    let mut size: u64 = (*(obj)).size;
    if (!(!(kgsl_memdesc_map((((&raw mut (*((*(obj)).entry)).memdesc)) as *mut kgsl_memdesc))).is_null())) {
        { {
}
_dev_err((((*((*(snapshot)).device)).dev) as *const device), ((b"snapshot: failed to map GPU object\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(section)).magic)) as *mut u16, (((43981 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(section)).id)) as *mut u16, (((2818 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(section)).size)) as *mut u32, ((((((size).wrapping_add((28u64)))).wrapping_add((8u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u64, ((size) >> (((2 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (*(obj)).gpuaddr);
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_pagetable_get_ttbr0((*((*((*(obj)).entry)).r#priv)).pagetable));
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (*(obj)).r#type);
    if kgsl_addr_range_overlap((*(obj)).gpuaddr, (*(obj)).size, (*(snapshot)).ib1base, (((*(snapshot)).ib1size) as u64)) {
        (*(snapshot)).ib1dumped = ((1 as i32)) != 0;
    }
    if kgsl_addr_range_overlap((*(obj)).gpuaddr, (*(obj)).size, (*(snapshot)).ib2base, (((*(snapshot)).ib2size) as u64)) {
        (*(snapshot)).ib2dumped = ((1 as i32)) != 0;
    }
    memcpy(((dest) as *mut core::ffi::c_void), (((((((*((*(obj)).entry)).memdesc).hostptr) as *mut u8).wrapping_offset(((*(obj)).offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), size);
    kgsl_memdesc_unmap((((&raw mut (*((*(obj)).entry)).memdesc)) as *mut kgsl_memdesc));
    return ((core::ptr::read_unaligned(((&raw mut (*(section)).size)) as *const u32)) as u64);
}

// source line 1244
unsafe extern "C" fn kgsl_snapshot_save_frozen_objs(mut work: *mut work_struct) {
    let mut snapshot: *mut kgsl_snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
    let mut obj: *mut kgsl_snapshot_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object);
    let mut tmp: *mut kgsl_snapshot_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object);
    let mut size: u64 = 0 as u64;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ret: u64 = 0 as u64;
    '__lbl_gmu_only: {
        '__lbl_done: {
            snapshot = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot) };
            size = (0 as u64);
            if (*((*(snapshot)).device)).gmu_fault {
                break '__lbl_gmu_only;
            }
            kgsl_snapshot_process_ib_obj_list(snapshot);
            {
                obj = { {
}
((((((((*((((&raw mut (*(snapshot)).obj_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_snapshot_object = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; obj = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(snapshot)).obj_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    (*(obj)).size = (((((*(obj)).size).wrapping_add((3 as u64)))) & ((!((3 as u64)))));
                    { let __old = size; let __nv = __old.wrapping_add((((((*(obj)).size).wrapping_add((28u64)))).wrapping_add((8u64)))); size = __nv; __nv };
                }
            }
            if ((size) == ((0 as u64))) {
                break '__lbl_done;
            }
            (*(snapshot)).mempool = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof(size);
    {
    }
} else {
    _res = vmalloc_noprof(size);
}
_res } }) as *mut u8);
            ptr = (((*(snapshot)).mempool) as *mut core::ffi::c_void);
            (*(snapshot)).mempool_size = (0 as u64);
            {
                { { let __v: *mut kgsl_snapshot_object = { {
}
((((((((*((((&raw mut (*(snapshot)).obj_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; obj = __v; __v }; { let __v: *mut kgsl_snapshot_object = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; tmp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut kgsl_snapshot_object = tmp; obj = __v; __v }; { let __v: *mut kgsl_snapshot_object = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_snapshot_object) }; tmp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(snapshot)).obj_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if !((*(snapshot)).mempool).is_null() {
                        ret = _mempool_add_object(snapshot, ((ptr) as *mut u8), obj);
                        { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset((ret) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
                        { let __lp = ((&raw mut (*(snapshot)).mempool_size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(ret); *__lp = __nv; __nv };
                    }
                    kgsl_snapshot_put_object(obj);
                }
            }
        } // label: done
        kgsl_process_private_put((*(snapshot)).process);
        (*(snapshot)).process = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
        if ((((*(snapshot)).ib1base) != 0) && ((!((*(snapshot)).ib1dumped)))) {
            { {
}
_dev_err((((*((*(snapshot)).device)).dev) as *const device), ((b"snapshot: Active IB1:%016llx not dumped\n\0".as_ptr()) as *const u8), (*(snapshot)).ib1base);
 };
        } else {
            if ((((*(snapshot)).ib2base) != 0) && ((!((*(snapshot)).ib2dumped)))) {
                { {
}
_dev_err((((*((*(snapshot)).device)).dev) as *const device), ((b"snapshot: Active IB2:%016llx not dumped\n\0".as_ptr()) as *const u8), (*(snapshot)).ib2base);
 };
            }
        }
    } // label: gmu_only
    {
        if core::hint::unlikely((((!((*((*(snapshot)).device)).skip_ib_capture))) && (((((*((*(snapshot)).device)).force_panic) as i32)) != 0))) {
            __kabi_asm_msm_kgsl_kgsl_snapshot_61();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    complete_all((((&raw mut (*(snapshot)).dump_gate)) as *mut completion));
}

