// ===========================================================================
// LAYER 1: Module Core Logic — dsi_pwr
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_pwr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t98_dsi_parser_get_of_utils"]
    fn dsi_parser_get_of_utils() -> *mut dsi_parser_utils;
}

// source line 18
unsafe extern "C" fn dsi_pwr_parse_supply_node(mut utils: *mut dsi_parser_utils, mut root: *mut device_node, mut regs: *mut dsi_regulator_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut tmp: u32 = 0 as u32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut st: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        tmp = (0 as u32);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        {
            node = (((*(utils)).get_next_child).unwrap_unchecked())(((root) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = (((*(utils)).get_next_child).unwrap_unchecked())(((root) as *const device_node), node); node = __v; __v }; }
                if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                st = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                rc = (((*(utils)).read_string).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-name\0".as_ptr()) as *const u8), (((&raw mut (st))) as *mut *const u8));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read name, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
                snprintf((((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), (32 as u64), ((b"%s\0".as_ptr()) as *const u8), st);
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-min-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read min voltage, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
                ((*((*(regs)).vregs).wrapping_offset((i) as isize))).min_voltage = tmp;
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-max-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read max voltage, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
                ((*((*(regs)).vregs).wrapping_offset((i) as isize))).max_voltage = tmp;
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-enable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read enable load, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
                ((*((*(regs)).vregs).wrapping_offset((i) as isize))).enable_load = tmp;
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-disable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read disable load, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
                ((*((*(regs)).vregs).wrapping_offset((i) as isize))).disable_load = tmp;
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-lp2-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: lp2-load not specified, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    ((*((*(regs)).vregs).wrapping_offset((i) as isize))).lp2_load = (0 as u32);
                    rc = (0 as i32);
                } else {
                    ((*((*(regs)).vregs).wrapping_offset((i) as isize))).lp2_load = tmp;
                }
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-off-min-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: off-min-voltage not specified\n\0".as_ptr()) as *const u8));
                    rc = (0 as i32);
                } else {
                    ((*((*(regs)).vregs).wrapping_offset((i) as isize))).off_min_voltage = tmp;
                }
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-pre-on-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: pre-on-sleep not specified\n\0".as_ptr()) as *const u8));
                    rc = (0 as i32);
                } else {
                    ((*((*(regs)).vregs).wrapping_offset((i) as isize))).pre_on_sleep = tmp;
                }
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-pre-off-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: pre-off-sleep not specified\n\0".as_ptr()) as *const u8));
                    rc = (0 as i32);
                } else {
                    ((*((*(regs)).vregs).wrapping_offset((i) as isize))).pre_off_sleep = tmp;
                }
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-post-on-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: post-on-sleep not specified\n\0".as_ptr()) as *const u8));
                    rc = (0 as i32);
                } else {
                    ((*((*(regs)).vregs).wrapping_offset((i) as isize))).post_on_sleep = tmp;
                }
                rc = (((*(utils)).read_u32).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,supply-post-off-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: post-off-sleep not specified\n\0".as_ptr()) as *const u8));
                    rc = (0 as i32);
                } else {
                    ((*((*(regs)).vregs).wrapping_offset((i) as isize))).post_off_sleep = tmp;
                }
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] minv=%d maxv=%d, en_load=%d, dis_load=%d\n\0".as_ptr()) as *const u8), (((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), ((*((*(regs)).vregs).wrapping_offset((i) as isize))).min_voltage, ((*((*(regs)).vregs).wrapping_offset((i) as isize))).max_voltage, ((*((*(regs)).vregs).wrapping_offset((i) as isize))).enable_load, ((*((*(regs)).vregs).wrapping_offset((i) as isize))).disable_load);
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pwr_set_lp2_load(mut regs: *mut dsi_regulator_info, mut enable: bool) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut vreg: *mut dsi_vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
    let mut load: u32 = 0 as u32;
    if (!(!(regs).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Bad params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
            vreg = (((((*(regs)).vregs).wrapping_offset((i) as isize))) as *mut dsi_vreg);
            if (!(((*(vreg)).lp2_load) != 0)) {
                continue '__kf_loop_1;
            }
            load = (if (((enable) as i32)) != 0 { (*(vreg)).lp2_load } else { (*(vreg)).enable_load });
            rc = regulator_set_load((*(vreg)).vreg, ((load) as i32));
            if ((rc) < ((0 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Set lp2 load (%d) failed for %s, rc=%d\0".as_ptr()) as *const u8), load, (((&raw mut (*(vreg)).vreg_name)) as *mut u8), rc);
                return rc;
            }
        }
    }
    return rc;
}

// source line 164
unsafe extern "C" fn dsi_pwr_enable_vregs(mut regs: *mut dsi_regulator_info, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vreg: *mut dsi_vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
    let mut num_of_v: i32 = 0 as i32;
    let mut pre_on_ms: u32 = 0 as u32;
    let mut post_on_ms: u32 = 0 as u32;
    let mut pre_off_ms: u32 = 0 as u32;
    let mut post_off_ms: u32 = 0 as u32;
    '__lbl_error: {
        '__lbl_error_disable_voltage: {
            '__lbl_error_disable_opt_mode: {
                rc = (0 as i32);
                i = (0 as i32);
                num_of_v = (0 as i32);
                if enable {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
                            vreg = (((((*(regs)).vregs).wrapping_offset((i) as isize))) as *mut dsi_vreg);
                            pre_on_ms = (*(vreg)).pre_on_sleep;
                            post_on_ms = (*(vreg)).post_on_sleep;
                            if ((*(vreg)).pre_on_sleep) != 0 {
                                usleep_range(((((pre_on_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((pre_on_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                            }
                            rc = regulator_set_load((*(vreg)).vreg, (((*(vreg)).enable_load) as i32));
                            if ((rc) < ((0 as i32))) {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Setting optimum mode failed for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(vreg)).vreg_name)) as *mut u8));
                                break '__lbl_error;
                            }
                            num_of_v = regulator_count_voltages((*(vreg)).vreg);
                            if ((num_of_v) > ((0 as i32))) {
                                rc = regulator_set_voltage((*(vreg)).vreg, (((*(vreg)).min_voltage) as i32), (((*(vreg)).max_voltage) as i32));
                                if (rc) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Set voltage(%s) fail, rc=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(vreg)).vreg_name)) as *mut u8), rc);
                                    break '__lbl_error_disable_opt_mode;
                                }
                            }
                            rc = regulator_enable((*(vreg)).vreg);
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: enable failed for %s, rc=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(vreg)).vreg_name)) as *mut u8), rc);
                                break '__lbl_error_disable_voltage;
                            }
                            if ((*(vreg)).post_on_sleep) != 0 {
                                usleep_range(((((post_on_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((post_on_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                            }
                        }
                    }
                } else {
                    {
                        i = (((((*(regs)).count).wrapping_sub((((1 as i32)) as u32)))) as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                            vreg = (((((*(regs)).vregs).wrapping_offset((i) as isize))) as *mut dsi_vreg);
                            pre_off_ms = (*(vreg)).pre_off_sleep;
                            post_off_ms = (*(vreg)).post_off_sleep;
                            if (pre_off_ms) != 0 {
                                usleep_range(((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                            }
                            regulator_disable(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
                            if (post_off_ms) != 0 {
                                usleep_range(((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                            }
                            regulator_set_load(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((i) as isize))).disable_load) as i32));
                            num_of_v = regulator_count_voltages((*(vreg)).vreg);
                            if ((num_of_v) > ((0 as i32))) {
                                regulator_set_voltage(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((i) as isize))).off_min_voltage) as i32), ((((*((*(regs)).vregs).wrapping_offset((i) as isize))).max_voltage) as i32));
                            }
                        }
                    }
                }
                return (0 as i32);
            } // label: error_disable_opt_mode
            regulator_set_load(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((i) as isize))).disable_load) as i32));
        } // label: error_disable_voltage
        if ((num_of_v) > ((0 as i32))) {
            regulator_set_voltage(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg, (0 as i32), ((((*((*(regs)).vregs).wrapping_offset((i) as isize))).max_voltage) as i32));
        }
    } // label: error
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            vreg = (((((*(regs)).vregs).wrapping_offset((i) as isize))) as *mut dsi_vreg);
            pre_off_ms = (*(vreg)).pre_off_sleep;
            post_off_ms = (*(vreg)).post_off_sleep;
            if (pre_off_ms) != 0 {
                usleep_range(((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
            }
            regulator_disable(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
            if (post_off_ms) != 0 {
                usleep_range(((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
            }
            regulator_set_load(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((i) as isize))).disable_load) as i32));
            num_of_v = regulator_count_voltages(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
            if ((num_of_v) > ((0 as i32))) {
                regulator_set_voltage(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg, (0 as i32), ((((*((*(regs)).vregs).wrapping_offset((i) as isize))).max_voltage) as i32));
            }
        }
    }
    return rc;
    0 as i32
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pwr_of_get_vreg_data(mut utils: *mut dsi_parser_utils, mut regs: *mut dsi_regulator_info, mut supply_name: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut supply_root_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (((!(!(utils).is_null()))) || ((!(!(regs).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Bad params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(regs)).count = (0 as u32);
    supply_root_node = (((*(utils)).get_child_by_name).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((supply_name) as *const u8));
    if (!(!(supply_root_node).is_null())) {
        supply_root_node = of_parse_phandle((((*(utils)).node) as *const device_node), ((supply_name) as *const u8), (0 as i32));
        if (!(!(supply_root_node).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: No supply entry present for %s\n\0".as_ptr()) as *const u8), supply_name);
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(regs)).count = (((((*(utils)).get_available_child_count).unwrap_unchecked())(((supply_root_node) as *const device_node))) as u32);
    if (((*(regs)).count) == ((0 as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: No vregs defined for %s\n\0".as_ptr()) as *const u8), supply_name);
        return ((22 as i32)).wrapping_neg();
    }
    (*(regs)).vregs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(regs)).count) as u64), (80u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(regs)).count) as u64), (80u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_vreg);
    if (!(!((*(regs)).vregs).is_null())) {
        (*(regs)).count = (0 as u32);
        return ((12 as i32)).wrapping_neg();
    }
    rc = dsi_pwr_parse_supply_node(utils, supply_root_node, regs);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse supply node for %s, rc = %d\n\0".as_ptr()) as *const u8), supply_name, rc);
        kfree((((*(regs)).vregs) as *const core::ffi::c_void));
        (*(regs)).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (*(regs)).count = (0 as u32);
    }
    return rc;
}

// source line 343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pwr_get_dt_vreg_data(mut dev: *mut device, mut regs: *mut dsi_regulator_info, mut supply_name: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut supply_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut supply_root_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut utils: dsi_parser_utils = (*(dsi_parser_get_of_utils()));
    if (((!(!(dev).is_null()))) || ((!(!(regs).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Bad params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    of_node = (*(dev)).of_node;
    (*(regs)).count = (0 as u32);
    supply_root_node = of_get_child_by_name(((of_node) as *const device_node), ((supply_name) as *const u8));
    if (!(!(supply_root_node).is_null())) {
        supply_root_node = of_parse_phandle(((of_node) as *const device_node), ((supply_name) as *const u8), (0 as i32));
        if (!(!(supply_root_node).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: No supply entry present for %s\n\0".as_ptr()) as *const u8), supply_name);
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        supply_node = of_get_next_child(((supply_root_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((supply_root_node) as *const device_node), supply_node); supply_node = __v; __v }; }
            if !(((supply_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (*(regs)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    if (((*(regs)).count) == ((0 as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: No vregs defined for %s\n\0".as_ptr()) as *const u8), supply_name);
        return ((22 as i32)).wrapping_neg();
    }
    (*(regs)).vregs = ((devm_kcalloc(dev, (((*(regs)).count) as u64), (80u64), (3264 as u32))) as *mut dsi_vreg);
    if (!(!((*(regs)).vregs).is_null())) {
        (*(regs)).count = (0 as u32);
        return ((12 as i32)).wrapping_neg();
    }
    (utils).data = ((of_node) as *mut core::ffi::c_void);
    (utils).node = of_node;
    rc = dsi_pwr_parse_supply_node((((&raw mut (utils))) as *mut dsi_parser_utils), supply_root_node, regs);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse supply node for %s, rc = %d\n\0".as_ptr()) as *const u8), supply_name, rc);
        devm_kfree(dev, (((*(regs)).vregs) as *const core::ffi::c_void));
        (*(regs)).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (*(regs)).count = (0 as u32);
    }
    return rc;
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pwr_enable_regulator(mut regs: *mut dsi_regulator_info, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((*(regs)).count) == ((0 as u32))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: No valid regulators to enable\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(!((*(regs)).vregs).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        if (((*(regs)).refcount) == ((0 as u32))) {
            rc = dsi_pwr_enable_vregs(regs, ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable regulators\n\0".as_ptr()) as *const u8));
            }
        }
        { let __lp = ((&raw mut (*(regs)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if (((*(regs)).refcount) == ((0 as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unbalanced regulator off:%s\n\0".as_ptr()) as *const u8), (((&raw mut (*((*(regs)).vregs)).vreg_name)) as *mut u8));
        } else {
            { let __lp = ((&raw mut (*(regs)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(regs)).refcount) == ((0 as u32))) {
                rc = dsi_pwr_enable_vregs(regs, ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable vregs\n\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    return rc;
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pwr_panel_regulator_mode_set(mut regs: *mut dsi_regulator_info, mut reg_name: *const u8, mut regulator_mode: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut vreg: *mut dsi_vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
    if (((*(regs)).count) == ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(regs)).vregs).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
            vreg = (((((*(regs)).vregs).wrapping_offset((i) as isize))) as *mut dsi_vreg);
            if (!((strcmp((((((&raw mut (*(vreg)).vreg_name)) as *mut u8)) as *const u8), reg_name)) != 0)) {
                rc = regulator_set_mode((*(vreg)).vreg, ((regulator_mode) as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Regulator %s set mode %d failed\n\0".as_ptr()) as *const u8), (((&raw mut (*(vreg)).vreg_name)) as *mut u8), rc);
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u32)) >= ((*(regs)).count)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Regulator %s was not found\n\0".as_ptr()) as *const u8), reg_name);
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

