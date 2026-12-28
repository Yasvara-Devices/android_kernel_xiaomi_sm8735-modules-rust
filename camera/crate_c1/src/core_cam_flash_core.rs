// ===========================================================================
// LAYER 1: Module Core Logic — cam_flash_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_flash/cam_flash_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_led_prepare(mut trigger: *mut led_trigger, mut options: i32, mut max_current: *mut i32, mut is_wled: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_wled {
        return ((1 as i32)).wrapping_neg();
    } else {
        rc = qti_flash_led_prepare(trigger, options, max_current);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_led_prepare\0".as_ptr()) as *const u8), (40 as i32), ((b"Regulator enable failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    return rc;
}

// source line 48
unsafe extern "C" fn cam_flash_pmic_flush_nrt(mut fctrl: *mut cam_flash_ctrl) -> i32 {
    let mut j: i32 = (0 as i32);
    let mut nrt_settings: *mut cam_flash_frame_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_frame_setting);
    if (!(!(fctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    nrt_settings = (((&raw mut (*(fctrl)).nrt_info)) as *mut cam_flash_frame_setting);
    if ((((((*(nrt_settings)).cmn_attr).cmd_type) as i32)) == ((10 as i32))) {
        (((*(fctrl)).flash_init_setting).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
    } else {
        if ((((((((((*(nrt_settings)).cmn_attr).cmd_type) as i32)) == ((14 as i32)))) || (((((((*(nrt_settings)).cmn_attr).cmd_type) as i32)) == ((12 as i32)))))) || (((((((*(nrt_settings)).cmn_attr).cmd_type) as i32)) == ((16 as i32))))) {
            (((*(fctrl)).nrt_info).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
            (((*(fctrl)).nrt_info).cmn_attr).count = (0 as u32);
            ((*(fctrl)).nrt_info).num_iterations = (0 as u16);
            ((*(fctrl)).nrt_info).led_on_delay_ms = (0 as u16);
            ((*(fctrl)).nrt_info).led_off_delay_ms = (0 as u16);
            {
                j = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut ((*(fctrl)).nrt_info).led_current_ma)) as *mut u32)).wrapping_offset((j) as isize)) = (0 as u32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 79
unsafe extern "C" fn cam_flash_i2c_flush_nrt(mut fctrl: *mut cam_flash_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((*(fctrl)).i2c_data).init_settings).is_settings_valid) == ((1 as i32))) {
        rc = delete_request((((&raw mut ((*(fctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_i2c_flush_nrt\0".as_ptr()) as *const u8), (88 as i32), ((b"Failed to delete Init i2c_setting: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    if (((((*(fctrl)).i2c_data).config_settings).is_settings_valid) == ((1 as i32))) {
        rc = delete_request((((&raw mut ((*(fctrl)).i2c_data).config_settings)) as *mut i2c_settings_array));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_i2c_flush_nrt\0".as_ptr()) as *const u8), (97 as i32), ((b"Failed to delete NRT i2c_setting: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    return rc;
}

// source line 105
unsafe extern "C" fn cam_flash_construct_default_power_setting(mut power_info: *mut cam_sensor_power_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_power_settings: {
        rc = (0 as i32);
        (*(power_info)).power_setting_size = (((1 as i32)) as u16);
        (*(power_info)).power_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_flash_construct_default_power_setting\0".as_ptr()) as *const u8), (113 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_power_setting);
        if (!(!((*(power_info)).power_setting).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).seq_type = (((6 as i32)) as u32);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).seq_val = (((4 as i32)) as u16);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).config_val = (0 as i64);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).delay = (((2 as i32)) as u16);
        (*(power_info)).power_down_setting_size = (((1 as i32)) as u16);
        (*(power_info)).power_down_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_flash_construct_default_power_setting\0".as_ptr()) as *const u8), (125 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sensor_power_setting);
        if (!(!((*(power_info)).power_down_setting).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_free_power_settings;
        }
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).seq_type = (((6 as i32)) as u32);
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).seq_val = (((4 as i32)) as u16);
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).config_val = (0 as i64);
        return rc;
    } // label: free_power_settings
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_setting_size = (0 as u16);
    return rc;
    0 as i32
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_i2c_power_ops(mut fctrl: *mut cam_flash_ctrl, mut regulator_enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    '__lbl_free_pwr_settings: {
        rc = (0 as i32);
        soc_info = (((&raw mut (*(fctrl)).soc_info)) as *mut cam_hw_soc_info);
        power_info = (((&raw mut (*(fctrl)).power_info)) as *mut cam_sensor_power_ctrl_t);
        if (((!(!(power_info).is_null()))) || ((!(!(soc_info).is_null())))) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_power_ops\0".as_ptr()) as *const u8), (153 as i32), ((b"Power Info is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(power_info)).dev = (*(soc_info)).dev;
        if (((((regulator_enable) as i32)) != 0) && ((((((*(fctrl)).is_regulator_enabled) as i32)) == ((0 as i32))))) {
            if (((((*(power_info)).power_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting)))) && ((((*(power_info)).power_down_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting))))) {
                { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_i2c_power_ops\0".as_ptr()) as *const u8), (162 as i32), ((b"Using default power settings\0".as_ptr()) as *const u8));
 };
                rc = cam_flash_construct_default_power_setting(power_info);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_power_ops\0".as_ptr()) as *const u8), (168 as i32), ((b"Construct default pwr setting failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
            rc = cam_sensor_core_power_up(power_info, soc_info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_power_ops\0".as_ptr()) as *const u8), (176 as i32), ((b"power up the core is failed:%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_pwr_settings;
            }
            rc = camera_io_init((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_power_ops\0".as_ptr()) as *const u8), (182 as i32), ((b"cci_init failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                cam_sensor_util_power_down(power_info, soc_info);
                break '__lbl_free_pwr_settings;
            }
            (*(fctrl)).is_regulator_enabled = ((1 as i32)) != 0;
        } else {
            if (((!(regulator_enable))) && ((((((*(fctrl)).is_regulator_enabled) as i32)) == ((1 as i32))))) {
                rc = cam_sensor_util_power_down(power_info, soc_info);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_power_ops\0".as_ptr()) as *const u8), (192 as i32), ((b"power down the core is failed:%d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                camera_io_release((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master));
                (*(fctrl)).is_regulator_enabled = ((0 as i32)) != 0;
                break '__lbl_free_pwr_settings;
            }
        }
        return rc;
    } // label: free_pwr_settings
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_setting_size = (0 as u16);
    (*(power_info)).power_down_setting_size = (0 as u16);
    return rc;
    0 as i32
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_pmic_flush_request(mut fctrl: *mut cam_flash_ctrl, mut r#type: u32, mut req_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut frame_offset: i32 = (0 as i32);
    let mut is_off_needed: bool = ((0 as i32)) != 0;
    let mut flash_data: *mut cam_flash_frame_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_frame_setting);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_flush_request\0".as_ptr()) as *const u8), (222 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((r#type) == ((0 as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                flash_data = (((((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((i) as isize))) as *mut cam_flash_frame_setting);
                if (((((((((*(flash_data)).opcode) as i32)) == ((1 as i32)))) && (((((*(flash_data)).cmn_attr).request_id) > ((0 as u64)))))) && ((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) != 0)) {
                    is_off_needed = ((1 as i32)) != 0;
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_flush_request\0".as_ptr()) as *const u8), (238 as i32), ((b"FLASH_ALL: Turn off the flash for req %llu\0".as_ptr()) as *const u8), ((*(flash_data)).cmn_attr).request_id);
 };
}
 };
                }
                ((*(flash_data)).cmn_attr).request_id = (0 as u64);
                ((*(flash_data)).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
                ((*(flash_data)).cmn_attr).count = (0 as u32);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((j) as isize)) = (0 as u32);
                    }
                }
            }
        }
        cam_flash_pmic_flush_nrt(fctrl);
    } else {
        if ((((r#type) == ((((1 as i32)) as u32)))) && (((req_id) != ((0 as u64))))) {
            frame_offset = (({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
            flash_data = (((((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frame_offset) as isize))) as *mut cam_flash_frame_setting);
            if (((((*(flash_data)).opcode) as i32)) == ((1 as i32))) {
                is_off_needed = ((1 as i32)) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_flush_request\0".as_ptr()) as *const u8), (260 as i32), ((b"FLASH_REQ: Turn off the flash for req %llu\0".as_ptr()) as *const u8), ((*(flash_data)).cmn_attr).request_id);
 };
}
 };
            }
            ((*(flash_data)).cmn_attr).request_id = (0 as u64);
            ((*(flash_data)).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
            ((*(flash_data)).cmn_attr).count = (0 as u32);
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_3; }
                    (*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                }
            }
        } else {
            if ((((r#type) == ((((1 as i32)) as u32)))) && (((req_id) == ((0 as u64))))) {
                cam_flash_pmic_flush_nrt(fctrl);
            } else {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_flush_request\0".as_ptr()) as *const u8), (273 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if is_off_needed {
        cam_flash_off(fctrl);
    }
    return rc;
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_i2c_flush_request(mut fctrl: *mut cam_flash_ctrl, mut r#type: u32, mut req_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut cancel_req_id_found: u32 = (0 as u32);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_flush_request\0".as_ptr()) as *const u8), (292 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((r#type) == ((((1 as i32)) as u32)))) && (((req_id) == ((0 as u64))))) {
        cam_flash_i2c_flush_nrt(fctrl);
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                i2c_set = ((((((*(fctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
                if ((((r#type) == ((((1 as i32)) as u32)))) && ((((((*(i2c_set)).request_id) as u64)) != (req_id)))) {
                    continue '__kf_loop_1;
                }
                if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                    rc = delete_request(i2c_set);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_flush_request\0".as_ptr()) as *const u8), (314 as i32), ((b"delete request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                    }
                    if ((r#type) == ((((1 as i32)) as u32))) {
                        cancel_req_id_found = (((1 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    if ((((((r#type) == ((((1 as i32)) as u32)))) && (((req_id) != ((0 as u64)))))) && ((!((cancel_req_id_found) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_flush_request\0".as_ptr()) as *const u8), (328 as i32), ((b"Flush request id:%lld not found in the pending list\0".as_ptr()) as *const u8), req_id);
 };
}
 };
    }
    return rc;
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_flush_request(mut flush: *mut cam_req_mgr_flush_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    '__lbl_end: {
        rc = (0 as i32);
        fctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
        fctrl = ((cam_get_device_priv((*(flush)).dev_hdl)) as *mut cam_flash_ctrl);
        if (!(!(fctrl).is_null())) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_flush_request\0".as_ptr()) as *const u8), (340 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
        if (((*(fctrl)).flash_state) == ((0 as u32))) {
            break '__lbl_end;
        }
        if (((*(flush)).r#type) == ((0 as u32))) {
            (*(fctrl)).last_flush_req = (((*(flush)).req_id) as u32);
            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_flush_request\0".as_ptr()) as *const u8), (351 as i32), ((b"last reqest to flush is %lld\0".as_ptr()) as *const u8), (*(flush)).req_id);
 };
}
 };
            rc = ((((*(fctrl)).func_tbl).flush_req).unwrap_unchecked())(fctrl, (0 as u32), (0 as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_flush_request\0".as_ptr()) as *const u8), (354 as i32), ((b"FLUSH_TYPE_ALL failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_end;
            }
        } else {
            if (((*(flush)).r#type) == ((((1 as i32)) as u32))) {
                rc = ((((*(fctrl)).func_tbl).flush_req).unwrap_unchecked())(fctrl, (((1 as i32)) as u32), (*(flush)).req_id);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_flush_request\0".as_ptr()) as *const u8), (361 as i32), ((b"FLUSH_REQ failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 370
unsafe extern "C" fn cam_flash_ops(mut flash_ctrl: *mut cam_flash_ctrl, mut flash_data: *mut cam_flash_frame_setting, mut op: u32) -> i32 {
    let mut curr: u32 = (0 as u32);
    let mut max_current: u32 = (0 as u32);
    let mut soc_private: *mut cam_flash_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_private_soc);
    let mut i: i32 = (0 as i32);
    if (((!(!(flash_ctrl).is_null()))) || ((!(!(flash_data).is_null())))) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (378 as i32), ((b"Fctrl or Data NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = ((((*(flash_ctrl)).soc_info).soc_private) as *mut cam_flash_private_soc);
    if ((((op) == ((((2 as i32)) as u32)))) || (((op) == ((((5 as i32)) as u32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(flash_ctrl)).torch_num_sources))) { break '__kf_loop_1; }
                if !((*((((&raw mut (*(flash_ctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))).is_null() {
                    max_current = (*((((&raw mut (*(soc_private)).torch_max_current)) as *mut u32)).wrapping_offset((i) as isize));
                    if (((*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize))) <= (max_current)) {
                        curr = (*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize));
                    } else {
                        curr = max_current;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (399 as i32), ((b"Led_Torch[%d]: Current: %d\0".as_ptr()) as *const u8), i, curr);
 };
}
 };
                cam_res_mgr_led_trigger_event((*((((&raw mut (*(flash_ctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), curr);
            }
        }
    } else {
        if ((((op) == ((((3 as i32)) as u32)))) || (((op) == ((((4 as i32)) as u32))))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(flash_ctrl)).flash_num_sources))) { break '__kf_loop_2; }
                    if !((*((((&raw mut (*(flash_ctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))).is_null() {
                        max_current = (*((((&raw mut (*(soc_private)).flash_max_current)) as *mut u32)).wrapping_offset((i) as isize));
                        if (((*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize))) <= (max_current)) {
                            curr = (*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize));
                        } else {
                            curr = max_current;
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (415 as i32), ((b"LED_Flash[%d]: Current: %d\0".as_ptr()) as *const u8), i, curr);
 };
}
 };
                    cam_res_mgr_led_trigger_event((*((((&raw mut (*(flash_ctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), curr);
                }
            }
        } else {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (420 as i32), ((b"Wrong Operation: %d\0".as_ptr()) as *const u8), op);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if !((*(flash_ctrl)).switch_trigger).is_null() {
        let mut rc: i32 = (0 as i32);
        if ((op) == ((((4 as i32)) as u32))) {
            let mut param: flash_led_param = core::mem::zeroed::<flash_led_param>();
            (param).off_time_ms = (*(flash_data)).flash_active_time_ms;
            (param).on_time_ms = (*(flash_data)).flash_on_wait_time_ms;
            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (436 as i32), ((b"Precise flash_on time: %u, Precise flash_off time: %u\0".as_ptr()) as *const u8), (param).on_time_ms, (param).off_time_ms);
 };
}
 };
            rc = qti_flash_led_set_param((*(flash_ctrl)).switch_trigger, param);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (442 as i32), ((b"LED set param fail rc= %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
        } else {
            if ((op) == ((((5 as i32)) as u32))) {
                let mut param: flash_led_param = core::mem::zeroed::<flash_led_param>();
                (param).off_time_ms = (*(flash_data)).flash_active_time_ms;
                (param).on_time_ms = (*(flash_data)).flash_on_wait_time_ms;
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (455 as i32), ((b"LowPrecise flash_on time: %u, Precise flash_off time: %u\0".as_ptr()) as *const u8), (param).on_time_ms, (param).off_time_ms);
 };
}
 };
                rc = qti_flash_led_set_param((*(flash_ctrl)).switch_trigger, param);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_ops\0".as_ptr()) as *const u8), (461 as i32), ((b"LowPrecise LED set param fail rc= %d, but process go on\0".as_ptr()) as *const u8), rc);
 };
                    rc = (0 as i32);
                }
            }
        }
        cam_res_mgr_led_trigger_event((*(flash_ctrl)).switch_trigger, (((1 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_off(mut flash_ctrl: *mut cam_flash_ctrl) -> i32 {
    if (!(!(flash_ctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_off\0".as_ptr()) as *const u8), (486 as i32), ((b"Flash control Null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_off\0".as_ptr()) as *const u8), (489 as i32), ((b"Flash OFF Triggered\0".as_ptr()) as *const u8));
 };
}
 };
    if !((*(flash_ctrl)).switch_trigger).is_null() {
        cam_res_mgr_led_trigger_event((*(flash_ctrl)).switch_trigger, (0 as u32));
    }
    return (0 as i32);
}

// source line 496
unsafe extern "C" fn cam_flash_low(mut flash_ctrl: *mut cam_flash_ctrl, mut flash_data: *mut cam_flash_frame_setting) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!(!(flash_data).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_low\0".as_ptr()) as *const u8), (503 as i32), ((b"Flash Data Null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(flash_ctrl)).flash_num_sources))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(flash_ctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))).is_null() {
                cam_res_mgr_led_trigger_event((*((((&raw mut (*(flash_ctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), (0 as u32));
            }
        }
    }
    rc = cam_flash_ops(flash_ctrl, flash_data, (((2 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_low\0".as_ptr()) as *const u8), (516 as i32), ((b"Fire Torch failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 521
unsafe extern "C" fn cam_flash_high(mut flash_ctrl: *mut cam_flash_ctrl, mut flash_data: *mut cam_flash_frame_setting) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!(!(flash_data).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_high\0".as_ptr()) as *const u8), (528 as i32), ((b"Flash Data Null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(flash_ctrl)).torch_num_sources))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(flash_ctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))).is_null() {
                cam_res_mgr_led_trigger_event((*((((&raw mut (*(flash_ctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), (0 as u32));
            }
        }
    }
    rc = cam_flash_ops(flash_ctrl, flash_data, (((3 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_high\0".as_ptr()) as *const u8), (541 as i32), ((b"Fire Flash Failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 546
unsafe extern "C" fn cam_flash_duration(mut fctrl: *mut cam_flash_ctrl, mut flash_data: *mut cam_flash_frame_setting) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!(!(flash_data).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_duration\0".as_ptr()) as *const u8), (552 as i32), ((b"Flash Data NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fctrl)).torch_num_sources))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(fctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))).is_null() {
                cam_res_mgr_led_trigger_event((*((((&raw mut (*(fctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), (0 as u32));
            }
        }
    }
    rc = cam_flash_ops(fctrl, flash_data, (((4 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_duration\0".as_ptr()) as *const u8), (565 as i32), ((b"Fire PreciseFlash Failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 578
unsafe extern "C" fn cam_flash_low_duration(mut fctrl: *mut cam_flash_ctrl, mut flash_data: *mut cam_flash_frame_setting) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!(!(flash_data).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_low_duration\0".as_ptr()) as *const u8), (584 as i32), ((b"Flash Data NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fctrl)).flash_num_sources))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(fctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))).is_null() {
                cam_res_mgr_led_trigger_event((*((((&raw mut (*(fctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), (0 as u32));
            }
        }
    }
    rc = cam_flash_ops(fctrl, flash_data, (((5 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_low_duration\0".as_ptr()) as *const u8), (597 as i32), ((b"Fire LowPreciseFlash Failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 603
unsafe extern "C" fn cam_flash_i2c_delete_req(mut fctrl: *mut cam_flash_ctrl, mut req_id: u64) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut top: u64 = (0 as u64);
    let mut del_req_id: u64 = (0 as u64);
    if ((req_id) != ((0 as u64))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                if ((((((req_id) >= (((((*(((*(fctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).request_id) as u64)))) && (((top) < (((((*(((*(fctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).request_id) as u64)))))) && (((((*(((*(fctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))))) {
                    del_req_id = top;
                    top = ((((*(((*(fctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).request_id) as u64);
                }
            }
        }
        if ((top) < (req_id)) {
            if (((((({ let __a: u64 = top; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_sub({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) >= ((((16 as i32)) as u64)))) || ((((({ let __a: u64 = top; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_sub({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) <= (((((16 as i32)).wrapping_neg()) as u64))))) {
                del_req_id = req_id;
            }
        }
        if (!((del_req_id) != 0)) {
            return rc;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_delete_req\0".as_ptr()) as *const u8), (634 as i32), ((b"top: %llu, del_req_id:%llu\0".as_ptr()) as *const u8), top, del_req_id);
 };
}
 };
    }
    cam_flash_i2c_flush_nrt(fctrl);
    return (0 as i32);
}

// source line 642
unsafe extern "C" fn cam_flash_pmic_delete_req(mut fctrl: *mut cam_flash_ctrl, mut req_id: u64) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut flash_data: *mut cam_flash_frame_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_frame_setting);
    let mut top: u64 = (0 as u64);
    let mut del_req_id: u64 = (0 as u64);
    let mut frame_offset: i32 = (0 as i32);
    if ((req_id) != ((0 as u64))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                flash_data = (((((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((i) as isize))) as *mut cam_flash_frame_setting);
                if ((((req_id) >= (((*(flash_data)).cmn_attr).request_id))) && (((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) == ((1 as i32))))) {
                    if ((top) < (((*(flash_data)).cmn_attr).request_id)) {
                        del_req_id = top;
                        top = ((*(flash_data)).cmn_attr).request_id;
                    } else {
                        if ((((top) > (((*(flash_data)).cmn_attr).request_id))) && (((del_req_id) < (((*(flash_data)).cmn_attr).request_id)))) {
                            del_req_id = ((*(flash_data)).cmn_attr).request_id;
                        }
                    }
                }
            }
        }
        if ((top) < (req_id)) {
            if (((((({ let __a: u64 = top; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_sub({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) >= ((((16 as i32)) as u64)))) || ((((({ let __a: u64 = top; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_sub({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) <= (((((16 as i32)).wrapping_neg()) as u64))))) {
                del_req_id = req_id;
            }
        }
        if (!((del_req_id) != 0)) {
            return (0 as i32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_delete_req\0".as_ptr()) as *const u8), (681 as i32), ((b"top: %llu, del_req_id:%llu\0".as_ptr()) as *const u8), top, del_req_id);
 };
}
 };
    }
    frame_offset = (({ let __a: u64 = del_req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    flash_data = (((((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frame_offset) as isize))) as *mut cam_flash_frame_setting);
    ((*(flash_data)).cmn_attr).request_id = (0 as u64);
    ((*(flash_data)).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
    ((*(flash_data)).cmn_attr).count = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 697
unsafe extern "C" fn cam_flash_slaveInfo_pkt_parser(mut fctrl: *mut cam_flash_ctrl, mut cmd_buf: *mut u32, mut len: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i2c_info: *mut cam_cmd_i2c_info = ((cmd_buf) as *mut cam_cmd_i2c_info);
    if ((len) < ((8u64))) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (704 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(fctrl)).io_master_info).master_type) == ((1 as i32))) {
        (*(((*(fctrl)).io_master_info).cci_client)).cci_i2c_master = (*(fctrl)).cci_i2c_master;
        (*(((*(fctrl)).io_master_info).cci_client)).i2c_freq_mode = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as u32);
        (*(((*(fctrl)).io_master_info).cci_client)).sid = ((((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) >> (((1 as i32)) as u32))) as u16);
        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (715 as i32), ((b"Slave addr: 0x%x Freq Mode: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as i32));
 };
}
 };
    } else {
        if ((((*(fctrl)).io_master_info).master_type) == ((2 as i32))) {
            if (!(!(((*(fctrl)).io_master_info).qup_client).is_null())) {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (718 as i32), ((b"io_master_info.qup_client is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*((*(((*(fctrl)).io_master_info).qup_client)).i2c_client)).addr = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) as u16);
            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (723 as i32), ((b"Slave addr: 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32));
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (726 as i32), ((b"Invalid Master type: %d\0".as_ptr()) as *const u8), ((*(fctrl)).io_master_info).master_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_i2c_apply_setting(mut fctrl: *mut cam_flash_ctrl, mut req_id: u64) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut frame_offset: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if ((req_id) == ((0 as u64))) {
        if (((((*(fctrl)).i2c_data).init_settings).is_settings_valid) == ((1 as i32))) {
            {
                i2c_list = { {
}
((((((((*((((&raw mut (((*(fctrl)).i2c_data).init_settings).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(fctrl)).i2c_data).init_settings).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    rc = cam_sensor_util_i2c_apply_setting((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                    if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(fctrl)).io_master_info).master_type) == ((1 as i32))))) {
                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_i2c_apply_setting\0".as_ptr()) as *const u8), (752 as i32), ((b"CCI HW is in reset mode: Reapplying Init settings\0".as_ptr()) as *const u8));
 };
                        usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                        rc = cam_sensor_util_i2c_apply_setting((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                    }
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_apply_setting\0".as_ptr()) as *const u8), (761 as i32), ((b"Failed to apply init settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                }
            }
        }
        if (((((*(fctrl)).i2c_data).config_settings).is_settings_valid) == ((1 as i32))) {
            {
                i2c_list = { {
}
((((((((*((((&raw mut (((*(fctrl)).i2c_data).config_settings).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(fctrl)).i2c_data).config_settings).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    rc = cam_sensor_util_i2c_apply_setting((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_apply_setting\0".as_ptr()) as *const u8), (775 as i32), ((b"Failed to apply NRT settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                }
            }
        }
    } else {
        frame_offset = (({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
        i2c_set = ((((((*(fctrl)).i2c_data).per_frame).wrapping_offset((frame_offset) as isize))) as *mut i2c_settings_array);
        if (((((*(i2c_set)).is_settings_valid) == ((1 as i32)))) && ((((((*(i2c_set)).request_id) as u64)) == (req_id)))) {
            {
                i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_set)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_set)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    rc = cam_sensor_util_i2c_apply_setting((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_apply_setting\0".as_ptr()) as *const u8), (792 as i32), ((b"Failed to apply settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                }
            }
        }
    }
    cam_flash_i2c_delete_req(fctrl, req_id);
    return rc;
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_pmic_apply_setting(mut fctrl: *mut cam_flash_ctrl, mut req_id: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut frame_offset: i32 = 0 as i32;
    let mut num_iterations: u16 = 0 as u16;
    let mut flash_data: *mut cam_flash_frame_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_frame_setting);
    '__lbl_apply_setting_err: {
        '__lbl_nrt_del_req: {
            rc = (0 as i32);
            i = (0 as i32);
            frame_offset = (0 as i32);
            flash_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_frame_setting);
            if ((req_id) == ((0 as u64))) {
                if (((((((*(fctrl)).nrt_info).cmn_attr).cmd_type) as i32)) == ((16 as i32))) {
                    flash_data = (((&raw mut (*(fctrl)).nrt_info)) as *mut cam_flash_frame_setting);
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (817 as i32), ((b"FLASH_INIT_FIRE req_id: %u flash_opcode: %d\0".as_ptr()) as *const u8), req_id, (((*(flash_data)).opcode) as i32));
 };
}
 };
                    if (((((*(flash_data)).opcode) as i32)) == ((3 as i32))) {
                        if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (825 as i32), ((b"Wrong state :Prev state: %d\0".as_ptr()) as *const u8), (*(fctrl)).flash_state);
 };
                        }
                        rc = cam_flash_high(fctrl, flash_data);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (831 as i32), ((b"FLASH ON failed : %d\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    if (((((*(flash_data)).opcode) as i32)) == ((2 as i32))) {
                        if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (839 as i32), ((b"Wrong state :Prev state: %d\0".as_ptr()) as *const u8), (*(fctrl)).flash_state);
 };
                        }
                        rc = cam_flash_low(fctrl, flash_data);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (845 as i32), ((b"TORCH ON failed : %d\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    if (((((*(flash_data)).opcode) as i32)) == ((5 as i32))) {
                        if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (854 as i32), ((b"Wrong state :Prev state: %d\0".as_ptr()) as *const u8), (*(fctrl)).flash_state);
 };
                        }
                        rc = cam_flash_low_duration(fctrl, flash_data);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (859 as i32), ((b"DURATION TORCH ON failed : %d\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    if (((((*(flash_data)).opcode) as i32)) == ((1 as i32))) {
                        rc = cam_flash_off(fctrl);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (868 as i32), ((b"LED OFF FAILED: %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                    }
                } else {
                    if (((((((*(fctrl)).nrt_info).cmn_attr).cmd_type) as i32)) == ((14 as i32))) {
                        flash_data = (((&raw mut (*(fctrl)).nrt_info)) as *mut cam_flash_frame_setting);
                        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (877 as i32), ((b"FLASH_WIDGET req_id: %u flash_opcode: %d\0".as_ptr()) as *const u8), req_id, (((*(flash_data)).opcode) as i32));
 };
}
 };
                        if (((((*(flash_data)).opcode) as i32)) == ((2 as i32))) {
                            rc = cam_flash_low(fctrl, flash_data);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (885 as i32), ((b"Torch ON failed : %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_nrt_del_req;
                            }
                        } else {
                            if (((((*(flash_data)).opcode) as i32)) == ((5 as i32))) {
                                rc = cam_flash_low_duration(fctrl, flash_data);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (895 as i32), ((b"Duration torch ON failed : %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_nrt_del_req;
                                }
                            } else {
                                if (((((*(flash_data)).opcode) as i32)) == ((1 as i32))) {
                                    rc = cam_flash_off(fctrl);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (905 as i32), ((b"LED off failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                    }
                                }
                            }
                        }
                    } else {
                        if (((((((*(fctrl)).nrt_info).cmn_attr).cmd_type) as i32)) == ((12 as i32))) {
                            flash_data = (((&raw mut (*(fctrl)).nrt_info)) as *mut cam_flash_frame_setting);
                            if (((*(fctrl)).flash_state) != ((((3 as i32)) as u32))) {
                                rc = cam_flash_off(fctrl);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (915 as i32), ((b"Flash off failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_nrt_del_req;
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (919 as i32), ((b"FLASH_RER req_id: %u\0".as_ptr()) as *const u8), req_id);
 };
}
 };
                            num_iterations = (*(flash_data)).num_iterations;
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (((num_iterations) as i32)))) { break '__kf_loop_1; }
                                    if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                                        rc = cam_flash_low(fctrl, flash_data);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (929 as i32), ((b"Fire Torch Failed\0".as_ptr()) as *const u8));
 };
                                            break '__lbl_nrt_del_req;
                                        }
                                        usleep_range((((((((*(flash_data)).led_on_delay_ms) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(flash_data)).led_on_delay_ms) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((100 as i32)))) as u64));
                                    }
                                    rc = cam_flash_off(fctrl);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (942 as i32), ((b"Flash off failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                        continue '__kf_loop_1;
                                    }
                                    (*(fctrl)).flash_state = (((3 as i32)) as u32);
                                    usleep_range((((((((*(flash_data)).led_off_delay_ms) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(flash_data)).led_off_delay_ms) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((100 as i32)))) as u64));
                                }
                            }
                        }
                    }
                }
            } else {
                frame_offset = (({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
                flash_data = (((((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frame_offset) as isize))) as *mut cam_flash_frame_setting);
                { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (955 as i32), ((b"FLASH_RT req_id: %u flash_opcode: %d\0".as_ptr()) as *const u8), req_id, (((*(flash_data)).opcode) as i32));
 };
}
 };
                if (((((((((*(flash_data)).opcode) as i32)) == ((3 as i32)))) && ((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) != 0))) && (((((*(flash_data)).cmn_attr).request_id) == (req_id)))) {
                    if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                        rc = cam_flash_high(fctrl, flash_data);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (966 as i32), ((b"Flash ON failed: rc= %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_apply_setting_err;
                        }
                    }
                } else {
                    if (((((((((*(flash_data)).opcode) as i32)) == ((2 as i32)))) && ((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) != 0))) && (((((*(flash_data)).cmn_attr).request_id) == (req_id)))) {
                        if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                            rc = cam_flash_low(fctrl, flash_data);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (980 as i32), ((b"Torch ON failed: rc= %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_apply_setting_err;
                            }
                        }
                    } else {
                        if (((((((((*(flash_data)).opcode) as i32)) == ((1 as i32)))) && ((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) != 0))) && (((((*(flash_data)).cmn_attr).request_id) == (req_id)))) {
                            rc = cam_flash_off(fctrl);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (990 as i32), ((b"Flash off failed %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_apply_setting_err;
                            }
                        } else {
                            if (((((((((*(flash_data)).opcode) as i32)) == ((4 as i32)))) && ((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) != 0))) && (((((*(flash_data)).cmn_attr).request_id) == (req_id)))) {
                                if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                                    rc = cam_flash_duration(fctrl, flash_data);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (1002 as i32), ((b"PreciaseFlash op failed:%d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_apply_setting_err;
                                    }
                                }
                            } else {
                                if (((((((((*(flash_data)).opcode) as i32)) == ((5 as i32)))) && ((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) != 0))) && (((((*(flash_data)).cmn_attr).request_id) == (req_id)))) {
                                    if (((*(fctrl)).flash_state) == ((((3 as i32)) as u32))) {
                                        rc = cam_flash_low_duration(fctrl, flash_data);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (1016 as i32), ((b"PreciaseFlash op failed:%d\0".as_ptr()) as *const u8), rc);
 };
                                            break '__lbl_apply_setting_err;
                                        }
                                    }
                                } else {
                                    if (((((*(flash_data)).opcode) as i32)) == ((127 as i32))) {
                                        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (1022 as i32), ((b"NOP Packet\0".as_ptr()) as *const u8));
 };
}
 };
                                    } else {
                                        rc = ((22 as i32)).wrapping_neg();
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_apply_setting\0".as_ptr()) as *const u8), (1026 as i32), ((b"Invalid opcode: %d req_id: %llu\0".as_ptr()) as *const u8), (((*(flash_data)).opcode) as i32), req_id);
 };
                                        break '__lbl_apply_setting_err;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } // label: nrt_del_req
        cam_flash_pmic_delete_req(fctrl, req_id);
    } // label: apply_setting_err
    return rc;
    0 as i32
}

// source line 1037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_i2c_pkt_parser(mut fctrl: *mut cam_flash_ctrl, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut generic_ptr: u64 = 0 as u64;
    let mut total_cmd_buf_in_bytes: u32 = 0 as u32;
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut frm_offset: u32 = 0 as u32;
    let mut len_of_buffer: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut flash_init: *mut cam_flash_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_init);
    let mut cmn_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut ioctl_ctrl: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut add_req: cam_req_mgr_add_request = core::mem::zeroed::<cam_req_mgr_add_request>();
    let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    '__lbl_put_ref: {
        '__lbl_end: {
            '__lbl_update_req_mgr: {
                rc = (0 as i32);
                i = (0 as i32);
                total_cmd_buf_in_bytes = (0 as u32);
                cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                frm_offset = (0 as u32);
                flash_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_init);
                cmn_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
                ioctl_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
                csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
                i2c_reg_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
                if (((!(!(fctrl).is_null()))) || ((!(!(arg).is_null())))) {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1059 as i32), ((b"fctrl/arg is NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                ioctl_ctrl = ((arg) as *mut cam_control);
                if (copy_from_user((((((&raw mut (config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (((((*(ioctl_ctrl)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (24u64))) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1067 as i32), ((b"Copy cmd handle from user failed\0".as_ptr()) as *const u8));
 };
                    return ((14 as i32)).wrapping_neg();
                }
                rc = cam_mem_get_cpu_buf((((config).packet_handle) as i32), (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buffer))) as *mut u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1074 as i32), ((b"Failed in getting the packet : %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                remain_len = len_of_buffer;
                if (((((64u64)) > (len_of_buffer))) || ((((config).offset) >= (((len_of_buffer).wrapping_sub((64u64))))))) {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1083 as i32), ((b"Inval cam_packet strut size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), len_of_buffer);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_put_ref;
                }
                { let __old = remain_len; let __nv = __old.wrapping_sub((config).offset); remain_len = __nv; __nv };
                csl_packet_u = ((((generic_ptr).wrapping_add((config).offset))) as *mut cam_packet);
                rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1094 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_put_ref;
                }
                if ((((((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) != ((0 as u32)))) && (((((*(csl_packet)).header).request_id) <= ((((*(fctrl)).last_flush_req) as u64)))))) && ((((*(fctrl)).last_flush_req) != ((0 as u32))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1104 as i32), ((b"reject request %lld, last request to flush %lld\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, (*(fctrl)).last_flush_req);
 };
}
 };
                    rc = ((53 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if ((((*(csl_packet)).header).request_id) > ((((*(fctrl)).last_flush_req) as u64))) {
                    (*(fctrl)).last_flush_req = (0 as u32);
                }
                match ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) as i128) {
                    0 => '__kf_sw_1: {
                        {
                            offset = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).cmd_buf_offset) as isize)) as *mut u32);
                            cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                            {
                                i = (1 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as u32)) < ((*(csl_packet)).num_cmd_buf))) { break '__kf_loop_2; }
                                    rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1123 as i32), ((b"Invalid cmd desc\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_end;
                                    }
                                    total_cmd_buf_in_bytes = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                                    if (!((total_cmd_buf_in_bytes) != 0)) {
                                        continue '__kf_loop_2;
                                    }
                                    rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buffer))) as *mut u64));
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1133 as i32), ((b"Failed to get cpu buf\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_end;
                                    }
                                    cmd_buf = ((generic_ptr) as *mut u32);
                                    if (!(!(cmd_buf).is_null())) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1138 as i32), ((b"invalid cmd buf\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                        break '__lbl_end;
                                    }
                                    if ((((len_of_buffer) < ((8u64)))) || (((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) > (((len_of_buffer).wrapping_sub((8u64))))))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1148 as i32), ((b"invalid cmd buf length\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                        break '__lbl_end;
                                    }
                                    remain_len = ((len_of_buffer).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)));
                                    { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                    cmn_hdr = ((cmd_buf) as *mut common_header);
                                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1160 as i32), ((b"command Type: %d,Total: %d\0".as_ptr()) as *const u8), (((*(cmn_hdr)).cmd_type) as i32), total_cmd_buf_in_bytes);
 };
}
 };
                                    match (((((*(cmn_hdr)).cmd_type) as i32)) as i128) {
                                        10 => '__kf_sw_3: {
                                            if ((len_of_buffer) < ((8u64))) {
                                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1165 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                                                rc = ((22 as i32)).wrapping_neg();
                                                break '__kf_sw_3;
                                            }
                                            flash_init = ((cmd_buf) as *mut cam_flash_init);
                                            (*(fctrl)).flash_type = ((core::ptr::read_unaligned(((&raw mut (*(flash_init)).flash_type)) as *const u32)) as u8);
                                            break '__kf_sw_3;
                                        },
                                        4 => '__kf_sw_3: {
                                            rc = cam_flash_slaveInfo_pkt_parser(fctrl, cmd_buf, remain_len);
                                            if ((rc) < ((0 as i32))) {
                                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1179 as i32), ((b"Failed parsing slave info: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                                break '__kf_sw_3;
                                            }
                                            break '__kf_sw_3;
                                        },
                                        2 | 3 => '__kf_sw_3: {
                                            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1186 as i32), ((b"Received power settings\0".as_ptr()) as *const u8));
 };
}
 };
                                            rc = cam_sensor_update_power_settings(((cmd_buf) as *mut core::ffi::c_void), total_cmd_buf_in_bytes, (((&raw mut (*(fctrl)).power_info)) as *mut cam_sensor_power_ctrl_t), remain_len);
                                            if (rc) != 0 {
                                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1193 as i32), ((b"Failed update power settings\0".as_ptr()) as *const u8));
 };
                                                break '__kf_sw_3;
                                            }
                                            break '__kf_sw_3;
                                        },
                                        _ => '__kf_sw_3: {
                                            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1199 as i32), ((b"Received initSettings\0".as_ptr()) as *const u8));
 };
}
 };
                                            i2c_reg_settings = (((&raw mut ((*(fctrl)).i2c_data).init_settings)) as *mut i2c_settings_array);
                                            (*(i2c_reg_settings)).request_id = (0 as i64);
                                            (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                                            rc = cam_sensor_i2c_command_parser((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                                            if ((rc) < ((0 as i32))) {
                                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1211 as i32), ((b"pkt parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                                break '__kf_sw_3;
                                            }
                                            break '__kf_sw_3;
                                        },
                                    }
                                    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                    if (rc) != 0 {
                                        break '__lbl_end;
                                    }
                                }
                            }
                            power_info = (((&raw mut (*(fctrl)).power_info)) as *mut cam_sensor_power_ctrl_t);
                            if (!(!(power_info).is_null())) {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1223 as i32), ((b"Power_info is NULL\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            rc = msm_camera_fill_vreg_params((((&raw mut (*(fctrl)).soc_info)) as *mut cam_hw_soc_info), (*(power_info)).power_setting, (*(power_info)).power_setting_size);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1235 as i32), ((b"failed to fill vreg params for power up rc:%d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                            rc = msm_camera_fill_vreg_params((((&raw mut (*(fctrl)).soc_info)) as *mut cam_hw_soc_info), (*(power_info)).power_down_setting, (*(power_info)).power_down_setting_size);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1247 as i32), ((b"failed to fill vreg params power down rc:%d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                            rc = ((((*(fctrl)).func_tbl).power_ops).unwrap_unchecked())(fctrl, ((1 as i32)) != 0);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1254 as i32), ((b"Enable Regulator Failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                            rc = ((((*(fctrl)).func_tbl).apply_setting).unwrap_unchecked())(fctrl, (0 as u64));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1260 as i32), ((b"cannot apply settings rc = %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                            (*(fctrl)).flash_state = (((2 as i32)) as u32);
                            break '__kf_sw_1;
                        }
                    },
                    1 => '__kf_sw_1: {
                        {
                            offset = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).cmd_buf_offset) as isize)) as *mut u32);
                            frm_offset = (({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
                            i2c_reg_settings = ((((((*(fctrl)).i2c_data).per_frame).wrapping_offset((frm_offset) as isize))) as *mut i2c_settings_array);
                            if (((*(i2c_reg_settings)).is_settings_valid) == ((1 as i32))) {
                                (*(i2c_reg_settings)).request_id = (0 as i64);
                                (*(i2c_reg_settings)).is_settings_valid = (0 as i32);
                                break '__lbl_update_req_mgr;
                            }
                            (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                            (*(i2c_reg_settings)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                            cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                            rc = cam_sensor_i2c_command_parser((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1289 as i32), ((b"Failed in parsing i2c packets\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            break '__kf_sw_1;
                        }
                    },
                    2 => '__kf_sw_1: {
                        {
                            offset = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).cmd_buf_offset) as isize)) as *mut u32);
                            i2c_reg_settings = (((&raw mut ((*(fctrl)).i2c_data).config_settings)) as *mut i2c_settings_array);
                            if (((*(i2c_reg_settings)).is_settings_valid) == ((1 as i32))) {
                                (*(i2c_reg_settings)).request_id = (0 as i64);
                                (*(i2c_reg_settings)).is_settings_valid = (0 as i32);
                                rc = delete_request(i2c_reg_settings);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1307 as i32), ((b"Failed in Deleting the err: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_end;
                                }
                            }
                            (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                            (*(i2c_reg_settings)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                            cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                            rc = cam_sensor_i2c_command_parser((((&raw mut (*(fctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1320 as i32), ((b"Failed in parsing i2c NRT packets\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            rc = ((((*(fctrl)).func_tbl).apply_setting).unwrap_unchecked())(fctrl, (0 as u64));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1326 as i32), ((b"Apply setting failed: %d\0".as_ptr()) as *const u8), rc);
 };
                            }
                            break '__lbl_end;
                        }
                    },
                    127 => '__kf_sw_1: {
                        {
                            if (((((*(fctrl)).flash_state) == ((0 as u32)))) || ((((*(fctrl)).flash_state) == ((((1 as i32)) as u32))))) {
                                { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1333 as i32), ((b"Rxed NOP packets without linking\0".as_ptr()) as *const u8));
 };
                                frm_offset = (({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
                                ((*(((*(fctrl)).i2c_data).per_frame).wrapping_offset((frm_offset) as isize))).is_settings_valid = (0 as i32);
                                break '__lbl_end;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1342 as i32), ((b"NOP Packet is Received: req_id: %u\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
}
 };
                            break '__lbl_update_req_mgr;
                        }
                    },
                    _ => '__kf_sw_1: {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1347 as i32), ((b"Wrong Opcode : %d\0".as_ptr()) as *const u8), ((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32))));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    },
                }
            } // label: update_req_mgr
            if ((((((((*(csl_packet)).header).op_code) & ((((1048575 as i32)) as u32)))) == ((((127 as i32)) as u32)))) || (((((((*(csl_packet)).header).op_code) & ((((1048575 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                memset((((((&raw mut (add_req))) as *mut cam_req_mgr_add_request)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                (add_req).link_hdl = ((*(fctrl)).bridge_intf).link_hdl;
                (add_req).req_id = ((*(csl_packet)).header).request_id;
                (add_req).dev_hdl = ((*(fctrl)).bridge_intf).device_hdl;
                if ((((((*(csl_packet)).header).op_code) & ((((1048575 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                    (add_req).trigger_eof = ((1 as i32)) != 0;
                    (add_req).skip_at_sof = (((1 as i32)) as u32);
                }
                if ((!(((*(fctrl)).bridge_intf).crm_cb).is_null()) && (((*(((*(fctrl)).bridge_intf).crm_cb)).add_req).is_some())) {
                    rc = (((*(((*(fctrl)).bridge_intf).crm_cb)).add_req).unwrap_unchecked())((((&raw mut (add_req))) as *mut cam_req_mgr_add_request));
                    if (rc) != 0 {
                        if ((rc) == (((53 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1374 as i32), ((b"Failed in adding request: %llu to request manager, it has been flushed\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
                        } else {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1378 as i32), ((b"Failed in adding request: %llu to request manager\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
                        }
                        break '__lbl_end;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_pkt_parser\0".as_ptr()) as *const u8), (1383 as i32), ((b"add req %lld to req_mgr, trigger_eof %d\0".as_ptr()) as *const u8), (add_req).req_id, (((add_req).trigger_eof) as i32));
 };
}
 };
                }
            }
        } // label: end
        cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    } // label: put_ref
    cam_mem_put_cpu_buf((((config).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 1394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_pmic_pkt_parser(mut fctrl: *mut cam_flash_ctrl, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut generic_ptr: u64 = 0 as u64;
    let mut cmd_buf_ptr: u64 = 0 as u64;
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut frm_offset: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut len_of_buffer: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut ioctl_ctrl: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut cmn_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut add_req: cam_req_mgr_add_request = core::mem::zeroed::<cam_req_mgr_add_request>();
    let mut cam_flash_info: *mut cam_flash_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_init);
    let mut flash_rer_info: *mut cam_flash_set_rer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_rer);
    let mut flash_rer_info_u: *mut cam_flash_set_rer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_rer);
    let mut flash_operation_info: *mut cam_flash_set_on_off = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_on_off);
    let mut flash_operation_info_u: *mut cam_flash_set_on_off = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_on_off);
    let mut flash_query_info: *mut cam_flash_query_curr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_query_curr);
    let mut flash_data: *mut cam_flash_frame_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_frame_setting);
    let mut soc_private: *mut cam_flash_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_private_soc);
    let mut query_curr_ma: i32 = 0 as i32;
    '__lbl_put_ref: {
        '__lbl_end: {
            rc = (0 as i32);
            i = (0 as i32);
            cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            frm_offset = (0 as u32);
            ioctl_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
            csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
            add_req = { let mut __init: cam_req_mgr_add_request = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
            cam_flash_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_init);
            flash_rer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_rer);
            flash_rer_info_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_rer);
            flash_operation_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_on_off);
            flash_operation_info_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_set_on_off);
            flash_query_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_query_curr);
            flash_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_frame_setting);
            soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_private_soc);
            if (((!(!(fctrl).is_null()))) || ((!(!(arg).is_null())))) {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1421 as i32), ((b"fctrl/arg is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            soc_private = ((((*(fctrl)).soc_info).soc_private) as *mut cam_flash_private_soc);
            ioctl_ctrl = ((arg) as *mut cam_control);
            if (copy_from_user((((((&raw mut (config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(ioctl_ctrl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1434 as i32), ((b"Copy cmd handle from user failed\0".as_ptr()) as *const u8));
 };
                rc = ((14 as i32)).wrapping_neg();
                return rc;
            }
            rc = cam_mem_get_cpu_buf((((config).packet_handle) as i32), (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buffer))) as *mut u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1442 as i32), ((b"Failed in getting the packet: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            remain_len = len_of_buffer;
            if (((((64u64)) > (len_of_buffer))) || ((((config).offset) >= (((len_of_buffer).wrapping_sub((64u64))))))) {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1452 as i32), ((b"Inval cam_packet strut size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), len_of_buffer);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_ref;
            }
            { let __old = remain_len; let __nv = __old.wrapping_sub((config).offset); remain_len = __nv; __nv };
            csl_packet_u = ((((generic_ptr).wrapping_add((config).offset))) as *mut cam_packet);
            rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1462 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_put_ref;
            }
            if ((((((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) != ((0 as u32)))) && (((((*(csl_packet)).header).request_id) <= ((((*(fctrl)).last_flush_req) as u64)))))) && ((((*(fctrl)).last_flush_req) != ((0 as u32))))) {
                { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1472 as i32), ((b"reject request %lld, last request to flush %d\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, (*(fctrl)).last_flush_req);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((((*(csl_packet)).header).request_id) > ((((*(fctrl)).last_flush_req) as u64))) {
                (*(fctrl)).last_flush_req = (0 as u32);
            }
            match ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) as i128) {
                0 => '__kf_sw_1: {
                    {
                        offset = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).cmd_buf_offset) as isize)) as *mut u32);
                        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                        rc = cam_mem_get_cpu_buf((*(cmd_desc)).mem_handle, (((&raw mut (cmd_buf_ptr))) as *mut u64), (((&raw mut (len_of_buffer))) as *mut u64));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1489 as i32), ((b"Fail in get buffer: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        if ((((len_of_buffer) < ((8u64)))) || ((((((*(cmd_desc)).offset) as u64)) > (((len_of_buffer).wrapping_sub((8u64))))))) {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1495 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                            break '__lbl_end;
                        }
                        remain_len = ((len_of_buffer).wrapping_sub((((*(cmd_desc)).offset) as u64)));
                        cmd_buf = (((((cmd_buf_ptr) as *mut u8)).wrapping_offset(((*(cmd_desc)).offset) as isize)) as *mut u32);
                        cam_flash_info = ((cmd_buf) as *mut cam_flash_init);
                        match ((((core::ptr::read_unaligned(((&raw mut (*(cam_flash_info)).cmd_type)) as *const u8)) as i32)) as i128) {
                            10 => '__kf_sw_2: {
                                {
                                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1507 as i32), ((b"INIT_INFO CMD CALLED\0".as_ptr()) as *const u8));
 };
}
 };
                                    (((*(fctrl)).flash_init_setting).cmn_attr).request_id = (0 as u64);
                                    (((*(fctrl)).flash_init_setting).cmn_attr).is_settings_valid = ((1 as i32)) != 0;
                                    (*(fctrl)).flash_type = ((core::ptr::read_unaligned(((&raw mut (*(cam_flash_info)).flash_type)) as *const u32)) as u8);
                                    (*(fctrl)).is_regulator_enabled = ((0 as i32)) != 0;
                                    (((*(fctrl)).nrt_info).cmn_attr).cmd_type = (((10 as i32)) as u8);
                                    (*(fctrl)).flash_state = (((2 as i32)) as u32);
                                    break '__kf_sw_2;
                                }
                            },
                            16 => '__kf_sw_2: {
                                {
                                    { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1522 as i32), ((b"INIT_FIRE Operation for dev_hdl: 0x%x\0".as_ptr()) as *const u8), ((*(fctrl)).bridge_intf).device_hdl);
 };
                                    if ((remain_len) < ((32u64))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1525 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_2;
                                    }
                                    flash_operation_info_u = ((cmd_buf) as *mut cam_flash_set_on_off);
                                    if (!(!(flash_operation_info_u).is_null())) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1534 as i32), ((b"flash_operation_info Null\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_2;
                                    }
                                    count = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info_u)).count)) as *const u32);
                                    rc = cam_common_mem_kdup((((((&raw mut (flash_operation_info))) as *mut *mut cam_flash_set_on_off)) as *mut *mut core::ffi::c_void), ((flash_operation_info_u) as *mut core::ffi::c_void), (32u64));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1544 as i32), ((b"Alloc and copy flash operation info failed\0".as_ptr()) as *const u8));
 };
                                        break '__kf_sw_2;
                                    }
                                    if ((count) != (core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1550 as i32), ((b"Count changed: userspace: %d, kernel: %d\0".as_ptr()) as *const u8), count, core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_2;
                                    }
                                    if ((core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32)) > ((((2 as i32)) as u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1558 as i32), ((b"led count out of limit\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_2;
                                    }
                                    (((*(fctrl)).nrt_info).cmn_attr).count = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32);
                                    (((*(fctrl)).nrt_info).cmn_attr).request_id = (0 as u64);
                                    ((*(fctrl)).nrt_info).opcode = ((core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).opcode)) as *const u8)) as i8);
                                    (((*(fctrl)).nrt_info).cmn_attr).cmd_type = (((16 as i32)) as u8);
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_3: bool = true;
                                        '__kf_loop_3: loop {
                                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32)))) { break '__kf_loop_3; }
                                            (*((((&raw mut ((*(fctrl)).nrt_info).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(flash_operation_info)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize));
                                        }
                                    }
                                    rc = ((((*(fctrl)).func_tbl).apply_setting).unwrap_unchecked())(fctrl, (0 as u64));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1579 as i32), ((b"Apply setting failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                    }
                                    cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                    break '__kf_sw_2;
                                }
                            },
                            _ => '__kf_sw_2: {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1585 as i32), ((b"Wrong cmd_type = %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(cam_flash_info)).cmd_type)) as *const u8)) as i32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__kf_sw_2;
                            },
                        }
                        cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                        break '__kf_sw_1;
                    }
                },
                1 => '__kf_sw_1: {
                    {
                        offset = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).cmd_buf_offset) as isize)) as *mut u32);
                        frm_offset = (({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
                        flash_data = (((((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frm_offset) as isize))) as *mut cam_flash_frame_setting);
                        if ((((((*(flash_data)).cmn_attr).is_settings_valid) as i32)) == ((1 as i32))) {
                            ((*(flash_data)).cmn_attr).request_id = (0 as u64);
                            ((*(flash_data)).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
                            {
                                i = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as u32)) < (((*(flash_data)).cmn_attr).count))) { break '__kf_loop_4; }
                                    (*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                                }
                            }
                        }
                        ((*(flash_data)).cmn_attr).request_id = ((*(csl_packet)).header).request_id;
                        ((*(flash_data)).cmn_attr).is_settings_valid = ((1 as i32)) != 0;
                        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                        rc = cam_mem_get_cpu_buf((*(cmd_desc)).mem_handle, (((&raw mut (cmd_buf_ptr))) as *mut u64), (((&raw mut (len_of_buffer))) as *mut u64));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1614 as i32), ((b"Fail in get buffer: 0x%x\0".as_ptr()) as *const u8), (*(cmd_desc)).mem_handle);
 };
                            break '__lbl_end;
                        }
                        if ((((len_of_buffer) < ((8u64)))) || ((((((*(cmd_desc)).offset) as u64)) > (((len_of_buffer).wrapping_sub((8u64))))))) {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1621 as i32), ((b"not enough buffer\0".as_ptr()) as *const u8));
 };
                            cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        remain_len = ((len_of_buffer).wrapping_sub((((*(cmd_desc)).offset) as u64)));
                        cmd_buf = (((((cmd_buf_ptr) as *mut u8)).wrapping_offset(((*(cmd_desc)).offset) as isize)) as *mut u32);
                        cmn_hdr = ((cmd_buf) as *mut common_header);
                        match (((((*(cmn_hdr)).cmd_type) as i32)) as i128) {
                            11 => '__kf_sw_5: {
                                {
                                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1636 as i32), ((b"CAMERA_SENSOR_FLASH_CMD_TYPE_FIRE cmd called, req:%lld\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
}
 };
                                    if (((((*(fctrl)).flash_state) == ((0 as u32)))) || ((((*(fctrl)).flash_state) == ((((1 as i32)) as u32))))) {
                                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1641 as i32), ((b"Rxed Flash fire ops without linking\0".as_ptr()) as *const u8));
 };
                                        ((*(flash_data)).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_5;
                                    }
                                    if ((remain_len) < ((32u64))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1647 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_5;
                                    }
                                    flash_operation_info_u = ((cmd_buf) as *mut cam_flash_set_on_off);
                                    if (!(!(flash_operation_info_u).is_null())) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1656 as i32), ((b"flash_operation_info Null\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_5;
                                    }
                                    count = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info_u)).count)) as *const u32);
                                    rc = cam_common_mem_kdup((((((&raw mut (flash_operation_info))) as *mut *mut cam_flash_set_on_off)) as *mut *mut core::ffi::c_void), ((flash_operation_info_u) as *mut core::ffi::c_void), (32u64));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1666 as i32), ((b"Alloc and copy flash operation info failed\0".as_ptr()) as *const u8));
 };
                                        break '__kf_sw_5;
                                    }
                                    if ((count) != (core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1672 as i32), ((b"Count changed: userspace: %d, kernel: %d\0".as_ptr()) as *const u8), count, core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_5;
                                    }
                                    if ((core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32)) > ((((2 as i32)) as u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1680 as i32), ((b"led count out of limit\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_5;
                                    }
                                    (*(flash_data)).opcode = ((core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).opcode)) as *const u8)) as i8);
                                    ((*(flash_data)).cmn_attr).count = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32);
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_6: bool = true;
                                        '__kf_loop_6: loop {
                                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32)))) { break '__kf_loop_6; }
                                            (*((((&raw mut (*(flash_data)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(flash_operation_info)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize));
                                        }
                                    }
                                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1695 as i32), ((b"FLASH_CMD_TYPE op:%d, req:%lld\0".as_ptr()) as *const u8), (((*(flash_data)).opcode) as i32), ((*(csl_packet)).header).request_id);
 };
}
 };
                                    if (((((((*(flash_data)).opcode) as i32)) == ((4 as i32)))) || ((((((*(flash_data)).opcode) as i32)) == ((5 as i32))))) {
                                        (*(flash_data)).flash_active_time_ms = { let __a: u64 = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).time_on_duration_ns)) as *const u64); let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                                        (*(flash_data)).flash_on_wait_time_ms = { let __a: u64 = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).led_on_wait_time_ns)) as *const u64); let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                                        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1713 as i32), ((b"PRECISE FLASH: active wait tme:%llu duration: %llu\0".as_ptr()) as *const u8), (*(flash_data)).flash_on_wait_time_ms, (*(flash_data)).flash_active_time_ms);
 };
}
 };
                                    }
                                    cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                    break '__kf_sw_5;
                                }
                            },
                            _ => '__kf_sw_5: {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1720 as i32), ((b"Wrong cmd_type = %d\0".as_ptr()) as *const u8), (((*(cmn_hdr)).cmd_type) as i32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__kf_sw_5;
                            },
                        }
                        cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                        break '__kf_sw_1;
                    }
                },
                2 => '__kf_sw_1: {
                    {
                        offset = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).cmd_buf_offset) as isize)) as *mut u32);
                        (((*(fctrl)).nrt_info).cmn_attr).is_settings_valid = ((1 as i32)) != 0;
                        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                        rc = cam_mem_get_cpu_buf((*(cmd_desc)).mem_handle, (((&raw mut (cmd_buf_ptr))) as *mut u64), (((&raw mut (len_of_buffer))) as *mut u64));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1736 as i32), ((b"Fail in get buffer: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        if ((((len_of_buffer) < ((8u64)))) || ((((((*(cmd_desc)).offset) as u64)) > (((len_of_buffer).wrapping_sub((8u64))))))) {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1743 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                            break '__lbl_end;
                        }
                        remain_len = ((len_of_buffer).wrapping_sub((((*(cmd_desc)).offset) as u64)));
                        cmd_buf = (((((cmd_buf_ptr) as *mut u8)).wrapping_offset(((*(cmd_desc)).offset) as isize)) as *mut u32);
                        cmn_hdr = ((cmd_buf) as *mut common_header);
                        match (((((*(cmn_hdr)).cmd_type) as i32)) as i128) {
                            14 => '__kf_sw_7: {
                                {
                                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1755 as i32), ((b"Widget Flash Operation\0".as_ptr()) as *const u8));
 };
}
 };
                                    if ((remain_len) < ((32u64))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1757 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_7;
                                    }
                                    flash_operation_info_u = ((cmd_buf) as *mut cam_flash_set_on_off);
                                    if (!(!(flash_operation_info_u).is_null())) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1766 as i32), ((b"flash_operation_info Null\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_7;
                                    }
                                    count = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info_u)).count)) as *const u32);
                                    rc = cam_common_mem_kdup((((((&raw mut (flash_operation_info))) as *mut *mut cam_flash_set_on_off)) as *mut *mut core::ffi::c_void), ((flash_operation_info_u) as *mut core::ffi::c_void), (32u64));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1776 as i32), ((b"Alloc and copy flash operation info failed\0".as_ptr()) as *const u8));
 };
                                        break '__kf_sw_7;
                                    }
                                    if ((count) != (core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1782 as i32), ((b"Count changed: userspace: %d, kernel: %d\0".as_ptr()) as *const u8), count, core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_7;
                                    }
                                    if ((core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32)) > ((((2 as i32)) as u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1790 as i32), ((b"led count out of limit\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_7;
                                    }
                                    (((*(fctrl)).nrt_info).cmn_attr).count = core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32);
                                    (((*(fctrl)).nrt_info).cmn_attr).request_id = (0 as u64);
                                    ((*(fctrl)).nrt_info).opcode = ((core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).opcode)) as *const u8)) as i8);
                                    (((*(fctrl)).nrt_info).cmn_attr).cmd_type = (((14 as i32)) as u8);
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_8: bool = true;
                                        '__kf_loop_8: loop {
                                            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(flash_operation_info)).count)) as *const u32)))) { break '__kf_loop_8; }
                                            (*((((&raw mut ((*(fctrl)).nrt_info).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(flash_operation_info)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize));
                                        }
                                    }
                                    rc = ((((*(fctrl)).func_tbl).apply_setting).unwrap_unchecked())(fctrl, (0 as u64));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1811 as i32), ((b"Apply setting failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                    }
                                    cam_common_mem_free(((flash_operation_info) as *mut core::ffi::c_void));
                                    break '__kf_sw_7;
                                }
                            },
                            13 => '__kf_sw_7: {
                                {
                                    query_curr_ma = (0 as i32);
                                    if ((remain_len) < ((8u64))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1820 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_7;
                                    }
                                    flash_query_info = ((cmd_buf) as *mut cam_flash_query_curr);
                                    rc = cam_flash_led_prepare((*(fctrl)).switch_trigger, (((4 as u64)) as i32), (((&raw mut (query_curr_ma))) as *mut i32), (*(soc_private)).is_wled_flash);
                                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1833 as i32), ((b"query_curr_ma = %d\0".as_ptr()) as *const u8), query_curr_ma);
 };
}
 };
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1840 as i32), ((b"Query current failed with rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__kf_sw_7;
                                    }
                                    core::ptr::write_unaligned(((&raw mut (*(flash_query_info)).query_current_ma)) as *mut u32, ((query_curr_ma) as u32));
                                    break '__kf_sw_7;
                                }
                            },
                            12 => '__kf_sw_7: {
                                {
                                    if ((remain_len) < ((24u64))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1848 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_7;
                                    }
                                    flash_rer_info_u = ((cmd_buf) as *mut cam_flash_set_rer);
                                    if (!(!(flash_rer_info_u).is_null())) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1855 as i32), ((b"flash_rer_info Null\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__kf_sw_7;
                                    }
                                    count = core::ptr::read_unaligned(((&raw mut (*(flash_rer_info_u)).count)) as *const u32);
                                    rc = cam_common_mem_kdup((((((&raw mut (flash_rer_info))) as *mut *mut cam_flash_set_rer)) as *mut *mut core::ffi::c_void), ((flash_rer_info_u) as *mut core::ffi::c_void), (24u64));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1866 as i32), ((b"Alloc and copy flash operation info failed\0".as_ptr()) as *const u8));
 };
                                        break '__kf_sw_7;
                                    }
                                    if (!(!(flash_rer_info).is_null())) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1871 as i32), ((b"Memory allocation for flash_rer_info failed\0".as_ptr()) as *const u8));
 };
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__kf_sw_7;
                                    }
                                    if ((count) != (core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).count)) as *const u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1878 as i32), ((b"Count changed: userspace: %d, kernel: %d\0".as_ptr()) as *const u8), count, core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).count)) as *const u32));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_rer_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_7;
                                    }
                                    if ((core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).count)) as *const u32)) > ((((2 as i32)) as u32))) {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1886 as i32), ((b"led count out of limit\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        cam_common_mem_free(((flash_rer_info) as *mut core::ffi::c_void));
                                        break '__kf_sw_7;
                                    }
                                    (((*(fctrl)).nrt_info).cmn_attr).cmd_type = (((12 as i32)) as u8);
                                    ((*(fctrl)).nrt_info).opcode = ((core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).opcode)) as *const u8)) as i8);
                                    (((*(fctrl)).nrt_info).cmn_attr).count = core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).count)) as *const u32);
                                    (((*(fctrl)).nrt_info).cmn_attr).request_id = (0 as u64);
                                    ((*(fctrl)).nrt_info).num_iterations = core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).num_iteration)) as *const u16);
                                    ((*(fctrl)).nrt_info).led_on_delay_ms = ((core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).led_on_delay_ms)) as *const u32)) as u16);
                                    ((*(fctrl)).nrt_info).led_off_delay_ms = ((core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).led_off_delay_ms)) as *const u32)) as u16);
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_9: bool = true;
                                        '__kf_loop_9: loop {
                                            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(flash_rer_info)).count)) as *const u32)))) { break '__kf_loop_9; }
                                            (*((((&raw mut ((*(fctrl)).nrt_info).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(flash_rer_info)).led_current_ma)) as *mut u32)).wrapping_offset((i) as isize));
                                        }
                                    }
                                    rc = ((((*(fctrl)).func_tbl).apply_setting).unwrap_unchecked())(fctrl, (0 as u64));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1911 as i32), ((b"apply_setting failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                    }
                                    cam_common_mem_free(((flash_rer_info) as *mut core::ffi::c_void));
                                    break '__kf_sw_7;
                                }
                            },
                            _ => '__kf_sw_7: {
                                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1917 as i32), ((b"Wrong cmd_type : %d\0".as_ptr()) as *const u8), (((*(cmn_hdr)).cmd_type) as i32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__kf_sw_7;
                            },
                        }
                        cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                        break '__kf_sw_1;
                    }
                },
                127 => '__kf_sw_1: {
                    {
                        frm_offset = (({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
                        if (((((*(fctrl)).flash_state) == ((0 as u32)))) || ((((*(fctrl)).flash_state) == ((((1 as i32)) as u32))))) {
                            { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1931 as i32), ((b"Rxed NOP packets without linking\0".as_ptr()) as *const u8));
 };
                            (((*((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frm_offset) as isize))).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        (((*((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frm_offset) as isize))).cmn_attr).is_settings_valid = ((0 as i32)) != 0;
                        (((*((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frm_offset) as isize))).cmn_attr).request_id = (0 as u64);
                        ((*((((&raw mut (*(fctrl)).per_frame)) as *mut cam_flash_frame_setting)).wrapping_offset((frm_offset) as isize))).opcode = (((127 as i32)) as i8);
                        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1942 as i32), ((b"NOP Packet is Received: req_id: %llu\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
}
 };
                        break '__kf_sw_1;
                    }
                },
                _ => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1947 as i32), ((b"Wrong Opcode : %d\0".as_ptr()) as *const u8), ((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32))));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                },
            }
            if (rc) != 0 {
                break '__lbl_end;
            }
            if ((((((((*(csl_packet)).header).op_code) & ((((1048575 as i32)) as u32)))) == ((((127 as i32)) as u32)))) || (((((((*(csl_packet)).header).op_code) & ((((1048575 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                memset((((((&raw mut (add_req))) as *mut cam_req_mgr_add_request)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                (add_req).link_hdl = ((*(fctrl)).bridge_intf).link_hdl;
                (add_req).req_id = ((*(csl_packet)).header).request_id;
                (add_req).dev_hdl = ((*(fctrl)).bridge_intf).device_hdl;
                if ((((((*(csl_packet)).header).op_code) & ((((1048575 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                    (add_req).trigger_eof = ((1 as i32)) != 0;
                    if (((((*(flash_data)).opcode) as i32)) == ((1 as i32))) {
                        (add_req).skip_at_sof = (((1 as i32)) as u32);
                        (add_req).skip_at_eof = (0 as u32);
                    } else {
                        (add_req).skip_at_sof = (((1 as i32)) as u32);
                        (add_req).skip_at_eof = (0 as u32);
                    }
                }
                if ((!(((*(fctrl)).bridge_intf).crm_cb).is_null()) && (((*(((*(fctrl)).bridge_intf).crm_cb)).add_req).is_some())) {
                    rc = (((*(((*(fctrl)).bridge_intf).crm_cb)).add_req).unwrap_unchecked())((((&raw mut (add_req))) as *mut cam_req_mgr_add_request));
                    if (rc) != 0 {
                        if ((rc) == (((53 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1983 as i32), ((b"Failed in adding request: %llu to request manager, it has been flushed\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
                        } else {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1987 as i32), ((b"Failed in adding request: %llu to request manager\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
                        }
                        break '__lbl_end;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_pmic_pkt_parser\0".as_ptr()) as *const u8), (1992 as i32), ((b"add req %lld to req_mgr, trigger_eof %d\0".as_ptr()) as *const u8), (add_req).req_id, (((add_req).trigger_eof) as i32));
 };
}
 };
                }
            }
        } // label: end
        cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    } // label: put_ref
    cam_mem_put_cpu_buf((((config).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 2003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_publish_dev_info(mut info: *mut cam_req_mgr_device_info) -> i32 {
    let mut fctrl: *mut cam_flash_ctrl = ((cam_get_device_priv((*(info)).dev_hdl)) as *mut cam_flash_ctrl);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_publish_dev_info\0".as_ptr()) as *const u8), (2009 as i32), ((b" Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(info)).dev_id = (((2 as i32)) as u32);
    snprintf((((&raw mut (*(info)).name)) as *mut u8), (256u64), ((b"%s(camera-flash%u)\0".as_ptr()) as *const u8), ((b"cam-flash\0".as_ptr()) as *mut u8), ((*(fctrl)).soc_info).index);
    (*(info)).p_delay = (((1 as i32)) as u32);
    (*(info)).m_delay = (((1 as i32)) as u32);
    (*(info)).trigger = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 2022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_establish_link(mut link: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    if (!(!(link).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    fctrl = ((cam_get_device_priv((*(link)).dev_hdl)) as *mut cam_flash_ctrl);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_establish_link\0".as_ptr()) as *const u8), (2031 as i32), ((b" Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    if ((*(link)).link_enable) != 0 {
        ((*(fctrl)).bridge_intf).link_hdl = (*(link)).link_hdl;
        ((*(fctrl)).bridge_intf).crm_cb = (*(link)).crm_cb;
    } else {
        ((*(fctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(fctrl)).bridge_intf).crm_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    }
    mutex_unlock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 2047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_release_dev(mut fctrl: *mut cam_flash_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((*(fctrl)).bridge_intf).device_hdl) != ((1 as i32))) {
        rc = cam_destroy_device_hdl(((*(fctrl)).bridge_intf).device_hdl);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_release_dev\0".as_ptr()) as *const u8), (2056 as i32), ((b"Failed in destroying device handle rc = %d\0".as_ptr()) as *const u8), rc);
 };
        }
        ((*(fctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
        ((*(fctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(fctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
        (*(fctrl)).last_flush_req = (0 as u32);
    }
    return rc;
}

// source line 2066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_shutdown(mut fctrl: *mut cam_flash_ctrl) {
    let mut rc: i32 = 0 as i32;
    if (((*(fctrl)).flash_state) == ((0 as u32))) {
        return;
    }
    if (((((*(fctrl)).flash_state) == ((((2 as i32)) as u32)))) || ((((*(fctrl)).flash_state) == ((((3 as i32)) as u32))))) {
        ((((*(fctrl)).func_tbl).flush_req).unwrap_unchecked())(fctrl, (0 as u32), (0 as u64));
        rc = cam_flash_off(fctrl);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_shutdown\0".as_ptr()) as *const u8), (2079 as i32), ((b"LED OFF FAILED: %d\0".as_ptr()) as *const u8), rc);
 };
        }
        if (((*(fctrl)).func_tbl).power_ops).is_some() {
            rc = ((((*(fctrl)).func_tbl).power_ops).unwrap_unchecked())(fctrl, ((0 as i32)) != 0);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_shutdown\0".as_ptr()) as *const u8), (2085 as i32), ((b"Power Down Failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
            }
        }
    }
    rc = cam_flash_release_dev(fctrl);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_shutdown\0".as_ptr()) as *const u8), (2091 as i32), ((b"Release failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    (*(fctrl)).flash_state = (0 as u32);
}

// source line 2096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_apply_request(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    if (!(!(apply).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    fctrl = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_flash_ctrl);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_apply_request\0".as_ptr()) as *const u8), (2106 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    rc = ((((*(fctrl)).func_tbl).apply_setting).unwrap_unchecked())(fctrl, (*(apply)).request_id);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_apply_request\0".as_ptr()) as *const u8), (2114 as i32), ((b"apply_setting failed with rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    mutex_unlock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    return rc;
}

