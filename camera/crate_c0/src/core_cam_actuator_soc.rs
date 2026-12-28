// ===========================================================================
// LAYER 1: Module Core Logic — cam_actuator_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_actuator/cam_actuator_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_parse_dt(mut a_ctrl: *mut cam_actuator_ctrl_t, mut dev: *mut device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(a_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_actuator_soc_private = ((((*(a_ctrl)).soc_info).soc_private) as *mut cam_actuator_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut of_parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex), ((b"&(a_ctrl->actuator_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(a_ctrl)).read_buf_lock)) as *mut mutex), ((b"&(a_ctrl->read_buf_lock)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (*(a_ctrl)).read_buf_list)) as *mut list_head));
    rc = cam_soc_util_get_dt_properties(soc_info);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (34 as i32), ((b"parsing common soc dt(rc %d)\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    of_node = (*((*(soc_info)).dev)).of_node;
    rc = ((of_property_read_bool(((of_node) as *const device_node), ((b"i3c-target\0".as_ptr()) as *const u8))) as i32);
    if (rc) != 0 {
        (*(a_ctrl)).is_i3c_device = ((1 as i32)) != 0;
        ((*(a_ctrl)).io_master_info).master_type = (4 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (46 as i32), ((b"I3C Target: %s\0".as_ptr()) as *const u8), (if ((((*(a_ctrl)).is_i3c_device) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if ((((*(a_ctrl)).io_master_info).master_type) == ((1 as i32))) {
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"cci-master\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).cci_i2c_master)) as *mut u32));
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (52 as i32), ((b"cci-master %d, rc %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cci_i2c_master, rc);
 };
}
 };
        if ((((rc) < ((0 as i32)))) || ((((*(a_ctrl)).cci_i2c_master) >= ((((2 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (56 as i32), ((b"Wrong info: rc: %d, dt CCI master:%d\0".as_ptr()) as *const u8), rc, (*(a_ctrl)).cci_i2c_master);
 };
            rc = ((14 as i32)).wrapping_neg();
            return rc;
        }
        of_parent = of_get_parent(((of_node) as *const device_node));
        if ((of_property_read_u32(((of_parent) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).cci_num)) as *mut u32))) < ((0 as i32))) {
            (*(a_ctrl)).cci_num = (0 as u32);
        }
        (*(((*(a_ctrl)).io_master_info).cci_client)).cci_device = (((*(a_ctrl)).cci_num) as u16);
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (67 as i32), ((b"cci-device %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cci_num);
 };
}
 };
    }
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
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (78 as i32), ((b"get failed for regulator %s %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)), rc);
 };
                return rc;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (82 as i32), ((b"get for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
        }
    }
    cam_sensor_utils_parse_pm_ctrl_flag(of_node, (((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master));
    if (!(!((*(soc_info)).gpio_data).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (88 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
}
 };
        rc = (0 as i32);
        return rc;
    }
    if (!(((*((*(soc_info)).gpio_data)).cam_gpio_common_tbl_size) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (94 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_sensor_util_init_gpio_pin_tbl(soc_info, (((&raw mut (*(power_info)).gpio_num_info)) as *mut *mut msm_camera_gpio_num_info));
    if ((((rc) < ((0 as i32)))) || ((!(!((*(power_info)).gpio_num_info).is_null())))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_parse_dt\0".as_ptr()) as *const u8), (101 as i32), ((b"No/Error Actuator GPIOs\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

