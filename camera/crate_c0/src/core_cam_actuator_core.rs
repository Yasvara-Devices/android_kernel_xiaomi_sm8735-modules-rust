// ===========================================================================
// LAYER 1: Module Core Logic — cam_actuator_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_actuator/cam_actuator_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t108_trace_cam_apply_req"]
    fn trace_cam_apply_req(entity: *const u8, id: u32, req_id: u64, link_hdl: i32);
    #[link_name = "__kabi_wrap_camera_c0_t108_trace_cam_i2c_write_log_event"]
    fn trace_cam_i2c_write_log_event(flag_name: *const u8, device_name: *const u8, req_id: u64, j: i32, w_r_status: *const u8, reg_addr: u32, reg_data: u32);
}

// source line 19
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_construct_default_power_setting(mut power_info: *mut cam_sensor_power_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_power_settings: {
        rc = (0 as i32);
        (*(power_info)).power_setting_size = (((1 as i32)) as u16);
        (*(power_info)).power_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_actuator_construct_default_power_setting\0".as_ptr()) as *const u8), (27 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).seq_type = (((4 as i32)) as u32);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).seq_val = (((3 as i32)) as u16);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).config_val = (((1 as i32)) as i64);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).delay = (((2 as i32)) as u16);
        (*(power_info)).power_down_setting_size = (((1 as i32)) as u16);
        (*(power_info)).power_down_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_actuator_construct_default_power_setting\0".as_ptr()) as *const u8), (39 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).seq_type = (((4 as i32)) as u32);
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).seq_val = (((3 as i32)) as u16);
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).config_val = (0 as i64);
        return rc;
    } // label: free_power_settings
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_setting_size = (0 as u16);
    return rc;
    0 as i32
}

// source line 58
unsafe extern "C" fn cam_actuator_power_up(mut a_ctrl: *mut cam_actuator_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_actuator_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut i3c_probe_completion: *mut completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    '__lbl_cci_failure: {
        rc = (0 as i32);
        soc_info = (((&raw mut (*(a_ctrl)).soc_info)) as *mut cam_hw_soc_info);
        i3c_probe_completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
        microsec = (0 as i64);
        ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (70 as i32), ((b"%s start power_up\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).device_name)) as *mut u8));
 };
}
 };
        soc_private = ((((*(a_ctrl)).soc_info).soc_private) as *mut cam_actuator_soc_private);
        power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
        if (((((*(power_info)).power_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting)))) && ((((*(power_info)).power_down_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting))))) {
            { cam_print_log((3 as i32), (13 as i32), (3 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (80 as i32), ((b"Using default power settings\0".as_ptr()) as *const u8));
 };
            rc = cam_actuator_construct_default_power_setting(power_info);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (84 as i32), ((b"Construct default actuator power setting failed.\0".as_ptr()) as *const u8));
 };
                return rc;
            }
        }
        rc = msm_camera_fill_vreg_params((((&raw mut (*(a_ctrl)).soc_info)) as *mut cam_hw_soc_info), (*(power_info)).power_setting, (*(power_info)).power_setting_size);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (96 as i32), ((b"failed to fill vreg params for power up rc:%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        rc = msm_camera_fill_vreg_params((((&raw mut (*(a_ctrl)).soc_info)) as *mut cam_hw_soc_info), (*(power_info)).power_down_setting, (*(power_info)).power_down_setting_size);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (107 as i32), ((b"failed to fill vreg params power down rc:%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        (*(power_info)).dev = (*(soc_info)).dev;
        if ((((*(a_ctrl)).io_master_info).master_type) == ((4 as i32))) {
            i3c_probe_completion = cam_actuator_get_i3c_completion(((*(a_ctrl)).soc_info).index);
        }
        rc = cam_sensor_core_power_up(power_info, soc_info, i3c_probe_completion);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (119 as i32), ((b"failed in actuator power up rc %d\0".as_ptr()) as *const u8), rc);
 };
            cam_hw_notify_v4l2_error_event(((b"cam-actuator\0".as_ptr()) as *mut u8), ((a_ctrl) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((3 as i32)) as u32), (*(power_info)).fail_type);
            return rc;
        }
        rc = camera_io_init((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (129 as i32), ((b"cci init failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_cci_failure;
        }
        ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
        { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (137 as i32), ((b"%s end power_up, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).device_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
        return rc;
    } // label: cci_failure
    if (cam_sensor_util_power_down(power_info, soc_info)) != 0 {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_up\0".as_ptr()) as *const u8), (143 as i32), ((b"Power down failure\0".as_ptr()) as *const u8));
 };
    }
    return rc;
    0 as i32
}

// source line 148
unsafe extern "C" fn cam_actuator_power_down(mut a_ctrl: *mut cam_actuator_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(a_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_actuator_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_actuator_power_down\0".as_ptr()) as *const u8), (159 as i32), ((b"%s start power_down\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).device_name)) as *mut u8));
 };
}
 };
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_down\0".as_ptr()) as *const u8), (163 as i32), ((b"failed: a_ctrl %pK\0".as_ptr()) as *const u8), a_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = ((((*(a_ctrl)).soc_info).soc_private) as *mut cam_actuator_soc_private);
    power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    soc_info = (((&raw mut (*(a_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    if (!(!(power_info).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_down\0".as_ptr()) as *const u8), (173 as i32), ((b"failed: power_info %pK\0".as_ptr()) as *const u8), power_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_sensor_util_power_down(power_info, soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_power_down\0".as_ptr()) as *const u8), (178 as i32), ((b"power down the core is failed:%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    camera_io_release((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master));
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_actuator_power_down\0".as_ptr()) as *const u8), (188 as i32), ((b"%s end power_down, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).device_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
    return rc;
}

// source line 194
unsafe extern "C" fn cam_actuator_i2c_modes_util(mut io_master_info: *mut camera_io_master, mut i2c_list: *mut i2c_settings_list) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    if (((*(i2c_list)).op_code) == ((0 as u32))) {
        rc = camera_io_dev_write(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_modes_util\0".as_ptr()) as *const u8), (207 as i32), ((b"Failed to random write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    } else {
        if (((*(i2c_list)).op_code) == ((((2 as i32)) as u32))) {
            rc = camera_io_dev_write_continuous(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((2 as i32)) as u8));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_modes_util\0".as_ptr()) as *const u8), (218 as i32), ((b"Failed to seq write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
        } else {
            if (((*(i2c_list)).op_code) == ((((1 as i32)) as u32))) {
                rc = camera_io_dev_write_continuous(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((1 as i32)) as u8));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_modes_util\0".as_ptr()) as *const u8), (229 as i32), ((b"Failed to burst write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            } else {
                if (((*(i2c_list)).op_code) == ((((5 as i32)) as u32))) {
                    size = ((*(i2c_list)).i2c_settings).size;
                    {
                        i = (0 as u32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (size))) { break '__kf_loop_1; }
                            rc = camera_io_dev_poll(io_master_info, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u16), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).data_mask, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_modes_util\0".as_ptr()) as *const u8), (245 as i32), ((b"i2c poll apply setting Fail: %d\0".as_ptr()) as *const u8), rc);
 };
                                return rc;
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_slaveInfo_pkt_parser(mut a_ctrl: *mut cam_actuator_ctrl_t, mut cmd_buf: *mut u32, mut len: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i2c_info: *mut cam_cmd_i2c_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_info);
    if (((((!(!(a_ctrl).is_null()))) || ((!(!(cmd_buf).is_null()))))) || (((len) < ((8u64))))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (261 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    i2c_info = ((cmd_buf) as *mut cam_cmd_i2c_info);
    if ((((*(a_ctrl)).io_master_info).master_type) == ((1 as i32))) {
        (*(((*(a_ctrl)).io_master_info).cci_client)).cci_i2c_master = (*(a_ctrl)).cci_i2c_master;
        (*(((*(a_ctrl)).io_master_info).cci_client)).i2c_freq_mode = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as u32);
        (*(((*(a_ctrl)).io_master_info).cci_client)).sid = ((((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) >> (((1 as i32)) as u32))) as u16);
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (274 as i32), ((b"Slave addr: 0x%x Freq Mode: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as i32));
 };
}
 };
    } else {
        if ((((((*(a_ctrl)).io_master_info).master_type) == ((2 as i32)))) && (((((*(a_ctrl)).io_master_info).qup_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client))))) {
            (*((*(((*(a_ctrl)).io_master_info).qup_client)).i2c_client)).addr = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) as u16);
            { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (278 as i32), ((b"Slave addr: 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32));
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (281 as i32), ((b"Invalid Master type: %d\0".as_ptr()) as *const u8), ((*(a_ctrl)).io_master_info).master_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_apply_settings(mut a_ctrl: *mut cam_actuator_ctrl_t, mut i2c_set: *mut i2c_settings_array) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    if ((((a_ctrl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t)))) || (((i2c_set) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_apply_settings\0".as_ptr()) as *const u8), (296 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(i2c_set)).is_settings_valid) != ((1 as i32))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_apply_settings\0".as_ptr()) as *const u8), (301 as i32), ((b" Invalid settings\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_set)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_set)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            match (((*(i2c_list)).op_code) as i128) {
                0 | 1 | 2 => '__kf_sw_2: {
                    {
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_3; }
                                trace_cam_i2c_write_log_event(((b"[ACTUATORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(a_ctrl)).device_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"WRITE\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                3 | 4 => '__kf_sw_2: {
                    {
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_4; }
                                trace_cam_i2c_write_log_event(((b"[ACTUATORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(a_ctrl)).device_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"READ\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                5 => '__kf_sw_2: {
                    {
                        {
                            j = (0 as i32);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_5; }
                                trace_cam_i2c_write_log_event(((b"[ACTUATORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(a_ctrl)).device_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"POLL\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            rc = cam_actuator_i2c_modes_util((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_apply_settings\0".as_ptr()) as *const u8), (346 as i32), ((b"Failed to apply settings: %d\0".as_ptr()) as *const u8), rc);
 };
                cam_hw_notify_v4l2_error_event(((b"cam-actuator\0".as_ptr()) as *mut u8), ((a_ctrl) as *mut core::ffi::c_void), (0 as u32), (((4 as i32)) as u32), cam_hw_get_cci_ops(i2c_list));
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_apply_settings\0".as_ptr()) as *const u8), (354 as i32), ((b"Success:request ID: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id);
 };
}
 };
            }
        }
    }
    return rc;
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_apply_request(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut request_id: i32 = 0 as i32;
    let mut del_req_id: i32 = 0 as i32;
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    '__lbl_release_mutex: {
        rc = (0 as i32);
        a_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
        i2c_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
        if (!(!(apply).is_null())) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_apply_request\0".as_ptr()) as *const u8), (368 as i32), ((b"Invalid Input Args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        a_ctrl = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_actuator_ctrl_t);
        if (!(!(a_ctrl).is_null())) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_apply_request\0".as_ptr()) as *const u8), (375 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        request_id = (({ let __a: u64 = (*(apply)).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
        trace_cam_apply_req(((b"Actuator\0".as_ptr()) as *const u8), ((*(a_ctrl)).soc_info).index, (*(apply)).request_id, (*(apply)).link_hdl);
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_apply_request\0".as_ptr()) as *const u8), (382 as i32), ((b"Request Id: %lld\0".as_ptr()) as *const u8), (*(apply)).request_id);
 };
}
 };
        mutex_lock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
        if (((((*(apply)).request_id) == (((((*(((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((request_id) as isize))).request_id) as u64)))) && (((((*(((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((request_id) as isize))).is_settings_valid) == ((1 as i32))))) {
            rc = cam_actuator_apply_settings(a_ctrl, ((((((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((request_id) as isize))) as *mut i2c_settings_array));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_apply_request\0".as_ptr()) as *const u8), (393 as i32), ((b"Failed in applying the request: %lld\n\0".as_ptr()) as *const u8), (*(apply)).request_id);
 };
                break '__lbl_release_mutex;
            }
        }
        {
            del_req_id = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = del_req_id; let __nv = (__old).wrapping_add(1); del_req_id = __nv; __old }; }
                if !(((del_req_id) < ((32 as i32)))) { break '__kf_loop_1; }
                i2c_set = ((((((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((del_req_id) as isize))) as *mut i2c_settings_array);
                if (((((*(i2c_set)).is_settings_valid) == ((1 as i32)))) && ((((*(apply)).request_id) > ((((((*(i2c_set)).request_id).wrapping_add((((2 as i32)) as i64)))) as u64))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_apply_request\0".as_ptr()) as *const u8), (403 as i32), ((b"Clean up per frame[%d] = %lld\0".as_ptr()) as *const u8), del_req_id, (*(i2c_set)).request_id);
 };
}
 };
                    (*(i2c_set)).request_id = (0 as i64);
                    rc = delete_request(i2c_set);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_apply_request\0".as_ptr()) as *const u8), (409 as i32), ((b"Fail deleting the req: %d err: %d\n\0".as_ptr()) as *const u8), del_req_id, rc);
 };
                        break '__lbl_release_mutex;
                    }
                }
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_apply_request\0".as_ptr()) as *const u8), (414 as i32), ((b"Req Per frame validation check Finished\0".as_ptr()) as *const u8));
 };
}
 };
    } // label: release_mutex
    mutex_unlock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_establish_link(mut link: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    if (!(!(link).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_establish_link\0".as_ptr()) as *const u8), (427 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    a_ctrl = ((cam_get_device_priv((*(link)).dev_hdl)) as *mut cam_actuator_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_establish_link\0".as_ptr()) as *const u8), (434 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    if ((*(link)).link_enable) != 0 {
        ((*(a_ctrl)).bridge_intf).link_hdl = (*(link)).link_hdl;
        ((*(a_ctrl)).bridge_intf).crm_cb = (*(link)).crm_cb;
    } else {
        ((*(a_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(a_ctrl)).bridge_intf).crm_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    }
    mutex_unlock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 451
unsafe extern "C" fn cam_actuator_update_req_mgr(mut a_ctrl: *mut cam_actuator_ctrl_t, mut csl_packet: *mut cam_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut add_req: cam_req_mgr_add_request = core::mem::zeroed::<cam_req_mgr_add_request>();
    memset((((((&raw mut (add_req))) as *mut cam_req_mgr_add_request)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (add_req).link_hdl = ((*(a_ctrl)).bridge_intf).link_hdl;
    (add_req).req_id = ((*(csl_packet)).header).request_id;
    (add_req).dev_hdl = ((*(a_ctrl)).bridge_intf).device_hdl;
    if ((!(((*(a_ctrl)).bridge_intf).crm_cb).is_null()) && (((*(((*(a_ctrl)).bridge_intf).crm_cb)).add_req).is_some())) {
        rc = (((*(((*(a_ctrl)).bridge_intf).crm_cb)).add_req).unwrap_unchecked())((((&raw mut (add_req))) as *mut cam_req_mgr_add_request));
        if (rc) != 0 {
            if ((rc) == (((53 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (13 as i32), (3 as i32), ((b"cam_actuator_update_req_mgr\0".as_ptr()) as *const u8), (470 as i32), ((b"Adding request: %llu failed: rc: %d, it has been flushed\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, rc);
 };
            } else {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_update_req_mgr\0".as_ptr()) as *const u8), (474 as i32), ((b"Adding request: %llu failed: rc: %d\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, rc);
 };
            }
            return rc;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_update_req_mgr\0".as_ptr()) as *const u8), (478 as i32), ((b"Request Id: %lld added to CRM\0".as_ptr()) as *const u8), (add_req).req_id);
 };
}
 };
    } else {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_update_req_mgr\0".as_ptr()) as *const u8), (481 as i32), ((b"Can't add Request ID: %lld to CRM\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_publish_dev_info(mut info: *mut cam_req_mgr_device_info) -> i32 {
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    if (!(!(info).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_publish_dev_info\0".as_ptr()) as *const u8), (493 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    a_ctrl = ((cam_get_device_priv((*(info)).dev_hdl)) as *mut cam_actuator_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_publish_dev_info\0".as_ptr()) as *const u8), (500 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(info)).dev_id = (((3 as i32)) as u32);
    snprintf((((&raw mut (*(info)).name)) as *mut u8), (256u64), ((b"%s(camera-actuator%u)\0".as_ptr()) as *const u8), ((b"cam-actuator\0".as_ptr()) as *mut u8), ((*(a_ctrl)).soc_info).index);
    (*(info)).p_delay = (((1 as i32)) as u32);
    (*(info)).m_delay = (((1 as i32)) as u32);
    (*(info)).trigger = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_i2c_pkt_parse(mut a_ctrl: *mut cam_actuator_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut total_cmd_buf_in_bytes: u32 = 0 as u32;
    let mut len_of_buff: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut generic_ptr: u64 = 0 as u64;
    let mut generic_pkt_ptr: u64 = 0 as u64;
    let mut cmm_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut ioctl_ctrl: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut i2c_data: *mut i2c_data_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_data_settings);
    let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut soc_private: *mut cam_actuator_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut parklens_power_down: bool = false;
    let mut parklens_state: i32 = 0 as i32;
    let mut qtime_ns: u64 = 0 as u64;
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut i2c_read_settings: i2c_settings_array = core::mem::zeroed::<i2c_settings_array>();
    let mut exit_result: i32 = 0 as i32;
    '__lbl_put_buf: {
        '__lbl_end: {
            rc = (0 as i32);
            i = (0 as i32);
            total_cmd_buf_in_bytes = (0 as u32);
            len_of_buff = (0 as u64);
            remain_len = (0 as u64);
            offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            cmm_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
            ioctl_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
            csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            i2c_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_data_settings);
            i2c_reg_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
            cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
            soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
            power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
            parklens_power_down = ((1 as i32)) != 0;
            parklens_state = (0 as i32);
            if (((!(!(a_ctrl).is_null()))) || ((!(!(arg).is_null())))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (540 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            soc_private = ((((*(a_ctrl)).soc_info).soc_private) as *mut cam_actuator_soc_private);
            power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
            ioctl_ctrl = ((arg) as *mut cam_control);
            if (copy_from_user((((((&raw mut (config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(ioctl_ctrl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            rc = cam_mem_get_cpu_buf((((config).packet_handle) as i32), (((&raw mut (generic_pkt_ptr))) as *mut u64), (((&raw mut (len_of_buff))) as *mut u64));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (558 as i32), ((b"Error in converting command Handle %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            remain_len = len_of_buff;
            if (((((64u64)) > (len_of_buff))) || ((((config).offset) >= (((len_of_buff).wrapping_sub((64u64))))))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (568 as i32), ((b"Inval cam_packet strut size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), len_of_buff);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_buf;
            }
            { let __old = remain_len; let __nv = __old.wrapping_sub((config).offset); remain_len = __nv; __nv };
            csl_packet_u = ((((generic_pkt_ptr).wrapping_add((((((config).offset) as u32)) as u64)))) as *mut cam_packet);
            rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (578 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (582 as i32), ((b"Pkt opcode: %d\0".as_ptr()) as *const u8), ((*(csl_packet)).header).op_code);
 };
}
 };
            if ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) != ((((4 as i32)) as u32))) {
                if ((((((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) != ((0 as u32)))) && (((((*(csl_packet)).header).request_id) <= ((((*(a_ctrl)).last_flush_req) as u64)))))) && ((((*(a_ctrl)).last_flush_req) != ((0 as u32))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (593 as i32), ((b"reject request %lld, last request to flush %lld\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, (*(a_ctrl)).last_flush_req);
 };
}
 };
                    rc = ((53 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
            if ((((*(csl_packet)).header).request_id) > ((((*(a_ctrl)).last_flush_req) as u64))) {
                (*(a_ctrl)).last_flush_req = (0 as u32);
            }
            match ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) as i128) {
                0 => '__kf_sw_1: {
                    offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                    { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                    cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(csl_packet)).num_cmd_buf))) { break '__kf_loop_2; }
                            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                            if (rc) != 0 {
                                break '__lbl_end;
                            }
                            total_cmd_buf_in_bytes = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                            if (!((total_cmd_buf_in_bytes) != 0)) {
                                continue '__kf_loop_2;
                            }
                            rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buff))) as *mut u64));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (620 as i32), ((b"Failed to get cpu buf\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            cmd_buf = ((generic_ptr) as *mut u32);
                            if (!(!(cmd_buf).is_null())) {
                                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (625 as i32), ((b"invalid cmd buf\0".as_ptr()) as *const u8));
 };
                                cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            if ((((len_of_buff) < ((8u64)))) || (((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) > (((len_of_buff).wrapping_sub((8u64))))))) {
                                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (634 as i32), ((b"Invalid length for sensor cmd\0".as_ptr()) as *const u8));
 };
                                cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            remain_len = ((len_of_buff).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)));
                            { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                            cmm_hdr = ((cmd_buf) as *mut common_header);
                            match (((((*(cmm_hdr)).cmd_type) as i32)) as i128) {
                                4 => '__kf_sw_3: {
                                    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (646 as i32), ((b"Received slave info buffer\0".as_ptr()) as *const u8));
 };
}
 };
                                    rc = cam_actuator_slaveInfo_pkt_parser(a_ctrl, cmd_buf, remain_len);
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (651 as i32), ((b"Failed to parse slave info: %d\0".as_ptr()) as *const u8), rc);
 };
                                        cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                        break '__lbl_end;
                                    }
                                    break '__kf_sw_3;
                                },
                                2 | 3 => '__kf_sw_3: {
                                    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (659 as i32), ((b"Received power settings buffer\0".as_ptr()) as *const u8));
 };
}
 };
                                    if (((0 as i32)) != (parklens_atomic_read((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t)))) {
                                        parklens_thread_stop(a_ctrl, (((3 as i32)) as u32));
                                        parklens_power_down = is_parklens_power_down(a_ctrl);
                                        deinit_parklens_info(a_ctrl);
                                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (671 as i32), ((b"[ParklensLog] stop parklens thread, powerdown:%d\0".as_ptr()) as *const u8), ((parklens_power_down) as i32));
 };
}
 };
                                    } else {
                                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (675 as i32), ((b"[ParklensLog] parklens thread is invalid, powerdown:%d\0".as_ptr()) as *const u8), ((parklens_power_down) as i32));
 };
}
 };
                                    }
                                    if ((((parklens_power_down) as i32)) == ((1 as i32))) {
                                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (680 as i32), ((b"[ParklensLog] need power up again\0".as_ptr()) as *const u8));
 };
}
 };
                                        rc = cam_sensor_update_power_settings(((cmd_buf) as *mut core::ffi::c_void), total_cmd_buf_in_bytes, power_info, remain_len);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (689 as i32), ((b"[ParklensLog] Failed:parse power settings: %d\0".as_ptr()) as *const u8), rc);
 };
                                            cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                            break '__lbl_end;
                                        }
                                    } else {
                                        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (696 as i32), ((b"[ParklensLog] no need repower up again\0".as_ptr()) as *const u8));
 };
                                    }
                                    break '__kf_sw_3;
                                },
                                _ => '__kf_sw_3: {
                                    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (702 as i32), ((b"Received initSettings buffer\0".as_ptr()) as *const u8));
 };
}
 };
                                    i2c_data = (((&raw mut (*(a_ctrl)).i2c_data)) as *mut i2c_data_settings);
                                    i2c_reg_settings = (((&raw mut (*(i2c_data)).init_settings)) as *mut i2c_settings_array);
                                    (*(i2c_reg_settings)).request_id = (0 as i64);
                                    (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                                    rc = cam_sensor_i2c_command_parser((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (716 as i32), ((b"Failed:parse init settings: %d\0".as_ptr()) as *const u8), rc);
 };
                                        cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                        break '__lbl_end;
                                    }
                                    break '__kf_sw_3;
                                },
                            }
                            cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                        }
                    }
                    if (((*(a_ctrl)).cam_act_state) == ((((1 as i32)) as u32))) {
                        if ((((parklens_power_down) as i32)) == ((1 as i32))) {
                            rc = cam_actuator_power_up(a_ctrl);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (730 as i32), ((b" Actuator Power up failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                        }
                        (*(a_ctrl)).cam_act_state = (((2 as i32)) as u32);
                    }
                    rc = cam_actuator_apply_settings(a_ctrl, (((&raw mut ((*(a_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (740 as i32), ((b"Cannot apply Init settings\0".as_ptr()) as *const u8));
 };
                        break '__lbl_end;
                    }
                    rc = delete_request((((&raw mut ((*(a_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (748 as i32), ((b"Fail in deleting the Init settings\0".as_ptr()) as *const u8));
 };
                        rc = (0 as i32);
                    }
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    if (((*(a_ctrl)).cam_act_state) < ((((2 as i32)) as u32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (757 as i32), ((b"Not in right state to move lens: %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state);
 };
                        break '__lbl_end;
                    }
                    (*(a_ctrl)).setting_apply_state = (0 as u32);
                    i2c_data = (((&raw mut (*(a_ctrl)).i2c_data)) as *mut i2c_data_settings);
                    i2c_reg_settings = (((&raw mut (*(i2c_data)).init_settings)) as *mut i2c_settings_array);
                    ((*(i2c_data)).init_settings).request_id = ((((*(csl_packet)).header).request_id) as i64);
                    (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                    offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                    { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                    cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                    rc = cam_sensor_i2c_command_parser((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (777 as i32), ((b"Auto move lens parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_end;
                    }
                    rc = cam_actuator_update_req_mgr(a_ctrl, csl_packet);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (783 as i32), ((b"Failed in adding request to request manager\0".as_ptr()) as *const u8));
 };
                        break '__lbl_end;
                    }
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    if (((*(a_ctrl)).cam_act_state) < ((((2 as i32)) as u32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (792 as i32), ((b"Not in right state to move lens: %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state);
 };
                        break '__lbl_end;
                    }
                    (*(a_ctrl)).setting_apply_state = (((1 as i32)) as u32);
                    i2c_data = (((&raw mut (*(a_ctrl)).i2c_data)) as *mut i2c_data_settings);
                    i2c_reg_settings = (((((*(i2c_data)).per_frame).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                    (*(i2c_reg_settings)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                    (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                    offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                    { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                    cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                    rc = cam_sensor_i2c_command_parser((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (813 as i32), ((b"Manual move lens parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_end;
                    }
                    rc = cam_actuator_update_req_mgr(a_ctrl, csl_packet);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (820 as i32), ((b"Failed in adding request to request manager\0".as_ptr()) as *const u8));
 };
                        break '__lbl_end;
                    }
                    break '__kf_sw_1;
                },
                127 => '__kf_sw_1: {
                    if (((*(a_ctrl)).cam_act_state) < ((((2 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (828 as i32), ((b"Received NOP packets in invalid state: %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    rc = cam_actuator_update_req_mgr(a_ctrl, csl_packet);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (835 as i32), ((b"Failed in adding request to request manager\0".as_ptr()) as *const u8));
 };
                        break '__lbl_end;
                    }
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    {
                        if (((*(a_ctrl)).cam_act_state) < ((((2 as i32)) as u32))) {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (848 as i32), ((b"Not in right state to read actuator: %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state);
 };
                            break '__lbl_end;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (852 as i32), ((b"number of I/O configs: %d:\0".as_ptr()) as *const u8), (*(csl_packet)).num_io_configs);
 };
}
 };
                        if (((*(csl_packet)).num_io_configs) == ((0 as u32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (854 as i32), ((b"No I/O configs to process\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        INIT_LIST_HEAD((((&raw mut (i2c_read_settings).list_head)) as *mut list_head));
                        io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
                        if ((io_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (866 as i32), ((b"I/O config is invalid(NULL)\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                        { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                        (i2c_read_settings).is_settings_valid = (1 as i32);
                        (i2c_read_settings).request_id = (0 as i64);
                        rc = cam_sensor_i2c_command_parser((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (i2c_read_settings))) as *mut i2c_settings_array), cmd_desc, (1 as i32), io_cfg);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (881 as i32), ((b"actuator read pkt parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        mutex_lock((((&raw mut (*(a_ctrl)).read_buf_lock)) as *mut mutex));
                        rc = cam_sensor_util_add_read_buf_to_list((((&raw mut (*(a_ctrl)).read_buf_list)) as *mut list_head), (*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (888 as i32), ((b"Add read buf to list failed rc:%d\0".as_ptr()) as *const u8), rc);
 };
                            mutex_unlock((((&raw mut (*(a_ctrl)).read_buf_lock)) as *mut mutex));
                            break '__lbl_end;
                        }
                        mutex_unlock((((&raw mut (*(a_ctrl)).read_buf_lock)) as *mut mutex));
                        rc = cam_sensor_i2c_read_and_write_data((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array), (((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (903 as i32), ((b"cannot read data, rc:%d\0".as_ptr()) as *const u8), rc);
 };
                            delete_request((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array));
                            break '__lbl_end;
                        }
                        if (((*(csl_packet)).num_io_configs) > ((((1 as i32)) as u32))) {
                            rc = cam_sensor_util_get_current_qtimer_ns((((&raw mut (qtime_ns))) as *mut u64));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (911 as i32), ((b"failed to get qtimer rc:%d\0".as_ptr()) as *const u8));
 };
                                delete_request((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array));
                                break '__lbl_end;
                            }
                            rc = cam_sensor_util_write_qtimer_to_io_buffer(qtime_ns, ((((io_cfg).wrapping_offset(((1 as i32)) as isize))) as *mut cam_buf_io_cfg));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (920 as i32), ((b"write qtimer failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                delete_request((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array));
                                break '__lbl_end;
                            }
                        }
                        rc = delete_request((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (929 as i32), ((b"Failed in deleting the read settings\0".as_ptr()) as *const u8));
 };
                            break '__lbl_end;
                        }
                        break '__kf_sw_1;
                    }
                },
                4 => '__kf_sw_1: {
                    {
                        exit_result = parklens_atomic_read((((&raw mut ((*(a_ctrl)).parklens_ctrl).exit_result)) as *mut atomic_t));
                        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (938 as i32), ((b"[ParklensLog] Received parklens buffer\0".as_ptr()) as *const u8));
 };
                        parklens_state = parklens_atomic_read((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t));
                        if ((((parklens_state) != ((0 as i32)))) || ((((*(a_ctrl)).cam_act_state) < ((((2 as i32)) as u32))))) {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (61 as i32), (2 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (948 as i32), ((b"[ParklensLog] Not in right state to do parklens: %d/%d, exit result %d release power control right\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state, parklens_state, exit_result);
 };
                            parklens_thread_stop(a_ctrl, (((2 as i32)) as u32));
                            deinit_parklens_info(a_ctrl);
                            break '__lbl_end;
                        }
                        i2c_reg_settings = (((&raw mut ((*(a_ctrl)).i2c_data).parklens_settings)) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).request_id = (0 as i64);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        offset = (((((&raw mut (*(csl_packet)).payload)) as *mut [u64; 1])) as *mut u32);
                        { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                        rc = cam_sensor_i2c_command_parser((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (968 as i32), ((b"[ParklensLog] Failed:parse parklens settings: %d\0".as_ptr()) as *const u8), rc);
 };
                            delete_request(i2c_reg_settings);
                            break '__lbl_end;
                        }
                        parklens_thread_trigger(a_ctrl);
                        break '__kf_sw_1;
                    }
                },
                _ => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_pkt_parse\0".as_ptr()) as *const u8), (979 as i32), ((b"Wrong Opcode: %d\0".as_ptr()) as *const u8), ((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32))));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                },
            }
        } // label: end
        cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    } // label: put_buf
    cam_mem_put_cpu_buf((((config).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_shutdown(mut a_ctrl: *mut cam_actuator_ctrl_t) {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_actuator_soc_private = ((((*(a_ctrl)).soc_info).soc_private) as *mut cam_actuator_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    if (((0 as i32)) != (parklens_atomic_read((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t)))) {
        parklens_thread_stop(a_ctrl, (((2 as i32)) as u32));
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_shutdown\0".as_ptr()) as *const u8), (1004 as i32), ((b"[ParklensLog] exit parklens with powerdown in shutdown\0".as_ptr()) as *const u8));
 };
    } else {
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_shutdown\0".as_ptr()) as *const u8), (1007 as i32), ((b"[ParklensLog] parklens is invalid in shutdown\0".as_ptr()) as *const u8));
 };
    }
    if (((*(a_ctrl)).cam_act_state) == ((0 as u32))) {
        return;
    }
    if (((*(a_ctrl)).cam_act_state) >= ((((2 as i32)) as u32))) {
        if (((0 as i32)) == (((is_parklens_power_down(a_ctrl)) as i32))) {
            rc = cam_actuator_power_down(a_ctrl);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_shutdown\0".as_ptr()) as *const u8), (1019 as i32), ((b"Actuator Power down failed\0".as_ptr()) as *const u8));
 };
            }
        } else {
            { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_shutdown\0".as_ptr()) as *const u8), (1021 as i32), ((b"[ParklensLog] parklens has been powerdown\0".as_ptr()) as *const u8));
 };
        }
        (*(a_ctrl)).cam_act_state = (((1 as i32)) as u32);
    } else {
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_shutdown\0".as_ptr()) as *const u8), (1028 as i32), ((b"[ParklensLog] shut down but not in CONFIG, parklens powerdown: %d\0".as_ptr()) as *const u8), ((is_parklens_power_down(a_ctrl)) as i32));
 };
    }
    if (((*(a_ctrl)).cam_act_state) >= ((((1 as i32)) as u32))) {
        rc = cam_destroy_device_hdl(((*(a_ctrl)).bridge_intf).device_hdl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_shutdown\0".as_ptr()) as *const u8), (1035 as i32), ((b"destroying  dhdl failed\0".as_ptr()) as *const u8));
 };
        }
        ((*(a_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
        ((*(a_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(a_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
    }
    if (((0 as i32)) != (parklens_atomic_read((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t)))) {
        deinit_parklens_info(a_ctrl);
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_shutdown\0".as_ptr()) as *const u8), (1047 as i32), ((b"[ParklensLog] parklens is valid, deinit parklens info\0".as_ptr()) as *const u8));
 };
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_setting_size = (0 as u16);
    (*(power_info)).power_down_setting_size = (0 as u16);
    (*(a_ctrl)).last_flush_req = (0 as u32);
    (*(a_ctrl)).cam_act_state = (0 as u32);
}

// source line 1062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_driver_cmd(mut a_ctrl: *mut cam_actuator_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut parklens_power_down: i32 = 0 as i32;
    let mut cmd: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut soc_private: *mut cam_actuator_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut actuator_acq_dev: cam_sensor_acquire_dev = core::mem::zeroed::<cam_sensor_acquire_dev>();
    let mut bridge_params: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut actuator_cap: cam_actuator_query_cap = core::mem::zeroed::<cam_actuator_query_cap>();
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i: i32 = 0 as i32;
    '__lbl_release_mutex: {
        rc = (0 as i32);
        parklens_power_down = (0 as i32);
        cmd = ((arg) as *mut cam_control);
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
        power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
        if (((!(!(a_ctrl).is_null()))) || ((!(!(cmd).is_null())))) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1072 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        soc_private = ((((*(a_ctrl)).soc_info).soc_private) as *mut cam_actuator_soc_private);
        power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
        if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1083 as i32), ((b"Invalid handle type: %d\0".as_ptr()) as *const u8), (*(cmd)).handle_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1087 as i32), ((b"Opcode to Actuator: %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
}
 };
        mutex_lock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
        match (((*(cmd)).op_code) as i128) {
            258 => '__kf_sw_1: {
                {
                    if ((((*(a_ctrl)).bridge_intf).device_hdl) != (((1 as i32)).wrapping_neg())) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1096 as i32), ((b"Device is already acquired\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    rc = ((copy_from_user((((((&raw mut (actuator_acq_dev))) as *mut cam_sensor_acquire_dev)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) as i32);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1104 as i32), ((b"Failed Copying from user\n\0".as_ptr()) as *const u8));
 };
                        break '__lbl_release_mutex;
                    }
                    (bridge_params).session_hdl = ((core::ptr::read_unaligned(((&raw mut (actuator_acq_dev).session_handle)) as *const u32)) as i32);
                    (bridge_params).ops = (((((&raw mut ((*(a_ctrl)).bridge_intf).ops)) as *mut cam_req_mgr_kmd_ops)) as *mut core::ffi::c_void);
                    (bridge_params).v4l2_sub_dev_flag = (0 as i32);
                    (bridge_params).media_entity_flag = (0 as i32);
                    (bridge_params).r#priv = ((a_ctrl) as *mut core::ffi::c_void);
                    (bridge_params).dev_id = (((13 as i32)) as u64);
                    core::ptr::write_unaligned(((&raw mut (actuator_acq_dev).device_handle)) as *mut u32, ((cam_create_device_hdl((((&raw mut (bridge_params))) as *mut cam_create_dev_hdl))) as u32));
                    if ((core::ptr::read_unaligned(((&raw mut (actuator_acq_dev).device_handle)) as *const u32)) <= ((0 as u32))) {
                        rc = ((14 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1119 as i32), ((b"Can not create device handle\0".as_ptr()) as *const u8));
 };
                        break '__lbl_release_mutex;
                    }
                    ((*(a_ctrl)).bridge_intf).device_hdl = ((core::ptr::read_unaligned(((&raw mut (actuator_acq_dev).device_handle)) as *const u32)) as i32);
                    ((*(a_ctrl)).bridge_intf).session_hdl = ((core::ptr::read_unaligned(((&raw mut (actuator_acq_dev).session_handle)) as *const u32)) as i32);
                    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1127 as i32), ((b"Device Handle: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (actuator_acq_dev).device_handle)) as *const u32));
 };
}
 };
                    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (actuator_acq_dev))) as *mut cam_sensor_acquire_dev)) as *const core::ffi::c_void), (24u64))) != 0 {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1131 as i32), ((b"Failed Copy to User\0".as_ptr()) as *const u8));
 };
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    (*(a_ctrl)).cam_act_state = (((1 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            262 => '__kf_sw_1: {
                {
                    if (((*(a_ctrl)).cam_act_state) == ((((3 as i32)) as u32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1143 as i32), ((b"Cant release actuator: in start state\0".as_ptr()) as *const u8));
 };
                        break '__lbl_release_mutex;
                    }
                    if ((((*(a_ctrl)).bridge_intf).device_hdl) == (((1 as i32)).wrapping_neg())) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1150 as i32), ((b"link hdl: %d device hdl: %d\0".as_ptr()) as *const u8), ((*(a_ctrl)).bridge_intf).device_hdl, ((*(a_ctrl)).bridge_intf).link_hdl);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    parklens_power_down = ((is_parklens_power_down(a_ctrl)) as i32);
                    { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1159 as i32), ((b"[ParklensLog] CAM_RELEASE_DEV is_parklens_power_down status %d/%d\0".as_ptr()) as *const u8), parklens_power_down, (*(a_ctrl)).cam_act_state);
 };
                    if (((*(a_ctrl)).cam_act_state) == ((((2 as i32)) as u32))) {
                        if ((parklens_power_down) == ((0 as i32))) {
                            rc = cam_actuator_power_down(a_ctrl);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1165 as i32), ((b"[ParklensLog] Actuator Power Down Failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_release_mutex;
                            }
                        }
                    }
                    if ((((*(a_ctrl)).bridge_intf).link_hdl) != (((1 as i32)).wrapping_neg())) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1176 as i32), ((b"Device [%d] still active on link 0x%x\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state, ((*(a_ctrl)).bridge_intf).link_hdl);
 };
                        rc = ((11 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    rc = cam_destroy_device_hdl(((*(a_ctrl)).bridge_intf).device_hdl);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1183 as i32), ((b"destroying the device hdl\0".as_ptr()) as *const u8));
 };
                    }
                    ((*(a_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                    ((*(a_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
                    ((*(a_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
                    (*(a_ctrl)).cam_act_state = (0 as u32);
                    (*(a_ctrl)).last_flush_req = (0 as u32);
                    if ((parklens_power_down) == ((0 as i32))) {
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
                        (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                        (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                        (*(power_info)).power_down_setting_size = (0 as u16);
                        (*(power_info)).power_setting_size = (0 as u16);
                    }
                }
                break '__kf_sw_1;
            },
            257 => '__kf_sw_1: {
                {
                    actuator_cap = { let mut __init: cam_actuator_query_cap = core::mem::zeroed();
__init.slot_info = (0 as u32);
__init };
                    core::ptr::write_unaligned(((&raw mut (actuator_cap).slot_info)) as *mut u32, ((*(a_ctrl)).soc_info).index);
                    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (actuator_cap))) as *mut cam_actuator_query_cap)) as *const core::ffi::c_void), (8u64))) != 0 {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1208 as i32), ((b"Failed Copy to User\0".as_ptr()) as *const u8));
 };
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                }
                break '__kf_sw_1;
            },
            259 => '__kf_sw_1: {
                {
                    if (((*(a_ctrl)).cam_act_state) != ((((2 as i32)) as u32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1219 as i32), ((b"Not in right state to start : %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state);
 };
                        break '__lbl_release_mutex;
                    }
                    (*(a_ctrl)).cam_act_state = (((3 as i32)) as u32);
                    (*(a_ctrl)).last_flush_req = (0 as u32);
                }
                break '__kf_sw_1;
            },
            260 => '__kf_sw_1: {
                {
                    i2c_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                    if (((*(a_ctrl)).cam_act_state) != ((((3 as i32)) as u32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1234 as i32), ((b"Not in right state to stop : %d\0".as_ptr()) as *const u8), (*(a_ctrl)).cam_act_state);
 };
                        break '__lbl_release_mutex;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                            i2c_set = ((((((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
                            if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                                rc = delete_request(i2c_set);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1246 as i32), ((b"delete request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                                }
                            }
                        }
                    }
                    (*(a_ctrl)).last_flush_req = (0 as u32);
                    (*(a_ctrl)).cam_act_state = (((2 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            261 => '__kf_sw_1: {
                {
                    (*(a_ctrl)).setting_apply_state = (((1 as i32)) as u32);
                    rc = cam_actuator_i2c_pkt_parse(a_ctrl, arg);
                    if ((rc) < ((0 as i32))) {
                        if ((rc) == (((53 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (13 as i32), (3 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1260 as i32), ((b"Failed in actuator Parsing, it has been flushed\0".as_ptr()) as *const u8));
 };
                        } else {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1263 as i32), ((b"Failed in actuator Parsing\0".as_ptr()) as *const u8));
 };
                        }
                        break '__lbl_release_mutex;
                    }
                    if (((*(a_ctrl)).setting_apply_state) == ((0 as u32))) {
                        rc = cam_actuator_apply_settings(a_ctrl, (((&raw mut ((*(a_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
                        if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(a_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                            { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1274 as i32), ((b"CCI HW is in resetting mode:: Reapplying Init settings\0".as_ptr()) as *const u8));
 };
                            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                            rc = cam_actuator_apply_settings(a_ctrl, (((&raw mut ((*(a_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
                        }
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1283 as i32), ((b"Failed to apply Init settings: rc = %d\0".as_ptr()) as *const u8), rc);
 };
                        }
                        rc = delete_request((((&raw mut ((*(a_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1289 as i32), ((b"Failed in Deleting the Init Pkt: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_release_mutex;
                        }
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_cmd\0".as_ptr()) as *const u8), (1296 as i32), ((b"Invalid Opcode %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
            },
        }
    } // label: release_mutex
    mutex_lock((((&raw mut (*(a_ctrl)).read_buf_lock)) as *mut mutex));
    cam_sensor_util_release_read_buf((((&raw mut (*(a_ctrl)).read_buf_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(a_ctrl)).read_buf_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_flush_request(mut flush_req: *mut cam_req_mgr_flush_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut cancel_req_id_found: u32 = (0 as u32);
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    if (!(!(flush_req).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    a_ctrl = ((cam_get_device_priv((*(flush_req)).dev_hdl)) as *mut cam_actuator_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_flush_request\0".as_ptr()) as *const u8), (1321 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(a_ctrl)).i2c_data).per_frame) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_flush_request\0".as_ptr()) as *const u8), (1326 as i32), ((b"i2c frame data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    if (((*(flush_req)).r#type) == ((0 as u32))) {
        (*(a_ctrl)).last_flush_req = (((*(flush_req)).req_id) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_flush_request\0".as_ptr()) as *const u8), (1334 as i32), ((b"last reqest to flush is %lld\0".as_ptr()) as *const u8), (*(flush_req)).req_id);
 };
}
 };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            i2c_set = ((((((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
            if (((((*(flush_req)).r#type) == ((((1 as i32)) as u32)))) && ((((((*(i2c_set)).request_id) as u64)) != ((*(flush_req)).req_id)))) {
                continue '__kf_loop_1;
            }
            if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                rc = delete_request(i2c_set);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_flush_request\0".as_ptr()) as *const u8), (1349 as i32), ((b"delete request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                }
                if (((*(flush_req)).r#type) == ((((1 as i32)) as u32))) {
                    cancel_req_id_found = (((1 as i32)) as u32);
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (((((*(flush_req)).r#type) == ((((1 as i32)) as u32)))) && ((!((cancel_req_id_found) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_flush_request\0".as_ptr()) as *const u8), (1363 as i32), ((b"Flush request id:%lld not found in the pending list\0".as_ptr()) as *const u8), (*(flush_req)).req_id);
 };
}
 };
    }
    mutex_unlock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    return rc;
}

// source line 1369
unsafe extern "C" fn parklens_thread_func(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut parklens_ctrl: *mut cam_actuator_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_parklens_ctrl_t);
    let mut soc_private: *mut cam_actuator_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut i2c_list_last: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut parklens_wakelock: parklens_wake_lock = core::mem::zeroed::<parklens_wake_lock>();
    let mut sleeptime: u16 = 0 as u16;
    let mut parklens_step: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut wait_result: i32 = 0 as i32;
    let mut parklens_opcode: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut size: u32 = 0 as u32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                parklens_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_parklens_ctrl_t);
                soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
                power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
                a_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
                i2c_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                i2c_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
                i2c_list_last = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
                sleeptime = (((10 as i32)) as u16);
                parklens_step = (10 as i32);
                i = (0 as i32);
                wait_result = (0 as i32);
                parklens_opcode = (0 as i32);
                rc = (0 as i32);
                size = (0 as u32);
                if (!(!(arg).is_null())) {
                    rc = ((22 as i32)).wrapping_neg();
                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (1 as i32));
                    { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1388 as i32), ((b"[ParklensLog] parklens_thread_func arg is NULL\0".as_ptr()) as *const u8));
 };
                } else {
                    a_ctrl = ((arg) as *mut cam_actuator_ctrl_t);
                    parklens_ctrl = (((&raw mut (*(a_ctrl)).parklens_ctrl)) as *mut cam_actuator_parklens_ctrl_t);
                    soc_private = ((((*(a_ctrl)).soc_info).soc_private) as *mut cam_actuator_soc_private);
                    i2c_set = (((&raw mut ((*(a_ctrl)).i2c_data).parklens_settings)) as *mut i2c_settings_array);
                    power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
                    rc = parklens_wake_lock_create((((&raw mut (parklens_wakelock))) as *mut parklens_wake_lock), ((b"parklens_wakeup\0".as_ptr()) as *const u8));
                    if ((rc) < ((0 as i32))) {
                        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (1 as i32));
                        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1402 as i32), ((b"[ParklensLog] acquire wakelock at parklens thread failed\0".as_ptr()) as *const u8));
 };
                    } else {
                        parklens_wake_lock_acquire((((&raw mut (parklens_wakelock))) as *mut parklens_wake_lock));
                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1405 as i32), ((b"[ParklensLog] acquire wakelock at parklens thread\0".as_ptr()) as *const u8));
 };
}
 };
                    }
                }
                parklens_event_set((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event));
                if ((rc) < ((0 as i32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1413 as i32), ((b"[ParklensLog] parklens thread start up\0".as_ptr()) as *const u8));
 };
}
 };
                '__kf_loop_1: while ((parklens_step) > ((0 as i32))) {
                    if ((i2c_set) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
                        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1418 as i32), ((b"[ParklensLog] parklens Invalid parklens settings\0".as_ptr()) as *const u8));
 };
                        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (4 as i32));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        if (((*(i2c_set)).is_settings_valid) != ((1 as i32))) {
                            { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1425 as i32), ((b"[ParklensLog] parklens settings is not valid\0".as_ptr()) as *const u8));
 };
                            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (4 as i32));
                            __kforge_lbl = 1; continue '__kforge_sm;
                        } else {
                            i2c_list_last = i2c_list;
                            if ((i2c_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list))) {
                                i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_set)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                            } else {
                                i2c_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                            }
                            if ((((i2c_list_last) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list)))) && ((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_set)).list_head)) as *mut list_head)) as *const list_head))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1440 as i32), ((b"[ParklensLog] parklens settings execute done\0".as_ptr()) as *const u8));
 };
}
 };
                                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (3 as i32));
                                __kforge_lbl = 1; continue '__kforge_sm;
                            } else {
                                if ((((((((*(i2c_list)).i2c_settings).delay) as i32)) > ((10 as i32)))) && (((((((*(i2c_list)).i2c_settings).delay) as i32)) < ((100 as i32))))) {
                                    sleeptime = ((*(i2c_list)).i2c_settings).delay;
                                } else {
                                    sleeptime = (((10 as i32)) as u16);
                                }
                                ((*(i2c_list)).i2c_settings).delay = (0 as u16);
                                rc = cam_actuator_i2c_modes_util((((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1457 as i32), ((b"[ParklensLog] parklens step failed, %d\0".as_ptr()) as *const u8), rc);
 };
                                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (5 as i32));
                                    __kforge_lbl = 1; continue '__kforge_sm;
                                } else {
                                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1465 as i32), ((b"[ParklensLog] parklens step %d success\0".as_ptr()) as *const u8), parklens_step);
 };
}
 };
                                }
                                size = ((*(i2c_list)).i2c_settings).size;
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_2: bool = true;
                                    '__kf_loop_2: loop {
                                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((i) as u32)) < (size))) { break '__kf_loop_2; }
                                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1473 as i32), ((b"[ParklensLog] parklens addr: %lld, data:%lld, delay:%u\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data, ((sleeptime) as i32));
 };
}
 };
                                    }
                                }
                                if (((1 as i32)) == (parklens_step)) {
                                    { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1477 as i32), ((b"[ParklensLog] parklens step exceed! power down\0".as_ptr()) as *const u8));
 };
                                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (3 as i32));
                                }
                            }
                        }
                    }
                    wait_result = (({ let mut __ret: i64 = ((msecs_to_jiffies(((sleeptime) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t))) >= ((2 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies(((sleeptime) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int = prepare_to_wait_event((((&raw mut (*(parklens_ctrl)).parklens_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = ((parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t))) >= ((2 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = ((parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t))) >= ((2 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (*(parklens_ctrl)).parklens_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                    if ((((wait_result) > ((0 as i32)))) || (((((512 as i32)).wrapping_neg()) == (wait_result)))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1494 as i32), ((b"[ParklensLog] Parklens time to be delayed %d\0".as_ptr()) as *const u8), wait_result);
 };
}
 };
                        parklens_opcode = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t));
                        if ((parklens_opcode) == ((3 as i32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1500 as i32), ((b"[ParklensLog] exit parklens thread no need power off\0".as_ptr()) as *const u8));
 };
}
 };
                            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (2 as i32));
                            __kforge_lbl = 2; continue '__kforge_sm;
                        } else {
                            if ((parklens_opcode) == ((2 as i32))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1507 as i32), ((b"[ParklensLog] exit parklens thread need power off\0".as_ptr()) as *const u8));
 };
}
 };
                                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (3 as i32));
                                __kforge_lbl = 1; continue '__kforge_sm;
                            } else {
                                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1514 as i32), ((b"[ParklensLog] Invalid opcode for parklens %d\0".as_ptr()) as *const u8), parklens_opcode);
 };
                                continue '__kf_loop_1;
                            }
                        }
                    } else {
                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1518 as i32), ((b"[ParklensLog] Parklens time out %d\0".as_ptr()) as *const u8), wait_result);
 };
}
 };
                    }
                    { let __old = parklens_step; let __nv = (__old).wrapping_sub(1); parklens_step = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1525 as i32), ((b"[ParklensLog] parklens_thread_func arg is %d/%d\0".as_ptr()) as *const u8), parklens_step, (*(parklens_ctrl)).parklens_state);
 };
}
 };
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit_with_powerdown
            1 => {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1530 as i32), ((b"[ParklensLog] parklens thread exit with power down\0".as_ptr()) as *const u8));
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1534 as i32), ((b"[ParklensLog] parklens thread exit step/result %d/%d\0".as_ptr()) as *const u8), parklens_step, parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t)));
 };
}
 };
                lock_power_sync_mutex(((*(a_ctrl)).io_master_info).cci_client, (((*(a_ctrl)).cci_i2c_master) as i32));
                rc = cam_actuator_power_down(a_ctrl);
                unlock_power_sync_mutex(((*(a_ctrl)).io_master_info).cci_client, (((*(a_ctrl)).cci_i2c_master) as i32));
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1541 as i32), ((b"[ParklensLog] parklens power down failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (6 as i32));
                }
                kfree((((*(power_info)).power_setting) as *const core::ffi::c_void));
                kfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void));
                (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                (*(power_info)).power_setting_size = (0 as u16);
                (*(power_info)).power_down_setting_size = (0 as u16);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: exit_without_powerdown
            2 => {
                if ((parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t))) <= ((2 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1558 as i32), ((b"[ParklensLog] parklens thread exit without power down\0".as_ptr()) as *const u8));
 };
}
 };
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1562 as i32), ((b"[ParklensLog] parklens thread exit step/result %d/%d\0".as_ptr()) as *const u8), parklens_step, parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t)));
 };
}
 };
                }
                rc = delete_request((((&raw mut ((*(a_ctrl)).i2c_data).parklens_settings)) as *mut i2c_settings_array));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"parklens_thread_func\0".as_ptr()) as *const u8), (1568 as i32), ((b"[ParklensLog] delete parklens request failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                }
                parklens_event_set((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event));
                parklens_wake_lock_release((((&raw mut (parklens_wakelock))) as *mut parklens_wake_lock));
                parklens_wake_lock_destroy((((&raw mut (parklens_wakelock))) as *mut parklens_wake_lock));
                parklens_exit_thread(((1 as i32)) != 0);
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_parklens_info(mut a_ctrl: *mut cam_actuator_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_actuator_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_parklens_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"init_parklens_info\0".as_ptr()) as *const u8), (1585 as i32), ((b"[ParklensLog] failed: a_ctrl %pK\0".as_ptr()) as *const u8), a_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    parklens_ctrl = (((&raw mut (*(a_ctrl)).parklens_ctrl)) as *mut cam_actuator_parklens_ctrl_t);
    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"init_parklens_info\0".as_ptr()) as *const u8), (1591 as i32), ((b"[ParklensLog] init parklens: %s\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).device_name)) as *mut u8));
 };
}
 };
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (0 as i32));
    rc = parklens_event_create((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"init_parklens_info\0".as_ptr()) as *const u8), (1603 as i32), ((b"[ParklensLog] failed to create start event for parklens\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = parklens_event_create((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"init_parklens_info\0".as_ptr()) as *const u8), (1610 as i32), ((b"[ParklensLog] failed to create shutdown event for parklens\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(parklens_ctrl)).parklens_wait_queue)) as *mut wait_queue_head), ((b"&(parklens_ctrl->parklens_wait_queue)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(parklens_ctrl)).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
    return (0 as i32);
}

// source line 1621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn deinit_parklens_info(mut a_ctrl: *mut cam_actuator_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_actuator_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_parklens_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"deinit_parklens_info\0".as_ptr()) as *const u8), (1627 as i32), ((b"[ParklensLog] failed: a_ctrl %pK\0".as_ptr()) as *const u8), a_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"deinit_parklens_info\0".as_ptr()) as *const u8), (1631 as i32), ((b"[ParklensLog] deinit parklens: %s\0".as_ptr()) as *const u8), (((&raw mut (*(a_ctrl)).device_name)) as *mut u8));
 };
}
 };
    parklens_ctrl = (((&raw mut (*(a_ctrl)).parklens_ctrl)) as *mut cam_actuator_parklens_ctrl_t);
    if (((1 as i32)) != (parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t)))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"deinit_parklens_info\0".as_ptr()) as *const u8), (1637 as i32), ((b"[ParklensLog] deinit parklens in wrong state\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = parklens_event_destroy((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"deinit_parklens_info\0".as_ptr()) as *const u8), (1644 as i32), ((b"[ParklensLog] failed to destroy start event for parklens\0".as_ptr()) as *const u8));
 };
    }
    rc = parklens_event_destroy((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"deinit_parklens_info\0".as_ptr()) as *const u8), (1649 as i32), ((b"[ParklensLog] failed to destroy shutdown event for parklens\0".as_ptr()) as *const u8));
 };
    }
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
}

// source line 1661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_parklens_power_down(mut a_ctrl: *mut cam_actuator_ctrl_t) -> bool {
    let mut is_power_down: bool = ((0 as i32)) != 0;
    let mut parklens_state: i32 = (0 as i32);
    let mut parklens_exit_status: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_actuator_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_parklens_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"is_parklens_power_down\0".as_ptr()) as *const u8), (1669 as i32), ((b"[ParklensLog] failed: a_ctrl %pK\0".as_ptr()) as *const u8), a_ctrl);
 };
        return ((0 as i32)) != 0;
    }
    parklens_ctrl = (((&raw mut (*(a_ctrl)).parklens_ctrl)) as *mut cam_actuator_parklens_ctrl_t);
    parklens_state = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t));
    match ((parklens_state) as i128) {
        2 => '__kf_sw_1: {
            {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"is_parklens_power_down\0".as_ptr()) as *const u8), (1678 as i32), ((b"[ParklensLog] parklens is running, no need powerdown\0".as_ptr()) as *const u8));
 };
}
 };
                is_power_down = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                parklens_exit_status = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
                if ((parklens_exit_status) <= ((2 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"is_parklens_power_down\0".as_ptr()) as *const u8), (1689 as i32), ((b"[ParklensLog] parklens stop without power down\0".as_ptr()) as *const u8));
 };
}
 };
                    is_power_down = ((0 as i32)) != 0;
                } else {
                    is_power_down = ((1 as i32)) != 0;
                }
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"is_parklens_power_down\0".as_ptr()) as *const u8), (1699 as i32), ((b"[ParklensLog] parklens is not created, power down\0".as_ptr()) as *const u8));
 };
}
 };
                is_power_down = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"is_parklens_power_down\0".as_ptr()) as *const u8), (1705 as i32), ((b"Invalid parklens_state %d\0".as_ptr()) as *const u8), parklens_state);
 };
        },
    }
    return is_power_down;
}

// source line 1711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_thread_trigger(mut a_ctrl: *mut cam_actuator_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut parklens_ctrl: *mut cam_actuator_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_parklens_ctrl_t);
    '__lbl_deinit_parklens: {
        '__lbl_clear_thread: {
            rc = (0 as i32);
            if (!(!(a_ctrl).is_null())) {
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_trigger\0".as_ptr()) as *const u8), (1717 as i32), ((b"[ParklensLog] failed: a_ctrl %pK\0".as_ptr()) as *const u8), a_ctrl);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = init_parklens_info(a_ctrl);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_trigger\0".as_ptr()) as *const u8), (1723 as i32), ((b"[ParklensLog] failed to init parklens info %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            parklens_ctrl = (((&raw mut (*(a_ctrl)).parklens_ctrl)) as *mut cam_actuator_parklens_ctrl_t);
            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (0 as i32));
            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (0 as i32));
            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
            (*(parklens_ctrl)).parklens_thread = parklens_thread_run(Some(parklens_thread_func), ((a_ctrl) as *mut core::ffi::c_void), ((b"parklens-thread\0".as_ptr()) as *mut u8));
            if (!(!((*(parklens_ctrl)).parklens_thread).is_null())) {
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_trigger\0".as_ptr()) as *const u8), (1743 as i32), ((b"[ParklensLog] parklens_thread create failed\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_deinit_parklens;
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_trigger\0".as_ptr()) as *const u8), (1747 as i32), ((b"[ParklensLog] trigger parklens thread\0".as_ptr()) as *const u8));
 };
}
 };
                parklens_wait_single_event((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event), (0 as u32));
                rc = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
                if ((rc) > ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_trigger\0".as_ptr()) as *const u8), (1752 as i32), ((b"[ParklensLog] parklens thread execute failed %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    break '__lbl_clear_thread;
                } else {
                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (2 as i32));
                }
            }
            return rc;
        } // label: clear_thread
        parklens_wait_single_event((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event), (0 as u32));
        rc = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_trigger\0".as_ptr()) as *const u8), (1764 as i32), ((b"[ParklensLog] parklens thread exit: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
        (*(parklens_ctrl)).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        return rc;
    } // label: deinit_parklens
    deinit_parklens_info(a_ctrl);
    return rc;
    0 as i32
}

// source line 1774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_thread_stop(mut a_ctrl: *mut cam_actuator_ctrl_t, mut opcode: u32) -> i32 {
    let mut exit_result: i32 = (0 as i32);
    let mut parklens_state: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_actuator_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_parklens_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1783 as i32), ((b"[ParklensLog] failed: a_ctrl %pK\0".as_ptr()) as *const u8), a_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    parklens_ctrl = (((&raw mut (*(a_ctrl)).parklens_ctrl)) as *mut cam_actuator_parklens_ctrl_t);
    parklens_state = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t));
    exit_result = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
    if ((parklens_state) != ((2 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1794 as i32), ((b"[ParklensLog] parklens thread is in other state: %d\0".as_ptr()) as *const u8), parklens_state);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((exit_result) != ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1799 as i32), ((b"[ParklensLog] parklens thread is already end: %d\0".as_ptr()) as *const u8), exit_result);
 };
}
 };
        } else {
            if ((((opcode) == ((((2 as i32)) as u32)))) || (((opcode) == ((((3 as i32)) as u32))))) {
                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), ((opcode) as i32));
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1806 as i32), ((b"[ParklensLog] Invalid stop opcode, stop parklens with power down\0".as_ptr()) as *const u8));
 };
}
 };
                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (2 as i32));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1811 as i32), ((b"[ParklensLog] wait for parklens thread start\0".as_ptr()) as *const u8));
 };
}
 };
            __wake_up((((&raw mut (*(parklens_ctrl)).parklens_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1813 as i32), ((b"[ParklensLog] wake up parklens thread to stop it\0".as_ptr()) as *const u8));
 };
}
 };
        }
        parklens_wait_single_event((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event), (0 as u32));
        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
        (*(parklens_ctrl)).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        exit_result = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
        if (exit_result) != 0 {
            { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1823 as i32), ((b"[ParklensLog] parklens thread exit status: %d\0".as_ptr()) as *const u8), exit_result);
 };
        } else {
            { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"parklens_thread_stop\0".as_ptr()) as *const u8), (1825 as i32), ((b"[ParklensLog] parklens thread exit failed ! ! !\0".as_ptr()) as *const u8));
 };
        }
    }
    return exit_result;
}

