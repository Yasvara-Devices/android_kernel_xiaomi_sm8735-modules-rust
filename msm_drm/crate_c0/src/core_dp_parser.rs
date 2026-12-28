// ===========================================================================
// LAYER 1: Module Core Logic — dp_parser
// Source: qcom/opensource/display-drivers/msm/dp/dp_parser.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
unsafe extern "C" fn dp_parser_unmap_io_resources(mut parser: *mut dp_parser) {
    let mut i: i32 = (0 as i32);
    let mut io: *mut dp_io = (((&raw mut (*(parser)).io)) as *mut dp_io);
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
unsafe extern "C" fn dp_parser_reg(mut parser: *mut dp_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reg_count: u32 = 0 as u32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut io: *mut dp_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_err: {
        rc = (0 as i32);
        i = (0 as i32);
        pdev = (*(parser)).pdev;
        io = (((&raw mut (*(parser)).io)) as *mut dp_io);
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        reg_count = ((of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"reg-names\0".as_ptr()) as *const u8))) as u32);
        if ((reg_count) <= ((0 as u32))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]no reg defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no reg defined\n\0".as_ptr()) as *const u8), ((b"dp_parser_reg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        (*(io)).len = reg_count;
        (*(io)).data = ((devm_kzalloc(dev, (((32u64)).wrapping_mul(((reg_count) as u64))), (3264 as u32))) as *mut dp_io_data);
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
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]unable to remap %s resources\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(io)).data).wrapping_offset((i) as isize))).name);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unable to remap %s resources\n\0".as_ptr()) as *const u8), ((b"dp_parser_reg\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(io)).data).wrapping_offset((i) as isize))).name) };
                    }
                    break '__lbl_err;
                }
            }
        }
        return (0 as i32);
    } // label: err
    dp_parser_unmap_io_resources(parser);
    return rc;
    0 as i32
}

// source line 63
unsafe extern "C" fn dp_get_phy_aux_config_property(mut cfg_type: u32) -> *const u8 {
    match ((cfg_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg0-settings\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg1-settings\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg2-settings\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg3-settings\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg4-settings\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg5-settings\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg6-settings\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg7-settings\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg8-settings\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"qcom,aux-cfg9-settings\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 91
unsafe extern "C" fn dp_parser_phy_aux_cfg_reset(mut parser: *mut dp_parser) {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize)) = { let mut __init: dp_aux_cfg = core::mem::zeroed();
__init.cfg_cnt = (0 as u32);
__init };
        }
    }
}

// source line 99
unsafe extern "C" fn dp_parser_aux(mut parser: *mut dp_parser) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut config_count: i32 = 0 as i32;
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut minimum_config_count: i32 = 0 as i32;
    let mut property: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        of_node = ((*((*(parser)).pdev)).dev).of_node;
        len = (0 as i32);
        i = (0 as i32);
        j = (0 as i32);
        config_count = (0 as i32);
        minimum_config_count = (1 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
                property = dp_get_phy_aux_config_property(((i) as u32));
                data = ((of_get_property(((of_node) as *const device_node), property, (((&raw mut (len))) as *mut i32))) as *const u8);
                if (!(!(data).is_null())) {
                    {
                        {
                            ipc_logging_context = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Unable to read %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, property);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to read %s\n\0".as_ptr()) as *const u8), ((b"dp_parser_aux\0".as_ptr()) as *const u8), (*(get_current())).pid, property) };
                    }
                    break '__lbl_error;
                }
                config_count = ((len).wrapping_sub((1 as i32)));
                if ((((config_count) < (minimum_config_count))) || (((config_count) > ((3 as i32))))) {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]Invalid config count (%d) configs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, config_count, property);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid config count (%d) configs for %s\n\0".as_ptr()) as *const u8), ((b"dp_parser_aux\0".as_ptr()) as *const u8), (*(get_current())).pid, config_count, property) };
                    }
                    break '__lbl_error;
                }
                ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).offset = (((*(data).wrapping_offset(((0 as i32)) as isize))) as u32);
                ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).cfg_cnt = ((config_count) as u32);
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]%s offset=0x%x, cfg_cnt=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, property, ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).cfg_cnt);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s offset=0x%x, cfg_cnt=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, property, ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).cfg_cnt);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                {
                    j = (1 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (len))) { break '__kf_loop_2; }
                        (*((((&raw mut ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((j).wrapping_sub((1 as i32)))) as isize)) = (((*(data).wrapping_offset((j) as isize))) as u32);
                        {
                            {
                                ipc_logging_context__3 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s lut[%d]=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, property, i, (*((((&raw mut ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((j).wrapping_sub((1 as i32)))) as isize)));
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s lut[%d]=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, property, i, (*((((&raw mut ((*((((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg)).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((j).wrapping_sub((1 as i32)))) as isize)));
                                } else {
                                    (0 as i32);
                                }
                            }
                        }
                    }
                }
            }
        }
        return (0 as i32);
    } // label: error
    dp_parser_phy_aux_cfg_reset(parser);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 144
unsafe extern "C" fn dp_parser_misc(mut parser: *mut dp_parser) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut of_node: *mut device_node = ((*((*(parser)).pdev)).dev).of_node;
    data = ((of_get_property(((of_node) as *const device_node), ((b"qcom,logical2physical-lane-map\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u8);
    if ((!(data).is_null()) && (((len) == ((4 as i32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                (*((((&raw mut (*(parser)).l_map)) as *mut u8)).wrapping_offset((i) as isize)) = (*(data).wrapping_offset((i) as isize));
            }
        }
    }
    data = ((of_get_property(((of_node) as *const device_node), ((b"qcom,pn-swap-lane-map\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u8);
    if ((!(data).is_null()) && (((len) == ((4 as i32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_2; }
                { let __lp = ((&raw mut (*(parser)).l_pnswap)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((((*(data).wrapping_offset((i) as isize))) as i32)) & ((1 as i32)))) << ((i) as u32))) as u8))); *__lp = __nv; __nv };
            }
        }
    }
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"qcom,max-pclk-frequency-khz\0".as_ptr()) as *const u8), (((&raw mut (*(parser)).max_pclk_khz)) as *mut u32));
    if (rc) != 0 {
        (*(parser)).max_pclk_khz = (((675000 as i32)) as u32);
    }
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"qcom,max-lclk-frequency-khz\0".as_ptr()) as *const u8), (((&raw mut (*(parser)).max_lclk_khz)) as *mut u32));
    if (rc) != 0 {
        (*(parser)).max_lclk_khz = (((810000 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_3; }
            of_property_read_u32_index(((of_node) as *const device_node), ((b"qcom,pclk-reg-off\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (*(parser)).pixel_base_off)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
        }
    }
    (*(parser)).display_type = ((of_get_property(((of_node) as *const device_node), ((b"qcom,display-type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if (!(!((*(parser)).display_type).is_null())) {
        (*(parser)).display_type = ((b"unknown\0".as_ptr()) as *const u8);
    }
    return (0 as i32);
}

// source line 186
unsafe extern "C" fn dp_parser_msm_hdcp_dev(mut parser: *mut dp_parser) -> i32 {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,msm-hdcp\0".as_ptr()) as *const u8));
    if (!(!(node).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]couldn't find msm-hdcp node\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]couldn't find msm-hdcp node\n\0".as_ptr()) as *const u8), ((b"dp_parser_msm_hdcp_dev\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as i32);
    }
    pdev = of_find_device_by_node(node);
    if (!(!(pdev).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]couldn't find msm-hdcp pdev\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]couldn't find msm-hdcp pdev\n\0".as_ptr()) as *const u8), ((b"dp_parser_msm_hdcp_dev\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as i32);
    }
    (*(parser)).msm_hdcp_dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    return (0 as i32);
}

// source line 210
unsafe extern "C" fn dp_parser_pinctrl(mut parser: *mut dp_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pinctrl: *mut dp_pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pinctrl);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        pinctrl = (((&raw mut (*(parser)).pinctrl)) as *mut dp_pinctrl);
        (*(pinctrl)).pin = devm_pinctrl_get((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device));
        if IS_ERR_OR_NULL((((*(pinctrl)).pin) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]failed to get pinctrl, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]failed to get pinctrl, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__lbl_error;
        }
        (*(pinctrl)).state_active = pinctrl_lookup_state((*(pinctrl)).pin, ((b"mdss_dp_active\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((*(pinctrl)).state_active) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(pinctrl)).state_active) as *const core::ffi::c_void))) as i32);
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to get pinctrl active state, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to get pinctrl active state, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_pinctrl\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_error;
        }
        (*(pinctrl)).state_suspend = pinctrl_lookup_state((*(pinctrl)).pin, ((b"mdss_dp_sleep\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((*(pinctrl)).state_suspend) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(pinctrl)).state_suspend) as *const core::ffi::c_void))) as i32);
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to get pinctrl suspend state, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to get pinctrl suspend state, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_pinctrl\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 241
unsafe extern "C" fn dp_parser_gpio(mut parser: *mut dp_parser) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    let mut of_node: *mut device_node = (*(dev)).of_node;
    let mut mp: *mut dss_module_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
    static mut dp_gpios: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"qcom,aux-en-gpio\0".as_ptr()) as *const u8);
__init[1] = ((b"qcom,aux-sel-gpio\0".as_ptr()) as *const u8);
__init[2] = ((b"qcom,usbplug-cc-gpio\0".as_ptr()) as *const u8);
__init[3] = ((b"qcom,edp-vcc-en-gpio\0".as_ptr()) as *const u8);
__init[4] = ((b"qcom,edp-backlight-pwr-gpio\0".as_ptr()) as *const u8);
__init[5] = ((b"qcom,edp-pwm-en-gpio\0".as_ptr()) as *const u8);
__init[6] = ((b"qcom,edp-backlight-en-gpio\0".as_ptr()) as *const u8);
__init } };
    if !(of_find_property(((of_node) as *const device_node), ((b"qcom,dp-gpio-aux-switch\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        (*(parser)).gpio_aux_switch = ((1 as i32)) != 0;
    }
    (*(mp)).gpio_config = ((devm_kzalloc(dev, (280 as u64), (3264 as u32))) as *mut dss_gpio);
    if (!(!((*(mp)).gpio_config).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(mp)).num_gpio = (((7 as u64)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
            ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio = ((of_get_named_gpio(((of_node) as *const device_node), (*((((&raw mut (dp_gpios))) as *const *const u8)).wrapping_offset((i) as isize)), (0 as i32))) as u32);
            if (!(gpio_is_valid(((((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio) as i32)))) {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s gpio not specified\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((((&raw mut (dp_gpios))) as *const *const u8)).wrapping_offset((i) as isize)));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s gpio not specified\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((((&raw mut (dp_gpios))) as *const *const u8)).wrapping_offset((i) as isize)));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                (*(parser)).gpio_aux_switch = ((0 as i32)) != 0;
                continue '__kf_loop_1;
            }
            sized_strscpy((((&raw mut ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio_name)) as *mut u8), (*((((&raw mut (dp_gpios))) as *const *const u8)).wrapping_offset((i) as isize)), (32 as u64));
            ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).value = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 288
unsafe extern "C" fn dp_parser_supply_node_name(mut module: u32) -> *const u8 {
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
        6 => '__kf_sw_1: {
            return ((b"qcom,pll-supply-entries\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"???\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 299
unsafe extern "C" fn dp_parser_get_vreg(mut parser: *mut dp_parser, mut module: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut tmp: u32 = 0 as u32;
    let mut pm_supply_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut supply_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut supply_root_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut st: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
            pm_supply_name = dp_parser_supply_node_name(module);
            supply_root_node = of_get_child_by_name(((of_node) as *const device_node), pm_supply_name);
            if (!(!(supply_root_node).is_null())) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]no supply entry present: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pm_supply_name);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]no supply entry present: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pm_supply_name);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                break '__lbl_novreg;
            }
            (*(mp)).num_vreg = ((of_get_available_child_count(((supply_root_node) as *const device_node))) as u32);
            if (((*(mp)).num_vreg) == ((0 as u32))) {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]no vreg\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]no vreg\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                break '__lbl_novreg;
            } else {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]vreg found. count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mp)).num_vreg);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]vreg found. count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mp)).num_vreg);
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
            (*(mp)).vreg_config = ((devm_kzalloc((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), (((72u64)).wrapping_mul((((*(mp)).num_vreg) as u64))), (3264 as u32))) as *mut dss_vreg);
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
                        {
                            {
                                ipc_logging_context__3 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]error reading name. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error reading name. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        }
                        break '__lbl_error;
                    }
                    snprintf((((&raw mut ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), (32 as u64), ((b"%s\0".as_ptr()) as *const u8), st);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-min-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        {
                            {
                                ipc_logging_context__4 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]error reading min volt. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error reading min volt. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        }
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).min_voltage = ((tmp) as i32);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-max-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        {
                            {
                                ipc_logging_context__5 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]error reading max volt. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error reading max volt. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        }
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).max_voltage = ((tmp) as i32);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-enable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        {
                            {
                                ipc_logging_context__6 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__6, ((b"[e][%-4d]error reading enable load. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error reading enable load. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        }
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).enable_load = ((tmp) as i32);
                    rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-disable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                    if (rc) != 0 {
                        {
                            {
                                ipc_logging_context__7 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__7, ((b"[e][%-4d]error reading disable load. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error reading disable load. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_get_vreg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                        }
                        break '__lbl_error;
                    }
                    ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).disable_load = ((tmp) as i32);
                    {
                        {
                            ipc_logging_context__8 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__8, ((b"[d][%-4d]%s min=%d, max=%d, enable=%d, disable=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).min_voltage, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).max_voltage, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).enable_load, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).disable_load);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s min=%d, max=%d, enable=%d, disable=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).min_voltage, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).max_voltage, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).enable_load, ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).disable_load);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
                }
            }
            return rc;
        } // label: error
        if !((*(mp)).vreg_config).is_null() {
            devm_kfree((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), (((*(mp)).vreg_config) as *const core::ffi::c_void));
            (*(mp)).vreg_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
        }
    } // label: novreg
    (*(mp)).num_vreg = (0 as u32);
    return rc;
    0 as i32
}

// source line 409
unsafe extern "C" fn dp_parser_put_vreg_data(mut dev: *mut device, mut mp: *mut dss_module_power) {
    if (!(!(mp).is_null())) {
        { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if !((*(mp)).vreg_config).is_null() {
        devm_kfree(dev, (((*(mp)).vreg_config) as *const core::ffi::c_void));
        (*(mp)).vreg_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
    }
    (*(mp)).num_vreg = (0 as u32);
}

// source line 424
unsafe extern "C" fn dp_parser_regulator(mut parser: *mut dp_parser) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (*(parser)).pdev;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
            rc = dp_parser_get_vreg(parser, ((i) as u32));
            if (rc) != 0 {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]get_dt_vreg_data failed for %s. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(((i) as u32)), rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]get_dt_vreg_data failed for %s. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_parser_regulator\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(((i) as u32)), rc) };
                }
                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
                {
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                        dp_parser_put_vreg_data((((&raw mut (*(pdev)).dev)) as *mut device), (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))) as *mut dss_module_power));
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 446
unsafe extern "C" fn dp_parser_check_prefix(mut clk_prefix: *const u8, mut clk_name: *const u8) -> bool {
    return (!((!(!(strnstr(clk_name, clk_prefix, strlen(clk_name))).is_null()))));
}

// source line 451
unsafe extern "C" fn dp_parser_put_clk_data(mut dev: *mut device, mut mp: *mut dss_module_power) {
    if (!(!(mp).is_null())) {
        { {
}
_printk(((b"\x013%s: invalid input\n\0".as_ptr()) as *const u8), ((b"dp_parser_put_clk_data\0".as_ptr()) as *const u8)) };
        return;
    }
    if !((*(mp)).clk_config).is_null() {
        devm_kfree(dev, (((*(mp)).clk_config) as *const core::ffi::c_void));
        (*(mp)).clk_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    }
    (*(mp)).num_clk = (0 as u32);
}

// source line 467
unsafe extern "C" fn dp_parser_put_gpio_data(mut dev: *mut device, mut mp: *mut dss_module_power) {
    if (!(!(mp).is_null())) {
        { {
}
_printk(((b"\x013%s: invalid input\n\0".as_ptr()) as *const u8), ((b"dp_parser_put_gpio_data\0".as_ptr()) as *const u8)) };
        return;
    }
    if !((*(mp)).gpio_config).is_null() {
        devm_kfree(dev, (((*(mp)).gpio_config) as *const core::ffi::c_void));
        (*(mp)).gpio_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_gpio);
    }
    (*(mp)).num_gpio = (0 as u32);
}

// source line 483
unsafe extern "C" fn dp_parser_init_clk_data(mut parser: *mut dp_parser) -> i32 {
    let mut num_clk: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut core_clk_count: i32 = 0 as i32;
    let mut link_clk_count: i32 = 0 as i32;
    let mut strm0_clk_count: i32 = 0 as i32;
    let mut strm1_clk_count: i32 = 0 as i32;
    let mut core_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut strm0_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut strm1_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut link_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut clk_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut core_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut strm0_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut strm1_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut link_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        '__lbl_strm0_clock_error: {
            '__lbl_strm1_clock_error: {
                '__lbl_link_clock_error: {
                    num_clk = (0 as i32);
                    i = (0 as i32);
                    rc = (0 as i32);
                    core_clk_count = (0 as i32);
                    link_clk_count = (0 as i32);
                    strm0_clk_count = (0 as i32);
                    strm1_clk_count = (0 as i32);
                    core_clk = ((b"core\0".as_ptr()) as *const u8);
                    strm0_clk = ((b"strm0\0".as_ptr()) as *const u8);
                    strm1_clk = ((b"strm1\0".as_ptr()) as *const u8);
                    link_clk = ((b"link\0".as_ptr()) as *const u8);
                    dev = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
                    core_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
                    strm0_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((3 as i32)) as isize))) as *mut dss_module_power);
                    strm1_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((4 as i32)) as isize))) as *mut dss_module_power);
                    link_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((5 as i32)) as isize))) as *mut dss_module_power);
                    num_clk = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
                    if ((num_clk) <= ((0 as i32))) {
                        {
                            {
                                ipc_logging_context = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]no clocks are defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no clocks are defined\n\0".as_ptr()) as *const u8), ((b"dp_parser_init_clk_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                        }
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
                            if dp_parser_check_prefix(core_clk, clk_name) {
                                { let __old = core_clk_count; let __nv = (__old).wrapping_add(1); core_clk_count = __nv; __old };
                            }
                            if dp_parser_check_prefix(strm0_clk, clk_name) {
                                { let __old = strm0_clk_count; let __nv = (__old).wrapping_add(1); strm0_clk_count = __nv; __old };
                            }
                            if dp_parser_check_prefix(strm1_clk, clk_name) {
                                { let __old = strm1_clk_count; let __nv = (__old).wrapping_add(1); strm1_clk_count = __nv; __old };
                            }
                            if dp_parser_check_prefix(link_clk, clk_name) {
                                { let __old = link_clk_count; let __nv = (__old).wrapping_add(1); link_clk_count = __nv; __old };
                            }
                        }
                    }
                    if ((core_clk_count) <= ((0 as i32))) {
                        {
                            {
                                ipc_logging_context__1 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]no core clocks are defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no core clocks are defined\n\0".as_ptr()) as *const u8), ((b"dp_parser_init_clk_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                        }
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                    (*(core_power)).num_clk = ((core_clk_count) as u32);
                    (*(core_power)).clk_config = ((devm_kzalloc(dev, (((120u64)).wrapping_mul((((*(core_power)).num_clk) as u64))), (3264 as u32))) as *mut dss_clk);
                    if (!(!((*(core_power)).clk_config).is_null())) {
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                    if ((strm0_clk_count) <= ((0 as i32))) {
                        {
                            {
                                ipc_logging_context__2 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]no strm0 clocks are defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]no strm0 clocks are defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                } else {
                                    (0 as i32);
                                }
                            }
                        }
                    } else {
                        (*(strm0_power)).num_clk = ((strm0_clk_count) as u32);
                        (*(strm0_power)).clk_config = ((devm_kzalloc(dev, (((120u64)).wrapping_mul((((*(strm0_power)).num_clk) as u64))), (3264 as u32))) as *mut dss_clk);
                        if (!(!((*(strm0_power)).clk_config).is_null())) {
                            (*(strm0_power)).num_clk = (0 as u32);
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_strm0_clock_error;
                        }
                    }
                    if ((strm1_clk_count) <= ((0 as i32))) {
                        {
                            {
                                ipc_logging_context__3 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]no strm1 clocks are defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]no strm1 clocks are defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                } else {
                                    (0 as i32);
                                }
                            }
                        }
                    } else {
                        (*(strm1_power)).num_clk = ((strm1_clk_count) as u32);
                        (*(strm1_power)).clk_config = ((devm_kzalloc(dev, (((120u64)).wrapping_mul((((*(strm1_power)).num_clk) as u64))), (3264 as u32))) as *mut dss_clk);
                        if (!(!((*(strm1_power)).clk_config).is_null())) {
                            (*(strm1_power)).num_clk = (0 as u32);
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_strm1_clock_error;
                        }
                    }
                    if ((link_clk_count) <= ((0 as i32))) {
                        {
                            {
                                ipc_logging_context__4 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]no link clocks are defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no link clocks are defined\n\0".as_ptr()) as *const u8), ((b"dp_parser_init_clk_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                        }
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_link_clock_error;
                    }
                    (*(link_power)).num_clk = ((link_clk_count) as u32);
                    (*(link_power)).clk_config = ((devm_kzalloc(dev, (((120u64)).wrapping_mul((((*(link_power)).num_clk) as u64))), (3264 as u32))) as *mut dss_clk);
                    if (!(!((*(link_power)).clk_config).is_null())) {
                        (*(link_power)).num_clk = (0 as u32);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_link_clock_error;
                    }
                    return rc;
                } // label: link_clock_error
                dp_parser_put_clk_data(dev, strm1_power);
            } // label: strm1_clock_error
            dp_parser_put_clk_data(dev, strm0_power);
        } // label: strm0_clock_error
        dp_parser_put_clk_data(dev, core_power);
    } // label: exit
    return rc;
    0 as i32
}

// source line 598
unsafe extern "C" fn dp_parser_clock(mut parser: *mut dp_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_clk: i32 = 0 as i32;
    let mut core_clk_index: i32 = 0 as i32;
    let mut link_clk_index: i32 = 0 as i32;
    let mut core_clk_count: i32 = 0 as i32;
    let mut link_clk_count: i32 = 0 as i32;
    let mut strm0_clk_index: i32 = 0 as i32;
    let mut strm1_clk_index: i32 = 0 as i32;
    let mut strm0_clk_count: i32 = 0 as i32;
    let mut strm1_clk_count: i32 = 0 as i32;
    let mut clock_mmrm: i32 = 0 as i32;
    let mut clk_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut core_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut strm0_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut strm1_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut link_clk: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut core_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut strm0_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut strm1_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut link_power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut clk: *mut dss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    let mut clk__1: *mut dss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    let mut clk__2: *mut dss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    let mut clk__3: *mut dss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        i = (0 as i32);
        num_clk = (0 as i32);
        core_clk_index = (0 as i32);
        link_clk_index = (0 as i32);
        core_clk_count = (0 as i32);
        link_clk_count = (0 as i32);
        strm0_clk_index = (0 as i32);
        strm1_clk_index = (0 as i32);
        strm0_clk_count = (0 as i32);
        strm1_clk_count = (0 as i32);
        clock_mmrm = (0 as i32);
        core_clk = ((b"core\0".as_ptr()) as *const u8);
        strm0_clk = ((b"strm0\0".as_ptr()) as *const u8);
        strm1_clk = ((b"strm1\0".as_ptr()) as *const u8);
        link_clk = ((b"link\0".as_ptr()) as *const u8);
        dev = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
        core_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
        strm0_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((3 as i32)) as isize))) as *mut dss_module_power);
        strm1_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((4 as i32)) as isize))) as *mut dss_module_power);
        link_power = (((((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((5 as i32)) as isize))) as *mut dss_module_power);
        rc = dp_parser_init_clk_data(parser);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to initialize power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize power data\n\0".as_ptr()) as *const u8), ((b"dp_parser_clock\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        core_clk_count = (((*(core_power)).num_clk) as i32);
        link_clk_count = (((*(link_power)).num_clk) as i32);
        strm0_clk_count = (((*(strm0_power)).num_clk) as i32);
        strm1_clk_count = (((*(strm1_power)).num_clk) as i32);
        num_clk = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_clk))) { break '__kf_loop_1; }
                of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), i, (((&raw mut (clk_name))) as *mut *const u8));
                if (((((dp_parser_check_prefix(core_clk, clk_name)) as i32)) != 0) && (((core_clk_index) < (core_clk_count)))) {
                    clk = (((((*(core_power)).clk_config).wrapping_offset((core_clk_index) as isize))) as *mut dss_clk);
                    sized_strscpy((((&raw mut (*(clk)).clk_name)) as *mut u8), clk_name, (32 as u64));
                    (*(clk)).r#type = (0 as u32);
                    { let __old = core_clk_index; let __nv = (__old).wrapping_add(1); core_clk_index = __nv; __old };
                } else {
                    if (((((dp_parser_check_prefix(link_clk, clk_name)) as i32)) != 0) && (((link_clk_index) < (link_clk_count)))) {
                        clk__1 = (((((*(link_power)).clk_config).wrapping_offset((link_clk_index) as isize))) as *mut dss_clk);
                        sized_strscpy((((&raw mut (*(clk__1)).clk_name)) as *mut u8), clk_name, (32 as u64));
                        { let __old = link_clk_index; let __nv = (__old).wrapping_add(1); link_clk_index = __nv; __old };
                        clock_mmrm = (0 as i32);
                        of_property_read_u32_index((((*(dev)).of_node) as *const device_node), ((b"clock-mmrm\0".as_ptr()) as *const u8), ((i) as u32), (((((&raw mut (clock_mmrm))) as *mut i32)) as *mut u32));
                        if (clock_mmrm) != 0 {
                            (*(clk__1)).r#type = (((2 as i32)) as u32);
                            ((*(clk__1)).mmrm).clk_id = ((clock_mmrm) as u32);
                        } else {
                            if (!((strcmp(clk_name, ((b"link_clk_src\0".as_ptr()) as *const u8))) != 0)) {
                                (*(clk__1)).r#type = (((1 as i32)) as u32);
                            } else {
                                (*(clk__1)).r#type = (0 as u32);
                            }
                        }
                    } else {
                        if (((((dp_parser_check_prefix(strm0_clk, clk_name)) as i32)) != 0) && (((strm0_clk_index) < (strm0_clk_count)))) {
                            clk__2 = (((((*(strm0_power)).clk_config).wrapping_offset((strm0_clk_index) as isize))) as *mut dss_clk);
                            sized_strscpy((((&raw mut (*(clk__2)).clk_name)) as *mut u8), clk_name, (32 as u64));
                            { let __old = strm0_clk_index; let __nv = (__old).wrapping_add(1); strm0_clk_index = __nv; __old };
                            (*(clk__2)).r#type = (((1 as i32)) as u32);
                        } else {
                            if (((((dp_parser_check_prefix(strm1_clk, clk_name)) as i32)) != 0) && (((strm1_clk_index) < (strm1_clk_count)))) {
                                clk__3 = (((((*(strm1_power)).clk_config).wrapping_offset((strm1_clk_index) as isize))) as *mut dss_clk);
                                sized_strscpy((((&raw mut (*(clk__3)).clk_name)) as *mut u8), clk_name, (32 as u64));
                                { let __old = strm1_clk_index; let __nv = (__old).wrapping_add(1); strm1_clk_index = __nv; __old };
                                (*(clk__3)).r#type = (((1 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]clock parsing successful\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]clock parsing successful\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 689
unsafe extern "C" fn dp_parser_catalog(mut parser: *mut dp_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut version: u32 = 0 as u32;
    let mut st: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,phy-version\0".as_ptr()) as *const u8), (((&raw mut (version))) as *mut u32));
    if (!((rc) != 0)) {
        ((*(parser)).hw_cfg).phy_version = version;
    }
    rc = of_property_read_string((((*(dev)).of_node) as *const device_node), ((b"qcom,phy-mode\0".as_ptr()) as *const u8), (((&raw mut (st))) as *mut *const u8));
    if (!((rc) != 0)) {
        if (!((strcmp(st, ((b"dp\0".as_ptr()) as *const u8))) != 0)) {
            ((*(parser)).hw_cfg).phy_mode = (((1 as i32)) as u32);
        } else {
            if (!((strcmp(st, ((b"minidp\0".as_ptr()) as *const u8))) != 0)) {
                ((*(parser)).hw_cfg).phy_mode = (((2 as i32)) as u32);
            } else {
                if (!((strcmp(st, ((b"edp\0".as_ptr()) as *const u8))) != 0)) {
                    ((*(parser)).hw_cfg).phy_mode = (((3 as i32)) as u32);
                } else {
                    if (!((strcmp(st, ((b"edp-highswing\0".as_ptr()) as *const u8))) != 0)) {
                        ((*(parser)).hw_cfg).phy_mode = (((4 as i32)) as u32);
                    } else {
                        ((*(parser)).hw_cfg).phy_mode = (0 as u32);
                        { {
}
_printk(((b"\x014unknown phy-mode %s\n\0".as_ptr()) as *const u8), st) };
                    }
                }
            }
        }
    } else {
        ((*(parser)).hw_cfg).phy_mode = (0 as u32);
    }
    return (0 as i32);
}

// source line 724
unsafe extern "C" fn dp_parser_mst(mut parser: *mut dp_parser) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    let mut i: i32 = 0 as i32;
    (*(parser)).has_mst = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,mst-enable\0".as_ptr()) as *const u8));
    (*(parser)).has_mst_sideband = (*(parser)).has_mst;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst parsing successful. mst:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).has_mst) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst parsing successful. mst:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).has_mst) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            of_property_read_u32_index((((*(dev)).of_node) as *const device_node), ((b"qcom,mst-fixed-topology-ports\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (*(parser)).mst_fixed_port)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
            of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"qcom,mst-fixed-topology-display-types\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(parser)).mst_fixed_display_type)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
            if (!(!((*((((&raw mut (*(parser)).mst_fixed_display_type)) as *mut *const u8)).wrapping_offset((i) as isize))).is_null())) {
                (*((((&raw mut (*(parser)).mst_fixed_display_type)) as *mut *const u8)).wrapping_offset((i) as isize)) = ((b"unknown\0".as_ptr()) as *const u8);
            }
        }
    }
    return (0 as i32);
}

// source line 750
unsafe extern "C" fn dp_parser_dsc(mut parser: *mut dp_parser) {
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    (*(parser)).dsc_feature_enable = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,dsc-feature-enable\0".as_ptr()) as *const u8));
    (*(parser)).dsc_continuous_pps = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,dsc-continuous-pps\0".as_ptr()) as *const u8));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dsc parsing successful. dsc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).dsc_feature_enable) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dsc parsing successful. dsc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).dsc_feature_enable) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]cont_pps:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).dsc_continuous_pps) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]cont_pps:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).dsc_continuous_pps) as i32));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 766
unsafe extern "C" fn dp_parser_qos(mut parser: *mut dp_parser) {
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    let mut mask: u32 = 0 as u32;
    let mut latency: u32 = 0 as u32;
    let mut rc: i32 = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,qos-cpu-latency-us\0".as_ptr()) as *const u8), (((&raw mut (latency))) as *mut u32));
    if (rc) != 0 {
        return;
    }
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,qos-cpu-mask\0".as_ptr()) as *const u8), (((&raw mut (mask))) as *mut u32));
    if (rc) != 0 {
        return;
    }
    (*(parser)).qos_cpu_mask = mask;
    (*(parser)).qos_cpu_latency = ((latency) as u64);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]qos parsing successful. mask:%x latency:%u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mask, latency);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]qos parsing successful. mask:%x latency:%u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mask, latency);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 786
unsafe extern "C" fn dp_parser_fec(mut parser: *mut dp_parser) {
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    (*(parser)).fec_feature_enable = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,fec-feature-enable\0".as_ptr()) as *const u8));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]fec parsing successful. fec:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).fec_feature_enable) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]fec parsing successful. fec:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).fec_feature_enable) as i32));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 797
unsafe extern "C" fn dp_parser_widebus(mut parser: *mut dp_parser) {
    let mut dev: *mut device = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
    (*(parser)).has_widebus = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,widebus-enable\0".as_ptr()) as *const u8));
    (*(parser)).has_4ppc_enabled = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,4ppc-enable\0".as_ptr()) as *const u8));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]widebus parsing successful. widebus:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).has_widebus) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]widebus parsing successful. widebus:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).has_widebus) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]4ppc enablement : %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).has_4ppc_enabled) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]4ppc enablement : %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(parser)).has_4ppc_enabled) as i32));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 812
unsafe extern "C" fn parse_lt_param(mut dev: *mut device, mut ptr: *mut *mut u8, mut property: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut index: i32 = (0 as i32);
    let mut out_val: u32 = (0 as u32);
    let mut expected_elems: u32 = (((16 as i32)) as u32);
    let mut parsed_val: u8 = (0 as u8);
    ret = of_property_count_u32_elems((((*(dev)).of_node) as *const device_node), ((property) as *const u8));
    if ((((ret) as u32)) != (expected_elems)) {
        return ret;
    }
    (*(ptr)) = ((devm_kzalloc(dev, (((1u64)).wrapping_mul(((expected_elems) as u64))), (3264 as u32))) as *mut u8);
    if (!(!((*(ptr))).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                    index = ((((i).wrapping_mul((4 as i32)))).wrapping_add(j));
                    ret = of_property_read_u32_index((((*(dev)).of_node) as *const device_node), ((property) as *const u8), ((index) as u32), (((&raw mut (out_val))) as *mut u32));
                    if (ret) != 0 {
                        return ret;
                    }
                    parsed_val = ((((out_val) & ((((255 as i32)) as u32)))) as u8);
                    (*((*(ptr))).wrapping_offset((index) as isize)) = parsed_val;
                }
            }
        }
    }
    return ret;
}

// source line 844
unsafe extern "C" fn dp_parser_clear_link_training_params(mut dp_parser: *mut dp_parser) {
    devm_kfree((((&raw mut (*((*(dp_parser)).pdev)).dev)) as *mut device), (((*(dp_parser)).swing_hbr2_3) as *const core::ffi::c_void));
    devm_kfree((((&raw mut (*((*(dp_parser)).pdev)).dev)) as *mut device), (((*(dp_parser)).pre_emp_hbr2_3) as *const core::ffi::c_void));
    devm_kfree((((&raw mut (*((*(dp_parser)).pdev)).dev)) as *mut device), (((*(dp_parser)).swing_hbr_rbr) as *const core::ffi::c_void));
    devm_kfree((((&raw mut (*((*(dp_parser)).pdev)).dev)) as *mut device), (((*(dp_parser)).pre_emp_hbr_rbr) as *const core::ffi::c_void));
    (*(dp_parser)).swing_hbr2_3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(dp_parser)).pre_emp_hbr2_3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(dp_parser)).swing_hbr_rbr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(dp_parser)).pre_emp_hbr_rbr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(dp_parser)).valid_lt_params = ((0 as i32)) != 0;
}

// source line 859
unsafe extern "C" fn dp_parser_link_training_params(mut parser: *mut dp_parser) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_early_exit: {
            dev = (((&raw mut (*((*(parser)).pdev)).dev)) as *mut device);
            ret = (0 as i32);
            ret = parse_lt_param(dev, (((&raw mut (*(parser)).swing_hbr2_3)) as *mut *mut u8), ((b"qcom,hbr2-3-voltage-swing\0".as_ptr()) as *mut u8));
            if (ret) != 0 {
                break '__lbl_early_exit;
            }
            ret = parse_lt_param(dev, (((&raw mut (*(parser)).pre_emp_hbr2_3)) as *mut *mut u8), ((b"qcom,hbr2-3-pre-emphasis\0".as_ptr()) as *mut u8));
            if (ret) != 0 {
                break '__lbl_early_exit;
            }
            ret = parse_lt_param(dev, (((&raw mut (*(parser)).swing_hbr_rbr)) as *mut *mut u8), ((b"qcom,hbr-rbr-voltage-swing\0".as_ptr()) as *mut u8));
            if (ret) != 0 {
                break '__lbl_early_exit;
            }
            ret = parse_lt_param(dev, (((&raw mut (*(parser)).pre_emp_hbr_rbr)) as *mut *mut u8), ((b"qcom,hbr-rbr-pre-emphasis\0".as_ptr()) as *mut u8));
            if (ret) != 0 {
                break '__lbl_early_exit;
            }
            (*(parser)).valid_lt_params = ((1 as i32)) != 0;
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]link training parameters parsing success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]link training parameters parsing success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__lbl_end;
        } // label: early_exit
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[w][%-4d]link training parameters not found - using default values\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]link training parameters not found - using default values\n\0".as_ptr()) as *const u8), ((b"dp_parser_link_training_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        } else {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]link training parameters parsing failure ret: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]link training parameters parsing failure ret: %d\n\0".as_ptr()) as *const u8), ((b"dp_parser_link_training_params\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        }
        dp_parser_clear_link_training_params(parser);
    } // label: end
    return;
}

// source line 896
unsafe extern "C" fn dp_parser_parse(mut parser: *mut dp_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_err: {
        rc = (0 as i32);
        if (!(!(parser).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_parser_parse\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        rc = dp_parser_reg(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_aux(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_misc(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_clock(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_regulator(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_gpio(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_catalog(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_pinctrl(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_msm_hdcp_dev(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        rc = dp_parser_mst(parser);
        if (rc) != 0 {
            break '__lbl_err;
        }
        dp_parser_dsc(parser);
        dp_parser_fec(parser);
        dp_parser_widebus(parser);
        dp_parser_qos(parser);
        dp_parser_link_training_params(parser);
    } // label: err
    return rc;
    0 as i32
}

// source line 955
unsafe extern "C" fn dp_parser_get_io(mut dp_parser: *mut dp_parser, mut name: *mut u8) -> *mut dp_io_data {
    let mut i: i32 = 0 as i32;
    let mut io: *mut dp_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    '__lbl_err: {
        i = (0 as i32);
        if (!(!(dp_parser).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_parser_get_io\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_err;
        }
        io = (((&raw mut (*(dp_parser)).io)) as *mut dp_io);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(io)).len))) { break '__kf_loop_1; }
                data = (((((*(io)).data).wrapping_offset((i) as isize))) as *mut dp_io_data);
                if (!((strcmp((*(data)).name, ((name) as *const u8))) != 0)) {
                    return data;
                }
            }
        }
    } // label: err
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data)
}

// source line 978
unsafe extern "C" fn dp_parser_get_io_buf(mut dp_parser: *mut dp_parser, mut name: *mut u8) {
    let mut i: i32 = (0 as i32);
    let mut io: *mut dp_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io);
    if (!(!(dp_parser).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_parser_get_io_buf\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    io = (((&raw mut (*(dp_parser)).io)) as *mut dp_io);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(io)).len))) { break '__kf_loop_1; }
            let mut data: *mut dp_io_data = (((((*(io)).data).wrapping_offset((i) as isize))) as *mut dp_io_data);
            if (!((strcmp((*(data)).name, ((name) as *const u8))) != 0)) {
                if (!(!((*(data)).buf).is_null())) {
                    (*(data)).buf = ((devm_kzalloc((((&raw mut (*((*(dp_parser)).pdev)).dev)) as *mut device), ((((*(data)).io).len) as u64), (3264 as u32))) as *mut u8);
                }
            }
        }
    }
}

// source line 1001
unsafe extern "C" fn dp_parser_clear_io_buf(mut dp_parser: *mut dp_parser) {
    let mut i: i32 = (0 as i32);
    let mut io: *mut dp_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io);
    if (!(!(dp_parser).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_parser_clear_io_buf\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    io = (((&raw mut (*(dp_parser)).io)) as *mut dp_io);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(io)).len))) { break '__kf_loop_1; }
            let mut data: *mut dp_io_data = (((((*(io)).data).wrapping_offset((i) as isize))) as *mut dp_io_data);
            if !((*(data)).buf).is_null() {
                devm_kfree((((&raw mut (*((*(dp_parser)).pdev)).dev)) as *mut device), (((*(data)).buf) as *const core::ffi::c_void));
            }
            (*(data)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
}

// source line 1023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_parser_get(mut pdev: *mut platform_device) -> *mut dp_parser {
    let mut parser: *mut dp_parser = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (856u64), (3264 as u32))) as *mut dp_parser);
    if (!(!(parser).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_parser);
    }
    (*(parser)).parse = Some(dp_parser_parse);
    (*(parser)).get_io = Some(dp_parser_get_io);
    (*(parser)).get_io_buf = Some(dp_parser_get_io_buf);
    (*(parser)).clear_io_buf = Some(dp_parser_clear_io_buf);
    (*(parser)).pdev = pdev;
    return parser;
}

// source line 1040
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_parser_put(mut parser: *mut dp_parser) {
    let mut i: i32 = (0 as i32);
    let mut power: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    if (!(!(parser).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid parser module\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid parser module\n\0".as_ptr()) as *const u8), ((b"dp_parser_put\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    power = (((&raw mut (*(parser)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
            dp_parser_put_clk_data((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((((power).wrapping_offset((i) as isize))) as *mut dss_module_power));
            dp_parser_put_vreg_data((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((((power).wrapping_offset((i) as isize))) as *mut dss_module_power));
            dp_parser_put_gpio_data((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((((power).wrapping_offset((i) as isize))) as *mut dss_module_power));
        }
    }
    dp_parser_clear_link_training_params(parser);
    dp_parser_clear_io_buf(parser);
    devm_kfree((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((((*(parser)).io).data) as *const core::ffi::c_void));
    devm_kfree((((&raw mut (*((*(parser)).pdev)).dev)) as *mut device), ((parser) as *const core::ffi::c_void));
}

