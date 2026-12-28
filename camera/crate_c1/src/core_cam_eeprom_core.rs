// ===========================================================================
// LAYER 1: Module Core Logic — cam_eeprom_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_eeprom/cam_eeprom_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
unsafe extern "C" fn cam_eeprom_read_memory(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut block: *mut cam_eeprom_memory_block_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    let mut i2c_reg_settings: cam_sensor_i2c_reg_setting = { let mut __init: cam_sensor_i2c_reg_setting = core::mem::zeroed();
__init.reg_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array);
__init };
    let mut i2c_reg_array: cam_sensor_i2c_reg_array = { let mut __init: cam_sensor_i2c_reg_array = core::mem::zeroed();
__init.reg_addr = (0 as u32);
__init };
    let mut emap: *mut cam_eeprom_memory_map_t = (*(block)).map;
    let mut eb_info: *mut cam_eeprom_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    let mut memptr: *mut u8 = (*(block)).mapdata;
    if (!(!(e_ctrl).is_null())) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (40 as i32), ((b"e_ctrl is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    eb_info = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(block)).num_map))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (47 as i32), ((b"slave-addr = 0x%X\0".as_ptr()) as *const u8), ((*(emap).wrapping_offset((j) as isize))).saddr);
 };
}
 };
            if (((*(emap).wrapping_offset((j) as isize))).saddr) != 0 {
                ((*(eb_info)).i2c_info).slave_addr = ((((*(emap).wrapping_offset((j) as isize))).saddr) as u16);
                rc = cam_eeprom_update_i2c_info(e_ctrl, (((&raw mut (*(eb_info)).i2c_info)) as *mut cam_eeprom_i2c_info_t));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (55 as i32), ((b"failed: to update i2c info rc %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
            if ((((*(emap).wrapping_offset((j) as isize))).page).valid_size) != 0 {
                (i2c_reg_settings).addr_type = (((*(emap).wrapping_offset((j) as isize))).page).addr_type;
                (i2c_reg_settings).data_type = (((*(emap).wrapping_offset((j) as isize))).page).data_type;
                (i2c_reg_settings).size = (((1 as i32)) as u32);
                (i2c_reg_array).reg_addr = (((*(emap).wrapping_offset((j) as isize))).page).addr;
                (i2c_reg_array).reg_data = (((*(emap).wrapping_offset((j) as isize))).page).data;
                (i2c_reg_array).delay = (((*(emap).wrapping_offset((j) as isize))).page).delay;
                (i2c_reg_settings).reg_setting = (((&raw mut (i2c_reg_array))) as *mut cam_sensor_i2c_reg_array);
                rc = camera_io_dev_write((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (i2c_reg_settings))) as *mut cam_sensor_i2c_reg_setting));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (72 as i32), ((b"page write failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
            if ((((*(emap).wrapping_offset((j) as isize))).pageen).valid_size) != 0 {
                (i2c_reg_settings).addr_type = (((*(emap).wrapping_offset((j) as isize))).pageen).addr_type;
                (i2c_reg_settings).data_type = (((*(emap).wrapping_offset((j) as isize))).pageen).data_type;
                (i2c_reg_settings).size = (((1 as i32)) as u32);
                (i2c_reg_array).reg_addr = (((*(emap).wrapping_offset((j) as isize))).pageen).addr;
                (i2c_reg_array).reg_data = (((*(emap).wrapping_offset((j) as isize))).pageen).data;
                (i2c_reg_array).delay = (((*(emap).wrapping_offset((j) as isize))).pageen).delay;
                (i2c_reg_settings).reg_setting = (((&raw mut (i2c_reg_array))) as *mut cam_sensor_i2c_reg_array);
                rc = camera_io_dev_write((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (i2c_reg_settings))) as *mut cam_sensor_i2c_reg_setting));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (89 as i32), ((b"page enable failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
            if ((((*(emap).wrapping_offset((j) as isize))).poll).valid_size) != 0 {
                rc = camera_io_dev_poll((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master), (((*(emap).wrapping_offset((j) as isize))).poll).addr, (((((*(emap).wrapping_offset((j) as isize))).poll).data) as u16), (0 as u32), (((*(emap).wrapping_offset((j) as isize))).poll).addr_type, (((*(emap).wrapping_offset((j) as isize))).poll).data_type, (((*(emap).wrapping_offset((j) as isize))).poll).delay);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (102 as i32), ((b"poll failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
            if ((((*(emap).wrapping_offset((j) as isize))).mem).valid_size) != 0 {
                rc = camera_io_dev_read_seq((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master), (((*(emap).wrapping_offset((j) as isize))).mem).addr, memptr, (((*(emap).wrapping_offset((j) as isize))).mem).addr_type, (((*(emap).wrapping_offset((j) as isize))).mem).data_type, (((((*(emap).wrapping_offset((j) as isize))).mem).valid_size) as i32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (115 as i32), ((b"read failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                { let __old = memptr; let __nv = __old.wrapping_offset(((((*(emap).wrapping_offset((j) as isize))).mem).valid_size) as isize); memptr = __nv; __nv };
            }
            if ((((*(emap).wrapping_offset((j) as isize))).pageen).valid_size) != 0 {
                (i2c_reg_settings).addr_type = (((*(emap).wrapping_offset((j) as isize))).pageen).addr_type;
                (i2c_reg_settings).data_type = (((*(emap).wrapping_offset((j) as isize))).pageen).data_type;
                (i2c_reg_settings).size = (((1 as i32)) as u32);
                (i2c_reg_array).reg_addr = (((*(emap).wrapping_offset((j) as isize))).pageen).addr;
                (i2c_reg_array).reg_data = (0 as u32);
                (i2c_reg_array).delay = (((*(emap).wrapping_offset((j) as isize))).pageen).delay;
                (i2c_reg_settings).reg_setting = (((&raw mut (i2c_reg_array))) as *mut cam_sensor_i2c_reg_array);
                rc = camera_io_dev_write((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (i2c_reg_settings))) as *mut cam_sensor_i2c_reg_setting));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_read_memory\0".as_ptr()) as *const u8), (134 as i32), ((b"page disable failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
        }
    }
    return rc;
}

// source line 149
unsafe extern "C" fn cam_eeprom_power_up(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut power_info: *mut cam_sensor_power_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut i3c_probe_completion: *mut completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    '__lbl_cci_failure: {
        rc = (0 as i32);
        soc_info = (((&raw mut (*(e_ctrl)).soc_info)) as *mut cam_hw_soc_info);
        i3c_probe_completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
        microsec = (0 as i64);
        ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_eeprom_power_up\0".as_ptr()) as *const u8), (160 as i32), ((b"%s start power_up\0".as_ptr()) as *const u8), (((&raw mut (*(e_ctrl)).device_name)) as *mut u8));
 };
}
 };
        rc = msm_camera_fill_vreg_params((((&raw mut (*(e_ctrl)).soc_info)) as *mut cam_hw_soc_info), (*(power_info)).power_setting, (*(power_info)).power_setting_size);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_up\0".as_ptr()) as *const u8), (170 as i32), ((b"failed to fill power up vreg params rc:%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        rc = msm_camera_fill_vreg_params((((&raw mut (*(e_ctrl)).soc_info)) as *mut cam_hw_soc_info), (*(power_info)).power_down_setting, (*(power_info)).power_down_setting_size);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_up\0".as_ptr()) as *const u8), (181 as i32), ((b"failed to fill power down vreg params  rc:%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        (*(power_info)).dev = (*(soc_info)).dev;
        if ((((*(e_ctrl)).io_master_info).master_type) == ((4 as i32))) {
            i3c_probe_completion = cam_eeprom_get_i3c_completion(((*(e_ctrl)).soc_info).index);
        }
        rc = cam_sensor_core_power_up(power_info, soc_info, i3c_probe_completion);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_up\0".as_ptr()) as *const u8), (192 as i32), ((b"failed in eeprom power up rc %d\0".as_ptr()) as *const u8), rc);
 };
            cam_hw_notify_v4l2_error_event(((b"cam-eeprom\0".as_ptr()) as *mut u8), ((e_ctrl) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((5 as i32)) as u32), (*(power_info)).fail_type);
            return rc;
        }
        rc = camera_io_init((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_up\0".as_ptr()) as *const u8), (202 as i32), ((b"cci_init failed\0".as_ptr()) as *const u8));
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
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_eeprom_power_up\0".as_ptr()) as *const u8), (210 as i32), ((b"%s end power_up, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(e_ctrl)).device_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
        return rc;
    } // label: cci_failure
    if (cam_sensor_util_power_down(power_info, soc_info)) != 0 {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_up\0".as_ptr()) as *const u8), (216 as i32), ((b"Power down failure\0".as_ptr()) as *const u8));
 };
    }
    return rc;
    0 as i32
}

// source line 227
unsafe extern "C" fn cam_eeprom_power_down(mut e_ctrl: *mut cam_eeprom_ctrl_t) -> i32 {
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_eeprom_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    let mut rc: i32 = (0 as i32);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_eeprom_power_down\0".as_ptr()) as *const u8), (238 as i32), ((b"%s start power_down\0".as_ptr()) as *const u8), (((&raw mut (*(e_ctrl)).device_name)) as *mut u8));
 };
}
 };
    if (!(!(e_ctrl).is_null())) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_down\0".as_ptr()) as *const u8), (242 as i32), ((b"failed: e_ctrl %pK\0".as_ptr()) as *const u8), e_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
    power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    soc_info = (((&raw mut (*(e_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    if (!(!(power_info).is_null())) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_down\0".as_ptr()) as *const u8), (252 as i32), ((b"failed: power_info %pK\0".as_ptr()) as *const u8), power_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_sensor_util_power_down(power_info, soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_power_down\0".as_ptr()) as *const u8), (257 as i32), ((b"power down the core is failed:%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    camera_io_release((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master));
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
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_eeprom_power_down\0".as_ptr()) as *const u8), (267 as i32), ((b"%s end power_down, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(e_ctrl)).device_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
    return rc;
}

// source line 279
unsafe extern "C" fn cam_eeprom_match_id(mut e_ctrl: *mut cam_eeprom_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client: *mut camera_io_master = (((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master);
    let mut id: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    rc = cam_spi_query_id(client, (0 as u32), (((2 as i32)) as u32), (((((((&raw mut (id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((2 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_match_id\0".as_ptr()) as *const u8), (291 as i32), ((b"read 0x%x 0x%x, check 0x%x 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((*(client)).spi_client)).mfr_id0) as i32), (((*((*(client)).spi_client)).device_id0) as i32));
 };
}
 };
    if (((((((*((((&raw mut (id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((((*((*(client)).spi_client)).mfr_id0) as i32)))) || ((((((*((((&raw mut (id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((((*((*(client)).spi_client)).device_id0) as i32))))) {
        return ((19 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_eeprom_parse_read_memory_map(mut of_node: *mut device_node, mut e_ctrl: *mut cam_eeprom_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_eeprom_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    '__lbl_data_mem_free: {
        '__lbl_power_down: {
            rc = (0 as i32);
            if (!(!(e_ctrl).is_null())) {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_read_memory_map\0".as_ptr()) as *const u8), (313 as i32), ((b"failed: e_ctrl is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
            power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
            rc = cam_eeprom_parse_dt_memory_map(of_node, (((&raw mut (*(e_ctrl)).cal_data)) as *mut cam_eeprom_memory_block_t));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_read_memory_map\0".as_ptr()) as *const u8), (323 as i32), ((b"failed: eeprom dt parse rc %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            rc = cam_eeprom_power_up(e_ctrl, power_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_read_memory_map\0".as_ptr()) as *const u8), (328 as i32), ((b"failed: eeprom power up rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_data_mem_free;
            }
            (*(e_ctrl)).cam_eeprom_state = (((2 as i32)) as u32);
            if (((*(e_ctrl)).eeprom_device_type) == ((((2 as i32)) as u32))) {
                rc = cam_eeprom_match_id(e_ctrl);
                if (rc) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_read_memory_map\0".as_ptr()) as *const u8), (336 as i32), ((b"eeprom not matching %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    break '__lbl_power_down;
                }
            }
            rc = cam_eeprom_read_memory(e_ctrl, (((&raw mut (*(e_ctrl)).cal_data)) as *mut cam_eeprom_memory_block_t));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_read_memory_map\0".as_ptr()) as *const u8), (342 as i32), ((b"read_eeprom_memory failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_power_down;
            }
            rc = cam_eeprom_power_down(e_ctrl);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_read_memory_map\0".as_ptr()) as *const u8), (348 as i32), ((b"failed: eeprom power down rc %d\0".as_ptr()) as *const u8), rc);
 };
            }
            (*(e_ctrl)).cam_eeprom_state = (((1 as i32)) as u32);
            return rc;
        } // label: power_down
        cam_eeprom_power_down(e_ctrl);
    } // label: data_mem_free
    vfree(((((*(e_ctrl)).cal_data).mapdata) as *const core::ffi::c_void));
    vfree(((((*(e_ctrl)).cal_data).map) as *const core::ffi::c_void));
    ((*(e_ctrl)).cal_data).num_data = (0 as u32);
    ((*(e_ctrl)).cal_data).num_map = (0 as u32);
    (*(e_ctrl)).cam_eeprom_state = (((1 as i32)) as u32);
    return rc;
    0 as i32
}

// source line 370
unsafe extern "C" fn cam_eeprom_get_dev_handle(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut eeprom_acq_dev: cam_sensor_acquire_dev = core::mem::zeroed::<cam_sensor_acquire_dev>();
    let mut bridge_params: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut cmd: *mut cam_control = ((arg) as *mut cam_control);
    if ((((*(e_ctrl)).bridge_intf).device_hdl) != (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_dev_handle\0".as_ptr()) as *const u8), (378 as i32), ((b"Device is already acquired\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (eeprom_acq_dev))) as *mut cam_sensor_acquire_dev)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_dev_handle\0".as_ptr()) as *const u8), (385 as i32), ((b"EEPROM:ACQUIRE_DEV: copy from user failed\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    (bridge_params).session_hdl = ((core::ptr::read_unaligned(((&raw mut (eeprom_acq_dev).session_handle)) as *const u32)) as i32);
    (bridge_params).ops = (((((&raw mut ((*(e_ctrl)).bridge_intf).ops)) as *mut cam_req_mgr_kmd_ops)) as *mut core::ffi::c_void);
    (bridge_params).v4l2_sub_dev_flag = (0 as i32);
    (bridge_params).media_entity_flag = (0 as i32);
    (bridge_params).r#priv = ((e_ctrl) as *mut core::ffi::c_void);
    (bridge_params).dev_id = (((16 as i32)) as u64);
    core::ptr::write_unaligned(((&raw mut (eeprom_acq_dev).device_handle)) as *mut u32, ((cam_create_device_hdl((((&raw mut (bridge_params))) as *mut cam_create_dev_hdl))) as u32));
    if ((core::ptr::read_unaligned(((&raw mut (eeprom_acq_dev).device_handle)) as *const u32)) <= ((0 as u32))) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_dev_handle\0".as_ptr()) as *const u8), (399 as i32), ((b"Can not create device handle\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    ((*(e_ctrl)).bridge_intf).device_hdl = ((core::ptr::read_unaligned(((&raw mut (eeprom_acq_dev).device_handle)) as *const u32)) as i32);
    ((*(e_ctrl)).bridge_intf).session_hdl = ((core::ptr::read_unaligned(((&raw mut (eeprom_acq_dev).session_handle)) as *const u32)) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_get_dev_handle\0".as_ptr()) as *const u8), (405 as i32), ((b"Device Handle: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (eeprom_acq_dev).device_handle)) as *const u32));
 };
}
 };
    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (eeprom_acq_dev))) as *mut cam_sensor_acquire_dev)) as *const core::ffi::c_void), (24u64))) != 0 {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_dev_handle\0".as_ptr()) as *const u8), (408 as i32), ((b"EEPROM:ACQUIRE_DEV: copy to user failed\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 421
unsafe extern "C" fn cam_eeprom_update_slaveInfo(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut cmd_buf: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_eeprom_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    let mut cmd_i2c_info: *mut cam_cmd_i2c_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_info);
    soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
    cmd_i2c_info = ((cmd_buf) as *mut cam_cmd_i2c_info);
    ((*(soc_private)).i2c_info).slave_addr = ((core::ptr::read_unaligned(((&raw mut (*(cmd_i2c_info)).slave_addr)) as *const u32)) as u16);
    ((*(soc_private)).i2c_info).i2c_freq_mode = core::ptr::read_unaligned(((&raw mut (*(cmd_i2c_info)).i2c_freq_mode)) as *const u8);
    rc = cam_eeprom_update_i2c_info(e_ctrl, (((&raw mut (*(soc_private)).i2c_info)) as *mut cam_eeprom_i2c_info_t));
    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_update_slaveInfo\0".as_ptr()) as *const u8), (438 as i32), ((b"Slave addr: 0x%x Freq Mode: %d\0".as_ptr()) as *const u8), ((((*(soc_private)).i2c_info).slave_addr) as i32), ((((*(soc_private)).i2c_info).i2c_freq_mode) as i32));
 };
}
 };
    return rc;
}

// source line 453
unsafe extern "C" fn cam_eeprom_parse_memory_map(mut data: *mut cam_eeprom_memory_block_t, mut cmd_buf: *mut core::ffi::c_void, mut cmd_length: i32, mut cmd_length_bytes: *mut u32, mut num_map: *mut i32, mut remain_buf_len: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut processed_size: i32 = (0 as i32);
    let mut payload_count: i32 = 0 as i32;
    let mut generic_op_code: u8 = 0 as u8;
    let mut map: *mut cam_eeprom_memory_map_t = (*(data)).map;
    let mut cmm_hdr: *mut common_header = ((cmd_buf) as *mut common_header);
    let mut cmd_length_in_bytes: u16 = (0 as u16);
    let mut i2c_random_wr: *mut cam_cmd_i2c_random_wr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_random_wr);
    let mut i2c_cont_rd: *mut cam_cmd_i2c_continuous_rd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_continuous_rd);
    let mut i2c_poll: *mut cam_cmd_conditional_wait = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_conditional_wait);
    let mut i2c_uncond_wait: *mut cam_cmd_unconditional_wait = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_unconditional_wait);
    let mut validate_size: u64 = (0 as u64);
    generic_op_code = (*(cmm_hdr)).fifth_byte;
    if (((((*(cmm_hdr)).cmd_type) as i32)) == ((5 as i32))) {
        validate_size = (16u64);
    } else {
        if (((((*(cmm_hdr)).cmd_type) as i32)) == ((8 as i32))) {
            validate_size = (12u64);
        } else {
            if (((((*(cmm_hdr)).cmd_type) as i32)) == ((9 as i32))) {
                validate_size = (8u64);
            }
        }
    }
    if ((((remain_buf_len) < (validate_size))) || ((((*(num_map))) >= ((8000 as i32))))) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_memory_map\0".as_ptr()) as *const u8), (485 as i32), ((b"not enough buffer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((((*(cmm_hdr)).cmd_type) as i32)) as i128) {
        5 => '__kf_sw_1: {
            i2c_random_wr = ((cmd_buf) as *mut cam_cmd_i2c_random_wr);
            payload_count = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_random_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32)) as i32);
            if ((((((payload_count) == ((0 as i32)))) || (((payload_count) >= ((100 as i32)))))) || ((((((*(num_map))) as u64)) >= ((((((8000 as i32)).wrapping_sub(payload_count))) as u64))))) {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_memory_map\0".as_ptr()) as *const u8), (498 as i32), ((b"OOB Error\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            cmd_length_in_bytes = (((((16u64)).wrapping_add(((((((payload_count).wrapping_sub((1 as i32)))) as u64)).wrapping_mul((8u64)))))) as u16);
            if ((((cmd_length_in_bytes) as u64)) > (remain_buf_len)) {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_memory_map\0".as_ptr()) as *const u8), (506 as i32), ((b"Not enough buffer remaining\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            {
                cnt = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                    if !(((cnt) < (payload_count))) { break '__kf_loop_2; }
                    (((*(map).wrapping_offset(((((*(num_map))).wrapping_add(cnt))) as isize))).page).addr = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(i2c_random_wr)).random_wr_payload_flex)) as *mut i2c_random_wr_payload)).wrapping_offset((cnt) as isize))).reg_addr)) as *const u32);
                    (((*(map).wrapping_offset(((((*(num_map))).wrapping_add(cnt))) as isize))).page).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_random_wr)).header)) as *mut i2c_rdwr_header)).addr_type)) as *const u8)) as u32);
                    (((*(map).wrapping_offset(((((*(num_map))).wrapping_add(cnt))) as isize))).page).data = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(i2c_random_wr)).random_wr_payload_flex)) as *mut i2c_random_wr_payload)).wrapping_offset((cnt) as isize))).reg_data)) as *const u32);
                    (((*(map).wrapping_offset(((((*(num_map))).wrapping_add(cnt))) as isize))).page).data_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_random_wr)).header)) as *mut i2c_rdwr_header)).data_type)) as *const u8)) as u32);
                    (((*(map).wrapping_offset(((((*(num_map))).wrapping_add(cnt))) as isize))).page).valid_size = (((1 as i32)) as u32);
                }
            }
            { let __lp = (num_map) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((payload_count).wrapping_sub((1 as i32)))); *__lp = __nv; __nv };
            { let __old = processed_size; let __nv = __old.wrapping_add(((cmd_length_in_bytes) as i32)); processed_size = __nv; __nv };
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            i2c_cont_rd = ((cmd_buf) as *mut cam_cmd_i2c_continuous_rd);
            cmd_length_in_bytes = (((12u64)) as u16);
            payload_count = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_cont_rd)).header)) as *mut i2c_rdwr_header)).count)) as *const u32)) as i32);
            if ((((payload_count) as u32)) >= ((((!((0 as u32)))).wrapping_sub((*(data)).num_data)))) {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_memory_map\0".as_ptr()) as *const u8), (533 as i32), ((b"int overflow on eeprom memory block\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (((*(map).wrapping_offset(((*(num_map))) as isize))).mem).addr = core::ptr::read_unaligned(((&raw mut (*(i2c_cont_rd)).reg_addr)) as *const u32);
            (((*(map).wrapping_offset(((*(num_map))) as isize))).mem).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_cont_rd)).header)) as *mut i2c_rdwr_header)).addr_type)) as *const u8)) as u32);
            (((*(map).wrapping_offset(((*(num_map))) as isize))).mem).data_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_cont_rd)).header)) as *mut i2c_rdwr_header)).data_type)) as *const u8)) as u32);
            (((*(map).wrapping_offset(((*(num_map))) as isize))).mem).valid_size = ((payload_count) as u32);
            { let __old = processed_size; let __nv = __old.wrapping_add(((cmd_length_in_bytes) as i32)); processed_size = __nv; __nv };
            { let __lp = ((&raw mut (*(data)).num_data)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(map).wrapping_offset(((*(num_map))) as isize))).mem).valid_size); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            if ((((((generic_op_code) as i32)) == ((2 as i32)))) || (((((generic_op_code) as i32)) == ((3 as i32))))) {
                i2c_uncond_wait = ((cmd_buf) as *mut cam_cmd_unconditional_wait);
                cmd_length_in_bytes = (((8u64)) as u16);
                if (((*(num_map))) < ((1 as i32))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_memory_map\0".as_ptr()) as *const u8), (558 as i32), ((b"invalid map number, num_map=%d\0".as_ptr()) as *const u8), (*(num_map)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (((*(map).wrapping_offset(((((*(num_map))).wrapping_sub((1 as i32)))) as isize))).mem).delay = ((core::ptr::read_unaligned(((&raw mut (*(i2c_uncond_wait)).delay)) as *const i16)) as u32);
                (((*(map).wrapping_offset(((((*(num_map))).wrapping_sub((1 as i32)))) as isize))).page).delay = ((core::ptr::read_unaligned(((&raw mut (*(i2c_uncond_wait)).delay)) as *const i16)) as u32);
                (((*(map).wrapping_offset(((((*(num_map))).wrapping_sub((1 as i32)))) as isize))).pageen).delay = ((core::ptr::read_unaligned(((&raw mut (*(i2c_uncond_wait)).delay)) as *const i16)) as u32);
            } else {
                if ((((generic_op_code) as i32)) == ((1 as i32))) {
                    i2c_poll = ((cmd_buf) as *mut cam_cmd_conditional_wait);
                    cmd_length_in_bytes = (((20u64)) as u16);
                    (((*(map).wrapping_offset(((*(num_map))) as isize))).poll).addr = core::ptr::read_unaligned(((&raw mut (*(i2c_poll)).reg_addr)) as *const u32);
                    (((*(map).wrapping_offset(((*(num_map))) as isize))).poll).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(i2c_poll)).addr_type)) as *const u8)) as u32);
                    (((*(map).wrapping_offset(((*(num_map))) as isize))).poll).data = core::ptr::read_unaligned(((&raw mut (*(i2c_poll)).reg_data)) as *const u32);
                    (((*(map).wrapping_offset(((*(num_map))) as isize))).poll).data_type = ((core::ptr::read_unaligned(((&raw mut (*(i2c_poll)).data_type)) as *const u8)) as u32);
                    (((*(map).wrapping_offset(((*(num_map))) as isize))).poll).delay = ((core::ptr::read_unaligned(((&raw mut (*(i2c_poll)).timeout)) as *const u16)) as u32);
                    (((*(map).wrapping_offset(((*(num_map))) as isize))).poll).valid_size = (((1 as i32)) as u32);
                }
            }
            { let __old = processed_size; let __nv = __old.wrapping_add(((cmd_length_in_bytes) as i32)); processed_size = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    (*(cmd_length_bytes)) = ((processed_size) as u32);
    return rc;
}

// source line 595
unsafe extern "C" fn cam_eeprom_get_i2c_ptr(mut i2c_reg_settings: *mut i2c_settings_array, mut size: u32) -> *mut i2c_settings_list {
    let mut tmp: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    tmp = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_eeprom_get_i2c_ptr\0".as_ptr()) as *const u8), (600 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut i2c_settings_list);
    if ((tmp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list))) {
        list_add_tail((((&raw mut (*(tmp)).list)) as *mut list_head), (((&raw mut (*(i2c_reg_settings)).list_head)) as *mut list_head));
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    }
    ((*(tmp)).seq_settings).reg_data = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"cam_eeprom_get_i2c_ptr\0".as_ptr()) as *const u8), (609 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((size) as u64), (1u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((size) as u64), (1u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut u8);
    if ((((*(tmp)).seq_settings).reg_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        list_del((((&raw mut (*(tmp)).list)) as *mut list_head));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((tmp) as *const core::ffi::c_void)); } } else { { kvfree(((tmp) as *const core::ffi::c_void)); } });
        tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    }
    ((*(tmp)).seq_settings).size = size;
    return tmp;
}

// source line 621
unsafe extern "C" fn cam_eeprom_handle_continuous_write(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut cam_cmd_i2c_continuous_wr: *mut cam_cmd_i2c_continuous_wr, mut i2c_reg_settings: *mut i2c_settings_array, mut cmd_length_in_bytes: *mut u32, mut offset: *mut i32, mut list: *mut *mut list_head) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_deallocate_i2c_list: {
        rc = (0 as i32);
        cnt = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_handle_continuous_write\0".as_ptr()) as *const u8), (633 as i32), ((b"Total Size: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32));
 };
}
 };
        i2c_list = cam_eeprom_get_i2c_ptr(i2c_reg_settings, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32));
        if ((((i2c_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list)))) || (((((*(i2c_list)).seq_settings).reg_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_eeprom_handle_continuous_write\0".as_ptr()) as *const u8), (639 as i32), ((b"Failed in allocating i2c_list\0".as_ptr()) as *const u8));
 };
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((i2c_list) as *const core::ffi::c_void)); } } else { { kvfree(((i2c_list) as *const core::ffi::c_void)); } });
            return ((12 as i32)).wrapping_neg();
        }
        (*(cmd_length_in_bytes)) = (((((12 as u64)).wrapping_add((((8u64)).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32)) as u64)))))) as u32);
        if ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).op_code)) as *const u8)) as i32)) == ((3 as i32))) {
            (*(i2c_list)).op_code = (((1 as i32)) as u32);
        } else {
            if ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).op_code)) as *const u8)) as i32)) == ((5 as i32))) {
                (*(i2c_list)).op_code = (((2 as i32)) as u32);
            } else {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_deallocate_i2c_list;
            }
        }
        ((*(i2c_list)).seq_settings).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).addr_type)) as *const u8)) as u32);
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_handle_continuous_write\0".as_ptr()) as *const u8), (663 as i32), ((b"Write Address: 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cam_cmd_i2c_continuous_wr)).reg_addr)) as *const u32));
 };
        if (((*(i2c_list)).op_code) == ((((2 as i32)) as u32))) {
            (*(i2c_list)).op_code = (0 as u32);
            ((*(e_ctrl)).eebin_info).start_address = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_i2c_continuous_wr)).reg_addr)) as *const u32);
            ((*(e_ctrl)).eebin_info).size = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
            { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_handle_continuous_write\0".as_ptr()) as *const u8), (671 as i32), ((b"Header Count: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32));
 };
}
 };
            ((*(e_ctrl)).eebin_info).is_valid = (((1 as i32)) as u32);
            ((*(i2c_list)).seq_settings).reg_addr = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_i2c_continuous_wr)).reg_addr)) as *const u32);
        } else {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_handle_continuous_write\0".as_ptr()) as *const u8), (677 as i32), ((b"Burst Mode Not Supported\n\0".as_ptr()) as *const u8));
 };
        }
        { let __lp = (offset) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(cnt); *__lp = __nv; __nv };
        (*(list)) = (((&raw mut (*(i2c_list)).list)) as *mut list_head);
        return rc;
    } // label: deallocate_i2c_list
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(i2c_list)).seq_settings).reg_data) as *const core::ffi::c_void)); } } else { { kvfree(((((*(i2c_list)).seq_settings).reg_data) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((i2c_list) as *const core::ffi::c_void)); } } else { { kvfree(((i2c_list) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 688
unsafe extern "C" fn cam_eeprom_handle_delay(mut cmd_buf: *mut *mut u32, mut generic_op_code: u16, mut i2c_reg_settings: *mut i2c_settings_array, mut offset: u32, mut byte_cnt: *mut u32, mut list_ptr: *mut list_head, mut remain_buf_len: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut cmd_uncond_wait: *mut cam_cmd_unconditional_wait = (((*(cmd_buf))) as *mut cam_cmd_unconditional_wait);
    if ((remain_buf_len) < ((8u64))) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_handle_delay\0".as_ptr()) as *const u8), (702 as i32), ((b"Not Enough buffer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((list_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_eeprom_handle_delay\0".as_ptr()) as *const u8), (707 as i32), ((b"Invalid list ptr\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((offset) > ((0 as u32))) {
        i2c_list = { {
}
(((((((list_ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
        if ((((generic_op_code) as i32)) == ((2 as i32))) {
            ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((((offset).wrapping_sub((((1 as i32)) as u32)))) as isize))).delay = ((core::ptr::read_unaligned(((&raw mut (*(cmd_uncond_wait)).delay)) as *const i16)) as u32);
        } else {
            ((*(i2c_list)).i2c_settings).delay = ((core::ptr::read_unaligned(((&raw mut (*(cmd_uncond_wait)).delay)) as *const i16)) as u16);
        }
        { let __lp = (cmd_buf) as *mut *mut u32; let __old = *__lp; let __nv = __old.wrapping_offset(((2 as u64)) as isize); *__lp = __nv; __nv };
        { let __lp = (byte_cnt) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((8u64)) as u32)); *__lp = __nv; __nv };
    } else {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_eeprom_handle_delay\0".as_ptr()) as *const u8), (728 as i32), ((b"Delay Rxed before any buffer: %d\0".as_ptr()) as *const u8), offset);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 742
unsafe extern "C" fn cam_eeprom_parse_write_memory_packet(mut csl_packet: *mut cam_packet, mut e_ctrl: *mut cam_eeprom_ctrl_t) -> i32 {
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut generic_pkt_addr: u64 = 0 as u64;
    let mut pkt_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut total_cmd_buf_in_bytes: u32 = 0 as u32;
    let mut processed_cmd_buf_in_bytes: u32 = 0 as u32;
    let mut cmm_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut cmd_length_in_bytes: u32 = 0 as u32;
    let mut i2c_info: *mut cam_cmd_i2c_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_info);
    let mut list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut generic_op_code: u16 = 0 as u16;
    let mut off: u32 = 0 as u32;
    let mut master: i32 = 0 as i32;
    let mut cci: *mut cam_sensor_cci_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_cci_client);
    let mut cam_cmd_i2c_continuous_wr: *mut cam_cmd_i2c_continuous_wr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_continuous_wr);
    '__lbl_end: {
        cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
        offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        rc = (0 as i32);
        cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        pkt_len = (0 as u64);
        remain_len = (0 as u64);
        total_cmd_buf_in_bytes = (0 as u32);
        processed_cmd_buf_in_bytes = (0 as u32);
        cmm_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
        cmd_length_in_bytes = (0 as u32);
        i2c_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_info);
        offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
        { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (765 as i32), ((b"Number of Command Buffers: %d\0".as_ptr()) as *const u8), (*(csl_packet)).num_cmd_buf);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(csl_packet)).num_cmd_buf))) { break '__kf_loop_1; }
                list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                off = (0 as u32);
                rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                if (rc) != 0 {
                    return rc;
                }
                total_cmd_buf_in_bytes = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                processed_cmd_buf_in_bytes = (0 as u32);
                if (!((total_cmd_buf_in_bytes) != 0)) {
                    continue '__kf_loop_1;
                }
                rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (generic_pkt_addr))) as *mut u64), (((&raw mut (pkt_len))) as *mut u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (786 as i32), ((b"Failed to get cpu buf\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
                cmd_buf = ((generic_pkt_addr) as *mut u32);
                if (!(!(cmd_buf).is_null())) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (792 as i32), ((b"invalid cmd buf\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if ((((pkt_len) < ((8u64)))) || (((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) > (((pkt_len).wrapping_sub((8u64))))))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (800 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                remain_len = ((pkt_len).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)));
                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                if ((((total_cmd_buf_in_bytes) as u64)) > (remain_len)) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (809 as i32), ((b"Not enough buffer for command\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                master = ((*(e_ctrl)).io_master_info).master_type;
                cci = ((*(e_ctrl)).io_master_info).cci_client;
                '__kf_loop_2: while ((processed_cmd_buf_in_bytes) < (total_cmd_buf_in_bytes)) {
                    if ((((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64)))) < ((8u64))) {
                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (819 as i32), ((b"Not Enough buffer\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    cmm_hdr = ((cmd_buf) as *mut common_header);
                    generic_op_code = (((*(cmm_hdr)).fifth_byte) as u16);
                    match (((((*(cmm_hdr)).cmd_type) as i32)) as i128) {
                        4 => '__kf_sw_3: {
                            i2c_info = ((cmd_buf) as *mut cam_cmd_i2c_info);
                            if ((((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64)))) < ((8u64))) {
                                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (831 as i32), ((b"Not enough buf\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            if ((master) == ((1 as i32))) {
                                (*(cci)).cci_i2c_master = (*(e_ctrl)).cci_i2c_master;
                                (*(cci)).i2c_freq_mode = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as u32);
                                (*(cci)).sid = ((((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) >> (((1 as i32)) as u32))) as u16);
                                { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (845 as i32), ((b"Slave addr: 0x%x Freq Mode: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as i32));
 };
}
 };
                            } else {
                                if ((master) == ((2 as i32))) {
                                    (*((*(((*(e_ctrl)).io_master_info).qup_client)).i2c_client)).addr = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) as u16);
                                    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (851 as i32), ((b"Slave addr: 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32));
 };
}
 };
                                } else {
                                    if ((master) == ((3 as i32))) {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (854 as i32), ((b"No Need of Slave Info\0".as_ptr()) as *const u8));
 };
                                    } else {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (858 as i32), ((b"Invalid Master type: %d\0".as_ptr()) as *const u8), master);
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_end;
                                    }
                                }
                            }
                            cmd_length_in_bytes = (((8u64)) as u32);
                            { let __old = processed_cmd_buf_in_bytes; let __nv = __old.wrapping_add(cmd_length_in_bytes); processed_cmd_buf_in_bytes = __nv; __nv };
                            { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u32 = cmd_length_in_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                            break '__kf_sw_3;
                        },
                        7 => '__kf_sw_3: {
                            {
                                cam_cmd_i2c_continuous_wr = ((cmd_buf) as *mut cam_cmd_i2c_continuous_wr);
                                if ((((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64)))) < ((20u64))) {
                                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (875 as i32), ((b"Not enough buf\0".as_ptr()) as *const u8));
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (881 as i32), ((b"CAMERA_SENSOR_CMD_TYPE_I2C_CONT_WR\0".as_ptr()) as *const u8));
 };
}
 };
                                rc = cam_eeprom_handle_continuous_write(e_ctrl, cam_cmd_i2c_continuous_wr, (((&raw mut (*(e_ctrl)).wr_settings)) as *mut i2c_settings_array), (((&raw mut (cmd_length_in_bytes))) as *mut u32), (((((&raw mut (off))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (889 as i32), ((b"Failed in continuous write %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_end;
                                }
                                { let __old = processed_cmd_buf_in_bytes; let __nv = __old.wrapping_add(cmd_length_in_bytes); processed_cmd_buf_in_bytes = __nv; __nv };
                                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        9 => '__kf_sw_3: {
                            {
                                { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (901 as i32), ((b"CAMERA_SENSOR_CMD_TYPE_WAIT\0".as_ptr()) as *const u8));
 };
}
 };
                                if ((((((generic_op_code) as i32)) == ((2 as i32)))) || (((((generic_op_code) as i32)) == ((3 as i32))))) {
                                    rc = cam_eeprom_handle_delay((((&raw mut (cmd_buf))) as *mut *mut u32), generic_op_code, (((&raw mut (*(e_ctrl)).wr_settings)) as *mut i2c_settings_array), off, (((&raw mut (cmd_length_in_bytes))) as *mut u32), list, ((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64))));
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (916 as i32), ((b"delay hdl failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_end;
                                    }
                                    { let __old = processed_cmd_buf_in_bytes; let __nv = __old.wrapping_add(cmd_length_in_bytes); processed_cmd_buf_in_bytes = __nv; __nv };
                                    { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                } else {
                                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (926 as i32), ((b"Wrong Wait Command: %d\0".as_ptr()) as *const u8), ((generic_op_code) as i32));
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                break '__kf_sw_3;
                            }
                        },
                        _ => '__kf_sw_3: {
                            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_write_memory_packet\0".as_ptr()) as *const u8), (935 as i32), ((b"Invalid Cmd_type rxed: %d\n\0".as_ptr()) as *const u8), (((*(cmm_hdr)).cmd_type) as i32));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__kf_sw_3;
                        },
                    }
                }
                cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
            }
        }
        return rc;
    } // label: end
    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
    return rc;
    0 as i32
}

// source line 955
unsafe extern "C" fn cam_eeprom_init_pkt_parser(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut csl_packet: *mut cam_packet) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut generic_pkt_addr: u64 = 0 as u64;
    let mut pkt_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut total_cmd_buf_in_bytes: u32 = 0 as u32;
    let mut processed_cmd_buf_in_bytes: u32 = 0 as u32;
    let mut cmm_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut cmd_length_in_bytes: u32 = 0 as u32;
    let mut i2c_info: *mut cam_cmd_i2c_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_info);
    let mut num_map: i32 = 0 as i32;
    let mut map: *mut cam_eeprom_memory_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_memory_map_t);
    let mut soc_private: *mut cam_eeprom_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        i = (0 as i32);
        cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
        offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        pkt_len = (0 as u64);
        remain_len = (0 as u64);
        total_cmd_buf_in_bytes = (0 as u32);
        processed_cmd_buf_in_bytes = (0 as u32);
        cmm_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
        cmd_length_in_bytes = (0 as u32);
        i2c_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_info);
        num_map = ((1 as i32)).wrapping_neg();
        map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_memory_map_t);
        soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
        power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
        ((*(e_ctrl)).cal_data).map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((800000 as u64));
    {
    }
} else {
    _res = vzalloc_noprof((800000 as u64));
}
_res } }) as *mut cam_eeprom_memory_map_t);
        if (!(!(((*(e_ctrl)).cal_data).map).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (982 as i32), ((b"failed\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        map = ((*(e_ctrl)).cal_data).map;
        offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
        { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(csl_packet)).num_cmd_buf))) { break '__kf_loop_1; }
                rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                if (rc) != 0 {
                    return rc;
                }
                total_cmd_buf_in_bytes = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                processed_cmd_buf_in_bytes = (0 as u32);
                if (!((total_cmd_buf_in_bytes) != 0)) {
                    continue '__kf_loop_1;
                }
                rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (generic_pkt_addr))) as *mut u64), (((&raw mut (pkt_len))) as *mut u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1004 as i32), ((b"Failed to get cpu buf\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
                cmd_buf = ((generic_pkt_addr) as *mut u32);
                if (!(!(cmd_buf).is_null())) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1009 as i32), ((b"invalid cmd buf\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if ((((pkt_len) < ((8u64)))) || (((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) > (((pkt_len).wrapping_sub((8u64))))))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1017 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                remain_len = ((pkt_len).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)));
                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                if ((((total_cmd_buf_in_bytes) as u64)) > (remain_len)) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1025 as i32), ((b"Not enough buffer for command\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                '__kf_loop_2: while ((processed_cmd_buf_in_bytes) < (total_cmd_buf_in_bytes)) {
                    if ((((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64)))) < ((8u64))) {
                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1033 as i32), ((b"Not enough buf\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    cmm_hdr = ((cmd_buf) as *mut common_header);
                    match (((((*(cmm_hdr)).cmd_type) as i32)) as i128) {
                        4 => '__kf_sw_3: {
                            i2c_info = ((cmd_buf) as *mut cam_cmd_i2c_info);
                            if ((((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64)))) < ((8u64))) {
                                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1043 as i32), ((b"Not enough buf\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            if ((((num_map).wrapping_add((1 as i32)))) >= ((8000 as i32))) {
                                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1050 as i32), ((b"OOB map read error\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            ((*(map).wrapping_offset((((num_map).wrapping_add((1 as i32)))) as isize))).saddr = core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32);
                            rc = cam_eeprom_update_slaveInfo(e_ctrl, ((cmd_buf) as *mut core::ffi::c_void));
                            cmd_length_in_bytes = (((8u64)) as u32);
                            { let __old = processed_cmd_buf_in_bytes; let __nv = __old.wrapping_add(cmd_length_in_bytes); processed_cmd_buf_in_bytes = __nv; __nv };
                            { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                            break '__kf_sw_3;
                        },
                        2 | 3 => '__kf_sw_3: {
                            cmd_length_in_bytes = total_cmd_buf_in_bytes;
                            rc = cam_sensor_update_power_settings(((cmd_buf) as *mut core::ffi::c_void), cmd_length_in_bytes, power_info, ((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64))));
                            { let __old = processed_cmd_buf_in_bytes; let __nv = __old.wrapping_add(cmd_length_in_bytes); processed_cmd_buf_in_bytes = __nv; __nv };
                            { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1078 as i32), ((b"Failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            break '__kf_sw_3;
                        },
                        5 | 8 | 9 => '__kf_sw_3: {
                            { let __old = num_map; let __nv = (__old).wrapping_add(1); num_map = __nv; __old };
                            rc = cam_eeprom_parse_memory_map((((&raw mut (*(e_ctrl)).cal_data)) as *mut cam_eeprom_memory_block_t), ((cmd_buf) as *mut core::ffi::c_void), ((total_cmd_buf_in_bytes) as i32), (((&raw mut (cmd_length_in_bytes))) as *mut u32), (((&raw mut (num_map))) as *mut i32), ((remain_len).wrapping_sub(((processed_cmd_buf_in_bytes) as u64))));
                            { let __old = processed_cmd_buf_in_bytes; let __nv = __old.wrapping_add(cmd_length_in_bytes); processed_cmd_buf_in_bytes = __nv; __nv };
                            { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1096 as i32), ((b"Parse memory map failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_init_pkt_parser\0".as_ptr()) as *const u8), (1102 as i32), ((b"Invalid cmd_type 0x%x\0".as_ptr()) as *const u8), (((*(cmm_hdr)).cmd_type) as i32));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        },
                    }
                }
                ((*(e_ctrl)).cal_data).num_map = ((((num_map).wrapping_add((1 as i32)))) as u32);
                cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
            }
        }
        return rc;
    } // label: end
    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
    return rc;
    0 as i32
}

// source line 1125
unsafe extern "C" fn cam_eeprom_get_cal_data(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut csl_packet: *mut cam_packet) -> i32 {
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut i: u32 = (0 as u32);
    let mut plane_offset: u64 = 0 as u64;
    let mut mem_handle: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut buf_addr: u64 = 0 as u64;
    let mut buf_size: u64 = 0 as u64;
    let mut read_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remain_len: u64 = (0 as u64);
    io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
    plane_offset = (((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    mem_handle = (*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1145 as i32), ((b"number of IO configs: %d:\0".as_ptr()) as *const u8), (*(csl_packet)).num_io_configs);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(csl_packet)).num_io_configs))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1148 as i32), ((b"Direction: %d:\0".as_ptr()) as *const u8), (*(io_cfg)).direction);
 };
}
 };
            if (((*(io_cfg)).direction) == ((((2 as i32)) as u32))) {
                rc = cam_mem_get_cpu_buf(mem_handle, (((&raw mut (buf_addr))) as *mut u64), (((&raw mut (buf_size))) as *mut u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1154 as i32), ((b"Fail in get buffer: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                if ((buf_size) <= (plane_offset)) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1158 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                    cam_mem_put_cpu_buf(mem_handle);
                    rc = ((22 as i32)).wrapping_neg();
                    return rc;
                }
                remain_len = ((buf_size).wrapping_sub(plane_offset));
                { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1166 as i32), ((b"buf_addr : %pK, buf_size : %zu\n\0".as_ptr()) as *const u8), ((buf_addr) as *mut core::ffi::c_void), buf_size);
 };
}
 };
                read_buffer = ((buf_addr) as *mut u8);
                if (!(!(read_buffer).is_null())) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1171 as i32), ((b"invalid buffer to copy data\0".as_ptr()) as *const u8));
 };
                    cam_mem_put_cpu_buf(mem_handle);
                    rc = ((22 as i32)).wrapping_neg();
                    return rc;
                }
                { let __old = read_buffer; let __nv = __old.wrapping_offset((plane_offset) as isize); read_buffer = __nv; __nv };
                if ((remain_len) < (((((*(e_ctrl)).cal_data).num_data) as u64))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1180 as i32), ((b"failed to copy, Invalid size\0".as_ptr()) as *const u8));
 };
                    cam_mem_put_cpu_buf(mem_handle);
                    rc = ((22 as i32)).wrapping_neg();
                    return rc;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1187 as i32), ((b"copy the data, len:%d\0".as_ptr()) as *const u8), ((*(e_ctrl)).cal_data).num_data);
 };
}
 };
                memcpy(((read_buffer) as *mut core::ffi::c_void), ((((*(e_ctrl)).cal_data).mapdata) as *const core::ffi::c_void), ((((*(e_ctrl)).cal_data).num_data) as u64));
                cam_mem_put_cpu_buf(mem_handle);
            } else {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_cal_data\0".as_ptr()) as *const u8), (1192 as i32), ((b"Invalid direction\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
            }
        }
    }
    return rc;
}

// source line 1200
unsafe extern "C" fn delete_eeprom_request(mut i2c_array: *mut i2c_settings_array) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut i2c_next: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    if ((i2c_array) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"delete_eeprom_request\0".as_ptr()) as *const u8), (1206 as i32), ((b"FATAL:: Invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut i2c_settings_list = { {
}
((((((((*((((&raw mut (*(i2c_array)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut i2c_settings_list = i2c_next; i2c_list = __v; __v }; { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_array)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(i2c_list)).seq_settings).reg_data) as *const core::ffi::c_void)); } } else { { kvfree(((((*(i2c_list)).seq_settings).reg_data) as *const core::ffi::c_void)); } });
            list_del((((&raw mut (*(i2c_list)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((i2c_list) as *const core::ffi::c_void)); } } else { { kvfree(((i2c_list) as *const core::ffi::c_void)); } });
        }
    }
    INIT_LIST_HEAD((((&raw mut (*(i2c_array)).list_head)) as *mut list_head));
    (*(i2c_array)).is_settings_valid = (0 as i32);
    return rc;
}

// source line 1228
unsafe extern "C" fn cam_eeprom_write(mut e_ctrl: *mut cam_eeprom_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    '__lbl_del_req: {
        rc = (0 as i32);
        i2c_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
        i2c_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
        i2c_set = (((&raw mut (*(e_ctrl)).wr_settings)) as *mut i2c_settings_array);
        if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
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
                    rc = camera_io_dev_write_continuous((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((1 as i32)) as u8));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_write\0".as_ptr()) as *const u8), (1244 as i32), ((b"Error in EEPROM write\0".as_ptr()) as *const u8));
 };
                        break '__lbl_del_req;
                    }
                }
            }
        }
    } // label: del_req
    delete_eeprom_request(i2c_set);
    return rc;
    0 as i32
}

// source line 1262
unsafe extern "C" fn cam_eeprom_pkt_parse(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ioctl_ctrl: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut dev_config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut generic_pkt_addr: u64 = 0 as u64;
    let mut pkt_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut soc_private: *mut cam_eeprom_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    '__lbl_error: {
        '__lbl_memdata_free: {
            '__lbl_power_down: {
                '__lbl_put_ref: {
                    '__lbl_end: {
                        rc = (0 as i32);
                        ioctl_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
                        remain_len = (0 as u64);
                        csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                        csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                        soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
                        power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
                        ioctl_ctrl = ((arg) as *mut cam_control);
                        if (copy_from_user((((((&raw mut (dev_config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(ioctl_ctrl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                        rc = cam_mem_get_cpu_buf((((dev_config).packet_handle) as i32), (((&raw mut (generic_pkt_addr))) as *mut u64), (((&raw mut (pkt_len))) as *mut u64));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1286 as i32), ((b"error in converting command Handle Error: %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        remain_len = pkt_len;
                        if (((((64u64)) > (pkt_len))) || ((((dev_config).offset) >= (((pkt_len).wrapping_sub((64u64))))))) {
                            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1296 as i32), ((b"Inval cam_packet strut size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), pkt_len);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_put_ref;
                        }
                        { let __old = remain_len; let __nv = __old.wrapping_sub((dev_config).offset); remain_len = __nv; __nv };
                        csl_packet_u = ((((generic_pkt_addr).wrapping_add((((((dev_config).offset) as u32)) as u64)))) as *mut cam_packet);
                        rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1306 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_put_ref;
                        }
                        match ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) as i128) {
                            0 => '__kf_sw_1: {
                                if (((((*(e_ctrl)).userspace_probe) as i32)) == ((0 as i32))) {
                                    rc = cam_eeprom_parse_read_memory_map((*(((*(e_ctrl)).soc_info).dev)).of_node, e_ctrl);
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1316 as i32), ((b"Failed: rc : %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_end;
                                    }
                                    rc = cam_eeprom_get_cal_data(e_ctrl, csl_packet);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (16 as i32), (2 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1322 as i32), ((b"failed to get calibration data rc %d\0".as_ptr()) as *const u8), rc);
 };
                                    }
                                    vfree(((((*(e_ctrl)).cal_data).mapdata) as *const core::ffi::c_void));
                                    ((*(e_ctrl)).cal_data).mapdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                                    vfree(((((*(e_ctrl)).cal_data).map) as *const core::ffi::c_void));
                                    ((*(e_ctrl)).cal_data).map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_memory_map_t);
                                    ((*(e_ctrl)).cal_data).num_data = (0 as u32);
                                    ((*(e_ctrl)).cal_data).num_map = (0 as u32);
                                    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1331 as i32), ((b"Returning the data using kernel probe\0".as_ptr()) as *const u8));
 };
}
 };
                                    break '__kf_sw_1;
                                }
                                rc = cam_eeprom_init_pkt_parser(e_ctrl, csl_packet);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1337 as i32), ((b"Failed in parsing the pkt\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_end;
                                }
                                ((*(e_ctrl)).cal_data).mapdata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((((*(e_ctrl)).cal_data).num_data) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((((*(e_ctrl)).cal_data).num_data) as u64));
}
_res } }) as *mut u8);
                                if (!(!(((*(e_ctrl)).cal_data).mapdata).is_null())) {
                                    rc = ((12 as i32)).wrapping_neg();
                                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1345 as i32), ((b"failed\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_error;
                                }
                                rc = cam_eeprom_power_up(e_ctrl, (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1352 as i32), ((b"failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_memdata_free;
                                }
                                if (((*(e_ctrl)).eeprom_device_type) == ((((2 as i32)) as u32))) {
                                    rc = cam_eeprom_match_id(e_ctrl);
                                    if (rc) != 0 {
                                        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1360 as i32), ((b"eeprom not matching %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                                        break '__lbl_memdata_free;
                                    }
                                }
                                (*(e_ctrl)).cam_eeprom_state = (((2 as i32)) as u32);
                                rc = cam_eeprom_read_memory(e_ctrl, (((&raw mut (*(e_ctrl)).cal_data)) as *mut cam_eeprom_memory_block_t));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1369 as i32), ((b"read_eeprom_memory failed\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_power_down;
                                }
                                rc = cam_eeprom_get_cal_data(e_ctrl, csl_packet);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (16 as i32), (2 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1375 as i32), ((b"failed to get calibration data rc %d\0".as_ptr()) as *const u8), rc);
 };
                                }
                                rc = cam_eeprom_power_down(e_ctrl);
                                (*(e_ctrl)).cam_eeprom_state = (((1 as i32)) as u32);
                                vfree(((((*(e_ctrl)).cal_data).mapdata) as *const core::ffi::c_void));
                                ((*(e_ctrl)).cal_data).mapdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                                vfree(((((*(e_ctrl)).cal_data).map) as *const core::ffi::c_void));
                                ((*(e_ctrl)).cal_data).map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_memory_map_t);
                                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
                                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
                                (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                                (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                                (*(power_info)).power_setting_size = (0 as u16);
                                (*(power_info)).power_down_setting_size = (0 as u16);
                                ((*(e_ctrl)).cal_data).num_data = (0 as u32);
                                ((*(e_ctrl)).cal_data).num_map = (0 as u32);
                                break '__kf_sw_1;
                            },
                            1 => '__kf_sw_1: {
                                {
                                    i2c_reg_settings = (((&raw mut (*(e_ctrl)).wr_settings)) as *mut i2c_settings_array);
                                    (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                                    rc = cam_eeprom_parse_write_memory_packet(csl_packet, e_ctrl);
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1400 as i32), ((b"Failed: rc : %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_end;
                                    }
                                    rc = cam_eeprom_power_up(e_ctrl, (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1407 as i32), ((b"failed power up rc %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_memdata_free;
                                    }
                                    usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
                                    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1415 as i32), ((b"Calling Erase : %d start Address: 0x%x size: %d\0".as_ptr()) as *const u8), rc, ((*(e_ctrl)).eebin_info).start_address, ((*(e_ctrl)).eebin_info).size);
 };
}
 };
                                    rc = camera_io_dev_erase((((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master), ((*(e_ctrl)).eebin_info).start_address, ((*(e_ctrl)).eebin_info).size);
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1421 as i32), ((b"Failed in erase : %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_memdata_free;
                                    }
                                    usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
                                    rc = cam_eeprom_write(e_ctrl);
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1430 as i32), ((b"Failed: rc : %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_memdata_free;
                                    }
                                    rc = cam_eeprom_power_down(e_ctrl);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1436 as i32), ((b"failed power down rc %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_memdata_free;
                                    }
                                    break '__kf_sw_1;
                                }
                            },
                            _ => '__kf_sw_1: {
                                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_pkt_parse\0".as_ptr()) as *const u8), (1444 as i32), ((b"Invalid op-code 0x%x\0".as_ptr()) as *const u8), ((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32))));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__kf_sw_1;
                            },
                        }
                    } // label: end
                    cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
                } // label: put_ref
                cam_mem_put_cpu_buf((((dev_config).packet_handle) as i32));
                return rc;
            } // label: power_down
            cam_eeprom_power_down(e_ctrl);
        } // label: memdata_free
        vfree(((((*(e_ctrl)).cal_data).mapdata) as *const core::ffi::c_void));
        ((*(e_ctrl)).cal_data).mapdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    } // label: error
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    vfree(((((*(e_ctrl)).cal_data).map) as *const core::ffi::c_void));
    ((*(e_ctrl)).cal_data).map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_memory_map_t);
    ((*(e_ctrl)).cal_data).num_data = (0 as u32);
    ((*(e_ctrl)).cal_data).num_map = (0 as u32);
    (*(e_ctrl)).cam_eeprom_state = (((1 as i32)) as u32);
    cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    cam_mem_put_cpu_buf((((dev_config).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 1474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_eeprom_shutdown(mut e_ctrl: *mut cam_eeprom_ctrl_t) {
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_eeprom_soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    if (((*(e_ctrl)).cam_eeprom_state) == ((0 as u32))) {
        return;
    }
    if (((*(e_ctrl)).cam_eeprom_state) == ((((2 as i32)) as u32))) {
        rc = cam_eeprom_power_down(e_ctrl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_shutdown\0".as_ptr()) as *const u8), (1487 as i32), ((b"EEPROM Power down failed\0".as_ptr()) as *const u8));
 };
        }
        (*(e_ctrl)).cam_eeprom_state = (((1 as i32)) as u32);
    }
    if (((*(e_ctrl)).cam_eeprom_state) == ((((1 as i32)) as u32))) {
        rc = cam_destroy_device_hdl(((*(e_ctrl)).bridge_intf).device_hdl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_shutdown\0".as_ptr()) as *const u8), (1494 as i32), ((b"destroying the device hdl\0".as_ptr()) as *const u8));
 };
        }
        ((*(e_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
        ((*(e_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(e_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
        (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        (*(power_info)).power_setting_size = (0 as u16);
        (*(power_info)).power_down_setting_size = (0 as u16);
    }
    (*(e_ctrl)).cam_eeprom_state = (0 as u32);
}

// source line 1518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_eeprom_driver_cmd(mut e_ctrl: *mut cam_eeprom_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut eeprom_cap: cam_eeprom_query_cap_t = core::mem::zeroed::<cam_eeprom_query_cap_t>();
    let mut cmd: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    '__lbl_release_mutex: {
        rc = (0 as i32);
        eeprom_cap = { let mut __init: cam_eeprom_query_cap_t = core::mem::zeroed();
__init.slot_info = (0 as u32);
__init };
        cmd = ((arg) as *mut cam_control);
        if (((!(!(e_ctrl).is_null()))) || ((!(!(cmd).is_null())))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1525 as i32), ((b"Invalid Arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1531 as i32), ((b"Invalid handle type: %d\0".as_ptr()) as *const u8), (*(cmd)).handle_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(e_ctrl)).eeprom_mutex)) as *mut mutex));
        match (((*(cmd)).op_code) as i128) {
            257 => '__kf_sw_1: {
                core::ptr::write_unaligned(((&raw mut (eeprom_cap).slot_info)) as *mut u32, ((*(e_ctrl)).soc_info).index);
                if (((((*(e_ctrl)).userspace_probe) as i32)) == ((0 as i32))) {
                    core::ptr::write_unaligned(((&raw mut (eeprom_cap).eeprom_kernel_probe)) as *mut u16, (((1 as i32)) as u16));
                } else {
                    core::ptr::write_unaligned(((&raw mut (eeprom_cap).eeprom_kernel_probe)) as *mut u16, (0 as u16));
                }
                core::ptr::write_unaligned(((&raw mut (eeprom_cap).is_multimodule_mode)) as *mut u16, (*(e_ctrl)).is_multimodule_mode);
                if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (eeprom_cap))) as *mut cam_eeprom_query_cap_t)) as *const core::ffi::c_void), (8u64))) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1550 as i32), ((b"Failed Copy to User\0".as_ptr()) as *const u8));
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_release_mutex;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1554 as i32), ((b"eeprom_cap: ID: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (eeprom_cap).slot_info)) as *const u32));
 };
}
 };
                break '__kf_sw_1;
            },
            258 => '__kf_sw_1: {
                rc = cam_eeprom_get_dev_handle(e_ctrl, arg);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1559 as i32), ((b"Failed to acquire dev\0".as_ptr()) as *const u8));
 };
                    break '__lbl_release_mutex;
                }
                (*(e_ctrl)).cam_eeprom_state = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            262 => '__kf_sw_1: {
                if (((*(e_ctrl)).cam_eeprom_state) != ((((1 as i32)) as u32))) {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (16 as i32), (2 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1569 as i32), ((b"Not in right state to release : %d\0".as_ptr()) as *const u8), (*(e_ctrl)).cam_eeprom_state);
 };
                    break '__lbl_release_mutex;
                }
                if ((((*(e_ctrl)).bridge_intf).device_hdl) == (((1 as i32)).wrapping_neg())) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1577 as i32), ((b"Invalid Handles: link hdl: %d device hdl: %d\0".as_ptr()) as *const u8), ((*(e_ctrl)).bridge_intf).device_hdl, ((*(e_ctrl)).bridge_intf).link_hdl);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_release_mutex;
                }
                rc = cam_destroy_device_hdl(((*(e_ctrl)).bridge_intf).device_hdl);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1584 as i32), ((b"failed in destroying the device hdl\0".as_ptr()) as *const u8));
 };
                }
                ((*(e_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                ((*(e_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
                ((*(e_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
                (*(e_ctrl)).cam_eeprom_state = (0 as u32);
                break '__kf_sw_1;
            },
            261 => '__kf_sw_1: {
                rc = cam_eeprom_pkt_parse(e_ctrl, arg);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1593 as i32), ((b"Failed in eeprom pkt Parsing\0".as_ptr()) as *const u8));
 };
                    break '__lbl_release_mutex;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_driver_cmd\0".as_ptr()) as *const u8), (1598 as i32), ((b"invalid opcode\0".as_ptr()) as *const u8));
 };
}
 };
                break '__kf_sw_1;
            },
        }
    } // label: release_mutex
    mutex_unlock((((&raw mut (*(e_ctrl)).eeprom_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

