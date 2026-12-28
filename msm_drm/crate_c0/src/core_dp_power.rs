// ===========================================================================
// LAYER 1: Module Core Logic — dp_power
// Source: qcom/opensource/display-drivers/msm/dp/dp_power.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn dp_power_regulator_init(mut power: *mut dp_power_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut parser: *mut dp_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_parser);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        j = (0 as i32);
        parser = (*(power)).parser;
        pdev = (*(power)).pdev;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((!((rc) != 0))) && (((i) < ((7 as i32)))))) { break '__kf_loop_1; }
                rc = msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), ((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).num_vreg) as i32), (1 as i32));
                if (rc) != 0 {
                    {
                        {
                            ipc_logging_context = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to init vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(((i) as u32)));
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to init vregs for %s\n\0".as_ptr()) as *const u8), ((b"dp_power_regulator_init\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(((i) as u32))) };
                    }
                    {
                        j = ((i).wrapping_sub((1 as i32)));
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                            if !(((j) >= ((0 as i32)))) { break '__kf_loop_2; }
                            msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), ((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((j) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((j) as isize))).num_vreg) as i32), (0 as i32));
                        }
                    }
                    break '__lbl_error;
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 73
unsafe extern "C" fn dp_power_regulator_deinit(mut power: *mut dp_power_private) {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut parser: *mut dp_parser = (*(power)).parser;
    pdev = (*(power)).pdev;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
            rc = msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), ((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).num_vreg) as i32), (0 as i32));
            if (rc) != 0 {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to deinit vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(((i) as u32)));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to deinit vregs for %s\n\0".as_ptr()) as *const u8), ((b"dp_power_regulator_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(((i) as u32))) };
            }
        }
    }
}

// source line 92
unsafe extern "C" fn dp_power_phy_gdsc(mut dp_power: *mut dp_power, mut on: bool) {
    let mut rc: i32 = (0 as i32);
    if IS_ERR_OR_NULL((((*(dp_power)).dp_phy_gdsc) as *const core::ffi::c_void)) {
        return;
    }
    if on {
        rc = regulator_enable((*(dp_power)).dp_phy_gdsc);
    } else {
        rc = regulator_disable((*(dp_power)).dp_phy_gdsc);
    }
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Fail to %s dp_phy_gdsc regulator ret =%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((on) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), rc);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Fail to %s dp_phy_gdsc regulator ret =%d\n\0".as_ptr()) as *const u8), ((b"dp_power_phy_gdsc\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((on) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), rc) };
    }
}

// source line 109
unsafe extern "C" fn dp_power_regulator_ctrl(mut power: *mut dp_power_private, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut parser: *mut dp_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_parser);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        j = (0 as i32);
        parser = (*(power)).parser;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
                if ((i) == ((6 as i32))) {
                    dp_power_phy_gdsc((((&raw mut (*(power)).dp_power)) as *mut dp_power), enable);
                    {
                        {
                            ipc_logging_context = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]skipping: '%s' vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(((i) as u32)));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]skipping: '%s' vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(((i) as u32)));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    continue '__kf_loop_1;
                }
                rc = msm_dss_enable_vreg(((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).num_vreg) as i32), ((enable) as i32));
                if (rc) != 0 {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to '%s' vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(((i) as u32)));
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to '%s' vregs for %s\n\0".as_ptr()) as *const u8), ((b"dp_power_regulator_ctrl\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(((i) as u32))) };
                    }
                    if enable {
                        {
                            j = ((i).wrapping_sub((1 as i32)));
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                                if !(((j) >= ((0 as i32)))) { break '__kf_loop_2; }
                                msm_dss_enable_vreg(((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((j) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((j) as isize))).num_vreg) as i32), (0 as i32));
                            }
                        }
                    }
                    break '__lbl_error;
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 151
unsafe extern "C" fn dp_power_pinctrl_set(mut power: *mut dp_power_private, mut active: bool) -> i32 {
    let mut rc: i32 = ((14 as i32)).wrapping_neg();
    let mut pin_state: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    let mut parser: *mut dp_parser = (*(power)).parser;
    if IS_ERR_OR_NULL(((((*(parser)).pinctrl).pin) as *const core::ffi::c_void)) {
        return (0 as i32);
    }
    pin_state = (if (((active) as i32)) != 0 { ((*(parser)).pinctrl).state_active } else { ((*(parser)).pinctrl).state_suspend });
    if (!(IS_ERR_OR_NULL(((pin_state) as *const core::ffi::c_void)))) {
        rc = pinctrl_select_state(((*(parser)).pinctrl).pin, pin_state);
        if (rc) != 0 {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]can not set %s pins\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((active) as i32)) != 0 { ((b"dp_active\0".as_ptr()) as *mut u8) } else { ((b"dp_sleep\0".as_ptr()) as *mut u8) }));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]can not set %s pins\n\0".as_ptr()) as *const u8), ((b"dp_power_pinctrl_set\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((active) as i32)) != 0 { ((b"dp_active\0".as_ptr()) as *mut u8) } else { ((b"dp_sleep\0".as_ptr()) as *mut u8) })) };
        }
    } else {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid '%s' pinstate\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((active) as i32)) != 0 { ((b"dp_active\0".as_ptr()) as *mut u8) } else { ((b"dp_sleep\0".as_ptr()) as *mut u8) }));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid '%s' pinstate\n\0".as_ptr()) as *const u8), ((b"dp_power_pinctrl_set\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((active) as i32)) != 0 { ((b"dp_active\0".as_ptr()) as *mut u8) } else { ((b"dp_sleep\0".as_ptr()) as *mut u8) })) };
        }
    }
    return rc;
}

// source line 180
unsafe extern "C" fn dp_power_clk_put(mut power: *mut dp_power_private) {
    let mut module: u32 = 0 as u32;
    {
        module = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module; let __nv = (__old).wrapping_add(1); module = __nv; __old }; }
            if !(((module) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut pm: *mut dss_module_power = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
            if (!(((*(pm)).num_clk) != 0)) {
                continue '__kf_loop_1;
            }
            msm_dss_mmrm_deregister((((&raw mut (*((*(power)).pdev)).dev)) as *mut device), pm);
            msm_dss_put_clk((*(pm)).clk_config, (((*(pm)).num_clk) as i32));
        }
    }
}

// source line 196
unsafe extern "C" fn dp_power_clk_init(mut power: *mut dp_power_private, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut module: u32 = 0 as u32;
    let mut pm: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        '__lbl_err_pixel_clk_rcg: {
            '__lbl_err_pixel_parent: {
                '__lbl_err_xo_clk: {
                    '__lbl_err_pixel1_clk_rcg: {
                        '__lbl_err_link_clk_rcg: {
                            rc = (0 as i32);
                            dev = (((&raw mut (*((*(power)).pdev)).dev)) as *mut device);
                            if enable {
                                {
                                    module = (0 as u32);
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module; let __nv = (__old).wrapping_add(1); module = __nv; __old }; }
                                        if !(((module) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
                                        pm = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
                                        if (!(((*(pm)).num_clk) != 0)) {
                                            continue '__kf_loop_1;
                                        }
                                        rc = msm_dss_get_clk(dev, (*(pm)).clk_config, (((*(pm)).num_clk) as i32));
                                        if (rc) != 0 {
                                            {
                                                {
                                                    ipc_logging_context = get_ipc_log_context();
                                                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to get %s clk. err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(module), rc);
                                                }
                                                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to get %s clk. err=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(module), rc) };
                                            }
                                            break '__lbl_exit;
                                        }
                                    }
                                }
                                (*(power)).pixel_clk_rcg = clk_get(dev, ((b"pixel_clk_rcg\0".as_ptr()) as *const u8));
                                if __kforge_is_err((((*(power)).pixel_clk_rcg) as *const core::ffi::c_void)) {
                                    {
                                        {
                                            ipc_logging_context__1 = get_ipc_log_context();
                                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]Unable to get DP pixel clk RCG: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel_clk_rcg) as *const core::ffi::c_void)));
                                        }
                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to get DP pixel clk RCG: %ld\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel_clk_rcg) as *const core::ffi::c_void))) };
                                    }
                                    rc = ((__kforge_ptr_err((((*(power)).pixel_clk_rcg) as *const core::ffi::c_void))) as i32);
                                    (*(power)).pixel_clk_rcg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                    break '__lbl_err_pixel_clk_rcg;
                                }
                                (*(power)).pixel_parent = clk_get(dev, ((b"pixel_parent\0".as_ptr()) as *const u8));
                                if __kforge_is_err((((*(power)).pixel_parent) as *const core::ffi::c_void)) {
                                    {
                                        {
                                            ipc_logging_context__2 = get_ipc_log_context();
                                            ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Unable to get DP pixel RCG parent: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel_parent) as *const core::ffi::c_void)));
                                        }
                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to get DP pixel RCG parent: %ld\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel_parent) as *const core::ffi::c_void))) };
                                    }
                                    rc = ((__kforge_ptr_err((((*(power)).pixel_parent) as *const core::ffi::c_void))) as i32);
                                    (*(power)).pixel_parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                    break '__lbl_err_pixel_parent;
                                }
                                (*(power)).xo_clk = clk_get(dev, ((b"rpmh_cxo_clk\0".as_ptr()) as *const u8));
                                if __kforge_is_err((((*(power)).xo_clk) as *const core::ffi::c_void)) {
                                    {
                                        {
                                            ipc_logging_context__3 = get_ipc_log_context();
                                            ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]Unable to get XO clk: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).xo_clk) as *const core::ffi::c_void)));
                                        }
                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to get XO clk: %ld\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).xo_clk) as *const core::ffi::c_void))) };
                                    }
                                    rc = ((__kforge_ptr_err((((*(power)).xo_clk) as *const core::ffi::c_void))) as i32);
                                    (*(power)).xo_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                    break '__lbl_err_xo_clk;
                                }
                                if (*((*(power)).parser)).has_mst {
                                    (*(power)).pixel1_clk_rcg = clk_get(dev, ((b"pixel1_clk_rcg\0".as_ptr()) as *const u8));
                                    if __kforge_is_err((((*(power)).pixel1_clk_rcg) as *const core::ffi::c_void)) {
                                        {
                                            {
                                                ipc_logging_context__4 = get_ipc_log_context();
                                                ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]Unable to get DP pixel1 clk RCG: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel1_clk_rcg) as *const core::ffi::c_void)));
                                            }
                                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to get DP pixel1 clk RCG: %ld\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel1_clk_rcg) as *const core::ffi::c_void))) };
                                        }
                                        rc = ((__kforge_ptr_err((((*(power)).pixel1_clk_rcg) as *const core::ffi::c_void))) as i32);
                                        (*(power)).pixel1_clk_rcg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                        break '__lbl_err_pixel1_clk_rcg;
                                    }
                                }
                                (*(power)).link_clk_rcg = clk_get(dev, ((b"link_clk_src\0".as_ptr()) as *const u8));
                                if __kforge_is_err((((*(power)).link_clk_rcg) as *const core::ffi::c_void)) {
                                    {
                                        {
                                            ipc_logging_context__5 = get_ipc_log_context();
                                            ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]Unable to get DP link clk RCG: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).link_clk_rcg) as *const core::ffi::c_void)));
                                        }
                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to get DP link clk RCG: %ld\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).link_clk_rcg) as *const core::ffi::c_void))) };
                                    }
                                    rc = ((__kforge_ptr_err((((*(power)).link_clk_rcg) as *const core::ffi::c_void))) as i32);
                                    (*(power)).link_clk_rcg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                    break '__lbl_err_link_clk_rcg;
                                }
                                (*((*(power)).pll)).clk_factor = (((1000 as i32)) as u32);
                                (*(power)).link_parent = clk_get(dev, ((b"link_parent\0".as_ptr()) as *const u8));
                                if __kforge_is_err((((*(power)).link_parent) as *const core::ffi::c_void)) {
                                    {
                                        {
                                            ipc_logging_context__6 = get_ipc_log_context();
                                            ipc_log_string(ipc_logging_context__6, ((b"[w][%-4d]Unable to get DP link parent: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).link_parent) as *const core::ffi::c_void)));
                                        }
                                        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Unable to get DP link parent: %ld\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).link_parent) as *const core::ffi::c_void))) };
                                    }
                                    (*(power)).link_parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                    (*((*(power)).pll)).clk_factor = (((1 as i32)) as u32);
                                }
                            } else {
                                if !((*(power)).pixel1_clk_rcg).is_null() {
                                    clk_put((*(power)).pixel1_clk_rcg);
                                }
                                if !((*(power)).pixel_parent).is_null() {
                                    clk_put((*(power)).pixel_parent);
                                }
                                if !((*(power)).pixel_clk_rcg).is_null() {
                                    clk_put((*(power)).pixel_clk_rcg);
                                }
                                if !((*(power)).link_parent).is_null() {
                                    clk_put((*(power)).link_parent);
                                }
                                if !((*(power)).link_clk_rcg).is_null() {
                                    clk_put((*(power)).link_clk_rcg);
                                }
                                dp_power_clk_put(power);
                            }
                            return rc;
                        } // label: err_link_clk_rcg
                        if !((*(power)).pixel1_clk_rcg).is_null() {
                            clk_put((*(power)).pixel1_clk_rcg);
                        }
                    } // label: err_pixel1_clk_rcg
                    clk_put((*(power)).xo_clk);
                } // label: err_xo_clk
                clk_put((*(power)).pixel_parent);
            } // label: err_pixel_parent
            clk_put((*(power)).pixel_clk_rcg);
        } // label: err_pixel_clk_rcg
        dp_power_clk_put(power);
    } // label: exit
    return rc;
    0 as i32
}

// source line 310
unsafe extern "C" fn dp_power_park_module(mut power: *mut dp_power_private, mut module: u32) -> i32 {
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut rc: i32 = 0 as i32;
    let mut parked: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        rc = (0 as i32);
        mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
        if ((module) == ((((3 as i32)) as u32))) {
            clk = (*(power)).pixel_clk_rcg;
            parked = (((&raw mut (*(power)).strm0_clks_parked)) as *mut bool);
        } else {
            if ((module) == ((((4 as i32)) as u32))) {
                clk = (*(power)).pixel1_clk_rcg;
                parked = (((&raw mut (*(power)).strm1_clks_parked)) as *mut bool);
            } else {
                if ((module) == ((((5 as i32)) as u32))) {
                    clk = (*(power)).link_clk_rcg;
                    parked = (((&raw mut (*(power)).link_clks_parked)) as *mut bool);
                } else {
                    break '__lbl_exit;
                }
            }
        }
        if (!(!(clk).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[w][%-4d]clk type %d not supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid, module);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]clk type %d not supported\n\0".as_ptr()) as *const u8), ((b"dp_power_park_module\0".as_ptr()) as *const u8), (*(get_current())).pid, module) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(!((*(power)).xo_clk).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (*(parked)) {
            break '__lbl_exit;
        }
        rc = clk_set_parent(clk, (*(power)).xo_clk);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]unable to set xo parent on clk %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, module);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unable to set xo parent on clk %d\n\0".as_ptr()) as *const u8), ((b"dp_power_park_module\0".as_ptr()) as *const u8), (*(get_current())).pid, module) };
            }
            break '__lbl_exit;
        }
        (*((*(mp)).clk_config)).rate = (((19200000 as i32)) as u64);
        rc = msm_dss_clk_set_rate((*(mp)).clk_config, (((*(mp)).num_clk) as i32));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to set clk rate.\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to set clk rate.\n\0".as_ptr()) as *const u8), ((b"dp_power_park_module\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        (*(parked)) = ((1 as i32)) != 0;
    } // label: exit
    return rc;
    0 as i32
}

// source line 366
unsafe extern "C" fn dp_power_clk_set_rate(mut power: *mut dp_power_private, mut module: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(power).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
        if enable {
            rc = msm_dss_clk_set_rate((*(mp)).clk_config, (((*(mp)).num_clk) as i32));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to set clks rate.\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to set clks rate.\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_exit;
            }
            rc = msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), (1 as i32));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to enable clks\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable clks\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_exit;
            }
        } else {
            rc = msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), (0 as i32));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to disable clks\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to disable clks\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_exit;
            }
            dp_power_park_module(power, module);
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 405
unsafe extern "C" fn dp_power_clk_status(mut dp_power: *mut dp_power, mut pm_type: u32) -> bool {
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    if (!(!(dp_power).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_status\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((0 as i32)) != 0;
    }
    power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
    if ((pm_type) == ((((5 as i32)) as u32))) {
        return (*(power)).link_clks_on;
    } else {
        if ((pm_type) == ((0 as u32))) {
            return (*(power)).core_clks_on;
        } else {
            if ((pm_type) == ((((3 as i32)) as u32))) {
                return (*(power)).strm0_clks_on;
            } else {
                if ((pm_type) == ((((4 as i32)) as u32))) {
                    return (*(power)).strm1_clks_on;
                } else {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    false
}

// source line 428
unsafe extern "C" fn dp_power_clk_enable(mut dp_power: *mut dp_power, mut pm_type: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dp_power).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
        mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((pm_type) as isize))) as *mut dss_module_power);
        if ((pm_type) >= ((((7 as i32)) as u32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]unsupported power module: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(pm_type));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unsupported power module: %s\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(pm_type)) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        if enable {
            if dp_power_clk_status(dp_power, pm_type) {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]%s clks already enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(pm_type));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s clks already enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name(pm_type));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                return (0 as i32);
            }
            if ((((pm_type) == ((((1 as i32)) as u32)))) && ((!((*(power)).core_clks_on)))) {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]Need to enable core clks before link clks\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Need to enable core clks before link clks\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                rc = dp_power_clk_set_rate(power, pm_type, enable);
                if (rc) != 0 {
                    {
                        {
                            ipc_logging_context__4 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]failed to enable clks: %s. err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name((0 as u32)), rc);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable clks: %s. err=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_parser_pm_name((0 as u32)), rc) };
                    }
                    break '__lbl_error;
                } else {
                    (*(power)).core_clks_on = ((1 as i32)) != 0;
                }
            }
            if ((((pm_type) == ((((5 as i32)) as u32)))) && (!((*(power)).link_parent).is_null())) {
                rc = clk_set_parent((*(power)).link_clk_rcg, (*(power)).link_parent);
                if (rc) != 0 {
                    {
                        {
                            ipc_logging_context__5 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]failed to set link parent\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to set link parent\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    }
                    break '__lbl_error;
                }
            }
        }
        rc = dp_power_clk_set_rate(power, pm_type, enable);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__6 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__6, ((b"[e][%-4d]failed to '%s' clks for: %s. err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(pm_type), rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to '%s' clks for: %s. err=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(pm_type), rc) };
            }
            break '__lbl_error;
        }
        if ((pm_type) == ((0 as u32))) {
            (*(power)).core_clks_on = enable;
        } else {
            if ((pm_type) == ((((3 as i32)) as u32))) {
                (*(power)).strm0_clks_on = enable;
            } else {
                if ((pm_type) == ((((4 as i32)) as u32))) {
                    (*(power)).strm1_clks_on = enable;
                } else {
                    if ((pm_type) == ((((5 as i32)) as u32))) {
                        (*(power)).link_clks_on = enable;
                    }
                }
            }
        }
        if ((pm_type) == ((((3 as i32)) as u32))) {
            (*(power)).strm0_clks_parked = ((0 as i32)) != 0;
        }
        if ((pm_type) == ((((4 as i32)) as u32))) {
            (*(power)).strm1_clks_parked = ((0 as i32)) != 0;
        }
        if ((pm_type) == ((((5 as i32)) as u32))) {
            (*(power)).link_clks_parked = ((0 as i32)) != 0;
        }
        {
            {
                ipc_logging_context__7 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__7, ((b"[i][%-4d]core:%s link:%s strm0:%s strm1:%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(power)).core_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).link_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).strm0_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).strm1_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]core:%s link:%s strm0:%s strm1:%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(power)).core_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).link_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).strm0_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).strm1_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) })) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]core:%s link:%s strm0:%s strm1:%s\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(power)).core_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).link_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).strm0_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).strm1_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) })) };
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 518
unsafe extern "C" fn dp_power_request_gpios(mut power: *mut dp_power_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut gpio: u32 = 0 as u32;
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut gpio__2: u32 = 0 as u32;
    static mut gpio_names: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"aux_enable\0".as_ptr()) as *const u8);
__init[1] = ((b"aux_sel\0".as_ptr()) as *const u8);
__init[2] = ((b"usbplug_cc\0".as_ptr()) as *const u8);
__init[3] = ((b"edp_vcc_enable\0".as_ptr()) as *const u8);
__init[4] = ((b"edp_backlight_pwr\0".as_ptr()) as *const u8);
__init[5] = ((b"edp_pwm_en\0".as_ptr()) as *const u8);
__init[6] = ((b"edp_backlight_en\0".as_ptr()) as *const u8);
__init } };
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(power).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_request_gpios\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dev = (((&raw mut (*((*(power)).pdev)).dev)) as *mut device);
        mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
                gpio = ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio;
                if gpio_is_valid(((gpio) as i32)) {
                    rc = gpio_request(gpio, (*((((&raw mut (gpio_names))) as *const *const u8)).wrapping_offset((i) as isize)));
                    if (rc) != 0 {
                        {
                            {
                                ipc_logging_context__1 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]request %s gpio failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((((&raw mut (gpio_names))) as *const *const u8)).wrapping_offset((i) as isize)), rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]request %s gpio failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_request_gpios\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((((&raw mut (gpio_names))) as *const *const u8)).wrapping_offset((i) as isize)), rc) };
                        }
                        break '__lbl_error;
                    }
                }
            }
        }
        return (0 as i32);
    } // label: error
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_2; }
            gpio__2 = ((*((*(mp)).gpio_config).wrapping_offset((i) as isize))).gpio;
            if gpio_is_valid(((gpio__2) as i32)) {
                gpio_free(gpio__2);
            }
        }
    }
    return rc;
    0 as i32
}

// source line 560
unsafe extern "C" fn dp_power_find_gpio(mut gpio1: *const u8, mut gpio2: *const u8) -> bool {
    return (!((!(!(strnstr(gpio1, gpio2, strlen(gpio1))).is_null()))));
}

// source line 565
unsafe extern "C" fn dp_power_set_gpio(mut power: *mut dp_power_private, mut flip: bool) {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
    let mut config: *mut dss_gpio = (*(mp)).gpio_config;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((2 as i32)))) { break '__kf_loop_1; }
            if dp_power_find_gpio((((((&raw mut (*(config)).gpio_name)) as *mut u8)) as *const u8), ((b"aux-sel\0".as_ptr()) as *const u8)) {
                (*(config)).value = ((flip) as u32);
            }
            if gpio_is_valid((((*(config)).gpio) as i32)) {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]gpio %s, value %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(config)).gpio_name)) as *mut u8), (*(config)).value);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]gpio %s, value %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(config)).gpio_name)) as *mut u8), (*(config)).value);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                if (((((dp_power_find_gpio((((((&raw mut (*(config)).gpio_name)) as *mut u8)) as *const u8), ((b"aux-en\0".as_ptr()) as *const u8))) as i32)) != 0) || ((((dp_power_find_gpio((((((&raw mut (*(config)).gpio_name)) as *mut u8)) as *const u8), ((b"aux-sel\0".as_ptr()) as *const u8))) as i32)) != 0)) {
                    gpio_direction_output((*(config)).gpio, (((*(config)).value) as i32));
                } else {
                    gpio_set_value((*(config)).gpio, (((*(config)).value) as i32));
                }
            }
            { let __old = config; let __nv = (__old).wrapping_offset(1); config = __nv; __old };
        }
    }
}

// source line 591
unsafe extern "C" fn dp_power_config_gpios(mut power: *mut dp_power_private, mut flip: bool, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut config: *mut dss_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_gpio);
    mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
    config = (*(mp)).gpio_config;
    if enable {
        rc = dp_power_request_gpios(power);
        if (rc) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]gpio request failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]gpio request failed\n\0".as_ptr()) as *const u8), ((b"dp_power_config_gpios\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return rc;
        }
        dp_power_set_gpio(power, flip);
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(mp)).num_gpio))) { break '__kf_loop_1; }
                if gpio_is_valid(((((*(config).wrapping_offset((i) as isize))).gpio) as i32)) {
                    gpio_set_value(((*(config).wrapping_offset((i) as isize))).gpio, (0 as i32));
                    gpio_free(((*(config).wrapping_offset((i) as isize))).gpio);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 621
unsafe extern "C" fn dp_power_mmrm_init(mut dp_power: *mut dp_power, mut phandle: *mut sde_power_handle, mut dp: *mut core::ffi::c_void, mut dp_display_mmrm_callback: Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut module: u32 = 0 as u32;
    let mut power: *mut dp_power_private = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
    let mut dev: *mut device = (((&raw mut (*((*(power)).pdev)).dev)) as *mut device);
    {
        module = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module; let __nv = (__old).wrapping_add(1); module = __nv; __old }; }
            if !(((module) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut pm: *mut dss_module_power = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
            if (!(((*(pm)).num_clk) != 0)) {
                continue '__kf_loop_1;
            }
            rc = msm_dss_mmrm_register(dev, pm, dp_display_mmrm_callback, dp, (((&raw mut (*(phandle)).mmrm_enable)) as *mut bool));
            if (rc) != 0 {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mmrm register failed rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mmrm register failed rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_mmrm_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
        }
    }
    return rc;
}

// source line 643
unsafe extern "C" fn dp_power_client_init(mut dp_power: *mut dp_power, mut phandle: *mut sde_power_handle, mut drm_dev: *mut drm_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error_power: {
        '__lbl_error_clk: {
            rc = (0 as i32);
            if (!(!(drm_dev).is_null())) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid drm_dev\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid drm_dev\n\0".as_ptr()) as *const u8), ((b"dp_power_client_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                return ((22 as i32)).wrapping_neg();
            }
            power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
            rc = dp_power_regulator_init(power);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to init regulators\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to init regulators\n\0".as_ptr()) as *const u8), ((b"dp_power_client_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_error_power;
            }
            rc = dp_power_clk_init(power, ((1 as i32)) != 0);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to init clocks\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to init clocks\n\0".as_ptr()) as *const u8), ((b"dp_power_client_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_error_clk;
            }
            (*(dp_power)).phandle = phandle;
            (*(dp_power)).drm_dev = drm_dev;
            return (0 as i32);
        } // label: error_clk
        dp_power_regulator_deinit(power);
    } // label: error_power
    return rc;
    0 as i32
}

// source line 678
unsafe extern "C" fn dp_power_client_deinit(mut dp_power: *mut dp_power) {
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    if (!(!(dp_power).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_client_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
    dp_power_clk_init(power, ((0 as i32)) != 0);
    dp_power_regulator_deinit(power);
}

// source line 693
unsafe extern "C" fn dp_power_park_clocks(mut dp_power: *mut dp_power) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dp_power).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_park_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
        rc = dp_power_park_module(power, (((3 as i32)) as u32));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to park stream 0. err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to park stream 0. err=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_park_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_error;
        }
        if (*((*(power)).parser)).has_mst {
            rc = dp_power_park_module(power, (((4 as i32)) as u32));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to park stream 1. err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to park stream 1. err=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_park_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                }
                break '__lbl_error;
            }
        }
        rc = dp_power_park_module(power, (((5 as i32)) as u32));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to park link clock. err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to park link clock. err=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_park_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 729
unsafe extern "C" fn dp_power_set_pixel_clk_parent(mut dp_power: *mut dp_power, mut strm_id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        if (((!(!(dp_power).is_null()))) || (((strm_id) >= ((((2 as i32)) as u32))))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data. stream %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data. stream %d\n\0".as_ptr()) as *const u8), ((b"dp_power_set_pixel_clk_parent\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
        if ((strm_id) == ((0 as u32))) {
            if ((!((*(power)).pixel_clk_rcg).is_null()) && (!((*(power)).pixel_parent).is_null())) {
                rc = clk_set_parent((*(power)).pixel_clk_rcg, (*(power)).pixel_parent);
            } else {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[w][%-4d]skipped for strm_id=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]skipped for strm_id=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_set_pixel_clk_parent\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id) };
            }
        } else {
            if ((strm_id) == ((((1 as i32)) as u32))) {
                if ((!((*(power)).pixel1_clk_rcg).is_null()) && (!((*(power)).pixel_parent).is_null())) {
                    rc = clk_set_parent((*(power)).pixel1_clk_rcg, (*(power)).pixel_parent);
                } else {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[w][%-4d]skipped for strm_id=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id);
                    }
                    { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]skipped for strm_id=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_set_pixel_clk_parent\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id) };
                }
            }
        }
        if (rc) != 0 {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed. strm_id=%d, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed. strm_id=%d, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_power_set_pixel_clk_parent\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id, rc) };
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 762
unsafe extern "C" fn dp_power_clk_get_rate(mut dp_power: *mut dp_power, mut clk_name: *mut u8) -> u64 {
    let mut i: u64 = 0 as u64;
    let mut j: u32 = 0 as u32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut clk_found: bool = ((0 as i32)) != 0;
    let mut rate: u64 = (0 as u64);
    if (!(!(clk_name).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid pointer for clk_name\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid pointer for clk_name\n\0".as_ptr()) as *const u8), ((b"dp_power_clk_get_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as u64);
    }
    power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
    mp = (((&raw mut (*((*(dp_power)).phandle)).mp)) as *mut dss_module_power);
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(mp)).num_clk) as u64)))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((clk_name) as *const u8))) != 0)) {
                rate = clk_get_rate(((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk);
                clk_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    {
        j = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) < ((((7 as i32)) as u32)))) && ((!(clk_found))))) { break '__kf_loop_2; }
            mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((j) as isize))) as *mut dss_module_power);
            {
                i = (0 as u64);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(mp)).num_clk) as u64)))) { break '__kf_loop_3; }
                    if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((clk_name) as *const u8))) != 0)) {
                        rate = clk_get_rate(((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk);
                        clk_found = ((1 as i32)) != 0;
                        break '__kf_loop_3;
                    }
                }
            }
        }
    }
    return rate;
}

// source line 800
unsafe extern "C" fn dp_power_init(mut dp_power: *mut dp_power, mut flip: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        '__lbl_err_pinctrl: {
            '__lbl_err_gpio: {
                '__lbl_err_sde_power: {
                    '__lbl_err_clk: {
                        rc = (0 as i32);
                        if (!(!(dp_power).is_null())) {
                            {
                                {
                                    ipc_logging_context = get_ipc_log_context();
                                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                }
                                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                        power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
                        rc = dp_power_regulator_ctrl(power, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            {
                                {
                                    ipc_logging_context__1 = get_ipc_log_context();
                                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to enable regulators\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                }
                                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable regulators\n\0".as_ptr()) as *const u8), ((b"dp_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            }
                            break '__lbl_exit;
                        }
                        rc = dp_power_pinctrl_set(power, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            {
                                {
                                    ipc_logging_context__2 = get_ipc_log_context();
                                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to set pinctrl state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                }
                                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to set pinctrl state\n\0".as_ptr()) as *const u8), ((b"dp_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            }
                            break '__lbl_err_pinctrl;
                        }
                        rc = dp_power_config_gpios(power, flip, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            {
                                {
                                    ipc_logging_context__3 = get_ipc_log_context();
                                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to enable gpios\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                }
                                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable gpios\n\0".as_ptr()) as *const u8), ((b"dp_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            }
                            break '__lbl_err_gpio;
                        }
                        rc = pm_runtime_resume_and_get((*((*(dp_power)).drm_dev)).dev);
                        if ((rc) < ((0 as i32))) {
                            {
                                {
                                    ipc_logging_context__4 = get_ipc_log_context();
                                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]failed to enable power resource %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                }
                                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"dp_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                            }
                            break '__lbl_err_sde_power;
                        }
                        rc = dp_power_clk_enable(dp_power, (0 as u32), ((1 as i32)) != 0);
                        if (rc) != 0 {
                            {
                                {
                                    ipc_logging_context__5 = get_ipc_log_context();
                                    ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]failed to enable DP core clocks\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                }
                                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable DP core clocks\n\0".as_ptr()) as *const u8), ((b"dp_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            }
                            break '__lbl_err_clk;
                        }
                        return (0 as i32);
                    } // label: err_clk
                    pm_runtime_put_sync((*((*(dp_power)).drm_dev)).dev);
                } // label: err_sde_power
                dp_power_config_gpios(power, flip, ((0 as i32)) != 0);
            } // label: err_gpio
            dp_power_pinctrl_set(power, ((0 as i32)) != 0);
        } // label: err_pinctrl
        dp_power_regulator_ctrl(power, ((0 as i32)) != 0);
    } // label: exit
    return rc;
    0 as i32
}

// source line 857
unsafe extern "C" fn dp_power_deinit(mut dp_power: *mut dp_power) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(dp_power).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
        if (*(power)).link_clks_on {
            dp_power_clk_enable(dp_power, (((5 as i32)) as u32), ((0 as i32)) != 0);
        }
        dp_power_clk_enable(dp_power, (0 as u32), ((0 as i32)) != 0);
        pm_runtime_put_sync((*((*(dp_power)).drm_dev)).dev);
        dp_power_config_gpios(power, ((0 as i32)) != 0, ((0 as i32)) != 0);
        dp_power_pinctrl_set(power, ((0 as i32)) != 0);
        dp_power_regulator_ctrl(power, ((0 as i32)) != 0);
    } // label: exit
    return rc;
    0 as i32
}

// source line 883
unsafe extern "C" fn dp_power_edp_panel_set_gpio(mut dp_power: *mut dp_power, mut pin_state: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut config: *mut dss_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_gpio);
    if (!(!(dp_power).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid power data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"dp_power_edp_panel_set_gpio\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
    mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
    config = (*(mp)).gpio_config;
    if ((config) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_gpio))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((pin_state) >= ((((3 as i32)) as u32)))) && (((pin_state) < ((((7 as i32)) as u32))))) {
        gpio_direction_output(((*(config).wrapping_offset((pin_state) as isize))).gpio, ((enable) as i32));
    } else {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid GPIO call with pin state: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pin_state);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid GPIO call with pin state: %d\n\0".as_ptr()) as *const u8), ((b"dp_power_edp_panel_set_gpio\0".as_ptr()) as *const u8), (*(get_current())).pid, pin_state) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_power_get(mut parser: *mut dp_parser, mut pll: *mut dp_pll) -> *mut dp_power {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    let mut dp_power: *mut dp_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(parser).is_null()))) || ((!(!(pll).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_power_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        power = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_power_private);
        if (!(!(power).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(power)).parser = parser;
        (*(power)).pll = pll;
        (*(power)).pdev = (*(parser)).pdev;
        dp_power = (((&raw mut (*(power)).dp_power)) as *mut dp_power);
        dev = (((&raw mut (*((*(power)).pdev)).dev)) as *mut device);
        (*(dp_power)).init = Some(dp_power_init);
        (*(dp_power)).deinit = Some(dp_power_deinit);
        (*(dp_power)).clk_enable = Some(dp_power_clk_enable);
        (*(dp_power)).clk_status = Some(dp_power_clk_status);
        (*(dp_power)).set_pixel_clk_parent = Some(dp_power_set_pixel_clk_parent);
        (*(dp_power)).park_clocks = Some(dp_power_park_clocks);
        (*(dp_power)).clk_get_rate = Some(dp_power_clk_get_rate);
        (*(dp_power)).power_client_init = Some(dp_power_client_init);
        (*(dp_power)).power_client_deinit = Some(dp_power_client_deinit);
        (*(dp_power)).power_mmrm_init = Some(dp_power_mmrm_init);
        (*(dp_power)).edp_panel_set_gpio = Some(dp_power_edp_panel_set_gpio);
        (*(dp_power)).dp_phy_gdsc = devm_regulator_get(dev, ((b"dp_phy_gdsc\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(dp_power)).dp_phy_gdsc) as *const core::ffi::c_void)) {
            (*(dp_power)).dp_phy_gdsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]Optional GDSC regulator is missing\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Optional GDSC regulator is missing\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
        return dp_power;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_power);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power)
}

// source line 963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_power_put(mut dp_power: *mut dp_power) {
    let mut power: *mut dp_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power_private);
    if (!(!(dp_power).is_null())) {
        return;
    }
    power = { {
}
(((((((dp_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_power_private) };
    kfree(((power) as *const core::ffi::c_void));
}

