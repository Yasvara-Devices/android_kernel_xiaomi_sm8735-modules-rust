// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_io
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_io/cam_sensor_io.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_dev_poll(mut io_master_info: *mut camera_io_master, mut addr: u32, mut data: u16, mut data_mask: u32, mut addr_type: u32, mut data_type: u32, mut delay_ms: u32) -> i32 {
    let mut mask: i16 = ((((data_mask) & ((((255 as i32)) as u32)))) as i16);
    if (!(!(io_master_info).is_null())) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_poll\0".as_ptr()) as *const u8), (25 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(io_master_info)).master_type) as i128) {
        1 => '__kf_sw_1: {
            return cam_cci_i2c_poll((*(io_master_info)).cci_client, addr, data, ((mask) as u16), data_type, addr_type, delay_ms);
        },
        2 => '__kf_sw_1: {
            if (!(!((*(io_master_info)).qup_client).is_null())) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_poll\0".as_ptr()) as *const u8), (35 as i32), ((b"qup_client is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            return cam_qup_i2c_poll((*((*(io_master_info)).qup_client)).i2c_client, addr, data, ((data_mask) as u16), addr_type, data_type, delay_ms);
        },
        4 => '__kf_sw_1: {
            if (!(!((*(io_master_info)).qup_client).is_null())) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_poll\0".as_ptr()) as *const u8), (42 as i32), ((b"qup_client is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            return cam_qup_i3c_poll((*((*(io_master_info)).qup_client)).i3c_client, addr, data, ((data_mask) as u16), addr_type, data_type, delay_ms);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_poll\0".as_ptr()) as *const u8), (48 as i32), ((b"Invalid Master Type: %d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_dev_erase(mut io_master_info: *mut camera_io_master, mut addr: u32, mut size: u32) -> i32 {
    if (!(!(io_master_info).is_null())) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_erase\0".as_ptr()) as *const u8), (58 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((size) == ((0 as u32))) {
        return (0 as i32);
    }
    match (((*(io_master_info)).master_type) as i128) {
        3 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"camera_io_dev_erase\0".as_ptr()) as *const u8), (67 as i32), ((b"Calling SPI Erase\0".as_ptr()) as *const u8));
 };
}
 };
            return cam_spi_erase(io_master_info, addr, (((2 as i32)) as u32), size);
        },
        2 | 1 | 4 => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_erase\0".as_ptr()) as *const u8), (73 as i32), ((b"Erase not supported on Master Type: %d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_erase\0".as_ptr()) as *const u8), (76 as i32), ((b"Invalid Master Type: %d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_dev_read(mut io_master_info: *mut camera_io_master, mut addr: u32, mut data: *mut u32, mut addr_type: u32, mut data_type: u32, mut is_probing: bool) -> i32 {
    if (!(!(io_master_info).is_null())) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_read\0".as_ptr()) as *const u8), (89 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(io_master_info)).master_type) as i128) {
        3 => '__kf_sw_1: {
            return cam_spi_read(io_master_info, addr, data, addr_type, data_type);
        },
        2 => '__kf_sw_1: {
            if (!(!((*(io_master_info)).qup_client).is_null())) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_read\0".as_ptr()) as *const u8), (98 as i32), ((b"Invalid Args: qup_client: NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            return cam_qup_i2c_read((*((*(io_master_info)).qup_client)).i2c_client, addr, data, addr_type, data_type);
        },
        1 => '__kf_sw_1: {
            return cam_cci_i2c_read((*(io_master_info)).cci_client, addr, data, addr_type, data_type, is_probing);
        },
        4 => '__kf_sw_1: {
            if (!(!((*(io_master_info)).qup_client).is_null())) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_read\0".as_ptr()) as *const u8), (108 as i32), ((b"Invalid Args: qup_client: NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            return cam_qup_i3c_read((*((*(io_master_info)).qup_client)).i3c_client, addr, data, addr_type, data_type);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_read\0".as_ptr()) as *const u8), (114 as i32), ((b"Invalid Master Type: %d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_dev_read_seq(mut io_master_info: *mut camera_io_master, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut data_type: u32, mut num_bytes: i32) -> i32 {
    match (((*(io_master_info)).master_type) as i128) {
        1 => '__kf_sw_1: {
            return cam_camera_cci_i2c_read_seq((*(io_master_info)).cci_client, addr, data, addr_type, data_type, ((num_bytes) as u32));
        },
        2 => '__kf_sw_1: {
            if (!(!((*(io_master_info)).qup_client).is_null())) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_read_seq\0".as_ptr()) as *const u8), (131 as i32), ((b"Invalid Args: qup_client: NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            return cam_qup_i2c_read_seq((*((*(io_master_info)).qup_client)).i2c_client, addr, data, addr_type, ((num_bytes) as u32));
        },
        3 => '__kf_sw_1: {
            return cam_spi_read_seq(io_master_info, addr, data, addr_type, num_bytes);
        },
        4 => '__kf_sw_1: {
            if (!(!((*(io_master_info)).qup_client).is_null())) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_read_seq\0".as_ptr()) as *const u8), (140 as i32), ((b"Invalid Args: qup_client: NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            return cam_qup_i3c_read_seq((*((*(io_master_info)).qup_client)).i3c_client, addr, data, addr_type, ((num_bytes) as u32));
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_read_seq\0".as_ptr()) as *const u8), (146 as i32), ((b"Invalid Master Type: %d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_dev_write(mut io_master_info: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut setting_segment_num: i32 = (0 as i32);
    let mut setting_size: i32 = (0 as i32);
    let mut is_segment_write: bool = ((0 as i32)) != 0;
    if (((!(!(write_setting).is_null()))) || ((!(!(io_master_info).is_null())))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_write\0".as_ptr()) as *const u8), (166 as i32), ((b"Input parameters not valid ws: %pK ioinfo: %pK\0".as_ptr()) as *const u8), write_setting, io_master_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(write_setting)).reg_setting).is_null())) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_write\0".as_ptr()) as *const u8), (171 as i32), ((b"Invalid Register Settings\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(io_master_info)).master_type) as i128) {
        1 => '__kf_sw_1: {
            return cam_cci_i2c_write_table(io_master_info, write_setting);
        },
        2 => '__kf_sw_1: {
            setting_size = (((*(write_setting)).size) as i32);
            setting_segment_num = { let __a: i32 = setting_size; let __b: i32 = (2500 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            '__kf_loop_2: while ((i) < (setting_segment_num)) {
                (*(write_setting)).size = (((2500 as i32)) as u32);
                { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"camera_io_dev_write\0".as_ptr()) as *const u8), (187 as i32), ((b"total size: %d, segment index: %d, write size:%d\0".as_ptr()) as *const u8), setting_size, i, (*(write_setting)).size);
 };
                rc = cam_qup_i2c_write_table(io_master_info, write_setting);
                if ((rc) != ((0 as i32))) {
                    (*(write_setting)).size = ((setting_size) as u32);
                    { let __lp = ((&raw mut (*(write_setting)).reg_setting)) as *mut *mut cam_sensor_i2c_reg_array; let __old = *__lp; let __nv = __old.wrapping_offset(((((i).wrapping_mul((2500 as i32)))) as isize).wrapping_neg()); *__lp = __nv; __nv };
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"camera_io_dev_write\0".as_ptr()) as *const u8), (194 as i32), ((b"write segment:%d failed!\0".as_ptr()) as *const u8), i);
 };
                    return rc;
                }
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                is_segment_write = ((1 as i32)) != 0;
                { let __lp = ((&raw mut (*(write_setting)).reg_setting)) as *mut *mut cam_sensor_i2c_reg_array; let __old = *__lp; let __nv = __old.wrapping_offset(((2500 as i32)) as isize); *__lp = __nv; __nv };
            }
            if is_segment_write {
                (*(write_setting)).size = ((((setting_size).wrapping_sub(((setting_segment_num).wrapping_mul((2500 as i32)))))) as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"camera_io_dev_write\0".as_ptr()) as *const u8), (206 as i32), ((b" the rest of segment write size:%d\0".as_ptr()) as *const u8), (*(write_setting)).size);
 };
}
 };
            }
            if (((*(write_setting)).size) > ((0 as u32))) {
                rc = cam_qup_i2c_write_table(io_master_info, write_setting);
            }
            if is_segment_write {
                (*(write_setting)).size = ((setting_size) as u32);
                { let __lp = ((&raw mut (*(write_setting)).reg_setting)) as *mut *mut cam_sensor_i2c_reg_array; let __old = *__lp; let __nv = __old.wrapping_offset(((((setting_segment_num).wrapping_mul((2500 as i32)))) as isize).wrapping_neg()); *__lp = __nv; __nv };
            }
            return rc;
        },
        3 => '__kf_sw_1: {
            return cam_spi_write_table(io_master_info, write_setting);
        },
        4 => '__kf_sw_1: {
            return cam_qup_i3c_write_table(io_master_info, write_setting);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_write\0".as_ptr()) as *const u8), (224 as i32), ((b"Invalid Master Type:%d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_dev_write_continuous(mut io_master_info: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting, mut cam_sensor_i2c_write_flag: u8) -> i32 {
    if (((!(!(write_setting).is_null()))) || ((!(!(io_master_info).is_null())))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_write_continuous\0".as_ptr()) as *const u8), (237 as i32), ((b"Input parameters not valid ws: %pK ioinfo: %pK\0".as_ptr()) as *const u8), write_setting, io_master_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(write_setting)).reg_setting).is_null())) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_write_continuous\0".as_ptr()) as *const u8), (242 as i32), ((b"Invalid Register Settings\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(io_master_info)).master_type) as i128) {
        1 => '__kf_sw_1: {
            return cam_cci_i2c_write_continuous_table(io_master_info, write_setting, cam_sensor_i2c_write_flag);
        },
        2 => '__kf_sw_1: {
            return cam_qup_i2c_write_continuous_table(io_master_info, write_setting, cam_sensor_i2c_write_flag);
        },
        3 => '__kf_sw_1: {
            return cam_spi_write_table(io_master_info, write_setting);
        },
        4 => '__kf_sw_1: {
            return cam_qup_i3c_write_continuous_table(io_master_info, write_setting, cam_sensor_i2c_write_flag);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_dev_write_continuous\0".as_ptr()) as *const u8), (259 as i32), ((b"Invalid Master Type:%d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_init(mut io_master_info: *mut camera_io_master) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(io_master_info).is_null())) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (270 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(io_master_info)).master_type) as i128) {
        1 => '__kf_sw_1: {
            (*((*(io_master_info)).cci_client)).cci_subdev = cam_cci_get_subdev((((*((*(io_master_info)).cci_client)).cci_device) as i32));
            return cam_sensor_cci_i2c_util((*(io_master_info)).cci_client, (0 as u16));
        },
        4 => '__kf_sw_1: {
            if (((((*(io_master_info)).qup_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client)))) && ((((*((*(io_master_info)).qup_client)).i3c_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i3c_device))))) {
                let mut parent_dev: *mut device = ((*((*((*(io_master_info)).qup_client)).i3c_client)).dev).parent;
                if ((parent_dev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
                    if (((((((((*(parent_dev)).of_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) && ((((*((*(parent_dev)).of_node)).data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) && (((((*((*(io_master_info)).qup_client)).i3c_wait_for_hotjoin) as i32)) != 0))) && (((((*((*(io_master_info)).qup_client)).pm_ctrl_client_enable) as i32)) != 0)) {
                        (*((((*((*(parent_dev)).of_node)).data) as *mut u32))) = (((1 as i32)) as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (294 as i32), ((b"%s:%d: %s: SET of_node->data: %d\0".as_ptr()) as *const u8), ((b"camera_io_init\0".as_ptr()) as *const u8), (294 as i32), (((&raw mut (*(io_master_info)).sensor_name)) as *mut u8), (*((((*((*(parent_dev)).of_node)).data) as *mut u32))));
 };
}
 };
                    }
                    if (*((*(io_master_info)).qup_client)).pm_ctrl_client_enable {
                        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (300 as i32), ((b"%s:%d: %s: wait_for_hotjoin: %d I3C_MASTER: Calling get_sync\0".as_ptr()) as *const u8), ((b"camera_io_init\0".as_ptr()) as *const u8), (300 as i32), (((&raw mut (*(io_master_info)).sensor_name)) as *mut u8), (((*((*(io_master_info)).qup_client)).i3c_wait_for_hotjoin) as i32));
 };
}
 };
                        rc = pm_runtime_get_sync(parent_dev);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (39 as i32), (2 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (305 as i32), ((b"Fail I3C getsync rc: %d for parent: %s\0".as_ptr()) as *const u8), rc, dev_name(((parent_dev) as *const device)));
 };
                        }
                    }
                    if (((((((((*(parent_dev)).of_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) && ((((*((*(parent_dev)).of_node)).data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) && (((((*((*(io_master_info)).qup_client)).i3c_wait_for_hotjoin) as i32)) != 0))) && (((((*((*(io_master_info)).qup_client)).pm_ctrl_client_enable) as i32)) != 0)) {
                        (*((((*((*(parent_dev)).of_node)).data) as *mut u32))) = (0 as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (316 as i32), ((b"%s:%d: %s: SET of_node->data: %d\0".as_ptr()) as *const u8), ((b"camera_io_init\0".as_ptr()) as *const u8), (316 as i32), (((&raw mut (*(io_master_info)).sensor_name)) as *mut u8), (*((((*((*(parent_dev)).of_node)).data) as *mut u32))));
 };
}
 };
                    }
                }
            }
            return (0 as i32);
        },
        2 => '__kf_sw_1: {
            if (((((((((*(io_master_info)).qup_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client)))) && ((((*((*(io_master_info)).qup_client)).i2c_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)))))) && ((((*((*((*(io_master_info)).qup_client)).i2c_client)).adapter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_adapter)))))) && (((((*((*(io_master_info)).qup_client)).pm_ctrl_client_enable) as i32)) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (327 as i32), ((b"%s:%d: %s: I2C_MASTER: Calling get_sync\0".as_ptr()) as *const u8), ((b"camera_io_init\0".as_ptr()) as *const u8), (327 as i32), (((&raw mut (*(io_master_info)).sensor_name)) as *mut u8));
 };
}
 };
                rc = pm_runtime_get_sync(((*((*((*((*(io_master_info)).qup_client)).i2c_client)).adapter)).dev).parent);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (331 as i32), ((b"Failed to get sync rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            return (0 as i32);
        },
        3 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_init\0".as_ptr()) as *const u8), (338 as i32), ((b"Invalid Master Type:%d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_io_release(mut io_master_info: *mut camera_io_master) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(io_master_info).is_null())) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_release\0".as_ptr()) as *const u8), (349 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(io_master_info)).master_type) as i128) {
        1 => '__kf_sw_1: {
            return cam_sensor_cci_i2c_util((*(io_master_info)).cci_client, (((1 as i32)) as u16));
        },
        4 => '__kf_sw_1: {
            if (((((((*(io_master_info)).qup_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client)))) && ((((*((*(io_master_info)).qup_client)).i3c_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i3c_device)))))) && (((((*((*(io_master_info)).qup_client)).pm_ctrl_client_enable) as i32)) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"camera_io_release\0".as_ptr()) as *const u8), (361 as i32), ((b"%s:%d: %s: I3C_MASTER: Calling put_sync\0".as_ptr()) as *const u8), ((b"camera_io_release\0".as_ptr()) as *const u8), (361 as i32), (((&raw mut (*(io_master_info)).sensor_name)) as *mut u8));
 };
}
 };
                rc = pm_runtime_put_sync(((*((*((*(io_master_info)).qup_client)).i3c_client)).dev).parent);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (39 as i32), (2 as i32), ((b"camera_io_release\0".as_ptr()) as *const u8), (368 as i32), ((b"Failed to I3C PUT_SYNC rc: %d parent: %s\0".as_ptr()) as *const u8), rc, dev_name(((((*((*((*(io_master_info)).qup_client)).i3c_client)).dev).parent) as *const device)));
 };
                }
            }
            return (0 as i32);
        },
        2 => '__kf_sw_1: {
            if (((((((((*(io_master_info)).qup_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client)))) && ((((*((*(io_master_info)).qup_client)).i2c_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)))))) && ((((*((*((*(io_master_info)).qup_client)).i2c_client)).adapter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_adapter)))))) && (((((*((*(io_master_info)).qup_client)).pm_ctrl_client_enable) as i32)) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"camera_io_release\0".as_ptr()) as *const u8), (378 as i32), ((b"%s:%d: %s: I2C_MASTER: Calling put_sync\0".as_ptr()) as *const u8), ((b"camera_io_release\0".as_ptr()) as *const u8), (378 as i32), (((&raw mut (*(io_master_info)).sensor_name)) as *mut u8));
 };
}
 };
                pm_runtime_put_sync(((*((*((*((*(io_master_info)).qup_client)).i2c_client)).adapter)).dev).parent);
            }
            return (0 as i32);
        },
        3 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"camera_io_release\0".as_ptr()) as *const u8), (385 as i32), ((b"Invalid Master Type:%d\0".as_ptr()) as *const u8), (*(io_master_info)).master_type);
 };
        },
    }
    return ((22 as i32)).wrapping_neg();
}

