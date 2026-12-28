// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor/cam_sensor_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 17
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_get_sub_module_index(mut of_node: *mut device_node, mut s_info: *mut cam_sensor_board_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut src_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut sensor_info: *mut cam_sensor_board_info = s_info;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(sensor_info)).subdev_id)) as *mut i32)).wrapping_offset((i) as isize)) = ((1 as i32)).wrapping_neg();
        }
    }
    src_node = of_parse_phandle(((of_node) as *const device_node), ((b"actuator-src\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(src_node).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (32 as i32), ((b"src_node NULL\0".as_ptr()) as *const u8));
 };
}
 };
    } else {
        rc = of_property_read_u32(((src_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (35 as i32), ((b"actuator cell index %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (37 as i32), ((b"failed %d\0".as_ptr()) as *const u8), rc);
 };
            of_node_put(src_node);
            return rc;
        }
        (*((((&raw mut (*(sensor_info)).subdev_id)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = ((val) as i32);
        of_node_put(src_node);
    }
    src_node = of_parse_phandle(((of_node) as *const device_node), ((b"ois-src\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(src_node).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (47 as i32), ((b"src_node NULL\0".as_ptr()) as *const u8));
 };
}
 };
    } else {
        rc = of_property_read_u32(((src_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (50 as i32), ((b" ois cell index %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (52 as i32), ((b"failed %d\0".as_ptr()) as *const u8), rc);
 };
            of_node_put(src_node);
            return rc;
        }
        (*((((&raw mut (*(sensor_info)).subdev_id)) as *mut i32)).wrapping_offset(((6 as i32)) as isize)) = ((val) as i32);
        of_node_put(src_node);
    }
    src_node = of_parse_phandle(((of_node) as *const device_node), ((b"eeprom-src\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(src_node).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (62 as i32), ((b"eeprom src_node NULL\0".as_ptr()) as *const u8));
 };
}
 };
    } else {
        rc = of_property_read_u32(((src_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (65 as i32), ((b"eeprom cell index %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (67 as i32), ((b"failed %d\0".as_ptr()) as *const u8), rc);
 };
            of_node_put(src_node);
            return rc;
        }
        (*((((&raw mut (*(sensor_info)).subdev_id)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = ((val) as i32);
        of_node_put(src_node);
    }
    src_node = of_parse_phandle(((of_node) as *const device_node), ((b"led-flash-src\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(src_node).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (77 as i32), ((b" src_node NULL\0".as_ptr()) as *const u8));
 };
}
 };
    } else {
        rc = of_property_read_u32(((src_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (80 as i32), ((b"led flash cell index %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (82 as i32), ((b"failed %d\0".as_ptr()) as *const u8), rc);
 };
            of_node_put(src_node);
            return rc;
        }
        (*((((&raw mut (*(sensor_info)).subdev_id)) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = ((val) as i32);
        of_node_put(src_node);
    }
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"csiphy-sd-index\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_get_sub_module_index\0".as_ptr()) as *const u8), (92 as i32), ((b"paring the dt node for csiphy rc %d\0".as_ptr()) as *const u8), rc);
 };
    } else {
        (*((((&raw mut (*(sensor_info)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize)) = ((val) as i32);
    }
    return rc;
}

// source line 99
unsafe extern "C" fn cam_sensor_init_bus_params(mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_init_bus_params\0".as_ptr()) as *const u8), (104 as i32), ((b"failed: invalid params s_ctrl %pK\0".as_ptr()) as *const u8), s_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_init_bus_params\0".as_ptr()) as *const u8), (109 as i32), ((b"master_type: %d\0".as_ptr()) as *const u8), ((*(s_ctrl)).io_master_info).master_type);
 };
}
 };
    if ((((*(s_ctrl)).io_master_info).master_type) == ((1 as i32))) {
        ((*(s_ctrl)).io_master_info).cci_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((40u64), (3264 as u32), ((b"cam_sensor_init_bus_params\0".as_ptr()) as *const u8), (113 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_cci_client);
        if (!(!(((*(s_ctrl)).io_master_info).cci_client).is_null())) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_init_bus_params\0".as_ptr()) as *const u8), (115 as i32), ((b"Memory allocation failed\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
    } else {
        if ((((*(s_ctrl)).io_master_info).master_type) == ((2 as i32))) {
            if (!(!(((*(s_ctrl)).io_master_info).qup_client).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
        } else {
            if ((((*(s_ctrl)).io_master_info).master_type) == ((4 as i32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_init_bus_params\0".as_ptr()) as *const u8), (122 as i32), ((b"I3C Master Type\0".as_ptr()) as *const u8));
 };
}
 };
            } else {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_init_bus_params\0".as_ptr()) as *const u8), (126 as i32), ((b"Invalid master / Master type Not supported : %d\0".as_ptr()) as *const u8), ((*(s_ctrl)).io_master_info).master_type);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 133
unsafe extern "C" fn cam_sensor_driver_get_dt_data(mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sensordata: *mut cam_sensor_board_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_board_info);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut of_parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_FREE_SENSOR_DATA: {
        rc = (0 as i32);
        i = (0 as i32);
        sensordata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_board_info);
        of_node = (*(s_ctrl)).of_node;
        of_parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
        (*(s_ctrl)).sensordata = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((200u64), (3264 as u32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (142 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((200u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((200u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_board_info);
        if (!(!((*(s_ctrl)).sensordata).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        sensordata = (*(s_ctrl)).sensordata;
        rc = cam_soc_util_get_dt_properties(soc_info);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (150 as i32), ((b"Failed to read DT properties rc %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_FREE_SENSOR_DATA;
        }
        rc = cam_sensor_util_init_gpio_pin_tbl(soc_info, (((&raw mut ((*(sensordata)).power_info).gpio_num_info)) as *mut *mut msm_camera_gpio_num_info));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (157 as i32), ((b"Failed to read gpios %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_FREE_SENSOR_DATA;
        }
        (*(s_ctrl)).id = (*(soc_info)).index;
        if (((*(s_ctrl)).id) >= ((((16 as i32)) as u32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (165 as i32), ((b"Failed invalid cell_id %d\0".as_ptr()) as *const u8), (*(s_ctrl)).id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_FREE_SENSOR_DATA;
        }
        rc = ((of_property_read_bool(((of_node) as *const device_node), ((b"i3c-target\0".as_ptr()) as *const u8))) as i32);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (172 as i32), ((b"I3C Target\0".as_ptr()) as *const u8));
 };
            (*(s_ctrl)).is_i3c_device = ((1 as i32)) != 0;
            ((*(s_ctrl)).io_master_info).master_type = (4 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_1; }
                if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)), ((b"cam_bob\0".as_ptr()) as *const u8))) != 0)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (182 as i32), ((b"i: %d cam_bob\0".as_ptr()) as *const u8), i);
 };
}
 };
                    (*(s_ctrl)).bob_reg_index = i;
                    (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = devm_regulator_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                    if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                        { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (189 as i32), ((b"Regulator: %s get failed\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                        (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                    } else {
                        if (!(of_property_read_bool(((of_node) as *const device_node), ((b"pwm-switch\0".as_ptr()) as *const u8)))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (195 as i32), ((b"No BoB PWM switch param defined\0".as_ptr()) as *const u8));
 };
}
 };
                            (*(s_ctrl)).bob_pwm_switch = ((0 as i32)) != 0;
                        } else {
                            (*(s_ctrl)).bob_pwm_switch = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
        rc = cam_sensor_get_sub_module_index(of_node, sensordata);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (208 as i32), ((b"failed to get sub module index, rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_FREE_SENSOR_DATA;
        }
        rc = cam_sensor_init_bus_params(s_ctrl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (215 as i32), ((b"Failed in Initialize Bus params, rc %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_FREE_SENSOR_DATA;
        }
        if ((((*(s_ctrl)).io_master_info).master_type) == ((1 as i32))) {
            if (of_property_read_u32(((of_node) as *const device_node), ((b"cci-master\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).cci_i2c_master)) as *mut u32))) != 0 {
                (*(s_ctrl)).cci_i2c_master = (0 as u32);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (228 as i32), ((b"cci-master %d\0".as_ptr()) as *const u8), (*(s_ctrl)).cci_i2c_master);
 };
}
 };
            of_parent = of_get_parent(((of_node) as *const device_node));
            if ((of_property_read_u32(((of_parent) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).cci_num)) as *mut u32))) < ((0 as i32))) {
                (*(s_ctrl)).cci_num = (0 as u32);
            }
            (*(((*(s_ctrl)).io_master_info).cci_client)).cci_device = (((*(s_ctrl)).cci_num) as u16);
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (239 as i32), ((b"cci-index %d\0".as_ptr()) as *const u8), (*(s_ctrl)).cci_num);
 };
}
 };
        }
        if ((of_property_read_u32(((of_node) as *const device_node), ((b"sensor-position-pitch\0".as_ptr()) as *const u8), (((((&raw mut (*(sensordata)).pos_pitch)) as *mut i32)) as *mut u32))) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (244 as i32), ((b"Invalid sensor position\0".as_ptr()) as *const u8));
 };
}
 };
            (*(sensordata)).pos_pitch = (360 as i32);
        }
        if ((of_property_read_u32(((of_node) as *const device_node), ((b"sensor-position-roll\0".as_ptr()) as *const u8), (((((&raw mut (*(sensordata)).pos_roll)) as *mut i32)) as *mut u32))) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (249 as i32), ((b"Invalid sensor position\0".as_ptr()) as *const u8));
 };
}
 };
            (*(sensordata)).pos_roll = (360 as i32);
        }
        if ((of_property_read_u32(((of_node) as *const device_node), ((b"sensor-position-yaw\0".as_ptr()) as *const u8), (((((&raw mut (*(sensordata)).pos_yaw)) as *mut i32)) as *mut u32))) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (254 as i32), ((b"Invalid sensor position\0".as_ptr()) as *const u8));
 };
}
 };
            (*(sensordata)).pos_yaw = (360 as i32);
        }
        if (of_property_read_u32(((of_node) as *const device_node), ((b"aon-camera-id\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).aon_camera_id)) as *mut u32))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (259 as i32), ((b"cell_idx: %d is not used for AON usecase\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
}
 };
            (*(s_ctrl)).aon_camera_id = (((255 as i32)) as u32);
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (266 as i32), ((b"AON Sensor detected in cell_idx: %d aon_camera_id: %d phy_index: %d\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(s_ctrl)).aon_camera_id, (*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize)));
 };
}
 };
            if (((((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) == ((2 as i32)))) && ((((*(s_ctrl)).aon_camera_id) != ((((1 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (270 as i32), ((b"Incorrect AON camera id for cphy_index %d\0".as_ptr()) as *const u8), (*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize)));
 };
                (*(s_ctrl)).aon_camera_id = (((255 as i32)) as u32);
            }
            if (((((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) == ((4 as i32)))) && ((((*(s_ctrl)).aon_camera_id) != ((0 as u32))))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (276 as i32), ((b"Incorrect AON camera id for cphy_index %d\0".as_ptr()) as *const u8), (*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize)));
 };
                (*(s_ctrl)).aon_camera_id = (((255 as i32)) as u32);
            }
        }
        rc = cam_sensor_util_aon_registration((((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as u32), (*(s_ctrl)).aon_camera_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (285 as i32), ((b"Aon registration failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_FREE_SENSOR_DATA;
        }
        if (!(of_property_read_bool(((of_node) as *const device_node), ((b"hw-no-ops\0".as_ptr()) as *const u8)))) {
            (*(s_ctrl)).hw_no_ops = ((0 as i32)) != 0;
        } else {
            (*(s_ctrl)).hw_no_ops = ((1 as i32)) != 0;
        }
        cam_sensor_utils_parse_pm_ctrl_flag(of_node, (((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master));
        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_get_dt_data\0".as_ptr()) as *const u8), (299 as i32), ((b"master: %d (1-CCI, 2-I2C, 3-SPI, 4-I3C) pm_ctrl_client_enable: %d\0".as_ptr()) as *const u8), ((*(s_ctrl)).io_master_info).master_type, (if (!(!(((*(s_ctrl)).io_master_info).qup_client).is_null())) { (0 as i32) } else { (((*(((*(s_ctrl)).io_master_info).qup_client)).pm_ctrl_client_enable) as i32) }));
 };
        return rc;
    } // label: FREE_SENSOR_DATA
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sensordata) as *const core::ffi::c_void)); } } else { { kvfree(((sensordata) as *const core::ffi::c_void)); } });
    (*(s_ctrl)).sensordata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_board_info);
    return rc;
    0 as i32
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_parse_dt(mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    rc = cam_sensor_driver_get_dt_data(s_ctrl);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_parse_dt\0".as_ptr()) as *const u8), (318 as i32), ((b"Failed to get dt data rc %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex), ((b"&(s_ctrl->cam_sensor_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_power_sync_mutex(((*(s_ctrl)).io_master_info).cci_client, (((*(s_ctrl)).cci_i2c_master) as i32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(s_ctrl)).read_buf_lock)) as *mut mutex), ((b"&(s_ctrl->read_buf_lock)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (*(s_ctrl)).read_buf_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = devm_clk_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            if __kforge_is_err((((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_parse_dt\0".as_ptr()) as *const u8), (334 as i32), ((b"get failed for %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                rc = ((2 as i32)).wrapping_neg();
                return rc;
            } else {
                if (!(!((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_parse_dt\0".as_ptr()) as *const u8), (339 as i32), ((b"%s handle is NULL skip get\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    continue '__kf_loop_1;
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_2; }
            (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = devm_regulator_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_parse_dt\0".as_ptr()) as *const u8), (351 as i32), ((b"get failed for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                return rc;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_parse_dt\0".as_ptr()) as *const u8), (355 as i32), ((b"get for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
        }
    }
    return rc;
}

