// ===========================================================================
// LAYER 1: Module Core Logic — resources_ext
// Source: qcom/opensource/video-driver/driver/vidc/src/resources_ext.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 21
unsafe extern "C" fn __fatal_error(mut fatal: bool) {
    { let mut __ret_warn_on: i32 = (((!((!(fatal))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_video_resources_ext_9();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 26
unsafe extern "C" fn __init_regulators(mut core: *mut msm_vidc_core) -> i32 {
    let mut regulator_tbl: *const regulator_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const regulator_table);
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut regulator_count: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    regulator_tbl = ((*((*(core)).platform)).data).regulator_tbl;
    regulator_count = ((*((*(core)).platform)).data).regulator_tbl_size;
    if (!((regulator_count) != 0)) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: regulators are not available in database\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_regulators\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (!(!(regulator_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid regulator tbl\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_regulators\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).regulator_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((24u64)).wrapping_mul(((regulator_count) as u64))), (3264 as u32))) as *mut regulator_info);
    if (!(!((*(core)).regulator_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for regulator table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_regulators\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).regulator_tbl_count = regulator_count;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).regulator_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))).name = ((*(regulator_tbl).wrapping_offset((cnt) as isize))).name;
            ((*((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))).hw_power_collapse = ((*(regulator_tbl).wrapping_offset((cnt) as isize))).hw_trigger;
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).regulator_tbl_count))) { break '__kf_loop_2; }
            rinfo = (((((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))) as *mut regulator_info);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: name %s hw_power_collapse %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_regulators\0".as_ptr()) as *const u8), (*(rinfo)).name, (((*(rinfo)).hw_power_collapse) as i32)) };
                }
            }
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).regulator_tbl_count))) { break '__kf_loop_3; }
            rinfo = (((((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))) as *mut regulator_info);
            (*(rinfo)).regulator = devm_regulator_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(rinfo)).name);
            if IS_ERR_OR_NULL((((*(rinfo)).regulator) as *const core::ffi::c_void)) {
                rc = (((if (__kforge_ptr_err((((*(rinfo)).regulator) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(rinfo)).regulator) as *const core::ffi::c_void)) } else { ((((521 as i32)).wrapping_neg()) as i64) })) as i32);
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get regulator: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_regulators\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                    }
                }
                (*(rinfo)).regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                return rc;
            }
        }
    }
    return rc;
}

// source line 86
unsafe extern "C" fn __acquire_regulator(mut core: *mut msm_vidc_core, mut rinfo: *mut regulator_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_assert_xo_reset: {
        '__lbl_exit: {
            rc = (0 as i32);
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_acquire).is_some())) { (((*((*(core)).res_ops)).reset_control_acquire).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__acquire_regulator\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_fail_assert_xo_reset;
            }
            if (*(rinfo)).hw_power_collapse {
                if (!(!((*(rinfo)).regulator).is_null())) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid regulator\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__acquire_regulator\0".as_ptr()) as *const u8)) };
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                if (!(is_core_sub_state(core, (((2 as i32)) as u32)))) {
                    {
                        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: regulator (%s) is already in software ctrl\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__acquire_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                        }
                    }
                    return rc;
                }
                if ((regulator_get_mode((*(rinfo)).regulator)) == ((((2 as i32)) as u32))) {
                    msm_vidc_change_core_sub_state(core, (((2 as i32)) as u32), (0 as u32), ((b"__acquire_regulator\0".as_ptr()) as *const u8));
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Skip acquire regulator %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(rinfo)).name) };
                        }
                    }
                    break '__lbl_exit;
                }
                rc = regulator_set_mode((*(rinfo)).regulator, (((2 as i32)) as u32));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to acquire regulator control: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(rinfo)).name) };
                        }
                    }
                    break '__lbl_exit;
                } else {
                    msm_vidc_change_core_sub_state(core, (((2 as i32)) as u32), (0 as u32), ((b"__acquire_regulator\0".as_ptr()) as *const u8));
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Acquired regulator control from HW: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(rinfo)).name) };
                        }
                    }
                }
                if (!((regulator_is_enabled((*(rinfo)).regulator)) != 0)) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Regulator is not enabled %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__acquire_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                        }
                    }
                    __fatal_error(((1 as i32)) != 0);
                }
            }
        } // label: exit
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
        if (rc) != 0 {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to release video_xo_reset reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__acquire_regulator\0".as_ptr()) as *const u8)) };
            }
        }
    } // label: fail_assert_xo_reset
    return rc;
    0 as i32
}

// source line 154
unsafe extern "C" fn __hand_off_regulator(mut core: *mut msm_vidc_core, mut rinfo: *mut regulator_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_assert_xo_reset: {
        '__lbl_exit: {
            rc = (0 as i32);
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_acquire).is_some())) { (((*((*(core)).res_ops)).reset_control_acquire).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__hand_off_regulator\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_fail_assert_xo_reset;
            }
            if (*(rinfo)).hw_power_collapse {
                if (!(!((*(rinfo)).regulator).is_null())) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid regulator\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__hand_off_regulator\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__lbl_exit;
                }
                if is_core_sub_state(core, (((2 as i32)) as u32)) {
                    {
                        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: regulator (%s) is already in Hardware ctrl\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__hand_off_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                        }
                    }
                    return rc;
                }
                rc = regulator_set_mode((*(rinfo)).regulator, (((1 as i32)) as u32));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to hand off regulator control: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(rinfo)).name) };
                        }
                    }
                    break '__lbl_exit;
                } else {
                    msm_vidc_change_core_sub_state(core, (0 as u32), (((2 as i32)) as u32), ((b"__hand_off_regulator\0".as_ptr()) as *const u8));
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Hand off regulator control to HW: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(rinfo)).name) };
                        }
                    }
                }
                if (!((regulator_is_enabled((*(rinfo)).regulator)) != 0)) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Regulator is not enabled %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__hand_off_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                        }
                    }
                    __fatal_error(((1 as i32)) != 0);
                }
            }
        } // label: exit
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
        if (rc) != 0 {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to release video_xo_reset reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__hand_off_regulator\0".as_ptr()) as *const u8)) };
            }
        }
    } // label: fail_assert_xo_reset
    return rc;
    0 as i32
}

// source line 206
unsafe extern "C" fn __enable_regulator(mut core: *mut msm_vidc_core, mut reg_name: *const u8) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut found: bool = false;
    let mut cnt: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_assert_xo_reset: {
        '__lbl_fail_regulator_enable: {
            cnt = (0 as u32);
            rc = (0 as i32);
            found = ((0 as i32)) != 0;
            {
                cnt = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                    if !(((cnt) < ((*(core)).regulator_tbl_count))) { break '__kf_loop_1; }
                    rinfo = (((((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))) as *mut regulator_info);
                    if (!(!((*(rinfo)).regulator).is_null())) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid regulator %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (strcmp((*(rinfo)).name, reg_name)) != 0 {
                        continue '__kf_loop_1;
                    }
                    found = ((1 as i32)) != 0;
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_acquire).is_some())) { (((*((*(core)).res_ops)).reset_control_acquire).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_regulator\0".as_ptr()) as *const u8)) };
                            }
                        }
                        break '__lbl_fail_assert_xo_reset;
                    }
                    rc = regulator_enable((*(rinfo)).regulator);
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to enable %s, rc = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name, rc) };
                            }
                        }
                        break '__lbl_fail_regulator_enable;
                    }
                    if (!((regulator_is_enabled((*(rinfo)).regulator)) != 0)) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: regulator %s not enabled\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                            }
                        }
                        regulator_disable((*(rinfo)).regulator);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_fail_regulator_enable;
                    }
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                    if (rc) != 0 {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to release video_xo_reset reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_regulator\0".as_ptr()) as *const u8)) };
                        }
                    }
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: enabled regulator %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                        }
                    }
                    break '__kf_loop_1;
                }
            }
            if (!(found)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: regulator %s not found\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_regulator\0".as_ptr()) as *const u8), reg_name) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            return rc;
        } // label: fail_regulator_enable
        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
    } // label: fail_assert_xo_reset
    return rc;
    0 as i32
}

// source line 265
unsafe extern "C" fn __disable_regulator(mut core: *mut msm_vidc_core, mut reg_name: *const u8) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut cnt: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut found: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_fail_assert_xo_reset: {
        '__lbl_fail_regulator_disable: {
            cnt = (0 as u32);
            rc = (0 as i32);
            found = ((0 as i32)) != 0;
            {
                cnt = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                    if !(((cnt) < ((*(core)).regulator_tbl_count))) { break '__kf_loop_1; }
                    rinfo = (((((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))) as *mut regulator_info);
                    if (!(!((*(rinfo)).regulator).is_null())) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid regulator %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (strcmp((*(rinfo)).name, reg_name)) != 0 {
                        continue '__kf_loop_1;
                    }
                    found = ((1 as i32)) != 0;
                    rc = __acquire_regulator(core, rinfo);
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire %s, rc = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name, rc) };
                            }
                        }
                        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_video_resources_ext_10();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        return rc;
                    }
                    msm_vidc_change_core_sub_state(core, (((2 as i32)) as u32), (0 as u32), ((b"__disable_regulator\0".as_ptr()) as *const u8));
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_acquire).is_some())) { (((*((*(core)).res_ops)).reset_control_acquire).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_regulator\0".as_ptr()) as *const u8)) };
                            }
                        }
                        break '__lbl_fail_assert_xo_reset;
                    }
                    rc = regulator_disable((*(rinfo)).regulator);
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to disable %s, rc = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name, rc) };
                            }
                        }
                        break '__lbl_fail_regulator_disable;
                    }
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                    if (rc) != 0 {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to release video_xo_reset reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_regulator\0".as_ptr()) as *const u8)) };
                        }
                    }
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disabled regulator %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                        }
                    }
                    break '__kf_loop_1;
                }
            }
            if (!(found)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: regulator %s not found\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_regulator\0".as_ptr()) as *const u8), reg_name) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            return rc;
        } // label: fail_regulator_disable
        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
    } // label: fail_assert_xo_reset
    return rc;
    0 as i32
}

// source line 328
unsafe extern "C" fn __hand_off_regulators(mut core: *mut msm_vidc_core) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut cnt: u32 = 0 as u32;
    let mut rcnt: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_err_reg_handoff_failed: {
        cnt = (0 as u32);
        rcnt = (0 as u32);
        rc = (0 as i32);
        {
            cnt = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((cnt) < ((*(core)).regulator_tbl_count))) { break '__kf_loop_1; }
                rinfo = (((((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))) as *mut regulator_info);
                rc = __hand_off_regulator(core, rinfo);
                if (rc) != 0 {
                    break '__lbl_err_reg_handoff_failed;
                }
            }
        }
        return rc;
    } // label: err_reg_handoff_failed
    {
        rcnt = cnt;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rcnt; let __nv = (__old).wrapping_sub(1); rcnt = __nv; __nv }; }
            if !(((rcnt) > ((0 as u32)))) { break '__kf_loop_2; }
            rinfo = (((((*(core)).regulator_tbl).wrapping_offset((((rcnt).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut regulator_info);
            __acquire_regulator(core, rinfo);
        }
    }
    return rc;
    0 as i32
}

// source line 356
unsafe extern "C" fn __acquire_regulators(mut core: *mut msm_vidc_core) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut cnt: u32 = (0 as u32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).regulator_tbl_count))) { break '__kf_loop_1; }
            rinfo = (((((*(core)).regulator_tbl).wrapping_offset((cnt) as isize))) as *mut regulator_info);
            __acquire_regulator(core, rinfo);
        }
    }
    return (0 as i32);
}

// source line 370
unsafe extern "C" fn __set_clk_rate(mut core: *mut msm_vidc_core, mut cl: *mut clock_info, mut rate: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client_data: mmrm_client_data = core::mem::zeroed::<mmrm_client_data>();
    let mut client: *mut mmrm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    let mut srate: u64 = 0 as u64;
    if (((((is_mmrm_supported(core)) as i32)) != 0) && ((!(!((*(cl)).mmrm_client).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid mmrm client\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__set_clk_rate\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_update_residency_stats).is_some())) { (((*((*(core)).res_ops)).clk_update_residency_stats).unwrap_unchecked())(core, cl, rate) } else { (0 as i32) });
    srate = ((rate).wrapping_mul((((3 as i32)) as u64)));
    if ((rate) == ((*(cl)).prev)) {
        return (0 as i32);
    }
    {
        if (((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Scaling clock %s to %llu, prev %llu\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(cl)).name, srate, (((*(cl)).prev).wrapping_mul((((3 as i32)) as u64)))) };
        }
    }
    if is_mmrm_supported(core) {
        client = (*(cl)).mmrm_client;
        memset((((((&raw mut (client_data))) as *mut mmrm_client_data)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        (client_data).num_hw_blocks = (((1 as i32)) as u32);
        rc = mmrm_client_set_value(client, (((&raw mut (client_data))) as *mut mmrm_client_data), srate);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to set mmrm clock rate %llu %s: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__set_clk_rate\0".as_ptr()) as *const u8), srate, (*(cl)).name, rc) };
                }
            }
            return rc;
        }
    } else {
        rc = clk_set_rate((*(cl)).clk, srate);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to set clock rate %llu %s: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__set_clk_rate\0".as_ptr()) as *const u8), srate, (*(cl)).name, rc) };
                }
            }
            return rc;
        }
    }
    (*(cl)).prev = rate;
    return rc;
}

// source line 462
unsafe extern "C" fn __set_clocks_ext(mut core: *mut msm_vidc_core, mut freq: u64) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cl = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            if (*(cl)).has_scaling {
                rc = __set_clk_rate(core, cl, freq);
                if (rc) != 0 {
                    return rc;
                }
            }
        }
    }
    return (0 as i32);
}

// source line 480
unsafe extern "C" fn qcom_clk_get_branch_flag(mut vidc_flag: u32, mut clk_flag: *mut u32) -> i32 {
    match ((vidc_flag) as i128) {
        0 => '__kf_sw_1: {
            (*(clk_flag)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(clk_flag)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(clk_flag)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(clk_flag)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(clk_flag)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(clk_flag)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid clk flag: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"qcom_clk_get_branch_flag\0".as_ptr()) as *const u8), vidc_flag) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 509
unsafe extern "C" fn __clock_set_flag_ext(mut core: *mut msm_vidc_core, mut name: *const u8, mut flag: u32) -> i32 {
    let mut cinfo: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut mem_flag: u32 = 0 as u32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cinfo = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            if (strcmp((*(cinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            rc = qcom_clk_get_branch_flag(flag, (((&raw mut (mem_flag))) as *mut u32));
            if (rc) != 0 {
                return rc;
            }
            qcom_clk_set_flags((*(cinfo)).clk, ((mem_flag) as u64));
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set flag %d on clock %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__clock_set_flag_ext\0".as_ptr()) as *const u8), mem_flag, name) };
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to find clock: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__clock_set_flag_ext\0".as_ptr()) as *const u8), name) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_res_ops_ext(mut core: *mut msm_vidc_core) -> *const msm_vidc_resources_ops {
    let mut res_ops: *const msm_vidc_resources_ops = get_resources_ops();
    static mut res_ops_ext: msm_vidc_resources_ops = unsafe { core::mem::zeroed() };
    let mut regulator_tbl: *const regulator_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const regulator_table);
    let mut regulator_count: u32 = (0 as u32);
    regulator_tbl = ((*((*(core)).platform)).data).regulator_tbl;
    regulator_count = ((*((*(core)).platform)).data).regulator_tbl_size;
    memcpy((((((&raw mut (res_ops_ext))) as *mut msm_vidc_resources_ops)) as *mut core::ffi::c_void), ((res_ops) as *const core::ffi::c_void), (160u64));
    if ((!(regulator_tbl).is_null()) && ((regulator_count) != 0)) {
        (res_ops_ext).gdsc_init = Some(__init_regulators);
        (res_ops_ext).gdsc_on = Some(__enable_regulator);
        (res_ops_ext).gdsc_off = Some(__disable_regulator);
        (res_ops_ext).gdsc_hw_ctrl = Some(__hand_off_regulators);
        (res_ops_ext).gdsc_sw_ctrl = Some(__acquire_regulators);
    }
    (res_ops_ext).set_clks = Some(__set_clocks_ext);
    (res_ops_ext).clk_set_flag = Some(__clock_set_flag_ext);
    return (((((&raw mut (res_ops_ext))) as *mut msm_vidc_resources_ops)) as *const msm_vidc_resources_ops);
}

