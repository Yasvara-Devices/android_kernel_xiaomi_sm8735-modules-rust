// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_res_parse
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_res_parse.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_load_u32_table: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_load_u32_table ; .previous");

// source line 30
unsafe extern "C" fn get_u32_array_num_elements(mut np: *mut device_node, mut name: *mut u8) -> u64 {
    let mut len: i32 = 0 as i32;
    let mut num_elements: u64 = 0 as u64;
    '__lbl_fail_read: {
        num_elements = (0 as u64);
        if (!(!(of_get_property(((np) as *const device_node), ((name) as *const u8), (((&raw mut (len))) as *mut i32))).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read %s from device tree\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), name) };
                        }
                    }
                }
            }
            break '__lbl_fail_read;
        }
        num_elements = { let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if ((num_elements) <= ((0 as u64))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s not specified in device tree\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), name) };
                        }
                    }
                }
            }
            break '__lbl_fail_read;
        }
        return num_elements;
    } // label: fail_read
    return (0 as u64);
    0 as u64
}

// source line 54
#[inline(always)]
unsafe extern "C" fn msm_cvp_free_allowed_clocks_table(mut res: *mut msm_cvp_platform_resources) {
    (*(res)).allowed_clks_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut allowed_clock_rates_table);
}

// source line 66
#[inline(always)]
unsafe extern "C" fn msm_cvp_free_reg_table(mut res: *mut msm_cvp_platform_resources) {
    ((*(res)).reg_set).reg_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_value_pair);
}

// source line 72
#[inline(always)]
unsafe extern "C" fn msm_cvp_free_qdss_addr_table(mut res: *mut msm_cvp_platform_resources) {
    ((*(res)).qdss_addr_set).addr_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut addr_range);
}

// source line 78
#[inline(always)]
unsafe extern "C" fn msm_cvp_free_bus_vectors(mut res: *mut msm_cvp_platform_resources) {
    kfree(((((*(res)).bus_set).bus_tbl) as *const core::ffi::c_void));
    ((*(res)).bus_set).bus_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    ((*(res)).bus_set).count = (0 as u32);
}

// source line 86
#[inline(always)]
unsafe extern "C" fn msm_cvp_free_regulator_table(mut res: *mut msm_cvp_platform_resources) {
    let mut c: i32 = (0 as i32);
    {
        c = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
            if !(((((c) as u32)) < (((*(res)).regulator_set).count))) { break '__kf_loop_1; }
            let mut rinfo: *mut regulator_info = ((((((*(res)).regulator_set).regulator_tbl).wrapping_offset((c) as isize))) as *mut regulator_info);
            (*(rinfo)).name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    ((*(res)).regulator_set).regulator_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    ((*(res)).regulator_set).count = (0 as u32);
}

// source line 102
#[inline(always)]
unsafe extern "C" fn msm_cvp_free_clock_table(mut res: *mut msm_cvp_platform_resources) {
    ((*(res)).clock_set).clock_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    ((*(res)).clock_set).count = (0 as u32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_free_platform_resources(mut res: *mut msm_cvp_platform_resources) {
    msm_cvp_free_clock_table(res);
    msm_cvp_free_regulator_table(res);
    msm_cvp_free_allowed_clocks_table(res);
    msm_cvp_free_reg_table(res);
    msm_cvp_free_qdss_addr_table(res);
    msm_cvp_free_bus_vectors(res);
}

// source line 120
unsafe extern "C" fn msm_cvp_load_ipcc_regs(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reg_config: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut pdev: *mut platform_device = (*(res)).pdev;
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,ipcc-reg\0".as_ptr()) as *const u8), (((&raw mut (reg_config))) as *mut u32), (((2 as i32)) as u64));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read ipcc reg: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ret) };
                    }
                }
            }
        }
        return ret;
    }
    (*(res)).ipcc_reg_base = (((*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    (*(res)).ipcc_reg_size = (*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: ipcc reg_base = %x, reg_size = %x\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(res)).ipcc_reg_base, (*(res)).ipcc_reg_size) };
                }
            }
        }
    }
    return ret;
}

// source line 145
unsafe extern "C" fn msm_cvp_load_regspace_mapping(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ipclite_mapping_config: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut hwmutex_mapping_config: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut aon_mapping_config: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut timer_config: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut pdev: *mut platform_device = (*(res)).pdev;
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"ipclite_mappings\0".as_ptr()) as *const u8), (((&raw mut (ipclite_mapping_config))) as *mut u32), (((3 as i32)) as u64));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read ipclite reg: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ret) };
                    }
                }
            }
        }
        return ret;
    }
    ((*(res)).reg_mappings).ipclite_iova = (((*((((&raw mut (ipclite_mapping_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    ((*(res)).reg_mappings).ipclite_size = (*((((&raw mut (ipclite_mapping_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ((*(res)).reg_mappings).ipclite_phyaddr = (((*((((&raw mut (ipclite_mapping_config))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64);
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"hwmutex_mappings\0".as_ptr()) as *const u8), (((&raw mut (hwmutex_mapping_config))) as *mut u32), (((3 as i32)) as u64));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read hwmutex reg: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ret) };
                    }
                }
            }
        }
        return ret;
    }
    ((*(res)).reg_mappings).hwmutex_iova = (((*((((&raw mut (hwmutex_mapping_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    ((*(res)).reg_mappings).hwmutex_size = (*((((&raw mut (hwmutex_mapping_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ((*(res)).reg_mappings).hwmutex_phyaddr = (((*((((&raw mut (hwmutex_mapping_config))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64);
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"aon_mappings\0".as_ptr()) as *const u8), (((&raw mut (aon_mapping_config))) as *mut u32), (((3 as i32)) as u64));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read aon reg: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ret) };
                    }
                }
            }
        }
        return ret;
    }
    ((*(res)).reg_mappings).aon_iova = (((*((((&raw mut (aon_mapping_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    ((*(res)).reg_mappings).aon_size = (*((((&raw mut (aon_mapping_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ((*(res)).reg_mappings).aon_phyaddr = (((*((((&raw mut (aon_mapping_config))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64);
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"aon_timer_mappings\0".as_ptr()) as *const u8), (((&raw mut (timer_config))) as *mut u32), (((3 as i32)) as u64));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read timer reg: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ret) };
                    }
                }
            }
        }
        return ret;
    }
    ((*(res)).reg_mappings).timer_iova = (((*((((&raw mut (timer_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    ((*(res)).reg_mappings).timer_size = (*((((&raw mut (timer_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ((*(res)).reg_mappings).timer_phyaddr = (((*((((&raw mut (timer_config))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64);
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: reg mappings %#x %#x %#x %#x %#x %#X %#x %#x %#x %#x %#x %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((*(res)).reg_mappings).ipclite_iova, ((*(res)).reg_mappings).ipclite_size, ((*(res)).reg_mappings).ipclite_phyaddr, ((*(res)).reg_mappings).hwmutex_iova, ((*(res)).reg_mappings).hwmutex_size, ((*(res)).reg_mappings).hwmutex_phyaddr, ((*(res)).reg_mappings).aon_iova, ((*(res)).reg_mappings).aon_size, ((*(res)).reg_mappings).aon_phyaddr, ((*(res)).reg_mappings).timer_iova, ((*(res)).reg_mappings).timer_size, ((*(res)).reg_mappings).timer_phyaddr) };
                }
            }
        }
    }
    return ret;
}

// source line 206
unsafe extern "C" fn msm_cvp_load_gcc_regs(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reg_config: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut pdev: *mut platform_device = (*(res)).pdev;
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,gcc-reg\0".as_ptr()) as *const u8), (((&raw mut (reg_config))) as *mut u32), (((2 as i32)) as u64));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No gcc reg configured: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ret) };
                    }
                }
            }
        }
        return ret;
    }
    (*(res)).gcc_reg_base = (((*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    (*(res)).gcc_reg_size = (*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    return ret;
}

// source line 226
unsafe extern "C" fn msm_cvp_load_reg_table(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut reg_set: *mut reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_set);
    let mut pdev: *mut platform_device = (*(res)).pdev;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,reg-presets\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())) {
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: qcom,reg-presets not found\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                    }
                }
            }
        }
        return (0 as i32);
    }
    reg_set = (((&raw mut (*(res)).reg_set)) as *mut reg_set);
    (*(reg_set)).count = ((get_u32_array_num_elements(((*(pdev)).dev).of_node, ((b"qcom,reg-presets\0".as_ptr()) as *mut u8))) as i32);
    { let __lp = ((&raw mut (*(reg_set)).count)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (((2 as u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    if (!(((*(reg_set)).count) != 0)) {
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: no elements in reg set\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                    }
                }
            }
        }
        return rc;
    }
    (*(reg_set)).reg_tbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((((*(reg_set)).count) as u64)).wrapping_mul((8u64))), (3264 as u32))) as *mut reg_value_pair);
    if (!(!((*(reg_set)).reg_tbl).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to alloc register table\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_load_reg_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,reg-presets\0".as_ptr()) as *const u8), (((*(reg_set)).reg_tbl) as *mut u32), (((((*(reg_set)).count).wrapping_mul((2 as i32)))) as u64))) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read register table\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        msm_cvp_free_reg_table(res);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(reg_set)).count))) { break '__kf_loop_1; }
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: reg = %x, value = %x\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((*((*(reg_set)).reg_tbl).wrapping_offset((i) as isize))).reg, ((*((*(reg_set)).reg_tbl).wrapping_offset((i) as isize))).value) };
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 275
unsafe extern "C" fn msm_cvp_load_qdss_table(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut qdss_addr_set: *mut addr_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut addr_set);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_err_qdss_addr_tbl: {
        pdev = (*(res)).pdev;
        rc = (0 as i32);
        if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,qdss-presets\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())) {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: qcom,qdss-presets not found\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            return rc;
        }
        qdss_addr_set = (((&raw mut (*(res)).qdss_addr_set)) as *mut addr_set);
        (*(qdss_addr_set)).count = ((get_u32_array_num_elements(((*(pdev)).dev).of_node, ((b"qcom,qdss-presets\0".as_ptr()) as *mut u8))) as i32);
        { let __lp = ((&raw mut (*(qdss_addr_set)).count)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (((2 as u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        if (!(((*(qdss_addr_set)).count) != 0)) {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: no elements in qdss reg set\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            return rc;
        }
        (*(qdss_addr_set)).addr_tbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((((*(qdss_addr_set)).count) as u64)).wrapping_mul((8u64))), (3264 as u32))) as *mut addr_range);
        if (!(!((*(qdss_addr_set)).addr_tbl).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to alloc register table\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_load_qdss_table\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err_qdss_addr_tbl;
        }
        rc = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,qdss-presets\0".as_ptr()) as *const u8), (((*(qdss_addr_set)).addr_tbl) as *mut u32), (((((*(qdss_addr_set)).count).wrapping_mul((2 as i32)))) as u64));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read qdss address table\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            msm_cvp_free_qdss_addr_table(res);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_qdss_addr_tbl;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(qdss_addr_set)).count))) { break '__kf_loop_1; }
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: qdss addr = %x, value = %x\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((*((*(qdss_addr_set)).addr_tbl).wrapping_offset((i) as isize))).start, ((*((*(qdss_addr_set)).addr_tbl).wrapping_offset((i) as isize))).size) };
                            }
                        }
                    }
                }
            }
        }
    } // label: err_qdss_addr_tbl
    return rc;
    0 as i32
}

// source line 329
unsafe extern "C" fn msm_cvp_load_subcache_info(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_subcaches: i32 = 0 as i32;
    let mut c: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut subcaches: *mut subcache_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_set);
    let mut vsc: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    '__lbl_err_load_subcache_table_fail: {
        rc = (0 as i32);
        num_subcaches = (0 as i32);
        pdev = (*(res)).pdev;
        subcaches = (((&raw mut (*(res)).subcache_set)) as *mut subcache_set);
        num_subcaches = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"cache-slice-names\0".as_ptr()) as *const u8));
        if ((num_subcaches) <= ((0 as i32))) {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: No subcaches found\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_load_subcache_table_fail;
        }
        (*(subcaches)).subcache_tbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((24u64)).wrapping_mul(((num_subcaches) as u64))), (3264 as u32))) as *mut subcache_info);
        if (!(!((*(subcaches)).subcache_tbl).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate memory for subcache tbl\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err_load_subcache_table_fail;
        }
        (*(subcaches)).count = ((num_subcaches) as u32);
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Found %d subcaches\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), num_subcaches) };
                    }
                }
            }
        }
        {
            c = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
                if !(((c) < (num_subcaches))) { break '__kf_loop_1; }
                vsc = ((((((*(res)).subcache_set).subcache_tbl).wrapping_offset((c) as isize))) as *mut subcache_info);
                of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"cache-slice-names\0".as_ptr()) as *const u8), c, (((&raw mut (*(vsc)).name)) as *mut *const u8));
            }
        }
        (*(res)).sys_cache_present = ((1 as i32)) != 0;
        return (0 as i32);
    } // label: err_load_subcache_table_fail
    (*(res)).sys_cache_present = ((0 as i32)) != 0;
    (*(subcaches)).count = (0 as u32);
    (*(subcaches)).subcache_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    return rc;
    0 as i32
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_load_u32_table(mut pdev: *mut platform_device, mut of_node: *mut device_node, mut table_name: *mut u8, mut struct_size: i32, mut table: *mut *mut u32, mut num_elements: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut num_elemts: i32 = (0 as i32);
    let mut ptbl: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (!(!(of_find_property(((of_node) as *const device_node), ((table_name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())) {
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s not found\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), table_name) };
                    }
                }
            }
        }
        return (0 as i32);
    }
    num_elemts = ((get_u32_array_num_elements(of_node, table_name)) as i32);
    if (!((num_elemts) != 0)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: no elements in %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), table_name) };
                    }
                }
            }
        }
        return (0 as i32);
    }
    { let __old = num_elemts; let __nv = { let __b: i32 = (({ let __a: u64 = ((struct_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; num_elemts = __nv; __nv };
    ptbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((num_elemts).wrapping_mul(struct_size))) as u64), (3264 as u32))) as *mut u32);
    if (!(!(ptbl).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to alloc table %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), table_name) };
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (of_property_read_u32_array(((of_node) as *const device_node), ((table_name) as *const u8), ptbl, { let __a: u64 = ((((num_elemts).wrapping_mul(struct_size))) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), table_name) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(table)) = ptbl;
    if !(num_elements).is_null() {
        (*(num_elements)) = ((num_elemts) as u32);
    }
    return rc;
}

// source line 430
unsafe extern "C" fn cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    return (((((*(((a) as *mut allowed_clock_rates_table))).clock_rate).wrapping_sub((*(((b) as *mut allowed_clock_rates_table))).clock_rate))) as i32);
}

// source line 436
unsafe extern "C" fn msm_cvp_load_allowed_clocks_table(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (*(res)).pdev;
    if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,allowed-clock-rates\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())) {
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: qcom,allowed-clock-rates not found\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                    }
                }
            }
        }
        return (0 as i32);
    }
    rc = msm_cvp_load_u32_table(pdev, ((*(pdev)).dev).of_node, ((b"qcom,allowed-clock-rates\0".as_ptr()) as *mut u8), (((4u64)) as i32), (((((&raw mut (*(res)).allowed_clks_tbl)) as *mut *mut allowed_clock_rates_table)) as *mut *mut u32), (((&raw mut (*(res)).allowed_clks_tbl_size)) as *mut u32));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to read allowed clocks table\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_load_allowed_clocks_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return rc;
    }
    sort((((*(res)).allowed_clks_tbl) as *mut core::ffi::c_void), (((*(res)).allowed_clks_tbl_size) as u64), (4u64), Some(cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    return (0 as i32);
}

// source line 465
unsafe extern "C" fn msm_cvp_populate_mem_cdsp(mut dev: *mut device, mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut mem_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = 0 as i32;
    mem_node = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
    if !(mem_node).is_null() {
        ret = of_reserved_mem_device_init_by_idx(dev, (*(dev)).of_node, (0 as i32));
        of_node_put((*(dev)).of_node);
        if (ret) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to initialize reserved mem, ret %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ret) };
                        }
                    }
                }
            }
            return ret;
        }
    }
    ((*(res)).mem_cdsp).dev = dev;
    return (0 as i32);
}

// source line 488
unsafe extern "C" fn msm_cvp_populate_bus(mut dev: *mut device, mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut buses: *mut bus_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_set);
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut temp_table: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut range: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_bus: {
        buses = (((&raw mut (*(res)).bus_set)) as *mut bus_set);
        bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
        rc = (0 as i32);
        temp_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof((((*(buses)).bus_tbl) as *const core::ffi::c_void), (((128u64)).wrapping_mul((((((*(buses)).count).wrapping_add((((1 as i32)) as u32)))) as u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof((((*(buses)).bus_tbl) as *const core::ffi::c_void), (((128u64)).wrapping_mul((((((*(buses)).count).wrapping_add((((1 as i32)) as u32)))) as u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut bus_info);
        if (!(!(temp_table).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to allocate memory\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_populate_bus\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err_bus;
        }
        (*(buses)).bus_tbl = temp_table;
        bus = (((((*(buses)).bus_tbl).wrapping_offset(((*(buses)).count) as isize))) as *mut bus_info);
        memset(((bus) as *mut core::ffi::c_void), (0 as i32), (128u64));
        rc = of_property_read_string((((*(dev)).of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), (((&raw mut (*(bus)).name)) as *mut *const u8));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: 'interconnect-names' not found in node\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_bus;
        }
        rc = of_property_read_string((((*(dev)).of_node) as *const device_node), ((b"qcom,bus-governor\0".as_ptr()) as *const u8), (((&raw mut (*(bus)).governor)) as *mut *const u8));
        if (rc) != 0 {
            rc = (0 as i32);
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: 'qcom,bus-governor' not found, default to performance governor\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            (*(bus)).governor = ((b"performance\0".as_ptr()) as *const u8);
        }
        if (!((strcmp((*(bus)).governor, ((b"performance\0".as_ptr()) as *const u8))) != 0)) {
            (*(bus)).is_prfm_gov_used = ((1 as i32)) != 0;
        }
        rc = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"qcom,bus-range-kbps\0".as_ptr()) as *const u8), (((&raw mut (range))) as *mut u32), (2 as u64));
        if (rc) != 0 {
            rc = (0 as i32);
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: 'qcom,range' not found defaulting to <0 INT_MAX>\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            (*((((&raw mut (range))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
            (*((((&raw mut (range))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((2147483647 as u32)) as i32)) as u32);
        }
        (*((((&raw mut (*(bus)).range)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (range))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (*(bus)).range)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (range))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        { let __lp = ((&raw mut (*(buses)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(bus)).dev = dev;
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Found bus %s with governor %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(bus)).name, (*(bus)).governor) };
                    }
                }
            }
        }
    } // label: err_bus
    return rc;
    0 as i32
}

// source line 547
unsafe extern "C" fn msm_cvp_load_regulator_table(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut regulators: *mut regulator_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_set);
    let mut domains_parent_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut domains_property: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut reg_count: i32 = 0 as i32;
    let mut search_string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut supply: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut matched: bool = false;
    let mut search_string__1: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut supply__2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut matched__3: bool = false;
    let mut regulator_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    '__lbl_err_reg_tbl_alloc: {
        '__lbl_err_reg_name_alloc: {
            rc = (0 as i32);
            pdev = (*(res)).pdev;
            regulators = (((&raw mut (*(res)).regulator_set)) as *mut regulator_set);
            domains_parent_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            domains_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
            reg_count = (0 as i32);
            (*(regulators)).count = (0 as u32);
            (*(regulators)).regulator_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
            domains_parent_node = ((*(pdev)).dev).of_node;
            {
                domains_property = (*(domains_parent_node)).properties;
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut property = (*(domains_property)).next; domains_property = __v; __v }; }
                    if !(((domains_property) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut property)))) { break '__kf_loop_1; }
                    search_string = ((b"-supply\0".as_ptr()) as *const u8);
                    matched = ((0 as i32)) != 0;
                    supply = strnstr((((*(domains_property)).name) as *const u8), search_string, ((strlen((((*(domains_property)).name) as *const u8))).wrapping_add((((1 as i32)) as u64))));
                    matched = ((!(supply).is_null()) && ((((((*((supply).wrapping_offset((strlen(search_string)) as isize)))) as i32)) == ((0 as i32)))));
                    if (!(matched)) {
                        continue '__kf_loop_1;
                    }
                    { let __old = reg_count; let __nv = (__old).wrapping_add(1); reg_count = __nv; __old };
                }
            }
            (*(regulators)).regulator_tbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((24u64)).wrapping_mul(((reg_count) as u64))), (3264 as u32))) as *mut regulator_info);
            if (!(!((*(regulators)).regulator_tbl).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to alloc memory for regulator table\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_reg_tbl_alloc;
            }
            {
                domains_property = (*(domains_parent_node)).properties;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut property = (*(domains_property)).next; domains_property = __v; __v }; }
                    if !(((domains_property) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut property)))) { break '__kf_loop_2; }
                    search_string__1 = ((b"-supply\0".as_ptr()) as *const u8);
                    matched__3 = ((0 as i32)) != 0;
                    regulator_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                    rinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
                    supply__2 = strnstr((((*(domains_property)).name) as *const u8), search_string__1, ((strlen((((*(domains_property)).name) as *const u8))).wrapping_add((((1 as i32)) as u64))));
                    matched__3 = ((!(supply__2).is_null()) && ((((((*(supply__2).wrapping_offset((strlen(search_string__1)) as isize))) as i32)) == ((0 as i32)))));
                    if (!(matched__3)) {
                        continue '__kf_loop_2;
                    }
                    regulator_node = of_parse_phandle(((domains_parent_node) as *const device_node), (((*(domains_property)).name) as *const u8), (0 as i32));
                    if __kforge_is_err(((regulator_node) as *const core::ffi::c_void)) {
                        {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s is not a phandle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(domains_property)).name) };
                                    }
                                }
                            }
                        }
                        continue '__kf_loop_2;
                    }
                    { let __lp = ((&raw mut (*(regulators)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    rinfo = (((((*(regulators)).regulator_tbl).wrapping_offset(((((*(regulators)).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut regulator_info);
                    (*(rinfo)).name = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((((((((supply__2) as usize as isize).wrapping_sub(((*(domains_property)).name) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add((((1 as i32)) as i64)))) as u64), (3264 as u32))) as *mut u8);
                    if (!(!((*(rinfo)).name).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to alloc memory for regulator name\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                    }
                                }
                            }
                        }
                        break '__lbl_err_reg_name_alloc;
                    }
                    sized_strscpy((*(rinfo)).name, (((*(domains_property)).name) as *const u8), ((((((((((supply__2) as usize as isize).wrapping_sub(((*(domains_property)).name) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add((((1 as i32)) as i64)))) as u64));
                    (*(rinfo)).has_hw_power_collapse = of_property_read_bool(((regulator_node) as *const device_node), ((b"qcom,support-hw-trigger\0".as_ptr()) as *const u8));
                    {
                        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Found regulator %s: h/w collapse = %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(rinfo)).name, (if ((((*(rinfo)).has_hw_power_collapse) as i32)) != 0 { ((b"yes\0".as_ptr()) as *mut u8) } else { ((b"no\0".as_ptr()) as *mut u8) })) };
                                }
                            }
                        }
                    }
                }
            }
            if (!(((*(regulators)).count) != 0)) {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: No regulators found\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            return (0 as i32);
        } // label: err_reg_name_alloc
    } // label: err_reg_tbl_alloc
    msm_cvp_free_regulator_table(res);
    return rc;
    0 as i32
}

// source line 643
unsafe extern "C" fn msm_cvp_load_clock_table(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_clocks: i32 = 0 as i32;
    let mut c: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut clock_ids: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut clock_props: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut clocks: *mut clock_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_set);
    let mut vc: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    '__lbl_err_load_clk_table_fail: {
        '__lbl_err_load_clk_prop_fail: {
            rc = (0 as i32);
            num_clocks = (0 as i32);
            c = (0 as i32);
            pdev = (*(res)).pdev;
            clock_ids = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            clock_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            clocks = (((&raw mut (*(res)).clock_set)) as *mut clock_set);
            num_clocks = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
            if ((num_clocks) <= ((0 as i32))) {
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: No clocks found\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                            }
                        }
                    }
                }
                (*(clocks)).count = (0 as u32);
                rc = (0 as i32);
                break '__lbl_err_load_clk_table_fail;
            }
            clock_ids = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((num_clocks) as u64)).wrapping_mul((4u64))), (3264 as u32))) as *mut i32);
            if (!(!(clock_ids).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No memory to read clock ids\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err_load_clk_table_fail;
            }
            rc = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-ids\0".as_ptr()) as *const u8), ((clock_ids) as *mut u32), ((num_clocks) as u64));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Failed to read clock ids: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), rc) };
                            }
                        }
                    }
                }
                msm_cvp_mmrm_enabled = ((0 as i32)) != 0;
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: flag msm_cvp_mmrm_enabled disabled\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                            }
                        }
                    }
                }
            }
            clock_props = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((num_clocks) as u64)).wrapping_mul((4u64))), (3264 as u32))) as *mut i32);
            if (!(!(clock_props).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No memory to read clock properties\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err_load_clk_table_fail;
            }
            rc = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,clock-configs\0".as_ptr()) as *const u8), ((clock_props) as *mut u32), ((num_clocks) as u64));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read clock properties: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                            }
                        }
                    }
                }
                break '__lbl_err_load_clk_prop_fail;
            }
            (*(clocks)).clock_tbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((32u64)).wrapping_mul(((num_clocks) as u64))), (3264 as u32))) as *mut clock_info);
            if (!(!((*(clocks)).clock_tbl).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate memory for clock tbl\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err_load_clk_prop_fail;
            }
            (*(clocks)).count = ((num_clocks) as u32);
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Found %d clocks\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), num_clocks) };
                        }
                    }
                }
            }
            {
                c = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
                    if !(((c) < (num_clocks))) { break '__kf_loop_1; }
                    vc = ((((((*(res)).clock_set).clock_tbl).wrapping_offset((c) as isize))) as *mut clock_info);
                    of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), c, (((&raw mut (*(vc)).name)) as *mut *const u8));
                    if ((((msm_cvp_mmrm_enabled) as i32)) == ((1 as i32))) {
                        (*(vc)).clk_id = (((*(clock_ids).wrapping_offset((c) as isize))) as u32);
                    }
                    if ((((*(clock_props).wrapping_offset((c) as isize))) & ((1 as i32)))) != 0 {
                        (*(vc)).has_scaling = ((1 as i32)) != 0;
                    } else {
                        (*(vc)).count = (0 as u32);
                        (*(vc)).has_scaling = ((0 as i32)) != 0;
                    }
                    if ((((*(clock_props).wrapping_offset((c) as isize))) & ((2 as i32)))) != 0 {
                        (*(vc)).has_mem_retention = ((1 as i32)) != 0;
                    } else {
                        (*(vc)).has_mem_retention = ((0 as i32)) != 0;
                    }
                    {
                        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Found clock %s id %d: scale-able = %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(vc)).name, (*(vc)).clk_id, (if ((*(vc)).count) != 0 { ((b"yes\0".as_ptr()) as *mut u8) } else { ((b"no\0".as_ptr()) as *mut u8) })) };
                                }
                            }
                        }
                    }
                }
            }
            return (0 as i32);
        } // label: err_load_clk_prop_fail
    } // label: err_load_clk_table_fail
    return rc;
    0 as i32
}

// source line 739
unsafe extern "C" fn msm_cvp_load_reset_table(mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut pdev: *mut platform_device = (*(res)).pdev;
    let mut rst: *mut reset_set = (((&raw mut (*(res)).reset_set)) as *mut reset_set);
    let mut num_clocks: i32 = (0 as i32);
    let mut c: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut pwr_stats: [i32; 5] = core::mem::zeroed::<[i32; 5]>();
    num_clocks = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"reset-names\0".as_ptr()) as *const u8));
    if ((((num_clocks) <= ((0 as i32)))) || (((num_clocks) > ((5 as i32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Num reset clocks out of range\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        (*(rst)).count = (0 as u32);
        return (0 as i32);
    }
    (*(rst)).reset_tbl = ((devm_kcalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((num_clocks) as u64), (24u64), (3264 as u32))) as *mut reset_info);
    if (!(!((*(rst)).reset_tbl).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(rst)).count = ((num_clocks) as u32);
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Found %d reset clocks\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), num_clocks) };
                }
            }
        }
    }
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"reset-power-status\0".as_ptr()) as *const u8), (((((&raw mut (pwr_stats))) as *mut i32)) as *mut u32), ((num_clocks) as u64));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read reset pwr state: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ret) };
                    }
                }
            }
        }
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(rst)).reset_tbl) as *const core::ffi::c_void));
        return ret;
    }
    {
        c = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
            if !(((c) < (num_clocks))) { break '__kf_loop_1; }
            let mut rc: *mut reset_info = ((((((*(res)).reset_set).reset_tbl).wrapping_offset((c) as isize))) as *mut reset_info);
            of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"reset-names\0".as_ptr()) as *const u8), c, (((&raw mut (*(rc)).name)) as *mut *const u8));
            (*(rc)).required_stage = (((*((((&raw mut (pwr_stats))) as *mut i32)).wrapping_offset((c) as isize))) as u32);
        }
    }
    return (0 as i32);
}

// source line 782
unsafe extern "C" fn find_key_value(mut platform_data: *mut msm_cvp_platform_data, mut key: *const u8) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut common_data: *mut msm_cvp_common_data = (*(platform_data)).common_data;
    let mut size: i32 = (((*(platform_data)).common_data_length) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*(common_data).wrapping_offset((i) as isize))).key)) as *mut u8)) as *const u8), key)) != 0)) {
                return ((*(common_data).wrapping_offset((i) as isize))).value;
            }
        }
    }
    return (0 as i32);
}

// source line 796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_read_platform_resources_from_drv_data(mut core: *mut msm_cvp_core) -> i32 {
    let mut platform_data: *mut msm_cvp_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_platform_data);
    let mut res: *mut msm_cvp_platform_resources = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_platform_resources);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (((!(!(core).is_null()))) || ((!(!((*(core)).platform_data).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_read_platform_resources_from_drv_data\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((2 as i32)).wrapping_neg();
    }
    platform_data = (*(core)).platform_data;
    res = (((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources);
    (*(res)).sku_version = (*(platform_data)).sku_version;
    (*(res)).fw_name = ((b"evass\0".as_ptr()) as *const u8);
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Firmware filename: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(res)).fw_name) };
                }
            }
        }
    }
    (*(res)).dsp_enabled = (find_key_value(platform_data, ((b"qcom,dsp-enabled\0".as_ptr()) as *const u8))) != 0;
    (*(res)).max_ssr_allowed = ((find_key_value(platform_data, ((b"qcom,max-ssr-allowed\0".as_ptr()) as *const u8))) as u32);
    (*(res)).sw_power_collapsible = (find_key_value(platform_data, ((b"qcom,sw-power-collapse\0".as_ptr()) as *const u8))) != 0;
    (*(res)).debug_timeout = (find_key_value(platform_data, ((b"qcom,debug-timeout\0".as_ptr()) as *const u8))) != 0;
    ((*(res)).pm_qos).latency_us = ((find_key_value(platform_data, ((b"qcom,pm-qos-latency-us\0".as_ptr()) as *const u8))) as u32);
    ((*(res)).pm_qos).silver_count = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset((i) as isize))).cluster_id) == ((0 as i32))) {
                { let __lp = ((&raw mut ((*(res)).pm_qos).silver_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                break '__kf_loop_1;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(res)).pm_qos).silver_count))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(res)).pm_qos).silver_cores)) as *mut i32)).wrapping_offset((i) as isize)) = i;
        }
    }
    ((*(res)).pm_qos).off_vote_cnt = (0 as u32);
    {
        spinlock_check((((&raw mut ((*(res)).pm_qos).lock)) as *mut spinlock));
        (*((((&raw mut ((*(res)).pm_qos).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(res)).max_secure_inst_count = ((find_key_value(platform_data, ((b"qcom,max-secure-instances\0".as_ptr()) as *const u8))) as u32);
    (*(res)).thermal_mitigable = (find_key_value(platform_data, ((b"qcom,enable-thermal-mitigation\0".as_ptr()) as *const u8))) != 0;
    (*(res)).msm_cvp_pwr_collapse_delay = ((find_key_value(platform_data, ((b"qcom,power-collapse-delay\0".as_ptr()) as *const u8))) as u32);
    (*(res)).msm_cvp_hw_rsp_timeout = find_key_value(platform_data, ((b"qcom,hw-resp-timeout\0".as_ptr()) as *const u8));
    (*(res)).msm_cvp_dsp_rsp_timeout = find_key_value(platform_data, ((b"qcom,dsp-resp-timeout\0".as_ptr()) as *const u8));
    (*(res)).non_fatal_pagefaults = (find_key_value(platform_data, ((b"qcom,domain-attr-non-fatal-faults\0".as_ptr()) as *const u8))) != 0;
    (*(res)).rcg_vnoc_clk_en_low = ((find_key_value(platform_data, ((b"qcom,rcg_vnoc_clk_en_low\0".as_ptr()) as *const u8))) as u32);
    (*(res)).vpu_ver = (*(platform_data)).vpu_ver;
    (*(res)).ubwc_config = (*(platform_data)).ubwc_config;
    (*(res)).fatal_ssr = ((0 as i32)) != 0;
    return rc;
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_read_platform_resources_from_dt(mut core: *mut msm_cvp_core) -> i32 {
    let mut res: *mut msm_cvp_platform_resources = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_platform_resources);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut kres: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut rc: i32 = 0 as i32;
    let mut firmware_base: u32 = 0 as u32;
    '__lbl_err_load_reg_table: {
        '__lbl_err_load_regulator_table: {
            '__lbl_err_load_clock_table: {
                '__lbl_err_load_allowed_clocks_table: {
                    '__lbl_err_load_reset_table: {
                        kres = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
                        rc = (0 as i32);
                        firmware_base = (0 as u32);
                        res = (((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources);
                        if (!(!(res).is_null())) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Resource not allocated\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            return ((2 as i32)).wrapping_neg();
                        }
                        pdev = (*(res)).pdev;
                        if (!(!(((*(pdev)).dev).of_node).is_null())) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: DT node not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            return ((2 as i32)).wrapping_neg();
                        }
                        INIT_LIST_HEAD((((&raw mut (*(res)).context_banks)) as *mut list_head));
                        (*(res)).firmware_base = ((firmware_base) as u64);
                        kres = platform_get_resource(pdev, (((512 as i32)) as u32), (0 as u32));
                        (*(res)).register_base = (if !(kres).is_null() { (*(kres)).start } else { ((((1 as i32)).wrapping_neg()) as u64) });
                        (*(res)).register_size = (((if !(kres).is_null() { (((((*(kres)).end).wrapping_add((((1 as i32)) as u64)))).wrapping_sub((*(kres)).start)) } else { ((((1 as i32)).wrapping_neg()) as u64) })) as u32);
                        (*(res)).irq = ((platform_get_irq(pdev, (0 as u32))) as u32);
                        {
                            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: res->irq:%d \n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((b"cvp_read_platform_resources_from_dt\0".as_ptr()) as *const u8), (*(res)).irq) };
                                    }
                                }
                            }
                        }
                        (*(res)).irq_wd = ((platform_get_irq(pdev, (((1 as i32)) as u32))) as u32);
                        {
                            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: res->irq_wd:%d \n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((b"cvp_read_platform_resources_from_dt\0".as_ptr()) as *const u8), (*(res)).irq_wd) };
                                    }
                                }
                            }
                        }
                        rc = msm_cvp_load_subcache_info(res);
                        if (rc) != 0 {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load subcache info: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                                    }
                                }
                            }
                        }
                        rc = msm_cvp_load_qdss_table(res);
                        if (rc) != 0 {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load qdss reg table: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                                    }
                                }
                            }
                        }
                        rc = msm_cvp_load_reg_table(res);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load reg table: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_load_reg_table;
                        }
                        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"soc_ver\0".as_ptr()) as *const u8), (((&raw mut (*(core)).soc_version)) as *mut u32));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: %d while reading DT for \"soc_ver\" default to 0x10000\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_read_platform_resources_from_dt\0".as_ptr()) as *const u8), rc) };
                                        }
                                    }
                                }
                            }
                            (*(core)).soc_version = (((65536 as i32)) as u32);
                        }
                        rc = msm_cvp_load_ipcc_regs(res);
                        if (rc) != 0 {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load IPCC regs: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                    }
                                }
                            }
                        }
                        rc = msm_cvp_load_regspace_mapping(res);
                        if (rc) != 0 {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load reg space mapping: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                    }
                                }
                            }
                        }
                        rc = msm_cvp_load_gcc_regs(res);
                        rc = msm_cvp_load_regulator_table(res);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load list of regulators %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_load_regulator_table;
                        }
                        rc = msm_cvp_load_clock_table(res);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load clock table: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_load_clock_table;
                        }
                        rc = msm_cvp_load_allowed_clocks_table(res);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load allowed clocks table: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_load_allowed_clocks_table;
                        }
                        rc = msm_cvp_load_reset_table(res);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load reset table: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_load_reset_table;
                        }
                        (*(res)).use_non_secure_pil = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,use-non-secure-pil\0".as_ptr()) as *const u8));
                        if ((((((*(res)).use_non_secure_pil) as i32)) != 0) || ((!(is_iommu_present(res))))) {
                            of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,fw-bias\0".as_ptr()) as *const u8), (((&raw mut (firmware_base))) as *mut u32));
                            (*(res)).firmware_base = ((firmware_base) as u64);
                            {
                                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016msm_cvp: %4s: Using fw-bias : %pa\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (((&raw mut (*(res)).firmware_base)) as *mut u64)) };
                                        }
                                    }
                                }
                            }
                        }
                        return rc;
                    } // label: err_load_reset_table
                    msm_cvp_free_allowed_clocks_table(res);
                } // label: err_load_allowed_clocks_table
                msm_cvp_free_clock_table(res);
            } // label: err_load_clock_table
            msm_cvp_free_regulator_table(res);
        } // label: err_load_regulator_table
        msm_cvp_free_reg_table(res);
    } // label: err_load_reg_table
    return rc;
    0 as i32
}

// source line 989
unsafe extern "C" fn msm_cvp_setup_context_bank(mut res: *mut msm_cvp_platform_resources, mut cb: *mut context_bank_info, mut dev: *mut device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bus: *const bus_type = (core::ptr::null_mut::<core::ffi::c_void>() as *const bus_type);
    '__lbl_remove_cb: {
        rc = (0 as i32);
        if (((((!(!(dev).is_null()))) || ((!(!(cb).is_null()))))) || ((!(!(res).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid Input params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_setup_context_bank\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (*(cb)).dev = dev;
        bus = (*((*(cb)).dev)).bus;
        if IS_ERR_OR_NULL(((bus) as *const core::ffi::c_void)) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - failed to get bus type\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_setup_context_bank\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = (({ let __kf_elvis = __kforge_ptr_err(((bus) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((19 as i32)).wrapping_neg()) as i64) } }) as i32);
            break '__lbl_remove_cb;
        }
        if (!(!((*(dev)).dma_parms).is_null())) {
            (*(dev)).dma_parms = ((devm_kzalloc(dev, (16u64), (3264 as u32))) as *mut device_dma_parameters);
        }
        dma_set_max_seg_size(dev, (((4294967295 as u64)) as u32));
        dma_set_seg_boundary(dev, (18446744073709551615 as u64));
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Attached %s and created mapping\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), dev_name(((dev) as *const device))) };
                    }
                }
            }
        }
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Context bank name:%s, buffer_type: %#x, is_secure: %d, address range start: %#x, size: %#x, dev: %pK\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(cb)).name, (*(cb)).buffer_type, (((*(cb)).is_secure) as i32), ((*(cb)).addr_range).start, ((*(cb)).addr_range).size, (*(cb)).dev) };
                    }
                }
            }
        }
        return rc;
    } // label: remove_cb
    return rc;
    0 as i32
}

// source line 1032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_smmu_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut iova: u64, mut flags: i32, mut token: *mut core::ffi::c_void) -> i32 {
    let mut core: *mut msm_cvp_core = ((token) as *mut msm_cvp_core);
    let mut hdev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut log: bool = ((0 as i32)) != 0;
    if (((!(!(domain).is_null()))) || ((!(!(core).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - invalid param %pK %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_smmu_fault_handler\0".as_ptr()) as *const u8), domain, core) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cvp_smmu_fault_handler\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%d,%d] msm_cvp: %4s: %s - faulting address: %lx fault cnt %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"err\0".as_ptr()) as *mut u8), ((b"msm_cvp_smmu_fault_handler\0".as_ptr()) as *const u8), iova, (*(core)).smmu_fault_count) };
}
 };
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    hdev = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    if !(hdev).is_null() {
        (*(hdev)).error = (2147483667 as u32);
        if (msm_cvp_smmu_fault_recovery) != 0 {
            (if ((!((*(core)).dev_ops).is_null()) && (((*((*(core)).dev_ops)).debug_hook).is_some())) { (((*((*(core)).dev_ops)).debug_hook).unwrap_unchecked())(((hdev) as *mut core::ffi::c_void)) } else { (0 as i32) });
        }
    }
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    if (((*(core)).smmu_fault_count) > ((0 as u32))) {
        { let __lp = ((&raw mut (*(core)).smmu_fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((38 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(core)).smmu_fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (!(((*(core)).last_fault_addr) != 0)) {
        (*(core)).last_fault_addr = ((iova) as u32);
    }
    log = ((if ((((*(core)).log).snapshot_index) > ((0 as u32))) { (0 as i32) } else { (1 as i32) })) != 0;
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            cvp_print_inst((((1 as i32)) as u32), inst);
            msm_cvp_print_inst_bufs(inst, log);
        }
    }
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    return ((38 as i32)).wrapping_neg();
}

// source line 1083
unsafe extern "C" fn msm_cvp_populate_context_bank(mut dev: *mut device, mut core: *mut msm_cvp_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_err_setup_cb: {
        rc = (0 as i32);
        cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
        np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        if (((!(!(dev).is_null()))) || ((!(!(core).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - invalid inputs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_populate_context_bank\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        np = (*(dev)).of_node;
        cb = ((devm_kzalloc(dev, (56u64), (3264 as u32))) as *mut context_bank_info);
        if (!(!(cb).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - Failed to allocate cb\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_populate_context_bank\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        rc = of_property_read_string(((np) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (((&raw mut (*(cb)).name)) as *mut *const u8));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Failed to read cb label from device tree\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            rc = (0 as i32);
        }
        INIT_LIST_HEAD((((&raw mut (*(cb)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(cb)).list)) as *mut list_head), (((&raw mut ((*(core)).resources).context_banks)) as *mut list_head));
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: context bank has name %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((b"msm_cvp_populate_context_bank\0".as_ptr()) as *const u8), (*(cb)).name) };
                    }
                }
            }
        }
        if (!((strcmp((*(cb)).name, ((b"cvp_camera\0".as_ptr()) as *const u8))) != 0)) {
            (*(cb)).is_secure = ((1 as i32)) != 0;
            rc = msm_cvp_setup_context_bank((((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources), cb, dev);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Cannot setup context bank %s %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(cb)).name, rc) };
                            }
                        }
                    }
                }
                break '__lbl_err_setup_cb;
            }
            return (0 as i32);
        }
        if (!((strcmp((*(cb)).name, ((b"cvp_hlos\0".as_ptr()) as *const u8))) != 0)) {
            ((*(cb)).addr_range).start = (((1258291200 as i32)) as u32);
            ((*(cb)).addr_range).size = (2415919104 as u32);
        } else {
            if (!((strcmp((*(cb)).name, ((b"cvp_sec_nonpixel\0".as_ptr()) as *const u8))) != 0)) {
                ((*(cb)).addr_range).start = (((16777216 as i32)) as u32);
                ((*(cb)).addr_range).size = (((629145600 as i32)) as u32);
            } else {
                if (!((strcmp((*(cb)).name, ((b"cvp_sec_pixel\0".as_ptr()) as *const u8))) != 0)) {
                    ((*(cb)).addr_range).start = (((645922816 as i32)) as u32);
                    ((*(cb)).addr_range).size = (((612368384 as i32)) as u32);
                }
            }
        }
        (*(cb)).is_secure = of_property_read_bool(((np) as *const device_node), ((b"qcom,iommu-vmid\0".as_ptr()) as *const u8));
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: context bank %s : secure = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(cb)).name, (((*(cb)).is_secure) as i32)) };
                    }
                }
            }
        }
        rc = of_property_read_u32(((np) as *const device_node), ((b"buffer-types\0".as_ptr()) as *const u8), (((&raw mut (*(cb)).buffer_type)) as *mut u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed to load buffer_type info %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                        }
                    }
                }
            }
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_err_setup_cb;
        }
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: context bank %s address start = %x address size = %x buffer_type = %x\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(cb)).name, ((*(cb)).addr_range).start, ((*(cb)).addr_range).size, (*(cb)).buffer_type) };
                    }
                }
            }
        }
        (*(cb)).domain = iommu_get_domain_for_dev(dev);
        if IS_ERR_OR_NULL((((*(cb)).domain) as *const core::ffi::c_void)) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Create domain failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_err_setup_cb;
        }
        rc = msm_cvp_setup_context_bank((((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources), cb, dev);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Cannot setup context bank %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                        }
                    }
                }
            }
            break '__lbl_err_setup_cb;
        }
        if ((!((*(cb)).domain).is_null()) && ((((*((*(cb)).domain)).cookie_type) == ((0 as u32))))) {
            iommu_set_fault_handler((*(cb)).domain, Some(msm_cvp_smmu_fault_handler), ((core) as *mut core::ffi::c_void));
        }
        return (0 as i32);
    } // label: err_setup_cb
    list_del((((&raw mut (*(cb)).list)) as *mut list_head));
    return rc;
    0 as i32
}

// source line 1177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_read_context_bank_resources_from_dt(mut pdev: *mut platform_device) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut rc: i32 = (0 as i32);
    if (!(!(pdev).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid platform device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!(((*(pdev)).dev).parent).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to find a parent for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
                        }
                    }
                }
            }
            return ((19 as i32)).wrapping_neg();
        }
    }
    core = ((dev_get_drvdata(((((*(pdev)).dev).parent) as *const device))) as *mut msm_cvp_core);
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to find cookie in parent device %s\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dev_name(((((*(pdev)).dev).parent) as *const device))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cvp_populate_context_bank((((&raw mut (*(pdev)).dev)) as *mut device), core);
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to probe context bank\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    } else {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Successfully probed context bank\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                }
            }
        }
    }
    return rc;
}

// source line 1207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_read_bus_resources_from_dt(mut pdev: *mut platform_device) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (!(!(pdev).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid platform device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!(((*(pdev)).dev).parent).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to find a parent for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
                        }
                    }
                }
            }
            return ((19 as i32)).wrapping_neg();
        }
    }
    core = ((dev_get_drvdata(((((*(pdev)).dev).parent) as *const device))) as *mut msm_cvp_core);
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to find cookie in parent device %s\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dev_name(((((*(pdev)).dev).parent) as *const device))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return msm_cvp_populate_bus((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources));
}

// source line 1230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_read_mem_cdsp_resources_from_dt(mut pdev: *mut platform_device) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (!(!(pdev).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid platform device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_read_mem_cdsp_resources_from_dt\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!(((*(pdev)).dev).parent).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to find a parent for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
                        }
                    }
                }
            }
            return ((19 as i32)).wrapping_neg();
        }
    }
    core = ((dev_get_drvdata(((((*(pdev)).dev).parent) as *const device))) as *mut msm_cvp_core);
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to find cookie in parent device %s\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dev_name(((((*(pdev)).dev).parent) as *const device))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return msm_cvp_populate_mem_cdsp((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources));
}

