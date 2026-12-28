// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_parser
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_parser.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
unsafe extern "C" fn hdmi_parser_unmap_io_resources(mut parser: *mut hdmi_parser) {
    let mut i: i32 = (0 as i32);
    let mut io: *mut hdmi_io = (((&raw mut (*(parser)).io)) as *mut hdmi_io);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(io)).len))) { break '__kf_loop_1; }
            msm_dss_iounmap((((&raw mut ((*((*(io)).data).wrapping_offset((i) as isize))).io)) as *mut dss_io_data));
        }
    }
}

// source line 25
unsafe extern "C" fn hdmi_parser_reg(mut parser: *mut hdmi_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reg_count: u32 = 0 as u32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut io: *mut hdmi_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut alloc_size: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        rc = (0 as i32);
        i = (0 as i32);
        pdev = (*(parser)).pdev;
        io = (((&raw mut (*(parser)).io)) as *mut hdmi_io);
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        reg_count = ((of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"reg-names\0".as_ptr()) as *const u8))) as u32);
        if ((reg_count) <= ((0 as u32))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]no reg defined\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_reg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(io)).len = reg_count;
        alloc_size = (((32u64)).wrapping_mul(((reg_count) as u64)));
        (*(io)).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdmi_io_data);
        if (!(!((*(io)).data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (reg_count))) { break '__kf_loop_1; }
                of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"reg-names\0".as_ptr()) as *const u8), i, (((&raw mut ((*((*(io)).data).wrapping_offset((i) as isize))).name)) as *mut *const u8));
                rc = msm_dss_ioremap_byname(pdev, (((&raw mut ((*((*(io)).data).wrapping_offset((i) as isize))).io)) as *mut dss_io_data), ((*((*(io)).data).wrapping_offset((i) as isize))).name);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]unable to remap %s resources\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_reg\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(io)).data).wrapping_offset((i) as isize))).name) };
                    break '__lbl_err;
                }
            }
        }
        return (0 as i32);
    } // label: err
    hdmi_parser_unmap_io_resources(parser);
    return rc;
    0 as i32
}

// source line 64
unsafe extern "C" fn hdmi_parser_put_clk_data(mut dev: *mut device, mut mp: *mut dss_module_power) {
    if (!(!(mp).is_null())) {
        { {
}
_printk(((b"\x013%s: invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_put_clk_data\0".as_ptr()) as *const u8)) };
        return;
    }
    kfree((((*(mp)).clk_config) as *const core::ffi::c_void));
    (*(mp)).clk_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    (*(mp)).num_clk = (0 as u32);
}

// source line 78
unsafe extern "C" fn hdmi_parser_check_prefix(mut clk_prefix: *const u8, mut clk_name: *const u8) -> bool {
    return (!((!(!(strnstr(clk_name, clk_prefix, strlen(clk_name))).is_null()))));
}

// source line 83
unsafe extern "C" fn hdmi_parser_clock(mut parser: *mut hdmi_parser) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut alloc_size: u64 = 0 as u64;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut core_mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut pclk_mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut core_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pclk_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut core_clk_count: i32 = 0 as i32;
    let mut pclk_clk_count: i32 = 0 as i32;
    let mut core_clk_index: i32 = 0 as i32;
    let mut pclk_clk_index: i32 = 0 as i32;
    let mut clk_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut num_clk: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut clk: *mut dss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    let mut clk__3: *mut dss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    '__lbl_exit: {
        '__lbl_error_core_clk: {
            i = (0 as i32);
            dev = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
            core_mp = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
            pclk_mp = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((5 as i32)) as isize))) as *mut dss_module_power);
            core_clk = ((b"core\0".as_ptr()) as *const u8);
            pclk_clk = ((b"pixel\0".as_ptr()) as *const u8);
            core_clk_count = (0 as i32);
            pclk_clk_count = (0 as i32);
            core_clk_index = (0 as i32);
            pclk_clk_index = (0 as i32);
            num_clk = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
            if ((num_clk) <= ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]no clocks are defined\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_clock\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_clk))) { break '__kf_loop_1; }
                    of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), i, (((&raw mut (clk_name))) as *mut *const u8));
                    if hdmi_parser_check_prefix(core_clk, clk_name) {
                        { let __old = core_clk_count; let __nv = (__old).wrapping_add(1); core_clk_count = __nv; __old };
                    }
                    if hdmi_parser_check_prefix(pclk_clk, clk_name) {
                        { let __old = pclk_clk_count; let __nv = (__old).wrapping_add(1); pclk_clk_count = __nv; __old };
                    }
                }
            }
            (*(core_mp)).num_clk = ((core_clk_count) as u32);
            alloc_size = (((120u64)).wrapping_mul(((core_clk_count) as u64)));
            (*(core_mp)).clk_config = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dss_clk);
            if (!(!((*(core_mp)).clk_config).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            (*(pclk_mp)).num_clk = ((pclk_clk_count) as u32);
            alloc_size = (((120u64)).wrapping_mul(((pclk_clk_count) as u64)));
            (*(pclk_mp)).clk_config = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dss_clk);
            if (!(!((*(pclk_mp)).clk_config).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error_core_clk;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_clk))) { break '__kf_loop_2; }
                    of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), i, (((&raw mut (clk_name))) as *mut *const u8));
                    if (((((hdmi_parser_check_prefix(core_clk, clk_name)) as i32)) != 0) && (((core_clk_index) < (core_clk_count)))) {
                        clk = (((((*(core_mp)).clk_config).wrapping_offset((core_clk_index) as isize))) as *mut dss_clk);
                        sized_strscpy((((&raw mut (*(clk)).clk_name)) as *mut u8), clk_name, (32 as u64));
                        (*(clk)).r#type = (0 as u32);
                        { let __old = core_clk_index; let __nv = (__old).wrapping_add(1); core_clk_index = __nv; __old };
                    }
                    if (((((hdmi_parser_check_prefix(pclk_clk, clk_name)) as i32)) != 0) && (((pclk_clk_index) < (pclk_clk_count)))) {
                        clk__3 = (((((*(pclk_mp)).clk_config).wrapping_offset((pclk_clk_index) as isize))) as *mut dss_clk);
                        sized_strscpy((((&raw mut (*(clk__3)).clk_name)) as *mut u8), clk_name, (32 as u64));
                        (*(clk__3)).r#type = (((1 as i32)) as u32);
                        { let __old = pclk_clk_index; let __nv = (__old).wrapping_add(1); pclk_clk_index = __nv; __old };
                    }
                }
            }
            return (0 as i32);
        } // label: error_core_clk
        hdmi_parser_put_clk_data((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), core_mp);
    } // label: exit
    return rc;
    0 as i32
}

// source line 163
unsafe extern "C" fn hdmi_parser_get_io(mut parser: *mut hdmi_parser, mut name: *mut u8) -> *mut hdmi_io_data {
    let mut i: i32 = 0 as i32;
    let mut io: *mut hdmi_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io);
    let mut data: *mut hdmi_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io_data);
    '__lbl_err: {
        i = (0 as i32);
        if (!(!(parser).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_get_io\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__lbl_err;
        }
        io = (((&raw mut (*(parser)).io)) as *mut hdmi_io);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(io)).len))) { break '__kf_loop_1; }
                data = (((((*(io)).data).wrapping_offset((i) as isize))) as *mut hdmi_io_data);
                if (!((strcmp((*(data)).name, ((name) as *const u8))) != 0)) {
                    return data;
                }
            }
        }
    } // label: err
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io_data);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io_data)
}

// source line 186
unsafe extern "C" fn hdmi_parser_get_io_buf(mut parser: *mut hdmi_parser, mut name: *mut u8) {
    let mut i: i32 = (0 as i32);
    let mut io: *mut hdmi_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io);
    if (!(!(parser).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_get_io_buf\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    io = (((&raw mut (*(parser)).io)) as *mut hdmi_io);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(io)).len))) { break '__kf_loop_1; }
            let mut data: *mut hdmi_io_data = (((((*(io)).data).wrapping_offset((i) as isize))) as *mut hdmi_io_data);
            if (!((strcmp((*(data)).name, ((name) as *const u8))) != 0)) {
                if (!(!((*(data)).buf).is_null())) {
                    (*(data)).buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((*(data)).io).len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((*(data)).io).len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                }
            }
        }
    }
}

// source line 208
unsafe extern "C" fn hdmi_parser_clear_io_buf(mut parser: *mut hdmi_parser) {
    let mut i: i32 = (0 as i32);
    let mut io: *mut hdmi_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io);
    if (!(!(parser).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_clear_io_buf\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    io = (((&raw mut (*(parser)).io)) as *mut hdmi_io);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(io)).len))) { break '__kf_loop_1; }
            let mut data: *mut hdmi_io_data = (((((*(io)).data).wrapping_offset((i) as isize))) as *mut hdmi_io_data);
            kfree((((*(data)).buf) as *const core::ffi::c_void));
            (*(data)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
}

// source line 229
unsafe extern "C" fn hdmi_parser_ddc(mut parser: *mut hdmi_parser) -> i32 {
    return (0 as i32);
}

// source line 235
unsafe extern "C" fn hdmi_parser_misc(mut parser: *mut hdmi_parser) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut of_node: *mut device_node = ((*((*(parser)).pdev)).dev).of_node;
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"qcom,max-pclk-frequency-khz\0".as_ptr()) as *const u8), (((&raw mut (*(parser)).max_pclk_khz)) as *mut u32));
    if (rc) != 0 {
        (*(parser)).max_pclk_khz = (((675000 as i32)) as u32);
    }
    (*(parser)).non_pluggable = of_property_read_bool(((of_node) as *const device_node), ((b"qcom,non-pluggable\0".as_ptr()) as *const u8));
    (*(parser)).skip_ddc = of_property_read_bool(((of_node) as *const device_node), ((b"qcom,skip-ddc\0".as_ptr()) as *const u8));
    (*(parser)).display_type = ((of_get_property(((of_node) as *const device_node), ((b"qcom,display-type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if (!(!((*(parser)).display_type).is_null())) {
        (*(parser)).display_type = ((b"unknown\0".as_ptr()) as *const u8);
    }
    if of_property_read_bool(((of_node) as *const device_node), ((b"qcom,hdmi-phy-snps-4nm\0".as_ptr()) as *const u8)) {
        (*(parser)).phy_version = (1 as i32);
    }
    return (0 as i32);
}

// source line 263
unsafe extern "C" fn hdmi_parser_supply_node_name(mut module: u32) -> *const u8 {
    match ((module) as i128) {
        0 => '__kf_sw_1: {
            return ((b"qcom,core-supply-entries\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"qcom,ctrl-supply-entries\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"qcom,phy-supply-entries\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"qcom,pll-supply-entries\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"qcom,hpd-supply-entries\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"???\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 275
unsafe extern "C" fn hdmi_parser_get_vreg(mut parser: *mut hdmi_parser, mut module: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut tmp: u32 = 0 as u32;
    let mut alloc_size: u64 = 0 as u64;
    let mut pm_supply_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut supply_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut supply_root_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut st: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_novreg: {
        '__lbl_error: {
            i = (0 as i32);
            rc = (0 as i32);
            tmp = (0 as u32);
            pm_supply_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            supply_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            of_node = ((*((*(parser)).pdev)).dev).of_node;
            supply_root_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            mp = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
            (*(mp)).num_vreg = (0 as u32);
            pm_supply_name = hdmi_parser_supply_node_name(module);
            supply_root_node = of_get_child_by_name(((of_node) as *const device_node), pm_supply_name);
            if (!(!(supply_root_node).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]no supply entry present: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pm_supply_name);
                    } else {
                        (0 as i32);
                    }
                }
                break '__lbl_novreg;
            }
            (*(mp)).num_vreg = ((of_get_available_child_count(((supply_root_node) as *const device_node))) as u32);
            if (((*(mp)).num_vreg) == ((0 as u32))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]no vreg\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
                break '__lbl_novreg;
            } else {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]vreg found. count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mp)).num_vreg);
                    } else {
                        (0 as i32);
                    }
                }
            }
            alloc_size = (((72u64)).wrapping_mul((((*(mp)).num_vreg) as u64)));
            (*(mp)).vreg_config = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dss_vreg);
            if (!(!((*(mp)).vreg_config).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            {
                supply_node = of_get_next_child(((supply_root_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((supply_root_node) as *const device_node), supply_node); supply_node = __v; __v }; }
                    if !(((supply_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    st = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                    rc = of_property_read_string(((supply_node) as *const device_node), ((b"qcom,supply-name\0".as_ptr()) as *const u8), (((&raw mut (st))) as *mut *const u8));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error reading name. rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        break '__lbl_error;
                    }
                    snprintf((((&raw mut ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), (32 as u64), ((b"%s\0".as_ptr()) as *const u8), st);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-min-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error reading min volt. rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).min_voltage = ((tmp) as i32);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-max-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error reading max volt. rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).max_voltage = ((tmp) as i32);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-enable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error reading enable load. rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).enable_load = ((tmp) as i32);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-disable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error reading disable load. rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).disable_load = ((tmp) as i32);
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s min=%d, max=%d, enable=%d, disable=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).min_voltage, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).max_voltage, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).enable_load, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).disable_load);
                        } else {
                            (0 as i32);
                        }
                    }
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
                }
            }
            return rc;
        } // label: error
        kfree((((*(mp)).vreg_config) as *const core::ffi::c_void));
        (*(mp)).vreg_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
    } // label: novreg
    (*(mp)).num_vreg = (0 as u32);
    return rc;
    0 as i32
}

// source line 384
unsafe extern "C" fn hdmi_parser_put_vreg_data(mut dev: *mut device, mut mp: *mut dss_module_power) {
    if (!(!(mp).is_null())) {
        { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
        return;
    }
    kfree((((*(mp)).vreg_config) as *const core::ffi::c_void));
    (*(mp)).vreg_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
    (*(mp)).num_vreg = (0 as u32);
}

// source line 397
unsafe extern "C" fn hdmi_parser_regulator(mut parser: *mut hdmi_parser) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (*(parser)).pdev;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            rc = hdmi_parser_get_vreg(parser, ((i) as u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]get_dt_vreg_data failed for %s. rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_regulator\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_parser_pm_name(((i) as u32)), rc) };
                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
                {
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                        hdmi_parser_put_vreg_data((((&raw mut (*(pdev)).dev)) as *mut device), (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))) as *mut dss_module_power));
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 419
unsafe extern "C" fn hdmi_parser_put_gpio_data(mut dev: *mut device, mut mp: *mut dss_module_power) {
    if (!(!(mp).is_null())) {
        { {
}
_printk(((b"\x013%s: invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_put_gpio_data\0".as_ptr()) as *const u8)) };
        return;
    }
    kfree((((*(mp)).gpio_config) as *const core::ffi::c_void));
    (*(mp)).gpio_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_gpio);
    (*(mp)).num_gpio = (0 as u32);
}

// source line 432
unsafe extern "C" fn hdmi_parser_gpio(mut parser: *mut hdmi_parser) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut alloc_size: u64 = 0 as u64;
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    let mut of_node: *mut device_node = (*(dev)).of_node;
    let mut mp: *mut dss_module_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
    static mut hdmi_gpios: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"qcom,ddc-clk-gpio\0".as_ptr()) as *const u8);
__init[1] = ((b"qcom,ddc-data-gpio\0".as_ptr()) as *const u8);
__init[2] = ((b"qcom,hdmi-hpd-gpio\0".as_ptr()) as *const u8);
__init[3] = ((b"qcom,mux-en-gpio\0".as_ptr()) as *const u8);
__init[4] = ((b"qcom,mux-sel-gpio\0".as_ptr()) as *const u8);
__init[5] = ((b"qcom,mux-lpm-gpio\0".as_ptr()) as *const u8);
__init[6] = ((b"qcom,hpd5v-gpio\0".as_ptr()) as *const u8);
__init[7] = ((b"qcom,hdmi-cec-gpio\0".as_ptr()) as *const u8);
__init } };
    alloc_size = (320 as u64);
    (*(mp)).gpio_config = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(alloc_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dss_gpio);
    if (!(!((*(mp)).gpio_config).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(mp)).num_gpio = (((8 as u64)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio = ((of_get_named_gpio(((of_node) as *const device_node), (*((((&raw mut (hdmi_gpios))) as *const *const u8)).wrapping_offset((i) as isize)), (0 as i32))) as u32);
            if (!(gpio_is_valid(((((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio) as i32)))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s gpio not specified\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((((&raw mut (hdmi_gpios))) as *const *const u8)).wrapping_offset((i) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            sized_strscpy((((&raw mut ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio_name)) as *mut u8), (*((((&raw mut (hdmi_gpios))) as *const *const u8)).wrapping_offset((i) as isize)), (32 as u64));
            ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).value = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 476
unsafe extern "C" fn hdmi_parser_pinctrl(mut parser: *mut hdmi_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pinctrl: *mut hdmi_pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pinctrl);
    '__lbl_error: {
        rc = (0 as i32);
        pinctrl = (((&raw mut (*(parser)).pinctrl)) as *mut hdmi_pinctrl);
        (*(pinctrl)).pin = devm_pinctrl_get((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device));
        if IS_ERR_OR_NULL((((*(pinctrl)).pin) as *const core::ffi::c_void)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]failed to get pinctrl, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_error;
        }
        (*(pinctrl)).state_active = pinctrl_lookup_state((*(pinctrl)).pin, ((b"mdss_hdmi_active\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((*(pinctrl)).state_active) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(pinctrl)).state_active) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to get pinctrl active state, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_pinctrl\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            break '__lbl_error;
        }
        (*(pinctrl)).state_suspend = pinctrl_lookup_state((*(pinctrl)).pin, ((b"mdss_hdmi_sleep\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((*(pinctrl)).state_suspend) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(pinctrl)).state_suspend) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to get pinctrl suspend state, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_pinctrl\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 507
unsafe extern "C" fn hdmi_parser_msm_hdcp_dev(mut parser: *mut hdmi_parser) -> i32 {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,msm-hdcp\0".as_ptr()) as *const u8));
    if (!(!(node).is_null())) {
        { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]couldn't find msm-hdcp node\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_msm_hdcp_dev\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return (0 as i32);
    }
    pdev = of_find_device_by_node(node);
    if (!(!(pdev).is_null())) {
        { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]couldn't find msm-hdcp pdev\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_msm_hdcp_dev\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return (0 as i32);
    }
    (*(parser)).msm_hdcp_dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    return (0 as i32);
}

// source line 532
unsafe extern "C" fn hdmi_parser_parse(mut parser: *mut hdmi_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        rc = (0 as i32);
        if (!(!(parser).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_parse\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        rc = hdmi_parser_reg(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = hdmi_parser_ddc(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = hdmi_parser_misc(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = hdmi_parser_clock(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = hdmi_parser_regulator(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = hdmi_parser_gpio(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = hdmi_parser_pinctrl(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = hdmi_parser_msm_hdcp_dev(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
    } // label: err
    return rc;
    0 as i32
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_parser_get(mut pdev: *mut platform_device) -> *mut hdmi_parser {
    let mut parser: *mut hdmi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_parser);
    parser = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((544u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((544u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdmi_parser);
    if (!(!(parser).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_parser);
    }
    (*(parser)).parse = Some(hdmi_parser_parse);
    (*(parser)).get_io = Some(hdmi_parser_get_io);
    (*(parser)).get_io_buf = Some(hdmi_parser_get_io_buf);
    (*(parser)).clear_io_buf = Some(hdmi_parser_clear_io_buf);
    (*(parser)).pdev = pdev;
    return parser;
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_parser_put(mut parser: *mut hdmi_parser) {
    let mut i: i32 = (0 as i32);
    let mut power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    if (!(!(parser).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid parser module\n\0".as_ptr()) as *const u8), ((b"hdmi_parser_put\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    power = (((&raw mut (*(parser)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            hdmi_parser_put_clk_data((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((((power).wrapping_offset((i) as isize))) as *mut dss_module_power));
            hdmi_parser_put_vreg_data((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((((power).wrapping_offset((i) as isize))) as *mut dss_module_power));
            hdmi_parser_put_gpio_data((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((((power).wrapping_offset((i) as isize))) as *mut dss_module_power));
        }
    }
    hdmi_parser_clear_io_buf(parser);
    kfree(((((*(parser)).io).data) as *const core::ffi::c_void));
    kfree(((parser) as *const core::ffi::c_void));
}

