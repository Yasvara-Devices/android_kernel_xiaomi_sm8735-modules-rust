// ===========================================================================
// LAYER 1: Module Core Logic — cam_ois_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 22
unsafe extern "C" fn cam_ois_get_dt_data(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(o_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_ois_soc_private = ((((*(o_ctrl)).soc_info).soc_private) as *mut cam_ois_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    of_node = (*((*(soc_info)).dev)).of_node;
    if (!(!(of_node).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (35 as i32), ((b"of_node is NULL, device type %d\0".as_ptr()) as *const u8), (*(o_ctrl)).ois_device_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_soc_util_get_dt_properties(soc_info);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (41 as i32), ((b"cam_soc_util_get_dt_properties rc %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = ((of_property_read_bool(((of_node) as *const device_node), ((b"i3c-target\0".as_ptr()) as *const u8))) as i32);
    if (rc) != 0 {
        (*(o_ctrl)).is_i3c_device = ((1 as i32)) != 0;
        ((*(o_ctrl)).io_master_info).master_type = (4 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (51 as i32), ((b"I3C Target: %s\0".as_ptr()) as *const u8), (if ((((*(o_ctrl)).is_i3c_device) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = devm_regulator_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (61 as i32), ((b"get failed for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                return rc;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (65 as i32), ((b"get for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
        }
    }
    cam_sensor_utils_parse_pm_ctrl_flag(of_node, (((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master));
    if (!(!((*(soc_info)).gpio_data).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (71 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    if (!(((*((*(soc_info)).gpio_data)).cam_gpio_common_tbl_size) != 0)) {
        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (76 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_sensor_util_init_gpio_pin_tbl(soc_info, (((&raw mut (*(power_info)).gpio_num_info)) as *mut *mut msm_camera_gpio_num_info));
    if ((((rc) < ((0 as i32)))) || ((!(!((*(power_info)).gpio_num_info).is_null())))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (83 as i32), ((b"No/Error OIS GPIOs\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_2; }
            (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = devm_clk_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            if __kforge_is_err((((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (92 as i32), ((b"get failed for %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                rc = ((2 as i32)).wrapping_neg();
                return rc;
            } else {
                if (!(!((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_get_dt_data\0".as_ptr()) as *const u8), (97 as i32), ((b"%s handle is NULL skip get\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    continue '__kf_loop_2;
                }
            }
        }
    }
    return rc;
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_driver_soc_init(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(o_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut of_parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (!(!((*(soc_info)).dev).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_soc_init\0".as_ptr()) as *const u8), (118 as i32), ((b"soc_info is not initialized\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    of_node = (*((*(soc_info)).dev)).of_node;
    if (!(!(of_node).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_soc_init\0".as_ptr()) as *const u8), (124 as i32), ((b"dev.of_node NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(o_ctrl)).ois_device_type) == ((((1 as i32)) as u32))) {
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"cci-master\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).cci_i2c_master)) as *mut u32));
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_driver_soc_init\0".as_ptr()) as *const u8), (132 as i32), ((b"failed rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
            return rc;
        }
        of_parent = of_get_parent(((of_node) as *const device_node));
        if ((of_property_read_u32(((of_parent) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).cci_num)) as *mut u32))) < ((0 as i32))) {
            (*(o_ctrl)).cci_num = (0 as u32);
        }
        (*(((*(o_ctrl)).io_master_info).cci_client)).cci_device = (((*(o_ctrl)).cci_num) as u16);
        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_driver_soc_init\0".as_ptr()) as *const u8), (143 as i32), ((b"cci-device %d\0".as_ptr()) as *const u8), (*(o_ctrl)).cci_num, rc);
 };
}
 };
    }
    rc = cam_ois_get_dt_data(o_ctrl);
    if ((rc) < ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_driver_soc_init\0".as_ptr()) as *const u8), (148 as i32), ((b"failed: ois get dt data rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    }
    memset((((((&raw mut (*(o_ctrl)).fw_info)) as *mut cam_cmd_ois_fw_info)) as *mut core::ffi::c_void), (0 as i32), (224u64));
    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_init_data).list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_calib_data).list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_fwinit_data).list_head)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).list_head)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).list_head)) as *mut list_head));
        }
    }
    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_fw_version_data).list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_mode_data).list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_time_data).list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_postinit_data).list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(o_ctrl)).read_buf_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(o_ctrl)).read_buf_lock)) as *mut mutex), ((b"&(o_ctrl->read_buf_lock)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return rc;
}

