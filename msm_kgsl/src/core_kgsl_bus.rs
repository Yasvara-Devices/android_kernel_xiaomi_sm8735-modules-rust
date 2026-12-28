// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_bus
// Source: qcom/opensource/graphics-kernel/kgsl_bus.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 17
unsafe extern "C" fn _ab_buslevel_update(mut pwr: *mut kgsl_pwrctrl, mut ib: u32) -> u32 {
    if (!((ib) != 0)) {
        return (0 as u32);
    }
    if (((!(((*(pwr)).bus_percent_ab) != 0))) && ((!(((*(pwr)).bus_ab_mbytes) != 0)))) {
        return { let __a: u32 = (((((25 as i32)) as u32)).wrapping_mul(ib)); let __b: u32 = (((100000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if ((*(pwr)).bus_width) != 0 {
        return (((*(pwr)).bus_ab_mbytes) as u32);
    }
    return (({ let __a: u64 = (((((*(pwr)).bus_percent_ab) as u64)).wrapping_mul((*(pwr)).bus_max)); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_bus_update(mut device: *mut kgsl_device, mut vote_state: u32) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut buslevel: i32 = 0 as i32;
    let mut ab: u32 = 0 as u32;
    if ((((vote_state) != ((0 as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return (0 as i32);
    }
    match ((vote_state) as i128) {
        0 => '__kf_sw_1: {
            (*(pwr)).cur_dcvs_buslevel = (0 as u32);
            (*(pwr)).bus_mod = (0 as i32);
            (*(pwr)).bus_percent_ab = (0 as u32);
            (*(pwr)).bus_ab_mbytes = (0 as u64);
            ab = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                let mut cur: i32 = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).active_pwrlevel) as isize))).bus_freq) as i32);
                buslevel = { let mut __UNIQUE_ID_x__711: i32 = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((0 as i32)) as isize))).bus_max) as i32);
let mut __UNIQUE_ID_y__712: i32 = ((cur).wrapping_add((*(pwr)).bus_mod));
(if ((__UNIQUE_ID_x__711) < (__UNIQUE_ID_y__712)) { __UNIQUE_ID_x__711 } else { __UNIQUE_ID_y__712 }) };
                buslevel = { let mut __UNIQUE_ID_x__713: i32 = buslevel;
let mut __UNIQUE_ID_y__714: i32 = (1 as i32);
(if ((__UNIQUE_ID_x__713) > (__UNIQUE_ID_y__714)) { __UNIQUE_ID_x__713 } else { __UNIQUE_ID_y__714 }) };
                (*(pwr)).cur_dcvs_buslevel = ((buslevel) as u32);
                ab = _ab_buslevel_update(pwr, (*((*(pwr)).ddr_table).wrapping_offset((buslevel) as isize)));
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            (*(pwr)).cur_dcvs_buslevel = (((1 as i32)) as u32);
            (*(pwr)).bus_mod = (0 as i32);
            (*(pwr)).bus_percent_ab = (0 as u32);
            (*(pwr)).bus_ab_mbytes = (0 as u64);
            ab = _ab_buslevel_update(pwr, (*((*(pwr)).ddr_table).wrapping_offset(((*(pwr)).cur_dcvs_buslevel) as isize)));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(pwr)).rt_bus_hint_active = ((1 as i32)) != 0;
            ab = (*(pwr)).cur_ab;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(pwr)).rt_bus_hint_active = ((0 as i32)) != 0;
            ab = (*(pwr)).cur_ab;
            break '__kf_sw_1;
        },
        _ => {}
    }
    buslevel = (((if ((((*(pwr)).rt_bus_hint_active) as i32)) != 0 { { let mut __UNIQUE_ID_x__715: u32 = (*(pwr)).cur_dcvs_buslevel;
let mut __UNIQUE_ID_y__716: u32 = (*(pwr)).rt_bus_hint;
{
    {
    }
}
(if ((__UNIQUE_ID_x__715) > (__UNIQUE_ID_y__716)) { __UNIQUE_ID_x__715 } else { __UNIQUE_ID_y__716 }) } } else { (*(pwr)).cur_dcvs_buslevel })) as i32);
    return (((*((*(device)).ftbl)).gpu_bus_set).unwrap_unchecked())(device, buslevel, ab);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_icc_set_tag(mut pwr: *mut kgsl_pwrctrl, mut buslevel: i32) {
    if ((((buslevel) as u32)) == (((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((0 as i32)) as isize))).bus_max)) {
        icc_set_tag((*(pwr)).icc_path, (((263 as i32)) as u32));
    } else {
        icc_set_tag((*(pwr)).icc_path, (((7 as i32)) as u32));
    }
}

// source line 108
unsafe extern "C" fn validate_pwrlevels(mut device: *mut kgsl_device, mut ibs: *mut u32, mut count: i32) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            let mut pwrlevel: *mut kgsl_pwrlevel = (((((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))) as *mut kgsl_pwrlevel);
            if (((*(pwrlevel)).bus_freq) >= (((count) as u32))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Bus setting for GPU freq %d is out of bounds\n\0".as_ptr()) as *const u8), (*(pwrlevel)).gpu_freq);
 };
                (*(pwrlevel)).bus_freq = ((((count).wrapping_sub((1 as i32)))) as u32);
            }
            if (((*(pwrlevel)).bus_max) >= (((count) as u32))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Bus max for GPU freq %d is out of bounds\n\0".as_ptr()) as *const u8), (*(pwrlevel)).gpu_freq);
 };
                (*(pwrlevel)).bus_max = ((((count).wrapping_sub((1 as i32)))) as u32);
            }
            if (((*(pwrlevel)).bus_min) >= (((count) as u32))) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Bus min for GPU freq %d is out of bounds\n\0".as_ptr()) as *const u8), (*(pwrlevel)).gpu_freq);
 };
                (*(pwrlevel)).bus_min = ((((count).wrapping_sub((1 as i32)))) as u32);
            }
            if (((*(pwrlevel)).bus_min) > ((*(pwrlevel)).bus_max)) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Bus min is bigger than bus max for GPU freq %d\n\0".as_ptr()) as *const u8), (*(pwrlevel)).gpu_freq);
 };
                (*(pwrlevel)).bus_min = (*(pwrlevel)).bus_max;
            }
        }
    }
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_bus_get_table(mut pdev: *mut platform_device, mut name: *const u8, mut count: *mut i32) -> *mut u32 {
    let mut levels: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut num: i32 = of_property_count_elems_of_size(((((*(pdev)).dev).of_node) as *const device_node), name, (((4u64)) as i32));
    if ((num) <= ((0 as i32))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut u32);
    }
    levels = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if (!(!(levels).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num))) { break '__kf_loop_1; }
            of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), name, ((i) as u32), ((((levels).wrapping_offset((i) as isize))) as *mut u32));
        }
    }
    (*(count)) = num;
    return levels;
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_bus_init(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut count: i32 = 0 as i32;
    let mut ddr: i32 = 0 as i32;
    let mut str: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_done: {
        pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
        ddr = of_fdt_get_ddrtype();
        if ((ddr) >= ((0 as i32))) {
            snprintf((((&raw mut (str))) as *mut u8), (32u64), ((b"qcom,bus-table-ddr%d\0".as_ptr()) as *const u8), ddr);
            (*(pwr)).ddr_table = kgsl_bus_get_table(pdev, (((((&raw mut (str))) as *mut u8)) as *const u8), (((&raw mut (count))) as *mut i32));
            if (!(__kforge_is_err((((*(pwr)).ddr_table) as *const core::ffi::c_void)))) {
                break '__lbl_done;
            }
        }
        (*(pwr)).ddr_table = kgsl_bus_get_table(pdev, ((b"qcom,bus-table-ddr\0".as_ptr()) as *const u8), (((&raw mut (count))) as *mut i32));
        if __kforge_is_err((((*(pwr)).ddr_table) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(pwr)).ddr_table) as *const core::ffi::c_void))) as i32);
            (*(pwr)).ddr_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            return ret;
        }
    } // label: done
    (*(pwr)).ddr_table_count = count;
    validate_pwrlevels(device, (*(pwr)).ddr_table, (*(pwr)).ddr_table_count);
    (*(pwr)).icc_path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"gpu_icc_path\0".as_ptr()) as *const u8));
    if (((((__kforge_is_err((((*(pwr)).icc_path) as *const core::ffi::c_void))) as i32)) != 0) && ((!(gmu_core_scales_bandwidth(device))))) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"The CPU has no way to set the GPU bus levels\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_bus_6();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        kfree((((*(pwr)).ddr_table) as *const core::ffi::c_void));
        (*(pwr)).ddr_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        return ((__kforge_ptr_err((((*(pwr)).icc_path) as *const core::ffi::c_void))) as i32);
    }
    return (0 as i32);
    0 as i32
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_bus_close(mut device: *mut kgsl_device) {
    kfree(((((*(device)).pwrctrl).ddr_table) as *const core::ffi::c_void));
    ((*(device)).pwrctrl).ddr_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    icc_put(((*(device)).pwrctrl).icc_path);
    ((*(device)).pwrctrl).icc_path = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
}

