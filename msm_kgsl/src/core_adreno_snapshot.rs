// ===========================================================================
// LAYER 1: Module Core Logic — adreno_snapshot
// Source: qcom/opensource/graphics-kernel/adreno_snapshot.c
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
    pub static mut ib_max_objs: i32 = 0 as i32;
    pub static mut snapshot_frozen_objsize: u64 = 0 as u64;
    pub static mut objbuf: [kgsl_snapshot_object; 64] = [unsafe { core::mem::zeroed() }; 64];
    pub static mut objbufptr: u32 = 0 as u32;
}
use __globals::ib_max_objs;
use __globals::snapshot_frozen_objsize;
use __globals::objbuf;
use __globals::objbufptr;

// source line 34
#[inline(always)]
unsafe extern "C" fn adreno_rb_ctxtswitch(mut adreno_dev: *mut adreno_device, mut cmd: *mut u32) -> i32 {
    return (((((((*(cmd).wrapping_offset(((0 as i32)) as isize))) == (cp_packet(adreno_dev, (16 as i32), (((1 as i32)) as u32))))) && ((((*(cmd).wrapping_offset(((1 as i32)) as isize))) == ((((783138543 as i32)) as u32)))))) as i32);
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_push_object(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut dwords: u64) {
    let mut index: i32 = 0 as i32;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    if ((((process) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private)))) || (((gpuaddr) == ((0 as u64))))) {
        return;
    }
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u32)) < (objbufptr))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr) == (gpuaddr))) && ((((*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv) == (process)))) {
                if (!(kgsl_gpuaddr_in_memdesc((((((&raw mut (*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc), gpuaddr, ((dwords) << (((2 as i32)) as u32))))) {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: gpuaddr 0x%016llX size is less than requested\n\0".as_ptr()) as *const u8), gpuaddr);
 };
                    return;
                }
                ((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size = { let mut __UNIQUE_ID_x__758: u64 = ((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size;
let mut __UNIQUE_ID_y__759: u64 = ((dwords) << (((2 as i32)) as u32));
(if ((__UNIQUE_ID_x__758) > (__UNIQUE_ID_y__759)) { __UNIQUE_ID_x__758 } else { __UNIQUE_ID_y__759 }) };
                return;
            }
        }
    }
    if ((objbufptr) == ((((64 as i32)) as u32))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: too many snapshot objects\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    entry = kgsl_sharedmem_find(process, gpuaddr);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Can't find entry for 0x%016llX\n\0".as_ptr()) as *const u8), gpuaddr);
 };
        return;
    }
    if ((((gpuaddr).wrapping_add(((dwords) << (((2 as i32)) as u32))))) > (((((*(entry)).memdesc).gpuaddr).wrapping_add(((*(entry)).memdesc).size)))) {
        dwords = ((((((*(entry)).memdesc).size).wrapping_sub(((gpuaddr).wrapping_sub(((*(entry)).memdesc).gpuaddr))))) >> (((2 as i32)) as u32));
    }
    if (!(kgsl_gpuaddr_in_memdesc((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc), gpuaddr, ((dwords) << (((2 as i32)) as u32))))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Mem entry 0x%016llX is too small\n\0".as_ptr()) as *const u8), gpuaddr);
 };
        kgsl_mem_entry_put(entry);
        return;
    }
    ((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((objbufptr) as isize))).gpuaddr = gpuaddr;
    ((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((objbufptr) as isize))).size = ((dwords) << (((2 as i32)) as u32));
    ((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset(({ let __old = objbufptr; let __nv = (__old).wrapping_add(1); objbufptr = __nv; __old }) as isize))).entry = entry;
}

// source line 122
unsafe extern "C" fn find_object(mut gpuaddr: u64, mut process: *mut kgsl_process_private) -> i32 {
    let mut index: i32 = 0 as i32;
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u32)) < (objbufptr))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr) == (gpuaddr))) && ((((*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv) == (process)))) {
                return index;
            }
        }
    }
    return ((2 as i32)).wrapping_neg();
}

// source line 143
unsafe extern "C" fn snapshot_freeze_obj_list(mut snapshot: *mut kgsl_snapshot, mut process: *mut kgsl_process_private, mut ib_obj_list: *mut adreno_ib_object_list) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ib_objs: *mut adreno_ib_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ib_obj_list)).num_objs))) { break '__kf_loop_1; }
            let mut temp_ret: i32 = 0 as i32;
            let mut index: i32 = 0 as i32;
            let mut freeze: i32 = (1 as i32);
            ib_objs = (((((*(ib_obj_list)).obj_list).wrapping_offset((i) as isize))) as *mut adreno_ib_object);
            {
                index = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                    if !(((((index) as u32)) < (objbufptr))) { break '__kf_loop_2; }
                    if ((((((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr) <= ((*(ib_objs)).gpuaddr))) && (((((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr).wrapping_add(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size))) >= ((((*(ib_objs)).gpuaddr).wrapping_add((*(ib_objs)).size))))))) && ((((*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv) == (process)))) {
                        freeze = (0 as i32);
                        atomic_and((!((((4096 as u64)) as i32))), (((&raw mut ((*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).memdesc).r#priv)) as *mut atomic_t));
                        break '__kf_loop_2;
                    }
                }
            }
            if (freeze) != 0 {
                temp_ret = kgsl_snapshot_get_object(snapshot, process, (*(ib_objs)).gpuaddr, (*(ib_objs)).size, (((*(ib_objs)).snapshot_obj_type) as u32));
                if ((temp_ret) < ((0 as i32))) {
                    if ((ret) >= ((0 as i32))) {
                        ret = temp_ret;
                    }
                } else {
                    { let __old = snapshot_frozen_objsize; let __nv = __old.wrapping_add(((temp_ret) as u64)); snapshot_frozen_objsize = __nv; __nv };
                }
            }
        }
    }
    return ret;
}

// source line 187
#[inline(always)]
unsafe extern "C" fn adreno_ib_addr_overlap(mut ibaddr: u64, mut gpuaddr: u64, mut dwords: u64) -> bool {
    let mut size: u64 = ((dwords) << (((2 as i32)) as u32));
    if ((size) > ((((!((0 as u64)))).wrapping_sub(gpuaddr)))) {
        return ((0 as i32)) != 0;
    }
    return ((((ibaddr) >= (gpuaddr))) && (((ibaddr) < (((gpuaddr).wrapping_add(size))))));
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_parse_ib(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut dwords: u64) {
    let mut ib_obj_list: *mut adreno_ib_object_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list);
    if adreno_ib_addr_overlap((*(snapshot)).ib1base, gpuaddr, dwords) {
        (*(snapshot)).ib1base = gpuaddr;
        (*(snapshot)).ib1size = ((dwords) as u32);
        kgsl_snapshot_push_object(device, process, gpuaddr, dwords);
        return;
    }
    if (kgsl_snapshot_have_object(snapshot, process, gpuaddr, ((dwords) << (((2 as i32)) as u32)))) != 0 {
        return;
    }
    if ((((7 as i32)).wrapping_neg()) == (adreno_ib_create_object_list(device, process, gpuaddr, dwords, (*(snapshot)).ib2base, (((&raw mut (ib_obj_list))) as *mut *mut adreno_ib_object_list)))) {
        ib_max_objs = (1 as i32);
    }
    if !(ib_obj_list).is_null() {
        kgsl_snapshot_add_ib_obj_list(snapshot, ib_obj_list);
    }
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_parse_ib_lpac(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut dwords: u64) {
    let mut ib_obj_list: *mut adreno_ib_object_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list);
    if adreno_ib_addr_overlap((*(snapshot)).ib1base_lpac, gpuaddr, dwords) {
        (*(snapshot)).ib1base_lpac = gpuaddr;
        (*(snapshot)).ib1size_lpac = ((dwords) as u32);
        kgsl_snapshot_push_object(device, process, gpuaddr, dwords);
        return;
    }
    if (kgsl_snapshot_have_object(snapshot, process, gpuaddr, ((dwords) << (((2 as i32)) as u32)))) != 0 {
        return;
    }
    if ((((7 as i32)).wrapping_neg()) == (adreno_ib_create_object_list(device, process, gpuaddr, dwords, (*(snapshot)).ib2base_lpac, (((&raw mut (ib_obj_list))) as *mut *mut adreno_ib_object_list)))) {
        ib_max_objs = (1 as i32);
    }
    if !(ib_obj_list).is_null() {
        kgsl_snapshot_add_ib_obj_list(snapshot, ib_obj_list);
    }
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_dump_all_ibs(mut device: *mut kgsl_device, mut rbptr: *mut u32, mut snapshot: *mut kgsl_snapshot) {
    let mut index: i32 = (0 as i32);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    {
        index = (0 as i32);
        '__kf_loop_1: while ((index) < ((8192 as i32))) {
            if (adreno_cmd_is_ib(adreno_dev, (*(rbptr).wrapping_offset((index) as isize)))) != 0 {
                let mut ibaddr: u64 = 0 as u64;
                let mut ibsize: u64 = 0 as u64;
                ibaddr = (((*(rbptr).wrapping_offset(({ let __a: i32 = ((index).wrapping_add((2 as i32))); let __b: i32 = (8192 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as u64);
                ibaddr = ((((ibaddr) << (((32 as i32)) as u32))) | ((((*(rbptr).wrapping_offset(({ let __a: i32 = ((index).wrapping_add((1 as i32))); let __b: i32 = (8192 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as u64)));
                ibsize = (((*(rbptr).wrapping_offset(({ let __a: i32 = ((index).wrapping_add((3 as i32))); let __b: i32 = (8192 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as u64);
                { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
                if kgsl_gpuaddr_in_memdesc((((*(iommu)).setstate) as *const kgsl_memdesc), ibaddr, ibsize) {
                    continue '__kf_loop_1;
                }
                if kgsl_gpuaddr_in_memdesc((((*(adreno_dev)).pwron_fixup) as *const kgsl_memdesc), ibaddr, ibsize) {
                    continue '__kf_loop_1;
                }
                adreno_parse_ib(device, snapshot, (*(snapshot)).process, ibaddr, ibsize);
            } else {
                index = ((index).wrapping_add((1 as i32)));
            }
        }
    }
}

// source line 314
unsafe extern "C" fn snapshot_rb_ibs(mut device: *mut kgsl_device, mut rb: *mut adreno_ringbuffer, mut snapshot: *mut kgsl_snapshot) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut rbptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rptr: u32 = adreno_get_rptr(rb);
    let mut index: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut parse_ibs: i32 = (0 as i32);
    let mut ib_parse_start: i32 = 0 as i32;
    if (*(device)).snapshot_atomic {
        return;
    }
    rbptr = (((*((*(rb)).buffer_desc)).hostptr) as *mut u32);
    if (*(device)).dump_all_ibs {
        adreno_snapshot_dump_all_ibs(device, rbptr, snapshot);
        return;
    }
    index = ((rptr) as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            { let __old = index; let __nv = (__old).wrapping_sub(1); index = __nv; __old };
            if ((index) < ((0 as i32))) {
                index = (8188 as i32);
                if ((((index) as u32)) < ((*(rb)).wptr)) {
                    index = (((*(rb)).wptr) as i32);
                    break '__kf_loop_1;
                }
            }
            if (adreno_cmd_is_ib(adreno_dev, (*(rbptr).wrapping_offset((index) as isize)))) != 0 {
                let mut ibaddr: u64 = 0 as u64;
                let mut ibsize: u64 = 0 as u64;
                ibaddr = (((*(rbptr).wrapping_offset((((index).wrapping_add((2 as i32)))) as isize))) as u64);
                ibaddr = ((((ibaddr) << (((32 as i32)) as u32))) | ((((*(rbptr).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as u64)));
                ibsize = (((*(rbptr).wrapping_offset((((index).wrapping_add((3 as i32)))) as isize))) as u64);
                if adreno_ib_addr_overlap((*(snapshot)).ib1base, ibaddr, ibsize) {
                    (*(snapshot)).ib1base = ibaddr;
                    (*(snapshot)).ib1size = ((ibsize) as u32);
                    break '__kf_loop_1;
                }
            }
        }
        if !(((((index) as u32)) != ((*(rb)).wptr))) { break '__kf_loop_1; }
    }
    if ((((index) as u32)) == ((*(rb)).wptr)) {
        adreno_snapshot_dump_all_ibs(device, (((*((*(rb)).buffer_desc)).hostptr) as *mut u32), snapshot);
        return;
    }
    '__kf_loop_2: while ((((index) as u32)) != ((*(rb)).wptr)) {
        { let __old = index; let __nv = (__old).wrapping_sub(1); index = __nv; __old };
        if ((index) < ((0 as i32))) {
            index = (8190 as i32);
            if ((((index) as u32)) < ((*(rb)).wptr)) {
                index = (((*(rb)).wptr) as i32);
                break '__kf_loop_2;
            }
        }
        if (((((*(rbptr).wrapping_offset((index) as isize))) == (cp_packet(adreno_dev, (16 as i32), (((1 as i32)) as u32))))) && ((((*(rbptr).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) == ((((783138543 as i32)) as u32))))) {
            break '__kf_loop_2;
        }
    }
    ib_parse_start = index;
    index = (((*(rb)).wptr) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8192 as i32)))) { break '__kf_loop_3; }
            if ((((parse_ibs) == ((0 as i32)))) && (((index) == (ib_parse_start)))) {
                parse_ibs = (1 as i32);
            } else {
                if ((((((index) as u32)) == (rptr))) || ((adreno_rb_ctxtswitch(adreno_dev, ((((rbptr).wrapping_offset((index) as isize))) as *mut u32))) != 0)) {
                    parse_ibs = (0 as i32);
                }
            }
            if (((parse_ibs) != 0) && ((adreno_cmd_is_ib(adreno_dev, (*(rbptr).wrapping_offset((index) as isize)))) != 0)) {
                let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
                let mut ibaddr: u64 = 0 as u64;
                let mut ibsize: u64 = 0 as u64;
                ibaddr = (((*(rbptr).wrapping_offset((((index).wrapping_add((2 as i32)))) as isize))) as u64);
                ibaddr = ((((ibaddr) << (((32 as i32)) as u32))) | ((((*(rbptr).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as u64)));
                ibsize = (((*(rbptr).wrapping_offset((((index).wrapping_add((3 as i32)))) as isize))) as u64);
                index = { let __a: i32 = ((index).wrapping_add((1 as i32))); let __b: i32 = (8192 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
                if kgsl_gpuaddr_in_memdesc((((*(iommu)).setstate) as *const kgsl_memdesc), ibaddr, ibsize) {
                    continue '__kf_loop_3;
                }
                if kgsl_gpuaddr_in_memdesc((((*(adreno_dev)).pwron_fixup) as *const kgsl_memdesc), ibaddr, ibsize) {
                    continue '__kf_loop_3;
                }
                adreno_parse_ib(device, snapshot, (*(snapshot)).process, ibaddr, ibsize);
            } else {
                index = { let __a: i32 = ((index).wrapping_add((1 as i32))); let __b: i32 = (8192 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
            }
        }
    }
}

// source line 480
unsafe extern "C" fn snapshot_rb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_rb_v2 = ((buf) as *mut kgsl_snapshot_rb_v2);
    let mut data: *mut u32 = (((buf).wrapping_offset(((44u64)) as isize)) as *mut u32);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut snap_rb_params: *mut snapshot_rb_params = ((r#priv) as *mut snapshot_rb_params);
    let mut snapshot: *mut kgsl_snapshot = (*(snap_rb_params)).snapshot;
    let mut rb: *mut adreno_ringbuffer = (*(snap_rb_params)).rb;
    if ((remain) < ((32812 as u64))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Not enough memory for the rb section\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).start)) as *mut i32, (0 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).end)) as *mut i32, (8192 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).wptr)) as *mut i32, (((*(rb)).wptr) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).rptr)) as *mut i32, ((adreno_get_rptr(rb)) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).rbsize)) as *mut i32, (8192 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, (8192 as i32));
    adreno_rb_readtimestamp(adreno_dev, ((rb) as *mut core::ffi::c_void), (((3 as i32)) as u32), (((&raw mut (*(header)).timestamp_queued)) as *mut u32));
    adreno_rb_readtimestamp(adreno_dev, ((rb) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (*(header)).timestamp_retired)) as *mut u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (*((*(rb)).buffer_desc)).gpuaddr);
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut u32, (((*(rb)).id) as u32));
    if ((rb) == ((*(adreno_dev)).cur_rb)) {
        snapshot_rb_ibs(device, rb, snapshot);
    }
    memcpy(((data) as *mut core::ffi::c_void), (((*((*(rb)).buffer_desc)).hostptr) as *const core::ffi::c_void), (((32768 as i32)) as u64));
    return (32812 as u64);
}

// source line 525
unsafe extern "C" fn _count_mem_entries(mut id: i32, mut ptr: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut count: *mut i32 = ((data) as *mut i32);
    (*(count)) = (((*(count))).wrapping_add((1 as i32)));
    return (0 as i32);
}

// source line 538
unsafe extern "C" fn snapshot_capture_mem_list(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mem_list_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_mem_list_v2);
    let mut id: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut num_mem: i32 = 0 as i32;
    let mut process: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut m: *mut mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_entry);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_mem_list_v2);
        index = (0 as i32);
        ret = (0 as i32);
        num_mem = (0 as i32);
        process = ((r#priv) as *mut kgsl_process_private);
        m = (((buf).wrapping_offset(((12u64)) as isize)) as *mut mem_entry);
        if ((process) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private))) {
            return (0 as u64);
        }
        spin_lock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
        idr_for_each((((((&raw mut (*(process)).mem_idr)) as *mut idr)) as *const idr), Some(_count_mem_entries), (((((&raw mut (num_mem))) as *mut i32)) as *mut core::ffi::c_void));
        if ((num_mem) == ((0 as i32))) {
            break '__lbl_out;
        }
        if ((remain) < (((((((num_mem) as u64)).wrapping_mul((20u64)))).wrapping_add((12u64))))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Not enough memory for the mem list\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_out;
        }
        core::ptr::write_unaligned(((&raw mut (*(header)).num_entries)) as *mut i32, num_mem);
        core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_pagetable_get_ttbr0((*(process)).pagetable));
        {
            id = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
                if !((({ let __v: *mut kgsl_mem_entry = ((idr_get_next((((&raw mut (*(process)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry); entry = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)))) { break '__kf_loop_1; }
                core::ptr::write_unaligned(((&raw mut ((*(m).wrapping_offset((index) as isize))).gpuaddr)) as *mut u64, ((*(entry)).memdesc).gpuaddr);
                core::ptr::write_unaligned(((&raw mut ((*(m).wrapping_offset((index) as isize))).size)) as *mut u64, ((*(entry)).memdesc).size);
                core::ptr::write_unaligned(((&raw mut ((*(m).wrapping_offset((index) as isize))).r#type)) as *mut u32, kgsl_memdesc_get_memtype((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
            }
        }
        ret = (((((12u64)).wrapping_add(((((num_mem) as u64)).wrapping_mul((20u64)))))) as i32);
    } // label: out
    spin_unlock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
    return ((ret) as u64);
    0 as u64
}

// source line 586
unsafe extern "C" fn kgsl_snapshot_add_active_ib_obj_list(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut ib_obj_list: *mut adreno_ib_object_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list);
    let mut index: i32 = ((2 as i32)).wrapping_neg();
    if (!((*(snapshot)).ib1dumped)) {
        index = find_object((*(snapshot)).ib1base, (*(snapshot)).process);
    }
    if ((((index) != (((2 as i32)).wrapping_neg()))) && ((((*(snapshot)).ib1base) == (((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr)))) {
        if ((((7 as i32)).wrapping_neg()) == (adreno_ib_create_object_list(device, (*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv, ((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr, ((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size) >> (((2 as i32)) as u32)), (*(snapshot)).ib2base, (((&raw mut (ib_obj_list))) as *mut *mut adreno_ib_object_list)))) {
            ib_max_objs = (1 as i32);
        }
        if !(ib_obj_list).is_null() {
            snapshot_freeze_obj_list(snapshot, (*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv, ib_obj_list);
            adreno_ib_destroy_obj_list(ib_obj_list);
        }
    } else {
        index = find_object((*(snapshot)).ib2base, (*(snapshot)).process);
        if ((index) != (((2 as i32)).wrapping_neg())) {
            adreno_parse_ib(device, snapshot, (*(snapshot)).process, (*(snapshot)).ib2base, ((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size) >> (((2 as i32)) as u32)));
        }
    }
}

// source line 622
unsafe extern "C" fn kgsl_snapshot_add_active_lpac_ib_obj_list(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut ib_obj_list: *mut adreno_ib_object_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list);
    let mut index: i32 = ((2 as i32)).wrapping_neg();
    if (!((*(snapshot)).ib1dumped_lpac)) {
        index = find_object((*(snapshot)).ib1base_lpac, (*(snapshot)).process_lpac);
    }
    if ((((index) != (((2 as i32)).wrapping_neg()))) && ((((*(snapshot)).ib1base_lpac) == (((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr)))) {
        if ((((7 as i32)).wrapping_neg()) == (adreno_ib_create_object_list(device, (*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv, ((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr, ((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size) >> (((2 as i32)) as u32)), (*(snapshot)).ib2base_lpac, (((&raw mut (ib_obj_list))) as *mut *mut adreno_ib_object_list)))) {
            ib_max_objs = (1 as i32);
        }
        if !(ib_obj_list).is_null() {
            snapshot_freeze_obj_list(snapshot, (*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv, ib_obj_list);
            adreno_ib_destroy_obj_list(ib_obj_list);
        }
    } else {
        index = find_object((*(snapshot)).ib2base_lpac, (*(snapshot)).process_lpac);
        if ((index) != (((2 as i32)).wrapping_neg())) {
            adreno_parse_ib_lpac(device, snapshot, (*(snapshot)).process_lpac, (*(snapshot)).ib2base_lpac, ((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size) >> (((2 as i32)) as u32)));
        }
    }
}

// source line 667
unsafe extern "C" fn active_ib_is_parsed(mut gpuaddr: u64, mut size: u64, mut process: *mut kgsl_process_private) -> bool {
    let mut index: i32 = 0 as i32;
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u32)) < (objbufptr))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr) <= (gpuaddr))) && (((((((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).gpuaddr).wrapping_add(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).size))) >= (((gpuaddr).wrapping_add(size))))))) && ((((*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((index) as isize))).entry)).r#priv) == (process)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 683
unsafe extern "C" fn snapshot_ib(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_ib_v2 = ((buf) as *mut kgsl_snapshot_ib_v2);
    let mut __loc_metadata: *mut snapshot_ib_meta = ((r#priv) as *mut snapshot_ib_meta);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dst: *mut u32 = (((buf).wrapping_offset(((24u64)) as isize)) as *mut u32);
    let mut ib_obj_list: *mut adreno_ib_object_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list);
    let mut snapshot: *mut kgsl_snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot);
    let mut obj: *mut kgsl_snapshot_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object);
    let mut memdesc: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    if ((((((__loc_metadata) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snapshot_ib_meta)))) || ((((*(__loc_metadata)).snapshot) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot)))))) || ((((*(__loc_metadata)).obj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_object))))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: bad metadata\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    snapshot = (*(__loc_metadata)).snapshot;
    obj = (*(__loc_metadata)).obj;
    memdesc = (((&raw mut (*((*(obj)).entry)).memdesc)) as *mut kgsl_memdesc);
    if (!(((*(obj)).size) != 0)) {
        (*(obj)).size = (((*(memdesc)).size).wrapping_sub((((*(obj)).gpuaddr).wrapping_sub((*(memdesc)).gpuaddr))));
    }
    if ((remain) < ((((*(obj)).size).wrapping_add((24u64))))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Not enough memory for the ib\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    src = ((kgsl_gpuaddr_to_vaddr(memdesc, (*(obj)).gpuaddr)) as *mut u32);
    if ((src) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Unable to map GPU memory object 0x%016llX into the kernel\n\0".as_ptr()) as *const u8), (*(obj)).gpuaddr);
 };
        return (0 as u64);
    }
    if (((*(__loc_metadata)).ib1base) == ((*(obj)).gpuaddr)) {
        (*(snapshot)).ib1dumped = active_ib_is_parsed((*(obj)).gpuaddr, (*(obj)).size, (*((*(obj)).entry)).r#priv);
        if ((((7 as i32)).wrapping_neg()) == (adreno_ib_create_object_list(device, (*((*(obj)).entry)).r#priv, (*(obj)).gpuaddr, (((*(obj)).size) >> (((2 as i32)) as u32)), (*(snapshot)).ib2base, (((&raw mut (ib_obj_list))) as *mut *mut adreno_ib_object_list)))) {
            ib_max_objs = (1 as i32);
        }
        if !(ib_obj_list).is_null() {
            snapshot_freeze_obj_list(snapshot, (*((*(obj)).entry)).r#priv, ib_obj_list);
            adreno_ib_destroy_obj_list(ib_obj_list);
        }
    }
    if (((*(__loc_metadata)).ib2base) == ((*(obj)).gpuaddr)) {
        (*(snapshot)).ib2dumped = active_ib_is_parsed((*(obj)).gpuaddr, (*(obj)).size, (*((*(obj)).entry)).r#priv);
    }
    if (((*(__loc_metadata)).ib1base_lpac) == ((*(obj)).gpuaddr)) {
        (*(snapshot)).ib1dumped_lpac = active_ib_is_parsed((*(obj)).gpuaddr, (*(obj)).size, (*((*(obj)).entry)).r#priv);
        if ((((7 as i32)).wrapping_neg()) == (adreno_ib_create_object_list(device, (*((*(obj)).entry)).r#priv, (*(obj)).gpuaddr, (((*(obj)).size) >> (((2 as i32)) as u32)), (*(snapshot)).ib2base_lpac, (((&raw mut (ib_obj_list))) as *mut *mut adreno_ib_object_list)))) {
            ib_max_objs = (1 as i32);
        }
        if !(ib_obj_list).is_null() {
            snapshot_freeze_obj_list(snapshot, (*((*(obj)).entry)).r#priv, ib_obj_list);
            adreno_ib_destroy_obj_list(ib_obj_list);
        }
    }
    if (((*(__loc_metadata)).ib2base_lpac) == ((*(obj)).gpuaddr)) {
        (*(snapshot)).ib2dumped_lpac = active_ib_is_parsed((*(obj)).gpuaddr, (*(obj)).size, (*((*(obj)).entry)).r#priv);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (*(obj)).gpuaddr);
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_pagetable_get_ttbr0((*((*((*(obj)).entry)).r#priv)).pagetable));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u64, (((*(obj)).size) >> (((2 as i32)) as u32)));
    memcpy(((dst) as *mut core::ffi::c_void), ((((src) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (*(obj)).size);
    return (((*(obj)).size).wrapping_add((24u64)));
}

// source line 782
unsafe extern "C" fn dump_object(mut device: *mut kgsl_device, mut obj: i32, mut snapshot: *mut kgsl_snapshot) {
    (metadata).snapshot = snapshot;
    (metadata).obj = (((((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((obj) as isize))) as *mut kgsl_snapshot_object);
    (metadata).ib1base = (*(snapshot)).ib1base;
    (metadata).ib1size = (((*(snapshot)).ib1size) as u64);
    (metadata).ib2base = (*(snapshot)).ib2base;
    (metadata).ib2size = (((*(snapshot)).ib2size) as u64);
    (metadata).ib3base = (*(snapshot)).ib3base;
    (metadata).ib3size = (((*(snapshot)).ib3size) as u64);
    (metadata).ib1base_lpac = (*(snapshot)).ib1base_lpac;
    (metadata).ib1size_lpac = (((*(snapshot)).ib1size_lpac) as u64);
    (metadata).ib2base_lpac = (*(snapshot)).ib2base_lpac;
    (metadata).ib2size_lpac = (((*(snapshot)).ib2size_lpac) as u64);
    kgsl_snapshot_add_section(device, (((1026 as i32)) as u16), snapshot, Some(snapshot_ib), (((((&raw mut (metadata))) as *mut snapshot_ib_meta)) as *mut core::ffi::c_void));
    if !(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((obj) as isize))).entry).is_null() {
        kgsl_memdesc_unmap((((&raw mut (*(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((obj) as isize))).entry)).memdesc)) as *mut kgsl_memdesc));
        kgsl_mem_entry_put(((*((((&raw mut (objbuf))) as *mut kgsl_snapshot_object)).wrapping_offset((obj) as isize))).entry);
    }
}

// source line 813
unsafe extern "C" fn setup_fault_process(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut context: *mut kgsl_context) -> *mut kgsl_process_private {
    let mut hw_ptbase: u64 = 0 as u64;
    let mut proc_ptbase: u64 = 0 as u64;
    let mut process: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut asid: i32 = 0 as i32;
    let mut tmp: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut pt_ttbr0: u64 = 0 as u64;
    '__lbl_done: {
        process = (if !(context).is_null() { (*(context)).proc_priv } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private) });
        if ((((process) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private)))) && ((!((kgsl_process_private_get(process)) != 0)))) {
            process = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
        }
        hw_ptbase = kgsl_mmu_get_current_ttbr0((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), context);
        if !(process).is_null() {
            asid = kgsl_mmu_pagetable_get_asid((*(process)).pagetable, context);
            proc_ptbase = kgsl_mmu_pagetable_get_ttbr0((*(process)).pagetable);
            if ((asid) >= ((0 as i32))) {
                { let __old = proc_ptbase; let __nv = (__old | ({ {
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
((((((asid) as u64)) << (((48 as i32)) as u32))) & ((18446462598732840960 as u64))) } })); proc_ptbase = __nv; __nv };
            }
            if ((hw_ptbase) == (proc_ptbase)) {
                break '__lbl_done;
            }
            kgsl_process_private_put(process);
            process = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: ptbase mismatch hw %llx sw %llx\n\0".as_ptr()) as *const u8), hw_ptbase, proc_ptbase);
 };
        }
        if kgsl_mmu_is_perprocess((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu)) {
            _raw_read_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
            {
                tmp = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; tmp = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(tmp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    pt_ttbr0 = kgsl_mmu_pagetable_get_ttbr0((*(tmp)).pagetable);
                    if ((((pt_ttbr0) == (((hw_ptbase) & ((281474976710655 as u64)))))) && ((kgsl_process_private_get(tmp)) != 0)) {
                        process = tmp;
                        break '__kf_loop_1;
                    }
                }
            }
            _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
        }
    } // label: done
    return process;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private)
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_global(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut memdesc: *mut kgsl_memdesc = ((r#priv) as *mut kgsl_memdesc);
    let mut header: *mut kgsl_snapshot_gpu_object_v2 = ((buf) as *mut kgsl_snapshot_gpu_object_v2);
    let mut ptr: *mut u8 = (buf).wrapping_offset(((28u64)) as isize);
    if (((((IS_ERR_OR_NULL(((memdesc) as *const core::ffi::c_void))) as i32)) != 0) || ((((*(memdesc)).size) == ((0 as u64))))) {
        return (0 as u64);
    }
    if ((remain) < ((((*(memdesc)).size).wrapping_add((28u64))))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Not enough memory for the memdesc\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    if (((*(memdesc)).hostptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: no kernel mapping for global object 0x%016llX\n\0".as_ptr()) as *const u8), (*(memdesc)).gpuaddr);
 };
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u64, (((*(memdesc)).size) >> (((2 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (*(memdesc)).gpuaddr);
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_pagetable_get_ttbr0(((*(device)).mmu).defaultpagetable));
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (5 as i32));
    memcpy(((ptr) as *mut core::ffi::c_void), (((*(memdesc)).hostptr) as *const core::ffi::c_void), (*(memdesc)).size);
    return (((*(memdesc)).size).wrapping_add((28u64)));
}

// source line 904
unsafe extern "C" fn adreno_snapshot_iommu(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(iommu)).setstate) as *mut core::ffi::c_void));
    if adreno_is_preemption_enabled(adreno_dev) {
        kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(iommu)).smmu_info) as *mut core::ffi::c_void));
    }
}

// source line 919
unsafe extern "C" fn adreno_snapshot_ringbuffer(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut rb: *mut adreno_ringbuffer) {
    let mut params: snapshot_rb_params = { let mut __init: snapshot_rb_params = core::mem::zeroed();
__init.snapshot = snapshot;
__init.rb = rb;
__init };
    if ((rb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer))) {
        return;
    }
    kgsl_snapshot_add_section(device, (((770 as i32)) as u16), snapshot, Some(snapshot_rb), (((((&raw mut (params))) as *mut snapshot_rb_params)) as *mut core::ffi::c_void));
}

// source line 934
unsafe extern "C" fn adreno_snapshot_os(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut guilty: *mut kgsl_context, mut guilty_lpac: *mut kgsl_context) {
    let mut sect: *mut kgsl_snapshot_section_header = (((*(snapshot)).ptr) as *mut kgsl_snapshot_section_header);
    let mut header: *mut kgsl_snapshot_linux_v4 = ((((*(snapshot)).ptr).wrapping_offset(((8u64)) as isize)) as *mut kgsl_snapshot_linux_v4);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut remain: u32 = 0 as u32;
    let mut mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut id: i32 = 0 as i32;
    if (((*(snapshot)).remain) < ((168 as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_snapshot_os\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"OS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).osid)) as *mut i32, (515 as i32));
    sized_strscpy((((&raw mut (*(header)).release)) as *mut u8), (((((&raw mut (*(init_utsname())).release)) as *mut u8)) as *const u8), (32 as u64));
    sized_strscpy((((&raw mut (*(header)).version)) as *mut u8), (((((&raw mut (*(init_utsname())).version)) as *mut u8)) as *const u8), (32 as u64));
    core::ptr::write_unaligned(((&raw mut (*(header)).seconds)) as *mut u32, ((ktime_get_real_seconds()) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).power_flags)) as *mut u32, ((((*(device)).pwrctrl).power_flags) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).power_level)) as *mut u32, ((*(device)).pwrctrl).active_pwrlevel);
    core::ptr::write_unaligned(((&raw mut (*(header)).power_interval_timeout)) as *mut u32, ((atomic64_read((((((&raw mut ((*(device)).pwrctrl).interval_timeout)) as *mut atomic64_t)) as *const atomic64_t))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).grpclk)) as *mut u32, ((clk_get_rate((*((((&raw mut ((*(device)).pwrctrl).grp_clks)) as *mut *mut clk)).wrapping_offset(((0 as i32)) as isize)))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_get_current_ttbr0((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), guilty));
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase_lpac)) as *mut u64, kgsl_mmu_get_current_ttbr0((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), guilty_lpac));
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxtcount)) as *mut u32, (0 as u32));
    if !(guilty).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(header)).current_context)) as *mut u32, (*(guilty)).id);
        core::ptr::write_unaligned(((&raw mut (*(header)).pid)) as *mut u32, (((*(guilty)).tid) as u32));
        sized_strscpy((((&raw mut (*(header)).comm)) as *mut u8), (((((&raw mut (*((*(guilty)).proc_priv)).comm)) as *mut u8)) as *const u8), (16 as u64));
    }
    if !(guilty_lpac).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(header)).current_context_lpac)) as *mut u32, (*(guilty_lpac)).id);
        core::ptr::write_unaligned(((&raw mut (*(header)).pid_lpac)) as *mut u32, (((*(guilty_lpac)).tid) as u32));
        sized_strscpy((((&raw mut (*(header)).comm_lpac)) as *mut u8), (((((&raw mut (*((*(guilty_lpac)).proc_priv)).comm)) as *mut u8)) as *const u8), (16 as u64));
    }
    remain = (((((((*(snapshot)).remain).wrapping_sub((8u64)))).wrapping_add((160u64)))) as u32);
    mem = (((((*(snapshot)).ptr).wrapping_offset(((8u64)) as isize)).wrapping_offset(((160u64)) as isize)) as *mut core::ffi::c_void);
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_1; }
            let mut c: *mut kgsl_snapshot_linux_context_v2 = ((mem) as *mut kgsl_snapshot_linux_context_v2);
            if ((((remain) as u64)) < ((16u64))) {
                break '__kf_loop_1;
            }
            kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((3 as i32)) as u32), (((&raw mut (*(c)).timestamp_queued)) as *mut u32));
            kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((&raw mut (*(c)).timestamp_consumed)) as *mut u32));
            kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (*(c)).timestamp_retired)) as *mut u32));
            { let __up = ((&raw mut (*(header)).ctxtcount)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
            { let __old = mem; let __nv = (((__old) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void); mem = __nv; __nv };
            { let __old = remain; let __nv = __old.wrapping_sub((((16u64)) as u32)); remain = __nv; __nv };
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    core::ptr::write_unaligned(((&raw mut (*(sect)).magic)) as *mut u16, (((43981 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(sect)).id)) as *mut u16, (((257 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(sect)).size)) as *mut u32, (((((168 as u64)).wrapping_add(((((core::ptr::read_unaligned(((&raw mut (*(header)).ctxtcount)) as *const u32)) as u64)).wrapping_mul((16u64)))))) as u32));
    { let __lp = ((&raw mut (*(snapshot)).ptr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(sect)).size)) as *const u32)) as isize); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).remain)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(sect)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(sect)).size)) as *const u32)) as u64)); *__lp = __nv; __nv };
}

// source line 1019
unsafe extern "C" fn adreno_static_ib_dump(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut ib1base: u64, mut ib1size: u32, mut ib2base: u64, mut ib2size: u32) {
    if ((process) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private))) {
        return;
    }
    if (((ib1base) != 0) && (((((2 as i32)).wrapping_neg()) == (find_object(ib1base, process))))) {
        let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
        let mut ibsize: u64 = 0 as u64;
        entry = kgsl_sharedmem_find(process, ib1base);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Can't find a memory entry containing IB1BASE %16llx\n\0".as_ptr()) as *const u8), ib1base);
 };
        } else {
            ibsize = ((((*(entry)).memdesc).size).wrapping_sub(((ib1base).wrapping_sub(((*(entry)).memdesc).gpuaddr))));
            kgsl_mem_entry_put(entry);
            kgsl_snapshot_push_object(device, process, ib1base, ((ibsize) >> (((2 as i32)) as u32)));
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"CP_IB1_BASE %16llx is not found in the ringbuffer. Dumping %llx dwords of the buffer\n\0".as_ptr()) as *const u8), ib1base, ((ibsize) >> (((2 as i32)) as u32)));
 };
        }
    }
    if (((ib2base) != 0) && (((((2 as i32)).wrapping_neg()) == (find_object(ib2base, process))))) {
        kgsl_snapshot_push_object(device, process, ib2base, ((ib2size) as u64));
    }
}

// source line 1083
unsafe extern "C" fn adreno_snapshot_sqe(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut data: *mut core::ffi::c_void = (((buf).wrapping_offset(((8u64)) as isize)) as *mut core::ffi::c_void);
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    if ((remain) < ((28 as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_snapshot_sqe\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"SQE VERSION DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (14 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (5 as i32));
    memcpy(data, (((*((*(fw)).memdesc)).hostptr) as *const core::ffi::c_void), (20 as u64));
    return (28 as u64);
}

// source line 1105
unsafe extern "C" fn adreno_snapshot_aqe(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((1 as i32)) as isize))) as *mut adreno_firmware);
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0)) {
        return (0 as u64);
    }
    if ((remain) < ((12 as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_snapshot_aqe\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"AQE VERSION DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (20 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (1 as i32));
    (*(data)) = (*(fw)).version;
    return (12 as u64);
}

// source line 1129
unsafe extern "C" fn adreno_snapshot_firmware(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(adreno_snapshot_sqe), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(adreno_snapshot_aqe), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut context: *mut kgsl_context, mut context_lpac: *mut kgsl_context) {
    let mut i: u32 = 0 as u32;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut header: *mut kgsl_snapshot_header = (((*(snapshot)).ptr) as *mut kgsl_snapshot_header);
    core::ptr::write_unaligned(((&raw mut (*(header)).magic)) as *mut u32, (((1347223554 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuid)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).chipid)) as *mut u32, (*(adreno_dev)).chipid);
    { let __lp = ((&raw mut (*(snapshot)).ptr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((12u64)) as isize); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).remain)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((12u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(snapshot)).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((12u64)); *__lp = __nv; __nv };
    adreno_snapshot_os(device, snapshot, context, context_lpac);
    ib_max_objs = (0 as i32);
    objbufptr = (0 as u32);
    snapshot_frozen_objsize = (0 as u64);
    (*(snapshot)).process = setup_fault_process(device, snapshot, context);
    (*(snapshot)).process_lpac = setup_fault_process(device, snapshot, context_lpac);
    adreno_snapshot_firmware(device, snapshot);
    if ((*(gpudev)).snapshot).is_some() {
        (((*(gpudev)).snapshot).unwrap_unchecked())(adreno_dev, snapshot);
    }
    (*(snapshot)).ib1dumped = ((0 as i32)) != 0;
    (*(snapshot)).ib2dumped = ((0 as i32)) != 0;
    (*(snapshot)).ib1dumped_lpac = ((0 as i32)) != 0;
    (*(snapshot)).ib2dumped_lpac = ((0 as i32)) != 0;
    adreno_snapshot_ringbuffer(device, snapshot, (*(adreno_dev)).cur_rb);
    if (((*(adreno_dev)).prev_rb) != ((*(adreno_dev)).cur_rb)) {
        adreno_snapshot_ringbuffer(device, snapshot, (*(adreno_dev)).prev_rb);
    }
    if (((((*(adreno_dev)).next_rb) != ((*(adreno_dev)).prev_rb))) && ((((*(adreno_dev)).next_rb) != ((*(adreno_dev)).cur_rb)))) {
        adreno_snapshot_ringbuffer(device, snapshot, (*(adreno_dev)).next_rb);
    }
    if (*(device)).snapshot_atomic {
        return;
    }
    kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(device)).memstore) as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(device)).scratch) as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(adreno_dev)).pwron_fixup) as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(adreno_dev)).profile_buffer) as *mut core::ffi::c_void));
    if ((kgsl_mmu_get_mmutype(device)) == ((0 as u32))) {
        adreno_snapshot_iommu(device, snapshot);
    }
    kgsl_snapshot_add_section(device, (((3586 as i32)) as u16), snapshot, Some(snapshot_capture_mem_list), (((*(snapshot)).process) as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((3586 as i32)) as u16), snapshot, Some(snapshot_capture_mem_list), (((*(snapshot)).process_lpac) as *mut core::ffi::c_void));
    adreno_static_ib_dump(device, (*(snapshot)).process, (*(snapshot)).ib1base, (*(snapshot)).ib1size, (*(snapshot)).ib2base, (*(snapshot)).ib2size);
    adreno_static_ib_dump(device, (*(snapshot)).process_lpac, (*(snapshot)).ib1base_lpac, (*(snapshot)).ib1size_lpac, (*(snapshot)).ib2base_lpac, (*(snapshot)).ib2size_lpac);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (objbufptr))) { break '__kf_loop_1; }
            dump_object(device, ((i) as i32), snapshot);
        }
    }
    if (((!((*(snapshot)).ib1dumped))) || ((!((*(snapshot)).ib2dumped)))) {
        kgsl_snapshot_add_active_ib_obj_list(device, snapshot);
    }
    if (ib_max_objs) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Max objects found in GC IB\n\0".as_ptr()) as *const u8));
 };
    }
    if (((!((*(snapshot)).ib1dumped_lpac))) || ((!((*(snapshot)).ib2dumped_lpac)))) {
        kgsl_snapshot_add_active_lpac_ib_obj_list(device, snapshot);
    }
    if (ib_max_objs) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Max objects found in LPAC IB\n\0".as_ptr()) as *const u8));
 };
    }
    if (snapshot_frozen_objsize) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU snapshot froze %zdKb of GPU buffers\n\0".as_ptr()) as *const u8), { let __a: u64 = snapshot_frozen_objsize; let __b: u64 = (((1024 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
 };
    }
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_registers(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut regs: *const u32, mut count: u32) {
    let mut r: kgsl_snapshot_registers = core::mem::zeroed::<kgsl_snapshot_registers>();
    (r).regs = regs;
    (r).count = count;
    kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(kgsl_snapshot_dump_registers), (((((&raw mut (r))) as *mut kgsl_snapshot_registers)) as *mut core::ffi::c_void));
}

// source line 1286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_regs_count(mut ptr: *const u32) -> i32 {
    let mut count: u32 = (0 as u32);
    let mut group_count: u32 = 0 as u32;
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            group_count = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((group_count) == ((((1 as i32)) as u32))) {
                { let __old = count; let __nv = __old.wrapping_add(((group_count).wrapping_add((((1 as i32)) as u32)))); count = __nv; __nv };
            } else {
                { let __old = count; let __nv = __old.wrapping_add(((group_count).wrapping_add((((2 as i32)) as u32)))); count = __nv; __nv };
            }
        }
    }
    return ((count) as i32);
}

// source line 1307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_registers_v2(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut ptr: *const u32 = ((r#priv) as *const u32);
    let mut data: *mut u32 = ((buf) as *mut u32);
    let mut count: i32 = (0 as i32);
    let mut k: i32 = 0 as i32;
    count = adreno_snapshot_regs_count(ptr);
    if ((remain) < (((((count).wrapping_mul((4 as i32)))) as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_snapshot_registers_v2\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    {
        ptr = ((r#priv) as *const u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            let mut cnt: i32 = (((((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)))) as i32);
            if ((cnt) == ((1 as i32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((((2147483648 as u64)) | ((((*(ptr).wrapping_offset(((0 as i32)) as isize))) as u64)))) as u32);
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((cnt) as u32);
            }
            {
                k = (((*(ptr).wrapping_offset(((0 as i32)) as isize))) as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as u32)) <= ((*(ptr).wrapping_offset(((1 as i32)) as isize))))) { break '__kf_loop_2; }
                    kgsl_regread(device, ((k) as u32), data);
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    return ((((count).wrapping_mul((4 as i32)))) as u64);
}

// source line 1341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_gmu_version(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut ver: *mut kgsl_snapshot_gmu_version = ((r#priv) as *mut kgsl_snapshot_gmu_version);
    if ((remain) < ((12 as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_snapshot_gmu_version\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"GMU Version\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, ((core::ptr::read_unaligned(((&raw mut (*(ver)).r#type)) as *const u32)) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (1 as i32));
    (*(data)) = core::ptr::read_unaligned(((&raw mut (*(ver)).value)) as *const u32);
    return (12 as u64);
}

// source line 1361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_gmu_mem(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut mem_hdr: *mut kgsl_snapshot_gmu_mem = ((buf) as *mut kgsl_snapshot_gmu_mem);
    let mut data: *mut core::ffi::c_void = (((buf).wrapping_offset(((28u64)) as isize)) as *mut core::ffi::c_void);
    let mut desc: *mut gmu_mem_type_desc = ((r#priv) as *mut gmu_mem_type_desc);
    if ((((r#priv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || ((((*((*(desc)).memdesc)).hostptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
        return (0 as u64);
    }
    if ((remain) < ((((*((*(desc)).memdesc)).size).wrapping_add((28u64))))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Not enough memory for the gmu section %d\n\0".as_ptr()) as *const u8), (*(desc)).r#type);
 };
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).r#type)) as *mut i32, (((*(desc)).r#type) as i32));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).hostaddr)) as *mut u64, (0 as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gmuaddr)) as *mut u64, (((*((*(desc)).memdesc)).gmuaddr) as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gpuaddr)) as *mut u64, (0 as u64));
    if (((*(desc)).r#type) == ((((7 as i32)) as u32))) {
        memcpy_fromio(data, (((*((*(desc)).memdesc)).hostptr) as *const core::ffi::c_void), (*((*(desc)).memdesc)).size);
    } else {
        memcpy(data, (((*((*(desc)).memdesc)).hostptr) as *const core::ffi::c_void), (*((*(desc)).memdesc)).size);
    }
    return (((*((*(desc)).memdesc)).size).wrapping_add((28u64)));
}

// source line 1394
unsafe extern "C" fn snapshot_preemption_record(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut memdesc: *mut kgsl_memdesc = ((r#priv) as *mut kgsl_memdesc);
    let mut header: *mut kgsl_snapshot_gpu_object_v2 = ((buf) as *mut kgsl_snapshot_gpu_object_v2);
    let mut ptr: *mut u8 = (buf).wrapping_offset(((28u64)) as isize);
    let mut ctxt_record_size: u64 = { let mut __UNIQUE_ID_x__765: u64 = (*(device)).snapshot_ctxt_record_size;
let mut __UNIQUE_ID_y__766: u64 = (*(memdesc)).size;
(if ((__UNIQUE_ID_x__765) < (__UNIQUE_ID_y__766)) { __UNIQUE_ID_x__765 } else { __UNIQUE_ID_y__766 }) };
    if ((remain) < (((ctxt_record_size).wrapping_add((28u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snapshot_preemption_record\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"PREEMPTION RECORD\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u64, ((ctxt_record_size) >> (((2 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(header)).gpuaddr)) as *mut u64, (*(memdesc)).gpuaddr);
    core::ptr::write_unaligned(((&raw mut (*(header)).ptbase)) as *mut u64, kgsl_mmu_pagetable_get_ttbr0(((*(device)).mmu).defaultpagetable));
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (5 as i32));
    memcpy(((ptr) as *mut core::ffi::c_void), (((*(memdesc)).hostptr) as *const core::ffi::c_void), ctxt_record_size);
    return ((ctxt_record_size).wrapping_add((28u64)));
}

// source line 1419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_snapshot_preemption_record(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut i: u32 = 0 as u32;
    if adreno_is_preemption_enabled(adreno_dev) {
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
                if !(((i) < ((((*(adreno_dev)).num_ringbuffers) as u32)))) { break '__kf_loop_1; }
                kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(snapshot_preemption_record), (((*(rb)).preemption_desc) as *mut core::ffi::c_void));
            }
        }
    }
}

