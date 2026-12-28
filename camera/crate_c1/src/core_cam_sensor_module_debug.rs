// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_module_debug
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_module_debug.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut devices: cam_sensor_i2c_devices = unsafe { { let mut __init: cam_sensor_i2c_devices = core::mem::zeroed();
__init } };
    pub static mut display_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    #[unsafe(no_mangle)]
    pub static i2c_operations: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(i2c_read);
__init.write = Some(i2c_write);
__init } };
}
use __globals::debugfs_root;
use __globals::devices;
use __globals::display_buf;
pub use __globals::i2c_operations;

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_module_get_io_master(mut device_type: i32, mut instance_number: i32, mut is_on: *mut bool) -> *mut camera_io_master {
    let mut io_master: *mut camera_io_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master);
    (*(is_on)) = ((0 as i32)) != 0;
    match ((device_type) as i128) {
        0 => '__kf_sw_1: {
            io_master = (if ((instance_number) >= ((devices).num_actuator)) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master) } else { (((&raw mut (*((*((((&raw mut (devices).actuator)) as *mut *mut cam_actuator_ctrl_t)).wrapping_offset((instance_number) as isize)))).io_master_info)) as *mut camera_io_master) });
            if !(io_master).is_null() {
                (*(is_on)) = ((if (((*((*((((&raw mut (devices).actuator)) as *mut *mut cam_actuator_ctrl_t)).wrapping_offset((instance_number) as isize)))).cam_act_state) == ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            io_master = (if ((instance_number) >= ((devices).num_eeprom)) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master) } else { (((&raw mut (*((*((((&raw mut (devices).eeprom)) as *mut *mut cam_eeprom_ctrl_t)).wrapping_offset((instance_number) as isize)))).io_master_info)) as *mut camera_io_master) });
            if !(io_master).is_null() {
                (*(is_on)) = ((if (((*((*((((&raw mut (devices).eeprom)) as *mut *mut cam_eeprom_ctrl_t)).wrapping_offset((instance_number) as isize)))).cam_eeprom_state) == ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            io_master = (if ((instance_number) >= ((devices).num_flash)) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master) } else { (((&raw mut (*((*((((&raw mut (devices).flash)) as *mut *mut cam_flash_ctrl)).wrapping_offset((instance_number) as isize)))).io_master_info)) as *mut camera_io_master) });
            if !(io_master).is_null() {
                (*(is_on)) = ((if (((*((*((((&raw mut (devices).flash)) as *mut *mut cam_flash_ctrl)).wrapping_offset((instance_number) as isize)))).flash_state) >= ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            io_master = (if ((instance_number) >= ((devices).num_ois)) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master) } else { (((&raw mut (*((*((((&raw mut (devices).ois)) as *mut *mut cam_ois_ctrl_t)).wrapping_offset((instance_number) as isize)))).io_master_info)) as *mut camera_io_master) });
            if !(io_master).is_null() {
                (*(is_on)) = ((if (((*((*((((&raw mut (devices).ois)) as *mut *mut cam_ois_ctrl_t)).wrapping_offset((instance_number) as isize)))).cam_ois_state) >= ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            io_master = (if ((instance_number) >= ((devices).num_sensor)) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master) } else { (((&raw mut (*((*((((&raw mut (devices).sensor)) as *mut *mut cam_sensor_ctrl_t)).wrapping_offset((instance_number) as isize)))).io_master_info)) as *mut camera_io_master) });
            if !(io_master).is_null() {
                (*(is_on)) = ((if (((*((*((((&raw mut (devices).sensor)) as *mut *mut cam_sensor_ctrl_t)).wrapping_offset((instance_number) as isize)))).sensor_state) >= ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_module_get_io_master\0".as_ptr()) as *const u8), (89 as i32), ((b"Unrecognized sensor device type: %d\0".as_ptr()) as *const u8), device_type);
 };
            break '__kf_sw_1;
        },
    }
    return io_master;
}

// source line 96
unsafe extern "C" fn cam_sensor_module_parse_line(mut p_line: *const u8, mut reg_list: *mut cam_sensor_i2c_reg_setting, mut io_master: *mut *mut camera_io_master, mut is_read: *mut bool, mut power_state: *mut bool) -> i32 {
    let mut device_type: i32 = 0 as i32;
    let mut instance_number: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut reg_array: *mut cam_sensor_i2c_reg_array = (*(reg_list)).reg_setting;
    if (!((strlen(p_line)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_module_parse_line\0".as_ptr()) as *const u8), (107 as i32), ((b"Sensor debugfs string: %s\0".as_ptr()) as *const u8), p_line);
 };
}
 };
    if (((((((*(p_line).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((114 as i32)))) || ((((((*(p_line).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((82 as i32))))) {
        (*(is_read)) = ((1 as i32)) != 0;
        rc = sscanf((p_line).wrapping_offset(((2 as i32)) as isize), ((b"%x,%d,%d,%d,%d\0".as_ptr()) as *const u8), (((&raw mut (*(reg_array)).reg_addr)) as *mut u32), (((&raw mut (*(reg_list)).addr_type)) as *mut u32), (((&raw mut (*(reg_list)).data_type)) as *mut u32), (((&raw mut (device_type))) as *mut i32), (((&raw mut (instance_number))) as *mut i32));
        if ((rc) == ((5 as i32))) {
            (*(io_master)) = cam_sensor_module_get_io_master(device_type, instance_number, power_state);
            return (0 as i32);
        }
    } else {
        if (((((((*(p_line).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((119 as i32)))) || ((((((*(p_line).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((87 as i32))))) {
            (*(is_read)) = ((0 as i32)) != 0;
            rc = sscanf((p_line).wrapping_offset(((2 as i32)) as isize), ((b"%x,%x,%d,%d,%d,%d,%d\0".as_ptr()) as *const u8), (((&raw mut (*(reg_array)).reg_addr)) as *mut u32), (((&raw mut (*(reg_array)).reg_data)) as *mut u32), (((&raw mut (*(reg_array)).delay)) as *mut u32), (((&raw mut (*(reg_list)).addr_type)) as *mut u32), (((&raw mut (*(reg_list)).data_type)) as *mut u32), (((&raw mut (device_type))) as *mut i32), (((&raw mut (instance_number))) as *mut i32));
            if ((rc) == ((7 as i32))) {
                (*(io_master)) = cam_sensor_module_get_io_master(device_type, instance_number, power_state);
                return (0 as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 137
unsafe extern "C" fn cam_sensor_get_device_status(mut offset: i32) {
    let mut i: i32 = 0 as i32;
    let mut line_buffer: [u8; 150] = core::mem::zeroed::<[u8; 150]>();
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if !(display_buf).is_null() {
        start = (display_buf).wrapping_offset((offset) as isize);
    } else {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((devices).num_actuator))) { break '__kf_loop_1; }
            snprintf((((&raw mut (line_buffer))) as *mut u8), (((150 as i32)) as u64), ((b"Device: %s, \t %u, state: %d, ID(device_type, instance_number): %d, %d\n\0".as_ptr()) as *const u8), (((&raw mut (*((*((((&raw mut (devices).actuator)) as *mut *mut cam_actuator_ctrl_t)).wrapping_offset((i) as isize)))).device_name)) as *mut u8), ((*((*((((&raw mut (devices).actuator)) as *mut *mut cam_actuator_ctrl_t)).wrapping_offset((i) as isize)))).soc_info).index, (*((*((((&raw mut (devices).actuator)) as *mut *mut cam_actuator_ctrl_t)).wrapping_offset((i) as isize)))).cam_act_state, (0 as i32), i);
            strlcat(start, (((((&raw mut (line_buffer))) as *mut u8)) as *const u8), (((((3000 as i32)).wrapping_sub(offset))) as u64));
        }
    }
    memset((((((&raw mut (line_buffer))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((150 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((devices).num_eeprom))) { break '__kf_loop_2; }
            snprintf((((&raw mut (line_buffer))) as *mut u8), (((150 as i32)) as u64), ((b"Device: %s, \t\t %u, state: %d, ID(device_type, instance_number): %d, %d\n\0".as_ptr()) as *const u8), (((&raw mut (*((*((((&raw mut (devices).eeprom)) as *mut *mut cam_eeprom_ctrl_t)).wrapping_offset((i) as isize)))).device_name)) as *mut u8), ((*((*((((&raw mut (devices).eeprom)) as *mut *mut cam_eeprom_ctrl_t)).wrapping_offset((i) as isize)))).soc_info).index, (*((*((((&raw mut (devices).eeprom)) as *mut *mut cam_eeprom_ctrl_t)).wrapping_offset((i) as isize)))).cam_eeprom_state, (1 as i32), i);
            strlcat(start, (((((&raw mut (line_buffer))) as *mut u8)) as *const u8), (((((3000 as i32)).wrapping_sub(offset))) as u64));
        }
    }
    memset((((((&raw mut (line_buffer))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((150 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((devices).num_flash))) { break '__kf_loop_3; }
            snprintf((((&raw mut (line_buffer))) as *mut u8), (((150 as i32)) as u64), ((b"Device: %s, \t\t %u, state: %d, ID(device_type, instance_number): %d, %d\n\0".as_ptr()) as *const u8), (((&raw mut (*((*((((&raw mut (devices).flash)) as *mut *mut cam_flash_ctrl)).wrapping_offset((i) as isize)))).device_name)) as *mut u8), ((*((*((((&raw mut (devices).flash)) as *mut *mut cam_flash_ctrl)).wrapping_offset((i) as isize)))).soc_info).index, (*((*((((&raw mut (devices).flash)) as *mut *mut cam_flash_ctrl)).wrapping_offset((i) as isize)))).flash_state, (2 as i32), i);
            strlcat(start, (((((&raw mut (line_buffer))) as *mut u8)) as *const u8), (((((3000 as i32)).wrapping_sub(offset))) as u64));
        }
    }
    memset((((((&raw mut (line_buffer))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((150 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((devices).num_ois))) { break '__kf_loop_4; }
            snprintf((((&raw mut (line_buffer))) as *mut u8), (((150 as i32)) as u64), ((b"Device: %s, \t\t %u, state: %d, ID(device_type, instance_number): %d, %d\n\0".as_ptr()) as *const u8), (((&raw mut (*((*((((&raw mut (devices).ois)) as *mut *mut cam_ois_ctrl_t)).wrapping_offset((i) as isize)))).device_name)) as *mut u8), ((*((*((((&raw mut (devices).ois)) as *mut *mut cam_ois_ctrl_t)).wrapping_offset((i) as isize)))).soc_info).index, (*((*((((&raw mut (devices).ois)) as *mut *mut cam_ois_ctrl_t)).wrapping_offset((i) as isize)))).cam_ois_state, (3 as i32), i);
            strlcat(start, (((((&raw mut (line_buffer))) as *mut u8)) as *const u8), (((((3000 as i32)).wrapping_sub(offset))) as u64));
        }
    }
    memset((((((&raw mut (line_buffer))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((150 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((devices).num_sensor))) { break '__kf_loop_5; }
            snprintf((((&raw mut (line_buffer))) as *mut u8), (((150 as i32)) as u64), ((b"Device: %s, \t\t %u, state: %d, ID(device_type, instance_number): %d, %d\n\0".as_ptr()) as *const u8), (((&raw mut (*((*((((&raw mut (devices).sensor)) as *mut *mut cam_sensor_ctrl_t)).wrapping_offset((i) as isize)))).sensor_name)) as *mut u8), ((*((*((((&raw mut (devices).sensor)) as *mut *mut cam_sensor_ctrl_t)).wrapping_offset((i) as isize)))).soc_info).index, (*((*((((&raw mut (devices).sensor)) as *mut *mut cam_sensor_ctrl_t)).wrapping_offset((i) as isize)))).sensor_state, (4 as i32), i);
            strlcat(start, (((((&raw mut (line_buffer))) as *mut u8)) as *const u8), (((((3000 as i32)).wrapping_sub(offset))) as u64));
        }
    }
    memset((((((&raw mut (line_buffer))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((150 as i32)) as u64));
}

// source line 189
unsafe extern "C" fn i2c_read(mut t_file: *mut file, mut t_char: *mut u8, mut t_size_t: u64, mut t_loff_t: *mut i64) -> i64 {
    let mut count: i64 = (0 as i64);
    if !(display_buf).is_null() {
        count = simple_read_from_buffer(((t_char) as *mut core::ffi::c_void), t_size_t, t_loff_t, ((display_buf) as *const core::ffi::c_void), (((3000 as i32)) as u64));
        memset(((display_buf) as *mut core::ffi::c_void), (0 as i32), (((3000 as i32)) as u64));
    }
    return count;
}

// source line 203
unsafe extern "C" fn i2c_write(mut t_file: *mut file, mut t_char: *const u8, mut t_size_t: u64, mut t_loff_t: *mut i64) -> i64 {
    let mut bytes_written: i64 = 0 as i64;
    let mut rc: i64 = 0 as i64;
    let mut read_write: cam_sensor_i2c_reg_setting = core::mem::zeroed::<cam_sensor_i2c_reg_setting>();
    let mut reg_array: cam_sensor_i2c_reg_array = core::mem::zeroed::<cam_sensor_i2c_reg_array>();
    let mut io_master: *mut camera_io_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master);
    let mut line_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_read: bool = false;
    let mut power_state: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        bytes_written = (0 as i64);
        rc = (0 as i64);
        io_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master);
        line_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        input_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (!(!(display_buf).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        line_buffer = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((150 as u64), (3264 as u32), ((b"i2c_write\0".as_ptr()) as *const u8), (217 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((150 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((150 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
        if (!(!(line_buffer).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        input_buf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3000 as u64), (3264 as u32), ((b"i2c_write\0".as_ptr()) as *const u8), (220 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3000 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3000 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut u8);
        if (!(!(input_buf).is_null())) {
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((line_buffer) as *const core::ffi::c_void)); } } else { { kvfree(((line_buffer) as *const core::ffi::c_void)); } });
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        memset(((display_buf) as *mut core::ffi::c_void), (0 as i32), (((3000 as i32)) as u64));
        (read_write).reg_setting = (((&raw mut (reg_array))) as *mut cam_sensor_i2c_reg_array);
        bytes_written = simple_write_to_buffer(((input_buf) as *mut core::ffi::c_void), (((2999 as i32)) as u64), t_loff_t, ((t_char) as *const core::ffi::c_void), t_size_t);
        (*(input_buf).wrapping_offset((((bytes_written).wrapping_add((((1 as i32)) as i64)))) as isize)) = (0 as u8);
        rc = ((cam_sensor_module_parse_line(((input_buf) as *const u8), (((&raw mut (read_write))) as *mut cam_sensor_i2c_reg_setting), (((&raw mut (io_master))) as *mut *mut camera_io_master), (((&raw mut (is_read))) as *mut bool), (((&raw mut (power_state))) as *mut bool))) as i64);
        if (!((rc) != 0)) {
            if (!(power_state)) {
                snprintf(line_buffer, (((150 as i32)) as u64), ((b"Dev not on\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            if (!(is_read)) {
                (read_write).size = (((1 as i32)) as u32);
                rc = ((camera_io_dev_write(io_master, (((&raw mut (read_write))) as *mut cam_sensor_i2c_reg_setting))) as i64);
                if (rc) != 0 {
                    snprintf(line_buffer, (((150 as i32)) as u64), ((b"Error: 0x%X, 0x%X, rc: %zu\n\0".as_ptr()) as *const u8), (*((read_write).reg_setting)).reg_addr, (*((read_write).reg_setting)).reg_data, rc);
                    strlcat(display_buf, ((line_buffer) as *const u8), (((3000 as i32)) as u64));
                }
            } else {
                rc = ((camera_io_dev_read(io_master, (*((read_write).reg_setting)).reg_addr, (((&raw mut (*((read_write).reg_setting)).reg_data)) as *mut u32), (read_write).addr_type, (read_write).data_type, ((0 as i32)) != 0)) as i64);
                if (!((rc) != 0)) {
                    snprintf(line_buffer, (((150 as i32)) as u64), ((b"Read data: 0x%X\n\0".as_ptr()) as *const u8), (*((read_write).reg_setting)).reg_data);
                } else {
                    snprintf(line_buffer, (((150 as i32)) as u64), ((b"Error, rc: %zu\n\0".as_ptr()) as *const u8), rc);
                }
                strlcat(display_buf, ((line_buffer) as *const u8), (((3000 as i32)) as u64));
            }
        } else {
            sized_strscpy(display_buf, ((b"Read format: r/R, reg_addr(hex), addr_type, data_type, device_type, instance_id (ID pair)\nWrite format: w/W, reg_addr(hex), reg_value(hex), delay, addr_type, data_type, device_type, instance_id (ID pair)\n\0".as_ptr()) as *const u8), (((3000 as i32)) as u64));
            cam_sensor_get_device_status(((strlen(((b"Read format: r/R, reg_addr(hex), addr_type, data_type, device_type, instance_id (ID pair)\nWrite format: w/W, reg_addr(hex), reg_value(hex), delay, addr_type, data_type, device_type, instance_id (ID pair)\n\0".as_ptr()) as *const u8))) as i32));
        }
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((line_buffer) as *const core::ffi::c_void)); } } else { { kvfree(((line_buffer) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((input_buf) as *const core::ffi::c_void)); } } else { { kvfree(((input_buf) as *const core::ffi::c_void)); } });
    return bytes_written;
    0 as i64
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_module_add_i2c_device(mut ctrl_struct: *mut core::ffi::c_void, mut device_type: i32) {
    if (!(cam_debugfs_available())) {
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_module_add_i2c_device\0".as_ptr()) as *const u8), (288 as i32), ((b"Adding device type: %d\0".as_ptr()) as *const u8), device_type);
 };
}
 };
    match ((device_type) as i128) {
        0 => '__kf_sw_1: {
            (*((((&raw mut (devices).actuator)) as *mut *mut cam_actuator_ctrl_t)).wrapping_offset(({ let __lp = ((&raw mut (devices).num_actuator)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((ctrl_struct) as *mut cam_actuator_ctrl_t);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*((((&raw mut (devices).eeprom)) as *mut *mut cam_eeprom_ctrl_t)).wrapping_offset(({ let __lp = ((&raw mut (devices).num_eeprom)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((ctrl_struct) as *mut cam_eeprom_ctrl_t);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*((((&raw mut (devices).flash)) as *mut *mut cam_flash_ctrl)).wrapping_offset(({ let __lp = ((&raw mut (devices).num_flash)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((ctrl_struct) as *mut cam_flash_ctrl);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*((((&raw mut (devices).ois)) as *mut *mut cam_ois_ctrl_t)).wrapping_offset(({ let __lp = ((&raw mut (devices).num_ois)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((ctrl_struct) as *mut cam_ois_ctrl_t);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*((((&raw mut (devices).sensor)) as *mut *mut cam_sensor_ctrl_t)).wrapping_offset(({ let __lp = ((&raw mut (devices).num_sensor)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((ctrl_struct) as *mut cam_sensor_ctrl_t);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_module_add_i2c_device\0".as_ptr()) as *const u8), (312 as i32), ((b"Unrecognized sensor device type: %d\0".as_ptr()) as *const u8), device_type);
 };
            break '__kf_sw_1;
        },
    }
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_module_debug_register() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        display_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (!(cam_debugfs_available())) {
            return (0 as i32);
        }
        rc = cam_debugfs_create_subdir(((b"i2c\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_sensor_module_debug_register\0".as_ptr()) as *const u8), (329 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        debugfs_root = dbgfileptr;
        debugfs_create_file_full(((b"i2c-rw\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (i2c_operations))) as *const file_operations));
        display_buf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3000 as u64), (3264 as u32), ((b"cam_sensor_module_debug_register\0".as_ptr()) as *const u8), (338 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((3000 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((3000 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
    } // label: end
    return rc;
    0 as i32
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_module_debug_deregister() {
    debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if !(display_buf).is_null() {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((display_buf) as *const core::ffi::c_void)); } } else { { kvfree(((display_buf) as *const core::ffi::c_void)); } });
    }
}

