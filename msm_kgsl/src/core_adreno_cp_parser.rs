// ===========================================================================
// LAYER 1: Module Core Logic — adreno_cp_parser
// Source: qcom/opensource/graphics-kernel/adreno_cp_parser.c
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
    #[unsafe(no_mangle)]
    pub static mut metadata: snapshot_ib_meta = unsafe { core::mem::zeroed() };
}
pub use __globals::metadata;

// source line 54
unsafe extern "C" fn adreno_ib_merge_range(mut ib_obj: *mut adreno_ib_object, mut gpuaddr: u64, mut size: u64) {
    let mut addr_end1: u64 = (((*(ib_obj)).gpuaddr).wrapping_add((*(ib_obj)).size));
    let mut addr_end2: u64 = ((gpuaddr).wrapping_add(size));
    if ((gpuaddr) < ((*(ib_obj)).gpuaddr)) {
        (*(ib_obj)).gpuaddr = gpuaddr;
    }
    if ((addr_end2) > (addr_end1)) {
        (*(ib_obj)).size = ((addr_end2).wrapping_sub((*(ib_obj)).gpuaddr));
    } else {
        (*(ib_obj)).size = ((addr_end1).wrapping_sub((*(ib_obj)).gpuaddr));
    }
}

// source line 78
unsafe extern "C" fn adreno_ib_check_overlap(mut gpuaddr: u64, mut size: u64, mut r#type: i32, mut ib_obj_list: *mut adreno_ib_object_list) -> *mut adreno_ib_object {
    let mut ib_obj: *mut adreno_ib_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ib_obj_list)).num_objs))) { break '__kf_loop_1; }
            ib_obj = (((((*(ib_obj_list)).obj_list).wrapping_offset((i) as isize))) as *mut adreno_ib_object);
            if ((((r#type) == ((*(ib_obj)).snapshot_obj_type))) && ((((kgsl_addr_range_overlap((*(ib_obj)).gpuaddr, (*(ib_obj)).size, gpuaddr, size)) as i32)) != 0)) {
                return ib_obj;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object);
}

// source line 109
unsafe extern "C" fn adreno_ib_add(mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut r#type: i32, mut ib_obj_list: *mut adreno_ib_object_list) -> i32 {
    let mut size: u64 = 0 as u64;
    let mut ib_obj: *mut adreno_ib_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    if (((*(ib_obj_list)).num_objs) >= ((1000 as i32))) {
        return ((7 as i32)).wrapping_neg();
    }
    entry = kgsl_sharedmem_find(process, gpuaddr);
    if (!(!(entry).is_null())) {
        return (0 as i32);
    }
    size = ((*(entry)).memdesc).size;
    gpuaddr = ((*(entry)).memdesc).gpuaddr;
    ib_obj = adreno_ib_check_overlap(gpuaddr, size, r#type, ib_obj_list);
    if !(ib_obj).is_null() {
        adreno_ib_merge_range(ib_obj, gpuaddr, size);
        kgsl_mem_entry_put(entry);
    } else {
        adreno_ib_init_ib_obj(gpuaddr, size, r#type, entry, (((((*(ib_obj_list)).obj_list).wrapping_offset(((*(ib_obj_list)).num_objs) as isize))) as *mut adreno_ib_object));
        { let __lp = ((&raw mut (*(ib_obj_list)).num_objs)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        atomic_or((((4096 as u64)) as i32), (((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t));
    }
    return (0 as i32);
}

// source line 156
unsafe extern "C" fn ib_add_type0_entries(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut ib_obj_list: *mut adreno_ib_object_list, mut ib_parse_vars: *mut ib_parser_variables) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut vfd_end: i32 = 0 as i32;
    let mut mask: u32 = (4294967295 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                ret = adreno_ib_add(process, (((((*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize))) & (mask))) as u64), (3 as i32), ib_obj_list);
                if (ret) != 0 {
                    return ret;
                }
                (*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                (*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)) = (0 as u32);
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
        }
    }
    vfd_end = (31 as i32);
    {
        i = (16 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (vfd_end))) { break '__kf_loop_2; }
            if ((*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                ret = adreno_ib_add(process, (((*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize))) as u64), (3 as i32), ib_obj_list);
                if (ret) != 0 {
                    return ret;
                }
                (*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
            }
        }
    }
    if ((*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset(((48 as i32)) as isize))) != 0 {
        ret = adreno_ib_add(process, (((((*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset(((48 as i32)) as isize))) & (mask))) as u64), (3 as i32), ib_obj_list);
        if (ret) != 0 {
            return ret;
        }
        (*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset(((48 as i32)) as isize)) = (0 as u32);
    }
    mask = (4294967264 as u32);
    {
        i = (49 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((52 as i32)))) { break '__kf_loop_3; }
            ret = adreno_ib_add(process, (((((*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize))) & (mask))) as u64), (3 as i32), ib_obj_list);
            if (ret) != 0 {
                return ret;
            }
            (*((((&raw mut (*(ib_parse_vars)).cp_addr_regs)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
        }
    }
    return ret;
}

// source line 224
unsafe extern "C" fn ib_parse_type7(mut device: *mut kgsl_device, mut ptr: *mut u32, mut process: *mut kgsl_process_private, mut ib_obj_list: *mut adreno_ib_object_list, mut ib_parse_vars: *mut ib_parser_variables) -> i32 {
    let mut opcode: i32 = (((((((*(ptr))) >> (((16 as i32)) as u32))) & ((((127 as i32)) as u32)))) as i32);
    match ((opcode) as i128) {
        67 => '__kf_sw_1: {
            return ib_parse_type7_set_draw_state(device, ptr, process, ib_obj_list);
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 240
unsafe extern "C" fn ib_parse_type7_set_draw_state(mut device: *mut kgsl_device, mut ptr: *mut u32, mut process: *mut kgsl_process_private, mut ib_obj_list: *mut adreno_ib_object_list) -> i32 {
    let mut size: i32 = (((((*(ptr))) & ((((16383 as i32)) as u32)))) as i32);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut flags: i32 = 0 as i32;
    let mut cmd_stream_dwords: u64 = 0 as u64;
    let mut cmd_stream_addr: u64 = 0 as u64;
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((3 as i32)); i = __nv; __nv }; }
            if !(((i) <= (size))) { break '__kf_loop_1; }
            if ((((i).wrapping_add((2 as i32)))) > (size)) {
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            flags = (((((((*(ptr).wrapping_offset((i) as isize))) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as i32);
            if (((((flags) & ((1 as i32)))) != 0) || ((!((flags) != 0)))) {
                cmd_stream_dwords = (((((*(ptr).wrapping_offset((i) as isize))) & ((((65535 as i32)) as u32)))) as u64);
                cmd_stream_addr = (((*(ptr).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) as u64);
                cmd_stream_addr = ((((cmd_stream_addr) << (((32 as i32)) as u32))) | ((((*(ptr).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u64)));
                if (cmd_stream_dwords) != 0 {
                    ret = adreno_ib_find_objs(device, process, cmd_stream_addr, cmd_stream_dwords, (0 as u64), (4 as i32), ib_obj_list, (2 as i32));
                }
                if (ret) != 0 {
                    break '__kf_loop_1;
                }
                continue '__kf_loop_1;
            }
            if (((flags) & ((8 as i32)))) != 0 {
                let mut gpuaddr: u64 = (((*(ptr).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) as u64);
                gpuaddr = ((((gpuaddr) << (((32 as i32)) as u32))) | ((((*(ptr).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u64)));
                ret = adreno_ib_find_objs(device, process, gpuaddr, (((((*(ptr).wrapping_offset((i) as isize))) & ((((65535 as i32)) as u32)))) as u64), (0 as u64), (2 as i32), ib_obj_list, (2 as i32));
                if (ret) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
    }
    return ret;
}

// source line 315
unsafe extern "C" fn adreno_cp_parse_ibn(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut dwords: u64, mut ibbase: u64, mut ib_obj_list: *mut adreno_ib_object_list, mut ib_level: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    if ((ib_level) >= ((3 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((ibbase) == (gpuaddr)) {
        kgsl_snapshot_push_object(device, process, gpuaddr, dwords);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ib_obj_list)).num_objs))) { break '__kf_loop_1; }
            let mut ib_obj: *mut adreno_ib_object = (((((*(ib_obj_list)).obj_list).wrapping_offset((i) as isize))) as *mut adreno_ib_object);
            if (((((((*(ib_obj)).snapshot_obj_type) == ((2 as i32)))) && (((gpuaddr) >= ((*(ib_obj)).gpuaddr))))) && (((((gpuaddr).wrapping_add(((dwords).wrapping_mul((4u64)))))) <= ((((*(ib_obj)).gpuaddr).wrapping_add((*(ib_obj)).size)))))) {
                return (0 as i32);
            }
        }
    }
    return adreno_ib_find_objs(device, process, gpuaddr, dwords, ibbase, (2 as i32), ib_obj_list, ((ib_level).wrapping_add((1 as i32))));
}

// source line 351
unsafe extern "C" fn get_ib_base(mut adreno_dev: *mut adreno_device, mut ib_level: i32) -> i64 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ibbase: i64 = (0 as i64);
    match ((ib_level) as i128) {
        2 => '__kf_sw_1: {
            ibbase = (((metadata).ib2base) as i64);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((!((adreno_is_a5xx(adreno_dev)) != 0))) && ((!((adreno_is_a6xx(adreno_dev)) != 0)))) {
                ibbase = (((metadata).ib3base) as i64);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Invalid IB level %d\n\0".as_ptr()) as *const u8), ib_level);
 };
            return ((((22 as i32)).wrapping_neg()) as i64);
        },
    }
    return ibbase;
}

// source line 388
unsafe extern "C" fn adreno_ib_find_objs(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut dwords: u64, mut ib2base: u64, mut obj_type: i32, mut ib_obj_list: *mut adreno_ib_object_list, mut ib_level: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rem: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut pkt_size: i32 = 0 as i32;
    let mut curr_size: i32 = 0 as i32;
    let mut ib_parse_vars: ib_parser_variables = core::mem::zeroed::<ib_parser_variables>();
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ib_obj: *mut adreno_ib_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut size: u64 = 0 as u64;
    let mut gpuaddribn: u64 = 0 as u64;
    let mut next_ibbase: i64 = 0 as i64;
    '__lbl_done: {
        ret = (0 as i32);
        rem = dwords;
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ib_obj_list)).num_objs))) { break '__kf_loop_1; }
                ib_obj = (((((*(ib_obj_list)).obj_list).wrapping_offset((i) as isize))) as *mut adreno_ib_object);
                if ((((((obj_type) == ((*(ib_obj)).snapshot_obj_type))) && ((((*(ib_obj)).gpuaddr) <= (gpuaddr))))) && ((((((*(ib_obj)).gpuaddr).wrapping_add((*(ib_obj)).size))) >= (((gpuaddr).wrapping_add(((dwords) << (((2 as i32)) as u32)))))))) {
                    return (0 as i32);
                }
            }
        }
        entry = kgsl_sharedmem_find(process, gpuaddr);
        if (!(!(entry).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(kgsl_gpuaddr_in_memdesc((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc), gpuaddr, ((dwords) << (((2 as i32)) as u32))))) {
            kgsl_mem_entry_put(entry);
            return ((22 as i32)).wrapping_neg();
        }
        src = ((kgsl_gpuaddr_to_vaddr((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), gpuaddr)) as *mut u32);
        if (!(!(src).is_null())) {
            kgsl_mem_entry_put(entry);
            return ((22 as i32)).wrapping_neg();
        }
        memset((((((&raw mut (ib_parse_vars))) as *mut ib_parser_variables)) as *mut core::ffi::c_void), (0 as i32), (728u64));
        ret = adreno_ib_add(process, gpuaddr, obj_type, ib_obj_list);
        if (ret) != 0 {
            break '__lbl_done;
        }
        {
            i = (0 as i32);
            '__kf_loop_2: while ((rem) > ((0 as u64))) {
                if (((((((((*(src).wrapping_offset((i) as isize))) & ((4026531840 as u32)))) == ((((1073741824 as i32)) as u32)))) && ((((((((*(src).wrapping_offset((i) as isize))) >> (((27 as i32)) as u32))) & ((((1 as i32)) as u32)))) == (pm4_calc_odd_parity_bit((((((*(src).wrapping_offset((i) as isize))) >> (((8 as i32)) as u32))) & ((((524287 as i32)) as u32))))))))) && ((((((((*(src).wrapping_offset((i) as isize))) >> (((7 as i32)) as u32))) & ((((1 as i32)) as u32)))) == (pm4_calc_odd_parity_bit((((*(src).wrapping_offset((i) as isize))) & ((((127 as i32)) as u32)))))))) {
                    pkt_size = (((((*(src).wrapping_offset((i) as isize))) & ((((127 as i32)) as u32)))) as i32);
                } else {
                    if (((((((((((*(src).wrapping_offset((i) as isize))) & ((4026531840 as u32)))) == ((((1879048192 as i32)) as u32)))) && ((((((*(src).wrapping_offset((i) as isize))) & ((((251658240 as i32)) as u32)))) == ((0 as u32)))))) && ((((((((*(src).wrapping_offset((i) as isize))) >> (((23 as i32)) as u32))) & ((((1 as i32)) as u32)))) == (pm4_calc_odd_parity_bit((((((*(src).wrapping_offset((i) as isize))) >> (((16 as i32)) as u32))) & ((((127 as i32)) as u32))))))))) && ((((((((*(src).wrapping_offset((i) as isize))) >> (((15 as i32)) as u32))) & ((((1 as i32)) as u32)))) == (pm4_calc_odd_parity_bit((((*(src).wrapping_offset((i) as isize))) & ((((16383 as i32)) as u32)))))))) {
                        pkt_size = (((((*(src).wrapping_offset((i) as isize))) & ((((16383 as i32)) as u32)))) as i32);
                    } else {
                        break '__kf_loop_2;
                    }
                }
                curr_size = ((pkt_size).wrapping_add((1 as i32)));
                if ((rem) < (((curr_size) as u64))) {
                    break '__kf_loop_2;
                }
                if (((((((((((*(src).wrapping_offset((i) as isize))) & ((4026531840 as u32)))) == ((((1879048192 as i32)) as u32)))) && ((((((*(src).wrapping_offset((i) as isize))) & ((((251658240 as i32)) as u32)))) == ((0 as u32)))))) && ((((((((*(src).wrapping_offset((i) as isize))) >> (((23 as i32)) as u32))) & ((((1 as i32)) as u32)))) == (pm4_calc_odd_parity_bit((((((*(src).wrapping_offset((i) as isize))) >> (((16 as i32)) as u32))) & ((((127 as i32)) as u32))))))))) && ((((((((*(src).wrapping_offset((i) as isize))) >> (((15 as i32)) as u32))) & ((((1 as i32)) as u32)))) == (pm4_calc_odd_parity_bit((((*(src).wrapping_offset((i) as isize))) & ((((16383 as i32)) as u32)))))))) {
                    if (adreno_cmd_is_ib(adreno_dev, (*(src).wrapping_offset((i) as isize)))) != 0 {
                        size = (((*(src).wrapping_offset((((i).wrapping_add((3 as i32)))) as isize))) as u64);
                        gpuaddribn = (((((((*(src).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) as u64)) << (((32 as i32)) as u32))) | ((((*(src).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u64)));
                        next_ibbase = get_ib_base(adreno_dev, ((ib_level).wrapping_add((1 as i32))));
                        if ((next_ibbase) == (((((22 as i32)).wrapping_neg()) as i64))) {
                            break '__lbl_done;
                        }
                        ret = adreno_cp_parse_ibn(device, process, gpuaddribn, size, ((next_ibbase) as u64), ib_obj_list, ib_level);
                        if (ret) != 0 {
                            break '__lbl_done;
                        }
                    } else {
                        ret = ib_parse_type7(device, ((((src).wrapping_offset((i) as isize))) as *mut u32), process, ib_obj_list, (((&raw mut (ib_parse_vars))) as *mut ib_parser_variables));
                        if (ret) != 0 {
                            break '__lbl_done;
                        }
                    }
                }
                { let __old = i; let __nv = __old.wrapping_add(curr_size); i = __nv; __nv };
                { let __old = rem; let __nv = __old.wrapping_sub(((curr_size) as u64)); rem = __nv; __nv };
            }
        }
    } // label: done
    if (((!((ret) != 0))) && ((((4 as i32)) == (obj_type)))) {
        ret = ib_add_type0_entries(device, process, ib_obj_list, (((&raw mut (ib_parse_vars))) as *mut ib_parser_variables));
    }
    kgsl_memdesc_unmap((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    kgsl_mem_entry_put(entry);
    return ret;
    0 as i32
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ib_create_object_list(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut gpuaddr: u64, mut dwords: u64, mut ib2base: u64, mut out_ib_obj_list: *mut *mut adreno_ib_object_list) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ib_obj_list: *mut adreno_ib_object_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list);
    if (!(!(out_ib_obj_list).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(out_ib_obj_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ib_object_list);
    ib_obj_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut adreno_ib_object_list);
    if (!(!(ib_obj_list).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(ib_obj_list)).obj_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((32000 as u64));
    {
    }
} else {
    _res = vmalloc_noprof((32000 as u64));
}
_res } }) as *mut adreno_ib_object);
    if (!(!((*(ib_obj_list)).obj_list).is_null())) {
        kfree(((ib_obj_list) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    ret = adreno_ib_find_objs(device, process, gpuaddr, dwords, ib2base, (2 as i32), ib_obj_list, (1 as i32));
    if ((*(ib_obj_list)).num_objs) != 0 {
        (*(out_ib_obj_list)) = ib_obj_list;
    }
    return ret;
}

// source line 561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_ib_destroy_obj_list(mut ib_obj_list: *mut adreno_ib_object_list) {
    let mut i: i32 = 0 as i32;
    if (!(!(ib_obj_list).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ib_obj_list)).num_objs))) { break '__kf_loop_1; }
            if !(((*((*(ib_obj_list)).obj_list).wrapping_offset((i) as isize))).entry).is_null() {
                kgsl_mem_entry_put(((*((*(ib_obj_list)).obj_list).wrapping_offset((i) as isize))).entry);
            }
        }
    }
    vfree((((*(ib_obj_list)).obj_list) as *const core::ffi::c_void));
    kfree(((ib_obj_list) as *const core::ffi::c_void));
}

