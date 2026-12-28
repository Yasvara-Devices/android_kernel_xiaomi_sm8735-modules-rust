// ===========================================================================
// LAYER 1: Module Core Logic — mmrm_res_parse
// Source: qcom/opensource/mmrm-driver/driver/src/mmrm_res_parse.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
unsafe extern "C" fn mmrm_find_key_value(mut pdata: *mut mmrm_platform_data, mut key: *const u8) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut cdata: *mut mmrm_common_data = (*(pdata)).common_data;
    let mut size: i32 = (((*(pdata)).common_data_length) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*(cdata).wrapping_offset((i) as isize))).key)) as *mut u8)) as *const u8), key)) != 0)) {
                return ((*(cdata).wrapping_offset((i) as isize))).value;
            }
        }
    }
    return (0 as i32);
}

// source line 30
unsafe extern "C" fn mmrm_read_clk_pltfrm_rsrc_frm_drv_data(mut ddata: *mut mmrm_driver_data) -> i32 {
    let mut pdata: *mut mmrm_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_platform_data);
    let mut cres: *mut mmrm_clk_platform_resources = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_clk_platform_resources);
    let mut i: i32 = (0 as i32);
    pdata = (*(ddata)).platform_data;
    cres = (((&raw mut (*(ddata)).clk_res)) as *mut mmrm_clk_platform_resources);
    (*(cres)).scheme = ((mmrm_find_key_value(pdata, ((b"qcom,mmrm_clk_mgr_scheme\0".as_ptr()) as *const u8))) as u32);
    {
        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: configured mmrm scheme %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_read_clk_pltfrm_rsrc_frm_drv_data\0".as_ptr()) as *const u8), (*(cres)).scheme) };
            }
        }
    }
    (*(cres)).throttle_clients_data_length = (*(pdata)).throttle_clk_clients_data_length;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pdata)).throttle_clk_clients_data_length) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cres)).clsid_threshold_clients)) as *mut u32)).wrapping_offset((i) as isize)) = ((((((*((*(pdata)).throttle_clk_clients_data).wrapping_offset((i) as isize))).domain) << (((16 as i32)) as u32))) | (((*((*(pdata)).throttle_clk_clients_data).wrapping_offset((i) as isize))).id));
        }
    }
    return (0 as i32);
}

// source line 55
unsafe extern "C" fn mmrm_free_rail_corner_table(mut cres: *mut mmrm_clk_platform_resources) {
    ((*(cres)).corner_set).corner_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut corner_info);
    ((*(cres)).corner_set).count = (0 as u32);
}

// source line 62
unsafe extern "C" fn mmrm_load_mm_rail_corner_table(mut cres: *mut mmrm_clk_platform_resources) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_corners: i32 = 0 as i32;
    let mut c: i32 = 0 as i32;
    let mut corners: *mut voltage_corner_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut voltage_corner_set);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ci: *mut corner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut corner_info);
    let mut ci__1: *mut corner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut corner_info);
    '__lbl_err_load_corner_tbl: {
        rc = (0 as i32);
        num_corners = (0 as i32);
        c = (0 as i32);
        corners = (((&raw mut (*(cres)).corner_set)) as *mut voltage_corner_set);
        pdev = (*(cres)).pdev;
        num_corners = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"mm-rail-corners\0".as_ptr()) as *const u8));
        if ((num_corners) <= ((0 as i32))) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: no mm rail corners found\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_load_mm_rail_corner_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            (*(corners)).count = (0 as u32);
            break '__lbl_err_load_corner_tbl;
        }
        (*(corners)).corner_tbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((24u64)).wrapping_mul(((num_corners) as u64))), (3264 as u32))) as *mut corner_info);
        if (!(!((*(corners)).corner_tbl).is_null())) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to allocate memory for corner_tbl\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_load_mm_rail_corner_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err_load_corner_tbl;
        }
        (*(corners)).count = ((num_corners) as u32);
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: found %d corners\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_load_mm_rail_corner_table\0".as_ptr()) as *const u8), num_corners) };
                }
            }
        }
        {
            c = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                if !(((c) < (num_corners))) { break '__kf_loop_1; }
                ci = (((((*(corners)).corner_tbl).wrapping_offset((c) as isize))) as *mut corner_info);
                of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"mm-rail-corners\0".as_ptr()) as *const u8), c, (((&raw mut (*(ci)).name)) as *mut *const u8));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"mm-rail-fact-volt\0".as_ptr()) as *const u8), ((c) as u32), (((&raw mut (*(ci)).volt_factor)) as *mut u32));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"scaling-fact-dyn\0".as_ptr()) as *const u8), ((c) as u32), (((&raw mut (*(ci)).scaling_factor_dyn)) as *mut u32));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"scaling-fact-leak\0".as_ptr()) as *const u8), ((c) as u32), (((&raw mut (*(ci)).scaling_factor_leak)) as *mut u32));
            }
        }
        {
            c = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                if !(((c) < (num_corners))) { break '__kf_loop_2; }
                ci__1 = (((((*(corners)).corner_tbl).wrapping_offset((c) as isize))) as *mut corner_info);
                {
                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: corner_name:%s volt_factor: %d sc_dyn: %d sc_leak: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_load_mm_rail_corner_table\0".as_ptr()) as *const u8), (*(ci__1)).name, (*(ci__1)).volt_factor, (*(ci__1)).scaling_factor_dyn, (*(ci__1)).scaling_factor_leak) };
                        }
                    }
                }
            }
        }
        return (0 as i32);
    } // label: err_load_corner_tbl
    return rc;
    0 as i32
}

// source line 119
unsafe extern "C" fn mmrm_free_nom_clk_src_table(mut cres: *mut mmrm_clk_platform_resources) {
    ((*(cres)).nom_clk_set).clk_src_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_info);
    ((*(cres)).nom_clk_set).count = (0 as u32);
}

// source line 126
unsafe extern "C" fn mmrm_load_nom_clk_src_table(mut cres: *mut mmrm_clk_platform_resources) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_clk_src: i32 = 0 as i32;
    let mut c: i32 = 0 as i32;
    let mut size_clk_src: i32 = 0 as i32;
    let mut entry_offset: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut clk_srcs: *mut nom_clk_src_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_set);
    let mut ci: *mut nom_clk_src_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_info);
    let mut ci__1: *mut nom_clk_src_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_info);
    '__lbl_err_load_clk_src_tbl: {
        rc = (0 as i32);
        num_clk_src = (0 as i32);
        c = (0 as i32);
        size_clk_src = (0 as i32);
        entry_offset = (5 as i32);
        pdev = (*(cres)).pdev;
        clk_srcs = (((&raw mut (*(cres)).nom_clk_set)) as *mut nom_clk_src_set);
        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-peak-threshold\0".as_ptr()) as *const u8), (((&raw mut (*(cres)).peak_threshold)) as *mut u32));
        if ((rc) < ((0 as i32))) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid or missing mmrm-peak-threshold DT property\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_load_nom_clk_src_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_err_load_clk_src_tbl;
        }
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm-peak-threshold threshold:%d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_load_nom_clk_src_table\0".as_ptr()) as *const u8), (*(cres)).peak_threshold) };
                }
            }
        }
        of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-client-info\0".as_ptr()) as *const u8), (((&raw mut (size_clk_src))) as *mut i32));
        if ((((((size_clk_src) as u64)) < ((20u64)))) || (({ let __a: u64 = ((size_clk_src) as u64); let __b: u64 = (20u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid size(%d) of clk src table\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_load_nom_clk_src_table\0".as_ptr()) as *const u8), size_clk_src) };
                    }
                }
            }
            (*(clk_srcs)).count = (0 as u32);
            break '__lbl_err_load_clk_src_tbl;
        }
        (*(clk_srcs)).clk_src_tbl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((size_clk_src) as u64), (3264 as u32))) as *mut nom_clk_src_info);
        if (!(!((*(clk_srcs)).clk_src_tbl).is_null())) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to allocate memory for clk_src_tbl\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_load_nom_clk_src_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err_load_clk_src_tbl;
        }
        num_clk_src = (({ let __a: u64 = ((size_clk_src) as u64); let __b: u64 = (20u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        (*(clk_srcs)).count = ((num_clk_src) as u32);
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: found %d clk_srcs size %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_load_nom_clk_src_table\0".as_ptr()) as *const u8), num_clk_src, size_clk_src) };
                }
            }
        }
        {
            c = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                if !(((c) < (num_clk_src))) { break '__kf_loop_1; }
                ci = (((((*(clk_srcs)).clk_src_tbl).wrapping_offset((c) as isize))) as *mut nom_clk_src_info);
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-client-info\0".as_ptr()) as *const u8), ((((c).wrapping_mul(entry_offset))) as u32), (((&raw mut (*(ci)).domain)) as *mut u32));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-client-info\0".as_ptr()) as *const u8), ((((((c).wrapping_mul(entry_offset))).wrapping_add((1 as i32)))) as u32), (((&raw mut (*(ci)).clk_src_id)) as *mut u32));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-client-info\0".as_ptr()) as *const u8), ((((((c).wrapping_mul(entry_offset))).wrapping_add((2 as i32)))) as u32), (((&raw mut (*(ci)).nom_dyn_pwr)) as *mut u32));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-client-info\0".as_ptr()) as *const u8), ((((((c).wrapping_mul(entry_offset))).wrapping_add((3 as i32)))) as u32), (((&raw mut (*(ci)).nom_leak_pwr)) as *mut u32));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-client-info\0".as_ptr()) as *const u8), ((((((c).wrapping_mul(entry_offset))).wrapping_add((4 as i32)))) as u32), (((&raw mut (*(ci)).num_hw_block)) as *mut u32));
            }
        }
        {
            c = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                if !(((c) < (num_clk_src))) { break '__kf_loop_2; }
                ci__1 = (((((*(clk_srcs)).clk_src_tbl).wrapping_offset((c) as isize))) as *mut nom_clk_src_info);
                {
                    if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: domain: %d clk_src: %d dyn_pwr: %d leak_pwr: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_load_nom_clk_src_table\0".as_ptr()) as *const u8), (*(ci__1)).domain, (*(ci__1)).clk_src_id, (*(ci__1)).nom_dyn_pwr, (*(ci__1)).nom_leak_pwr) };
                        }
                    }
                }
            }
        }
        return (0 as i32);
    } // label: err_load_clk_src_tbl
    return rc;
    0 as i32
}

// source line 198
unsafe extern "C" fn mmrm_read_clk_pltfrm_rsrc_frm_dt(mut cres: *mut mmrm_clk_platform_resources) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_load_mmrm_rail_table: {
        '__lbl_err_load_nom_clk_src_table: {
            rc = (0 as i32);
            rc = mmrm_load_mm_rail_corner_table(cres);
            if (rc) != 0 {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to load mm rail corner table\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_read_clk_pltfrm_rsrc_frm_dt\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_load_mmrm_rail_table;
            }
            if (((*(cres)).scheme) == ((0 as u32))) {
                rc = mmrm_load_nom_clk_src_table(cres);
                if (rc) != 0 {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to load nom clk src table\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_read_clk_pltfrm_rsrc_frm_dt\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    break '__lbl_err_load_nom_clk_src_table;
                }
            } else {
                if (((*(cres)).scheme) == ((((1 as i32)) as u32))) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: cxipeak is not supported with mmrm\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_read_clk_pltfrm_rsrc_frm_dt\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_load_mmrm_rail_table;
                }
            }
            return rc;
        } // label: err_load_nom_clk_src_table
        mmrm_free_nom_clk_src_table(cres);
    } // label: err_load_mmrm_rail_table
    mmrm_free_rail_corner_table(cres);
    return rc;
    0 as i32
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_count_clk_clients_frm_dt(mut pdev: *mut platform_device) -> i32 {
    let mut size_clk_src: u32 = (0 as u32);
    let mut num_clk_src: u32 = (0 as u32);
    of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"mmrm-client-info\0".as_ptr()) as *const u8), (((((&raw mut (size_clk_src))) as *mut u32)) as *mut i32));
    num_clk_src = (({ let __a: u64 = ((size_clk_src) as u64); let __b: u64 = (20u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: found %d clk_srcs size %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_count_clk_clients_frm_dt\0".as_ptr()) as *const u8), num_clk_src, size_clk_src) };
            }
        }
    }
    return ((num_clk_src) as i32);
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_read_platform_resources(mut pdev: *mut platform_device, mut __loc_drv_data: *mut mmrm_driver_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if !(((*(pdev)).dev).of_node).is_null() {
            ((*(__loc_drv_data)).clk_res).pdev = pdev;
            rc = mmrm_read_clk_pltfrm_rsrc_frm_drv_data(__loc_drv_data);
            if (rc) != 0 {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to read clk platform res from driver\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_read_platform_resources\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_exit;
            }
            rc = mmrm_read_clk_pltfrm_rsrc_frm_dt((((&raw mut (*(__loc_drv_data)).clk_res)) as *mut mmrm_clk_platform_resources));
            if (rc) != 0 {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to read clk platform res from dt\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_read_platform_resources\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_exit;
            }
        } else {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: of node is null\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_read_platform_resources\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_free_platform_resources(mut __loc_drv_data: *mut mmrm_driver_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    mmrm_free_nom_clk_src_table((((&raw mut (*(__loc_drv_data)).clk_res)) as *mut mmrm_clk_platform_resources));
    mmrm_free_rail_corner_table((((&raw mut (*(__loc_drv_data)).clk_res)) as *mut mmrm_clk_platform_resources));
    return rc;
}

