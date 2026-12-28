// ===========================================================================
// LAYER 1: Module Core Logic — sem1217s
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/sem1217s.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c1_t26_trace_cam_i2c_write_log_event"]
    fn trace_cam_i2c_write_log_event(flag_name: *const u8, device_name: *const u8, req_id: u64, j: i32, w_r_status: *const u8, reg_addr: u32, reg_data: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut semco_ois_fw_update_op: i32 = (0 as i32);
    pub static __param_str_semco_ois_fw_update_op: [u8; 23] = [115u8, 101u8, 109u8, 99u8, 111u8, 95u8, 111u8, 105u8, 115u8, 95u8, 102u8, 119u8, 95u8, 117u8, 112u8, 100u8, 97u8, 116u8, 101u8, 95u8, 111u8, 112u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_semco_ois_fw_update_op: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_semco_ois_fw_update_op))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (semco_ois_fw_update_op))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
}
use __globals::semco_ois_fw_update_op;
use __globals::__param_str_semco_ois_fw_update_op;
use __globals::__param_semco_ois_fw_update_op;

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sem1217s_ois_apply_settings(mut o_ctrl: *mut cam_ois_ctrl_t, mut i2c_set: *mut i2c_settings_array) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut j: i32 = (0 as i32);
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
                                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"sem1217s_ois_apply_settings\0".as_ptr()) as *const u8), (37 as i32), ((b"[sem1217s] ois name %s, request id %d, j=[%d], reg_addr 0x%x, 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), (*(i2c_set)).request_id, j, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
 };
}
 };
                                trace_cam_i2c_write_log_event(((b"[sem1217s]\0".as_ptr()) as *const u8), (((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"WRITE\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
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
                                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"sem1217s_ois_apply_settings\0".as_ptr()) as *const u8), (58 as i32), ((b"[sem1217s] ois name  %s, request id %d, j=[%d], reg_addr 0x%x, 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), (*(i2c_set)).request_id, j, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
 };
}
 };
                                trace_cam_i2c_write_log_event(((b"[sem1217s]\0".as_ptr()) as *const u8), (((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"READ\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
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
                                trace_cam_i2c_write_log_event(((b"[sem1217s]\0".as_ptr()) as *const u8), (((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"POLL\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            if (((*(i2c_list)).op_code) == ((0 as u32))) {
                rc = camera_io_dev_write((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_apply_settings\0".as_ptr()) as *const u8), (89 as i32), ((b"[sem1217s] Failed in Applying i2c wrt settings\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            } else {
                if (((*(i2c_list)).op_code) == ((((2 as i32)) as u32))) {
                    rc = camera_io_dev_write_continuous((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((2 as i32)) as u8));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_apply_settings\0".as_ptr()) as *const u8), (100 as i32), ((b"[sem1217s] Failed to seq write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                } else {
                    if (((*(i2c_list)).op_code) == ((((5 as i32)) as u32))) {
                        size = ((*(i2c_list)).i2c_settings).size;
                        {
                            i = (0 as u32);
                            let mut __kf_first_6: bool = true;
                            '__kf_loop_6: loop {
                                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (size))) { break '__kf_loop_6; }
                                rc = camera_io_dev_poll((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u16), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).data_mask, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_apply_settings\0".as_ptr()) as *const u8), (120 as i32), ((b"[sem1217s] i2c poll apply setting Fail\0".as_ptr()) as *const u8));
 };
                                    return rc;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 129
unsafe extern "C" fn i2c_read_data(mut o_ctrl: *mut cam_ois_ctrl_t, mut addr: u32, mut length: u32, mut data: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    rc = camera_io_dev_read_seq((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), addr, data, (((2 as i32)) as u32), (((1 as i32)) as u32), ((length) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (length))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"i2c_read_data\0".as_ptr()) as *const u8), (141 as i32), ((b"[SEM1217S] read addr 0x%04x[%d] = 0x%02x\0".as_ptr()) as *const u8), addr, i, (((*(data).wrapping_offset((i) as isize))) as i32));
 };
}
 };
        }
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"i2c_read_data\0".as_ptr()) as *const u8), (145 as i32), ((b"[SEM1217S] Failed to read, rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 151
unsafe extern "C" fn i2c_write_data(mut o_ctrl: *mut cam_ois_ctrl_t, mut addr: u32, mut length: u32, mut data: *mut u8, mut delay: u32) -> i32 {
    static mut w_data: [cam_sensor_i2c_reg_array; 256] = unsafe { { let mut __init: [cam_sensor_i2c_reg_array; 256] = core::mem::zeroed();
__init[0].reg_addr = (0 as u32);
__init } };
    let mut write_setting: cam_sensor_i2c_reg_setting = core::mem::zeroed::<cam_sensor_i2c_reg_setting>();
    let mut i: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (((((!(!(data).is_null()))) || ((!(!(o_ctrl).is_null()))))) || (((length) < ((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"i2c_write_data\0".as_ptr()) as *const u8), (160 as i32), ((b"[SEM1217S] Invalid Args\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (length))) && (((i) < ((((256 as i32)) as u32)))))) { break '__kf_loop_1; }
            ((*((((&raw mut (w_data))) as *mut cam_sensor_i2c_reg_array)).wrapping_offset((i) as isize))).reg_addr = addr;
            ((*((((&raw mut (w_data))) as *mut cam_sensor_i2c_reg_array)).wrapping_offset((i) as isize))).reg_data = (((*(data).wrapping_offset((i) as isize))) as u32);
            ((*((((&raw mut (w_data))) as *mut cam_sensor_i2c_reg_array)).wrapping_offset((i) as isize))).delay = (0 as u32);
            ((*((((&raw mut (w_data))) as *mut cam_sensor_i2c_reg_array)).wrapping_offset((i) as isize))).data_mask = (0 as u32);
        }
    }
    (write_setting).size = length;
    (write_setting).addr_type = (((2 as i32)) as u32);
    (write_setting).data_type = (((1 as i32)) as u32);
    (write_setting).delay = ((delay) as u16);
    (write_setting).reg_setting = (((&raw mut (w_data))) as *mut cam_sensor_i2c_reg_array);
    rc = camera_io_dev_write_continuous((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (write_setting))) as *mut cam_sensor_i2c_reg_setting), (((2 as i32)) as u8));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"i2c_write_data\0".as_ptr()) as *const u8), (185 as i32), ((b"[SEM1217S] OIS i2c_write_data write failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4 as i32)) as u32)); i = __nv; __nv }; }
            if !(((((i) < (length))) && (((i) < ((((256 as i32)) as u32)))))) { break '__kf_loop_2; }
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"i2c_write_data\0".as_ptr()) as *const u8), (192 as i32), ((b"[SEM1217S] Write addr 0x%04x = 0x%02x 0x%02x 0x%02x 0x%02x\0".as_ptr()) as *const u8), ((*((((&raw mut (w_data))) as *mut cam_sensor_i2c_reg_array)).wrapping_offset((i) as isize))).reg_addr, (((*(data).wrapping_offset((i) as isize))) as i32), (((*(data).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32), (((*(data).wrapping_offset((((i).wrapping_add((((2 as i32)) as u32)))) as isize))) as i32), (((*(data).wrapping_offset((((i).wrapping_add((((3 as i32)) as u32)))) as isize))) as i32));
 };
}
 };
        }
    }
    return rc;
}

// source line 198
unsafe extern "C" fn load_fw_buff(mut o_ctrl: *mut cam_ois_ctrl_t, mut firmware_name: *mut u8, mut read_data: *mut u8, mut read_length: u32) -> i32 {
    let mut total_bytes: u16 = (0 as u16);
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dev: *mut device = (((&raw mut (*((*(o_ctrl)).pdev)).dev)) as *mut device);
    fw_name = ((firmware_name) as *const u8);
    rc = request_firmware((((&raw mut (fw))) as *mut *const firmware), fw_name, dev);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"load_fw_buff\0".as_ptr()) as *const u8), (211 as i32), ((b"[SEM1217S] Failed to load %s\0".as_ptr()) as *const u8), fw_name);
 };
    } else {
        total_bytes = (((*(fw)).size) as u16);
        ptr = (((*(fw)).data) as *mut u8);
        if !(read_data).is_null() {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (read_length))) { break '__kf_loop_1; }
                    (*(read_data).wrapping_offset((i) as isize)) = (*((ptr).wrapping_offset((i) as isize)));
                }
            }
        }
    }
    release_firmware(fw);
    return rc;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sem1217s_ois_fw_download(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut txdata: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut rxdata: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut tx_buff_size: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut chk_index: u16 = 0 as u16;
    let mut idx: u16 = 0 as u16;
    let mut check_sum: u16 = 0 as u16;
    let mut updated_ver: u32 = 0 as u32;
    let mut new_fw_ver: u32 = 0 as u32;
    let mut current_fw_ver: u32 = 0 as u32;
    let mut fw_name_prog: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut name_prog: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut chk_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fw_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut current_fw_ver_temp: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_memory_free: {
        txdata = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        rxdata = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        tx_buff_size = (0 as u16);
        i = (0 as u16);
        chk_index = (0 as u16);
        idx = (0 as u16);
        check_sum = (0 as u16);
        updated_ver = (0 as u32);
        new_fw_ver = (0 as u32);
        current_fw_ver = (0 as u32);
        fw_name_prog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        name_prog = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        chk_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        fw_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        rc = (0 as i32);
        current_fw_ver_temp = (0 as u32);
        chk_buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((49152 as i32)) as u64));
    {
    }
} else {
    _res = vmalloc_noprof((((49152 as i32)) as u64));
}
_res } }) as *mut u8);
        fw_data = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vmalloc_noprof((((49152 as i32)) as u64));
    {
    }
} else {
    _res__1 = vmalloc_noprof((((49152 as i32)) as u64));
}
_res__1 } }) as *mut u8);
        if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (chk_buffer))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (fw_data)))) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_memory_free;
        }
        snprintf((((&raw mut (name_prog))) as *mut u8), (((64 as i32)) as u64), ((b"%s.prog\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
        fw_name_prog = (((&raw mut (name_prog))) as *mut u8);
        rc = load_fw_buff(o_ctrl, fw_name_prog, fw_data, (((49152 as i32)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (260 as i32), ((b"[SEM1217S] Failed to load firmware: %s\0".as_ptr()) as *const u8), fw_name_prog);
 };
            break '__lbl_memory_free;
        }
        new_fw_ver = (*(((((((fw_data).wrapping_offset(((49140 as i32)) as isize))) as *mut u8)) as *mut u32)));
        rc = i2c_read_data(o_ctrl, (((4104 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (270 as i32), ((b"[SEM1217S] Failed to read REG_APP_VER:0x%x\0".as_ptr()) as *const u8), (4104 as i32));
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_memory_free;
        }
        current_fw_ver = (*((((((&raw mut (rxdata))) as *mut u8)) as *mut u32)));
        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (280 as i32), ((b"[SEM1217S] Current firmware version = %d, new firmware version = %d, noUpdateForOisWithFlash %d\0".as_ptr()) as *const u8), current_fw_ver, new_fw_ver, ((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).noUpdateForOisWithFlash)) as *const bool)) as i32));
 };
        if ((((((((((current_fw_ver) < (new_fw_ver))) && ((((0 as i32)) == (semco_ois_fw_update_op))))) || (((current_fw_ver) != (new_fw_ver))))) && (((((false) as i32)) == (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).noUpdateForOisWithFlash)) as *const bool)) as i32)))))) || ((((1 as i32)) == (semco_ois_fw_update_op)))) {
            if (((0 as u32)) != (current_fw_ver)) {
                rc = i2c_read_data(o_ctrl, (((1 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (294 as i32), ((b"[SEM1217S] Failed to read REG_OIS_STS:0x%x\0".as_ptr()) as *const u8), (1 as i32));
 };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__lbl_memory_free;
                }
                if (((((*((((&raw mut (rxdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((1 as i32))) {
                    (*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                    rc = i2c_write_data(o_ctrl, (0 as u32), (((1 as i32)) as u32), (((&raw mut (txdata))) as *mut u8), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (307 as i32), ((b"[SEM1217S] Failed to set REG_OIS_CTRL:0x%x,0x%x\0".as_ptr()) as *const u8), (0 as i32), (((*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_memory_free;
                    }
                }
                rc = i2c_read_data(o_ctrl, (((513 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (319 as i32), ((b"[SEM1217S] Failed to read REG_AF_STS:0x%x\0".as_ptr()) as *const u8), (513 as i32));
 };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__lbl_memory_free;
                }
                if (((((*((((&raw mut (rxdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((1 as i32))) {
                    (*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                    rc = i2c_write_data(o_ctrl, (((512 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (txdata))) as *mut u8), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (332 as i32), ((b"[SEM1217S] Failed to set REG_AF_CTRL:0x%x,0x%x\0".as_ptr()) as *const u8), (512 as i32), (((*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_memory_free;
                    }
                }
            }
            tx_buff_size = (((256 as i32)) as u16);
            match ((((tx_buff_size) as i32)) as i128) {
                32 => '__kf_sw_1: {
                    (*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
                    break '__kf_sw_1;
                },
                64 => '__kf_sw_1: {
                    (*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
                    break '__kf_sw_1;
                },
                128 => '__kf_sw_1: {
                    (*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((5 as i32)) as u8);
                    break '__kf_sw_1;
                },
                256 => '__kf_sw_1: {
                    (*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((7 as i32)) as u8);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
            }
            rc = i2c_write_data(o_ctrl, (((4096 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (txdata))) as *mut u8), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (364 as i32), ((b"[SEM1217S] Failed to set REG_FWUP_CTRL:0x%x,0x%x\0".as_ptr()) as *const u8), (512 as i32), (((*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            msleep((((60 as i32)) as u32));
            rc = i2c_read_data(o_ctrl, (((1 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (375 as i32), ((b"[SEM1217S] Failed to read REG_OIS_STS:0x%x\0".as_ptr()) as *const u8), (1 as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            if (((2 as i32)) != ((((*((((&raw mut (rxdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (383 as i32), ((b"[SEM1217S] OIS firmware upgrade status check failed\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            rc = i2c_read_data(o_ctrl, (((4104 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (392 as i32), ((b"[SEM1217S] Failed to read REG_APP_VER:0x%x\0".as_ptr()) as *const u8), (4104 as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            current_fw_ver_temp = (*((((((&raw mut (rxdata))) as *mut u8)) as *mut u32)));
            if (((0 as u32)) != (current_fw_ver_temp)) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (401 as i32), ((b"[SEM1217S] OIS firmware version check failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_memory_free;
            }
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ({ let __a: i32 = (49152 as i32); let __b: i32 = ((tx_buff_size) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (407 as i32), ((b"[SEM1217S] Write REG_DATA_BUF i = %d\0".as_ptr()) as *const u8), ((i) as i32));
 };
                    memcpy(((((((chk_buffer).wrapping_offset((((((tx_buff_size) as i32)).wrapping_mul(((i) as i32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((((fw_data).wrapping_offset((idx) as isize))) as *mut u8)) as *const core::ffi::c_void), ((tx_buff_size) as u64));
                    {
                        chk_index = (0 as u16);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = chk_index; let __nv = __old.wrapping_add((((2 as i32)) as u16)); chk_index = __nv; __nv }; }
                            if !(((((chk_index) as i32)) < (((tx_buff_size) as i32)))) { break '__kf_loop_3; }
                            { let __old = check_sum; let __nv = __old.wrapping_add((((((((((*(chk_buffer).wrapping_offset((((((((chk_index) as i32)).wrapping_add((1 as i32)))).wrapping_add(((((tx_buff_size) as i32)).wrapping_mul(((i) as i32)))))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(chk_buffer).wrapping_offset((((((chk_index) as i32)).wrapping_add(((((tx_buff_size) as i32)).wrapping_mul(((i) as i32)))))) as isize))) as i32)))) as u16)); check_sum = __nv; __nv };
                        }
                    }
                    memcpy((((((&raw mut (txdata))) as *mut u8)) as *mut core::ffi::c_void), ((((((fw_data).wrapping_offset((idx) as isize))) as *mut u8)) as *const core::ffi::c_void), ((tx_buff_size) as u64));
                    rc = i2c_write_data(o_ctrl, (((4352 as i32)) as u32), ((tx_buff_size) as u32), (((&raw mut (txdata))) as *mut u8), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (427 as i32), ((b"[SEM1217S] Failed to write REG_DATA_BUF:0x%x, index = %d\0".as_ptr()) as *const u8), (4352 as i32), ((i) as i32));
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_memory_free;
                    }
                    { let __old = idx; let __nv = __old.wrapping_add(((((tx_buff_size) as i32)) as u16)); idx = __nv; __nv };
                    msleep((((20 as i32)) as u32));
                }
            }
            (*((((((&raw mut (txdata))) as *mut u8)) as *mut u16))) = check_sum;
            rc = i2c_write_data(o_ctrl, (((4098 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (txdata))) as *mut u8), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (441 as i32), ((b"[SEM1217S] Failed to set REG_FWUP_CTRL:0x%x,0x%x\0".as_ptr()) as *const u8), (512 as i32), (((*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            msleep((((200 as i32)) as u32));
            rc = i2c_read_data(o_ctrl, (((4098 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (452 as i32), ((b"[SEM1217S] Failed to read REG_FWUP_CHKSUM:0x%x\0".as_ptr()) as *const u8), (4098 as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (458 as i32), ((b"[SEM1217S] REG_FWUP_CHKSUM = 0x%x, 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (rxdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (rxdata))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
 };
            rc = i2c_read_data(o_ctrl, (((4097 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (464 as i32), ((b"[SEM1217S] Failed to read REG_FWUP_ERR:0x%x\0".as_ptr()) as *const u8), (4097 as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (469 as i32), ((b"[SEM1217S] REG_FWUP_ERR = 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (rxdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
 };
            if (((((*((((&raw mut (rxdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (473 as i32), ((b"[SEM1217S] Failed to update firmware\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            (*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((128 as i32)) as u8);
            rc = i2c_write_data(o_ctrl, (((4096 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (txdata))) as *mut u8), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (483 as i32), ((b"[SEM1217S] Failed to set REG_FWUP_CTRL:0x%x,0x%x\0".as_ptr()) as *const u8), (4096 as i32), (((*((((&raw mut (txdata))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            msleep((((200 as i32)) as u32));
            rc = i2c_read_data(o_ctrl, (((4104 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (rxdata))) as *mut u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (494 as i32), ((b"[SEM1217S] Failed to read REG_APP_VER:0x%x\0".as_ptr()) as *const u8), (4104 as i32));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            updated_ver = (*((((((&raw mut (rxdata))) as *mut u8)) as *mut u32)));
            { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (503 as i32), ((b"[SEM1217S] firmware version = %d, new firmware version = %d\0".as_ptr()) as *const u8), updated_ver, new_fw_ver);
 };
            if ((updated_ver) != (new_fw_ver)) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (507 as i32), ((b"[SEM1217S] updated_ver != new_fw_ver\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_memory_free;
            }
            { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (512 as i32), ((b"[SEM1217S] Firmware update success\0".as_ptr()) as *const u8));
 };
        }
        ois_fw_version_set(((current_fw_ver) as u64), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
        if ((*(o_ctrl)).is_ois_calib) != 0 {
            rc = sem1217s_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array));
            if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (525 as i32), ((b"[sem1217s] CCI HW is restting: Reapplying calib settings\0".as_ptr()) as *const u8));
 };
                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                rc = sem1217s_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array));
            }
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (533 as i32), ((b"[sem1217s] Cannot apply calib data %d flag %d\0".as_ptr()) as *const u8), rc, ((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).customized_ois_flag)) as *const u8)) as i32));
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (537 as i32), ((b"[sem1217s] apply calib data settings success\0".as_ptr()) as *const u8));
 };
}
 };
            }
        }
        if ((((*(o_ctrl)).i2c_init_data).is_settings_valid) == ((1 as i32))) {
            rc = sem1217s_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array));
            if ((rc) == (((11 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (548 as i32), ((b"[sem1217s] CCI HW is restting: Reapplying i2c_init_data settings\0".as_ptr()) as *const u8));
 };
                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                rc = sem1217s_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array));
            }
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (556 as i32), ((b"Cannot apply i2c_init_data data %d, flag %d\0".as_ptr()) as *const u8), rc, ((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).customized_ois_flag)) as *const u8)) as i32));
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"sem1217s_ois_fw_download\0".as_ptr()) as *const u8), (560 as i32), ((b"[sem1217s] OIS program Flash settings success\0".as_ptr()) as *const u8));
 };
}
 };
            }
        }
    } // label: memory_free
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) != (chk_buffer)) {
        vfree(((chk_buffer) as *const core::ffi::c_void));
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) != (fw_data)) {
        vfree(((fw_data) as *const core::ffi::c_void));
    }
    return rc;
    0 as i32
}

