// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_power
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_power.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn hdmi_power_regulator_init(mut power: *mut hdmi_power_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut parser: *mut hdmi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_parser);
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
                if !((((!((rc) != 0))) && (((i) < ((6 as i32)))))) { break '__kf_loop_1; }
                rc = msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), ((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).num_vreg) as i32), (1 as i32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to init vregs for %s\n\0".as_ptr()) as *const u8), ((b"hdmi_power_regulator_init\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_parser_pm_name(((i) as u32))) };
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

// source line 62
unsafe extern "C" fn hdmi_power_regulator_deinit(mut power: *mut hdmi_power_private) {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut parser: *mut hdmi_parser = (*(power)).parser;
    pdev = (*(power)).pdev;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            rc = msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), ((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).num_vreg) as i32), (0 as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to deinit vregs for %s\n\0".as_ptr()) as *const u8), ((b"hdmi_power_regulator_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_parser_pm_name(((i) as u32))) };
            }
        }
    }
}

// source line 81
unsafe extern "C" fn hdmi_power_phy_gdsc(mut hdmi_power: *mut hdmi_power, mut on: bool) {
    let mut rc: i32 = (0 as i32);
    if IS_ERR_OR_NULL((((*(hdmi_power)).hdmi_phy_gdsc) as *const core::ffi::c_void)) {
        return;
    }
    if on {
        rc = regulator_enable((*(hdmi_power)).hdmi_phy_gdsc);
    } else {
        rc = regulator_disable((*(hdmi_power)).hdmi_phy_gdsc);
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Fail to %s hdmi_phy_gdsc regulator ret =%d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_phy_gdsc\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((on) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), rc) };
    }
}

// source line 98
unsafe extern "C" fn hdmi_power_regulator_ctrl(mut power: *mut hdmi_power_private, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut parser: *mut hdmi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_parser);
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
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                if ((i) == ((3 as i32))) {
                    hdmi_power_phy_gdsc((((&raw mut (*(power)).hdmi_power)) as *mut hdmi_power), enable);
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]skipping: '%s' vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), hdmi_parser_pm_name(((i) as u32)));
                        } else {
                            (0 as i32);
                        }
                    }
                    continue '__kf_loop_1;
                }
                rc = msm_dss_enable_vreg(((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).vreg_config, ((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((i) as isize))).num_vreg) as i32), ((enable) as i32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to '%s' vregs for %s\n\0".as_ptr()) as *const u8), ((b"hdmi_power_regulator_ctrl\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), hdmi_parser_pm_name(((i) as u32))) };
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

// source line 143
unsafe extern "C" fn hdmi_power_pinctrl_set(mut power: *mut hdmi_power_private, mut active: bool) -> i32 {
    let mut rc: i32 = ((14 as i32)).wrapping_neg();
    let mut pin_state: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    let mut parser: *mut hdmi_parser = (*(power)).parser;
    if IS_ERR_OR_NULL(((((*(parser)).pinctrl).pin) as *const core::ffi::c_void)) {
        return (0 as i32);
    }
    pin_state = (if (((active) as i32)) != 0 { ((*(parser)).pinctrl).state_active } else { ((*(parser)).pinctrl).state_suspend });
    if (!(IS_ERR_OR_NULL(((pin_state) as *const core::ffi::c_void)))) {
        rc = pinctrl_select_state(((*(parser)).pinctrl).pin, pin_state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]can not set %s pins\n\0".as_ptr()) as *const u8), ((b"hdmi_power_pinctrl_set\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((active) as i32)) != 0 { ((b"hdmi_active\0".as_ptr()) as *mut u8) } else { ((b"hdmi_sleep\0".as_ptr()) as *mut u8) })) };
        }
    } else {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid '%s' pinstate\n\0".as_ptr()) as *const u8), ((b"hdmi_power_pinctrl_set\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((active) as i32)) != 0 { ((b"hdmi_active\0".as_ptr()) as *mut u8) } else { ((b"hdmi_sleep\0".as_ptr()) as *mut u8) })) };
    }
    return rc;
}

// source line 173
unsafe extern "C" fn hdmi_power_clk_put(mut power: *mut hdmi_power_private) {
    let mut module: u32 = 0 as u32;
    {
        module = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module; let __nv = (__old).wrapping_add(1); module = __nv; __old }; }
            if !(((module) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut pm: *mut dss_module_power = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
            if (!(((*(pm)).num_clk) != 0)) {
                continue '__kf_loop_1;
            }
            msm_dss_mmrm_deregister((((&raw mut (*((*(power)).pdev)).dev)) as *mut device), pm);
            msm_dss_put_clk((*(pm)).clk_config, (((*(pm)).num_clk) as i32));
        }
    }
}

// source line 189
unsafe extern "C" fn hdmi_power_clk_init(mut power: *mut hdmi_power_private, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut module: u32 = 0 as u32;
    let mut pm: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    '__lbl_exit: {
        '__lbl_err_pixel_clk_rcg: {
            '__lbl_err_pixel_parent: {
                '__lbl_err_xo_clk: {
                    rc = (0 as i32);
                    dev = (((&raw mut (*((*(power)).pdev)).dev)) as *mut device);
                    if enable {
                        {
                            module = (0 as u32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module; let __nv = (__old).wrapping_add(1); module = __nv; __old }; }
                                if !(((module) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
                                pm = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
                                if (!(((*(pm)).num_clk) != 0)) {
                                    continue '__kf_loop_1;
                                }
                                rc = msm_dss_get_clk(dev, (*(pm)).clk_config, (((*(pm)).num_clk) as i32));
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to get %s clk. err=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_parser_pm_name(module), rc) };
                                    break '__lbl_exit;
                                }
                            }
                        }
                        (*(power)).pixel_clk_rcg = clk_get(dev, ((b"pixel_clk_rcg\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(power)).pixel_clk_rcg) as *const core::ffi::c_void)) {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Unable to get HDMI pixel clk RCG: %ld\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel_clk_rcg) as *const core::ffi::c_void))) };
                            rc = ((__kforge_ptr_err((((*(power)).pixel_clk_rcg) as *const core::ffi::c_void))) as i32);
                            (*(power)).pixel_clk_rcg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                            break '__lbl_err_pixel_clk_rcg;
                        }
                        (*(power)).pixel_parent = clk_get(dev, ((b"pixel_parent\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(power)).pixel_parent) as *const core::ffi::c_void)) {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Unable to get HDMI pixel RCG parent: %ld\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).pixel_parent) as *const core::ffi::c_void))) };
                            rc = ((__kforge_ptr_err((((*(power)).pixel_parent) as *const core::ffi::c_void))) as i32);
                            (*(power)).pixel_parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                            break '__lbl_err_pixel_parent;
                        }
                        (*(power)).xo_clk = clk_get(dev, ((b"rpmh_cxo_clk\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(power)).xo_clk) as *const core::ffi::c_void)) {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Unable to get XO clk: %ld\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_init\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(power)).xo_clk) as *const core::ffi::c_void))) };
                            rc = ((__kforge_ptr_err((((*(power)).xo_clk) as *const core::ffi::c_void))) as i32);
                            (*(power)).xo_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                            break '__lbl_err_xo_clk;
                        }
                    } else {
                        if !((*(power)).pixel_parent).is_null() {
                            clk_put((*(power)).pixel_parent);
                        }
                        if !((*(power)).pixel_clk_rcg).is_null() {
                            clk_put((*(power)).pixel_clk_rcg);
                        }
                        if !((*(power)).xo_clk).is_null() {
                            clk_put((*(power)).xo_clk);
                        }
                        hdmi_power_clk_put(power);
                    }
                    return rc;
                } // label: err_xo_clk
                clk_put((*(power)).pixel_parent);
            } // label: err_pixel_parent
            clk_put((*(power)).pixel_clk_rcg);
        } // label: err_pixel_clk_rcg
        hdmi_power_clk_put(power);
    } // label: exit
    return rc;
    0 as i32
}

// source line 264
unsafe extern "C" fn hdmi_power_park_module(mut power: *mut hdmi_power_private, mut module: u32) -> i32 {
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut rc: i32 = 0 as i32;
    let mut parked: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    '__lbl_exit: {
        clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        rc = (0 as i32);
        mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
        if ((module) == ((((5 as i32)) as u32))) {
            clk = (*(power)).pixel_clk_rcg;
            parked = (((&raw mut (*(power)).pclk_clks_parked)) as *mut bool);
        } else {
            break '__lbl_exit;
        }
        if (!(!(clk).is_null())) {
            { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]clk type %d not supported\n\0".as_ptr()) as *const u8), ((b"hdmi_power_park_module\0".as_ptr()) as *const u8), (*(get_current())).pid, module) };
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
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]unable to set xo parent on clk %d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_park_module\0".as_ptr()) as *const u8), (*(get_current())).pid, module) };
            break '__lbl_exit;
        }
        (*((*(mp)).clk_config)).rate = (((((19200 as i32)).wrapping_mul((*((*(power)).pll)).clk_factor))) as u64);
        rc = msm_dss_clk_set_rate((*(mp)).clk_config, (((*(mp)).num_clk) as i32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to set clk rate.\n\0".as_ptr()) as *const u8), ((b"hdmi_power_park_module\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__lbl_exit;
        }
        (*(parked)) = ((1 as i32)) != 0;
    } // label: exit
    return rc;
    0 as i32
}

// source line 315
unsafe extern "C" fn hdmi_power_set_pixel_clk_parent(mut hdmi_power: *mut hdmi_power) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(hdmi_power).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data.\n\0".as_ptr()) as *const u8), ((b"hdmi_power_set_pixel_clk_parent\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
        if ((!((*(power)).pixel_clk_rcg).is_null()) && (!((*(power)).pixel_parent).is_null())) {
            rc = clk_set_parent((*(power)).pixel_clk_rcg, (*(power)).pixel_parent);
        } else {
            { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]pixel parent not set\n\0".as_ptr()) as *const u8), ((b"hdmi_power_set_pixel_clk_parent\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed. rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_set_pixel_clk_parent\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 341
unsafe extern "C" fn hdmi_power_park_clocks(mut hdmi_power: *mut hdmi_power) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(hdmi_power).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"hdmi_power_park_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
        rc = hdmi_power_park_module(power, (((5 as i32)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to park pixel clock. err=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_park_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 363
unsafe extern "C" fn hdmi_power_clk_set_rate(mut power: *mut hdmi_power_private, mut module: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(power).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((module) as isize))) as *mut dss_module_power);
        if enable {
            rc = msm_dss_clk_set_rate((*(mp)).clk_config, (((*(mp)).num_clk) as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to set clks rate.\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_exit;
            }
            rc = msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), (1 as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to enable clks\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_exit;
            }
        } else {
            rc = msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), (0 as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to disable clks\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_set_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_exit;
            }
            hdmi_power_park_module(power, module);
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 402
unsafe extern "C" fn hdmi_power_clk_status(mut hdmi_power: *mut hdmi_power, mut pm_type: u32) -> bool {
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    if (!(!(hdmi_power).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_status\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((0 as i32)) != 0;
    }
    power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
    if ((pm_type) == ((((5 as i32)) as u32))) {
        return (*(power)).pclk_clks_on;
    } else {
        if ((pm_type) == ((0 as u32))) {
            return (*(power)).core_clks_on;
        } else {
            return ((0 as i32)) != 0;
        }
    }
    false
}

// source line 424
unsafe extern "C" fn hdmi_power_clk_enable(mut hdmi_power: *mut hdmi_power, mut pm_type: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(hdmi_power).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
        mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((pm_type) as isize))) as *mut dss_module_power);
        if ((pm_type) >= ((((6 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]unsupported power module: %s\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_parser_pm_name(pm_type)) };
            return ((22 as i32)).wrapping_neg();
        }
        if enable {
            if hdmi_power_clk_status(hdmi_power, pm_type) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s clks already enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_parser_pm_name(pm_type));
                    } else {
                        (0 as i32);
                    }
                }
                return (0 as i32);
            }
            if ((((pm_type) == ((((1 as i32)) as u32)))) && ((!((*(power)).core_clks_on)))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]Need to enable core clks before pclk\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
                rc = hdmi_power_clk_set_rate(power, pm_type, enable);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to enable clks: %s. err=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_parser_pm_name((0 as u32)), rc) };
                    break '__lbl_error;
                } else {
                    (*(power)).core_clks_on = ((1 as i32)) != 0;
                }
            }
            if ((((pm_type) == ((((5 as i32)) as u32)))) && (!((*(power)).pixel_parent).is_null())) {
                rc = clk_set_parent((*(power)).pixel_clk_rcg, (*(power)).pixel_parent);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to set pixel parent\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    break '__lbl_error;
                }
            }
        }
        rc = hdmi_power_clk_set_rate(power, pm_type, enable);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to '%s' clks for: %s. err=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), hdmi_parser_pm_name(pm_type), rc) };
            break '__lbl_error;
        }
        if ((pm_type) == ((0 as u32))) {
            (*(power)).core_clks_on = enable;
        } else {
            if ((pm_type) == ((((5 as i32)) as u32))) {
                (*(power)).pclk_clks_on = enable;
            }
        }
        if ((pm_type) == ((((5 as i32)) as u32))) {
            (*(power)).pclk_clks_parked = ((0 as i32)) != 0;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-hdmi-info][%-4d]core:%s pclk:%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(power)).core_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).pclk_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) })) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-hdmi-info][%-4d]core:%s pclk:%s\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(power)).core_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if ((((*(power)).pclk_clks_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) })) };
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 507
unsafe extern "C" fn hdmi_power_find_gpio(mut gpio1: *const u8, mut gpio2: *const u8) -> bool {
    return (!((!(!(strnstr(gpio1, gpio2, strlen(gpio1))).is_null()))));
}

// source line 512
unsafe extern "C" fn hdmi_power_set_gpio(mut power: *mut hdmi_power_private) {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
    let mut config: *mut dss_gpio = (*(mp)).gpio_config;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((8 as i32)))) { break '__kf_loop_1; }
            if gpio_is_valid((((*(config)).gpio) as i32)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]gpio %s, value %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(config)).gpio_name)) as *mut u8), (*(config)).value);
                    } else {
                        (0 as i32);
                    }
                }
                if (((((((hdmi_power_find_gpio((((((&raw mut (*(config)).gpio_name)) as *mut u8)) as *const u8), ((b"mux-en\0".as_ptr()) as *const u8))) as i32)) != 0) || ((((hdmi_power_find_gpio((((((&raw mut (*(config)).gpio_name)) as *mut u8)) as *const u8), ((b"mux-lpm\0".as_ptr()) as *const u8))) as i32)) != 0))) || ((((hdmi_power_find_gpio((((((&raw mut (*(config)).gpio_name)) as *mut u8)) as *const u8), ((b"mux-sel\0".as_ptr()) as *const u8))) as i32)) != 0)) {
                    gpio_direction_output((*(config)).gpio, (((*(config)).value) as i32));
                }
            }
            { let __old = config; let __nv = (__old).wrapping_offset(1); config = __nv; __old };
        }
    }
}

// source line 534
unsafe extern "C" fn hdmi_power_config_gpios(mut power: *mut hdmi_power_private, mut enable: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut config: *mut dss_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_gpio);
    mp = (((((((&raw mut (*((*(power)).parser)).mp)) as *mut dss_module_power)).wrapping_offset(((0 as i32)) as isize))) as *mut dss_module_power);
    config = (*(mp)).gpio_config;
    if enable {
        hdmi_power_set_gpio(power);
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

// source line 558
unsafe extern "C" fn hdmi_power_mmrm_init(mut hdmi_power: *mut hdmi_power, mut phandle: *mut sde_power_handle, mut hdmi: *mut core::ffi::c_void, mut hdmi_display_mmrm_callback: Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>) -> i32 {
    return (0 as i32);
}

// source line 567
unsafe extern "C" fn hdmi_power_clk_get_rate(mut hdmi_power: *mut hdmi_power, mut clk_name: *mut u8) -> u64 {
    let mut i: u64 = 0 as u64;
    let mut j: u32 = 0 as u32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    let mut clk_found: bool = ((0 as i32)) != 0;
    let mut rate: u64 = (0 as u64);
    if (!(!(clk_name).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid pointer for clk_name\n\0".as_ptr()) as *const u8), ((b"hdmi_power_clk_get_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return (0 as u64);
    }
    power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
    mp = (((&raw mut (*((*(hdmi_power)).phandle)).mp)) as *mut dss_module_power);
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
            if !(((((j) < ((((6 as i32)) as u32)))) && ((!(clk_found))))) { break '__kf_loop_2; }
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

// source line 607
unsafe extern "C" fn hdmi_power_init(mut hdmi_power: *mut hdmi_power) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    '__lbl_exit: {
        '__lbl_err_pinctrl: {
            '__lbl_err_gpio: {
                '__lbl_err_sde_power: {
                    '__lbl_err_clk: {
                        rc = (0 as i32);
                        if (!(!(hdmi_power).is_null())) {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"hdmi_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                        power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
                        rc = hdmi_power_regulator_ctrl(power, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to enable regulators\n\0".as_ptr()) as *const u8), ((b"hdmi_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            break '__lbl_exit;
                        }
                        rc = hdmi_power_pinctrl_set(power, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to set pinctrl state\n\0".as_ptr()) as *const u8), ((b"hdmi_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            break '__lbl_err_pinctrl;
                        }
                        rc = hdmi_power_config_gpios(power, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to enable gpios\n\0".as_ptr()) as *const u8), ((b"hdmi_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            break '__lbl_err_gpio;
                        }
                        rc = pm_runtime_resume_and_get((*((*(hdmi_power)).drm_dev)).dev);
                        if ((rc) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"hdmi_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                            break '__lbl_err_sde_power;
                        }
                        rc = hdmi_power_clk_enable(hdmi_power, (0 as u32), ((1 as i32)) != 0);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to enable HDMI core clocks\n\0".as_ptr()) as *const u8), ((b"hdmi_power_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            break '__lbl_err_clk;
                        }
                        return (0 as i32);
                    } // label: err_clk
                    pm_runtime_put_sync((*((*(hdmi_power)).drm_dev)).dev);
                } // label: err_sde_power
                hdmi_power_config_gpios(power, ((0 as i32)) != 0);
            } // label: err_gpio
            hdmi_power_pinctrl_set(power, ((0 as i32)) != 0);
        } // label: err_pinctrl
        hdmi_power_regulator_ctrl(power, ((0 as i32)) != 0);
    } // label: exit
    return rc;
    0 as i32
}

// source line 665
unsafe extern "C" fn hdmi_power_deinit(mut hdmi_power: *mut hdmi_power) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(hdmi_power).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"hdmi_power_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
        if (*(power)).pclk_clks_on {
            hdmi_power_clk_enable(hdmi_power, (((5 as i32)) as u32), ((0 as i32)) != 0);
        }
        hdmi_power_clk_enable(hdmi_power, (0 as u32), ((0 as i32)) != 0);
        pm_runtime_put_sync((*((*(hdmi_power)).drm_dev)).dev);
        hdmi_power_config_gpios(power, ((0 as i32)) != 0);
        hdmi_power_pinctrl_set(power, ((0 as i32)) != 0);
        hdmi_power_regulator_ctrl(power, ((0 as i32)) != 0);
    } // label: exit
    return rc;
    return (0 as i32);
    0 as i32
}

// source line 694
unsafe extern "C" fn hdmi_power_client_init(mut hdmi_power: *mut hdmi_power, mut phandle: *mut sde_power_handle, mut drm_dev: *mut drm_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    '__lbl_error_power: {
        '__lbl_error_clk: {
            rc = (0 as i32);
            if (!(!(drm_dev).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid drm_dev\n\0".as_ptr()) as *const u8), ((b"hdmi_power_client_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                return ((22 as i32)).wrapping_neg();
            }
            power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
            rc = hdmi_power_regulator_init(power);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to init regulators\n\0".as_ptr()) as *const u8), ((b"hdmi_power_client_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_error_power;
            }
            rc = hdmi_power_clk_init(power, ((1 as i32)) != 0);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to init clocks\n\0".as_ptr()) as *const u8), ((b"hdmi_power_client_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_error_clk;
            }
            (*(hdmi_power)).phandle = phandle;
            (*(hdmi_power)).drm_dev = drm_dev;
            return (0 as i32);
        } // label: error_clk
        hdmi_power_regulator_deinit(power);
    } // label: error_power
    return rc;
    0 as i32
}

// source line 730
unsafe extern "C" fn hdmi_power_client_deinit(mut hdmi_power: *mut hdmi_power) {
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    if (!(!(hdmi_power).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid power data\n\0".as_ptr()) as *const u8), ((b"hdmi_power_client_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
    hdmi_power_clk_init(power, ((0 as i32)) != 0);
    hdmi_power_regulator_deinit(power);
}

// source line 745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_power_get(mut parser: *mut hdmi_parser, mut pll: *mut hdmi_pll) -> *mut hdmi_power {
    let mut rc: i32 = 0 as i32;
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    let mut hdmi_power: *mut hdmi_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(parser).is_null()))) || ((!(!(pll).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_power_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        power = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((160u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((160u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdmi_power_private);
        if (!(!(power).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(power)).parser = parser;
        (*(power)).pll = pll;
        (*(power)).pdev = (*(parser)).pdev;
        hdmi_power = (((&raw mut (*(power)).hdmi_power)) as *mut hdmi_power);
        dev = (((&raw mut (*((*(power)).pdev)).dev)) as *mut device);
        (*(hdmi_power)).init = Some(hdmi_power_init);
        (*(hdmi_power)).deinit = Some(hdmi_power_deinit);
        (*(hdmi_power)).clk_enable = Some(hdmi_power_clk_enable);
        (*(hdmi_power)).clk_status = Some(hdmi_power_clk_status);
        (*(hdmi_power)).set_pixel_clk_parent = Some(hdmi_power_set_pixel_clk_parent);
        (*(hdmi_power)).park_clocks = Some(hdmi_power_park_clocks);
        (*(hdmi_power)).clk_get_rate = Some(hdmi_power_clk_get_rate);
        (*(hdmi_power)).power_client_init = Some(hdmi_power_client_init);
        (*(hdmi_power)).power_client_deinit = Some(hdmi_power_client_deinit);
        (*(hdmi_power)).power_mmrm_init = Some(hdmi_power_mmrm_init);
        (*(hdmi_power)).hdmi_phy_gdsc = devm_regulator_get(dev, ((b"hdmi_phy_gdsc\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(hdmi_power)).hdmi_phy_gdsc) as *const core::ffi::c_void)) {
            (*(hdmi_power)).hdmi_phy_gdsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]Optional GDSC regulator is missing\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return hdmi_power;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut hdmi_power);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power)
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_power_put(mut hdmi_power: *mut hdmi_power) {
    let mut power: *mut hdmi_power_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_power_private);
    if (!(!(hdmi_power).is_null())) {
        return;
    }
    power = { {
}
(((((((hdmi_power) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_power_private) };
    kfree(((power) as *const core::ffi::c_void));
}

