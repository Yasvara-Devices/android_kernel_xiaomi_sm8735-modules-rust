// ===========================================================================
// LAYER 1: Module Core Logic — cam_dump_util
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_dump_util.c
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
    #[unsafe(no_mangle)]
    pub static mut cam_key_buffer: *mut cam_debug_record_key_message_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_debug_record_key_message_buffer);
    #[unsafe(no_mangle)]
    pub static mut cam_io_record_buffer: *mut cam_io_data_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record);
    #[unsafe(no_mangle)]
    pub static mut cam_power_record_buffer: *mut cam_power_info_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_power_info_record);
}
pub use __globals::cam_key_buffer;
pub use __globals::cam_io_record_buffer;
pub use __globals::cam_power_record_buffer;

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_subdev_id(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) != (strstr((*(soc_info)).dev_name, ((b"sensor\0".as_ptr()) as *const u8)))) {
        return (5 as i32);
    } else {
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) != (strstr((*(soc_info)).dev_name, ((b"eeprom\0".as_ptr()) as *const u8)))) {
            return (16 as i32);
        } else {
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) != (strstr((*(soc_info)).dev_name, ((b"actuator\0".as_ptr()) as *const u8)))) {
                return (13 as i32);
            } else {
                if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) != (strstr((*(soc_info)).dev_name, ((b"ois\0".as_ptr()) as *const u8)))) {
                    return (20 as i32);
                }
            }
        }
    }
    return (64 as i32);
}

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_subdev_name(mut subdev_id: i32) -> *mut u8 {
    match ((subdev_id) as i128) {
        5 => '__kf_sw_1: {
            return ((b"sensor\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            return ((b"eeprom\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            return ((b"actuator\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            return ((b"ois\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            return ((b"sensor\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((b"unknown subdev\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    return ((b"\0".as_ptr()) as *mut u8);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_opcode_name(mut opcode: i32) -> *mut u8 {
    match ((opcode) as i128) {
        1 => '__kf_sw_1: {
            return ((b"record_eof_req\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            return ((b"record_epoch_req\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            return ((b"record_sof_req\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            return ((b"record_add_req\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            return ((b"record_apply_req\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            return ((b"record_power_up\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            return ((b"record_power_down\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            return ((b"record_apply_setting_start\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            return ((b"record_apply_setting end\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((b"unknown subdev\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    return ((b"\0".as_ptr()) as *mut u8);
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debug_record_key_message(mut subdev_id: i32, mut ctrl: *mut core::ffi::c_void, mut info: *mut core::ffi::c_void, mut request_id: u64, mut idx: i32, mut opcode: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut microsec: i64 = (0 as i64);
    let mut req_id: u64 = request_id;
    let mut min_volt: u32 = 0 as u32;
    let mut max_volt: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut IO_index: u32 = 0 as u32;
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut debug_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut power_ctrl: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut add_request: *mut cam_req_mgr_add_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_add_request);
    let mut i2c_set: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut power_setting: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut apply: *mut cam_req_mgr_apply_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply_request);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (115 as i32), ((b"device: %s operation: %s,seq_id: %llu\0".as_ptr()) as *const u8), get_subdev_name(subdev_id), get_opcode_name(opcode), request_id);
 };
}
 };
    if ((((((cam_key_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_debug_record_key_message_buffer)))) || (((cam_io_record_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record)))))) || (((cam_power_record_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_power_info_record))))) {
        return (0 as i32);
    }
    ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
    if ((subdev_id) == ((3 as i32))) {
        ctx = ((ctrl) as *mut cam_context);
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context)) == (ctx)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (124 as i32), ((b"ctx is NULL\0".as_ptr()) as *const u8));
 };
            return (0 as i32);
        }
        if ((opcode) == ((0 as i32))) {
            ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
            if ((ctx_isp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (130 as i32), ((b"ctx_isp is NULL\0".as_ptr()) as *const u8));
 };
                return (0 as i32);
            }
            link = cam_get_link_priv((*(ctx)).link_hdl);
            if ((link) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (135 as i32), ((b"link_handle is NULL\0".as_ptr()) as *const u8));
 };
                return (0 as i32);
            }
            {
                let mut i: i32 = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
                    dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                    if ((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32))) {
                        break '__kf_loop_1;
                    }
                }
            }
            if ((((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device)))) || (((((*(dev)).dev_info).dev_id) != ((((1 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (146 as i32), ((b"dev info Not valid\0".as_ptr()) as *const u8));
 };
                return (0 as i32);
            }
            s_ctrl = ((cam_get_device_priv((*(dev)).dev_hdl)) as *mut cam_sensor_ctrl_t);
            soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
            div_u64_rem({ let __lp = ((((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
            ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).opcode = (0 as i16);
            if !(soc_info).is_null() {
                sized_strscpy((((&raw mut ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).frame_info).dev_name)) as *mut u8), (*(soc_info)).dev_name, (((40 as i32)) as u64));
            }
            ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).frame_info).frame_id = (*(ctx_isp)).frame_id;
            { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
            ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).req_id = req_id;
        } else {
            if ((opcode) == ((1 as i32))) {
                div_u64_rem({ let __lp = ((((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).opcode = (((1 as i32)) as i16);
                { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
                if ((ctx_isp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (197 as i32), ((b"ctx_isp is NULL\0".as_ptr()) as *const u8));
 };
                    return (0 as i32);
                }
                link = cam_get_link_priv((*(ctx)).link_hdl);
                if ((link) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (202 as i32), ((b"link_handle is NULL\0".as_ptr()) as *const u8));
 };
                    return (0 as i32);
                }
                {
                    let mut i: i32 = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                        if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_2; }
                        dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                        if ((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32))) {
                            break '__kf_loop_2;
                        }
                    }
                }
                if ((((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device)))) || (((((*(dev)).dev_info).dev_id) != ((((1 as i32)) as u32))))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (213 as i32), ((b"dev info Not valid\0".as_ptr()) as *const u8));
 };
                    return (0 as i32);
                }
                s_ctrl = ((cam_get_device_priv((*(dev)).dev_hdl)) as *mut cam_sensor_ctrl_t);
                soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
                if !(soc_info).is_null() {
                    sized_strscpy((((&raw mut ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).frame_info).dev_name)) as *mut u8), (*(soc_info)).dev_name, (((40 as i32)) as u64));
                }
                ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).frame_info).frame_id = (*(ctx_isp)).frame_id;
            } else {
                if ((opcode) == ((2 as i32))) {
                    div_u64_rem({ let __lp = ((((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                    ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((2 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).opcode = (((2 as i32)) as i16);
                    { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((2 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((2 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((2 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((2 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
                    if ((ctx_isp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (247 as i32), ((b"ctx_isp is NULL\0".as_ptr()) as *const u8));
 };
                        return (0 as i32);
                    }
                    link = cam_get_link_priv((*(ctx)).link_hdl);
                    if ((link) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (252 as i32), ((b"link_handle is NULL\0".as_ptr()) as *const u8));
 };
                        return (0 as i32);
                    }
                    {
                        let mut i: i32 = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_3; }
                            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                            if ((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32))) {
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if ((((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device)))) || (((((*(dev)).dev_info).dev_id) != ((((1 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (263 as i32), ((b"dev info Not valid\0".as_ptr()) as *const u8));
 };
                        return (0 as i32);
                    }
                    s_ctrl = ((cam_get_device_priv((*(dev)).dev_hdl)) as *mut cam_sensor_ctrl_t);
                    soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
                    if !(soc_info).is_null() {
                        sized_strscpy((((&raw mut ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((2 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).frame_info).dev_name)) as *mut u8), (*(soc_info)).dev_name, (((40 as i32)) as u64));
                    }
                    ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((2 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).frame_info).frame_id = (*(ctx_isp)).frame_id;
                } else {
                    if ((opcode) == ((3 as i32))) {
                        link = cam_get_link_priv((*(ctx)).link_hdl);
                        {
                            let mut i: i32 = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                                if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_4; }
                                dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                                if ((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32))) {
                                    break '__kf_loop_4;
                                }
                            }
                        }
                        s_ctrl = ((cam_get_device_priv((*(dev)).dev_hdl)) as *mut cam_sensor_ctrl_t);
                        soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
                        div_u64_rem({ let __lp = ((((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                        ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).opcode = (((3 as i32)) as i16);
                        { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                        add_request = ((info) as *mut cam_req_mgr_add_request);
                        ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).req_id = (*(add_request)).req_id;
                        ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).module_id = (*(soc_info)).index;
                        ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).subdev_id = ((subdev_id) as i16);
                        ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).dev_hdl = (*(add_request)).dev_hdl;
                        ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).link_hdl = (*(add_request)).link_hdl;
                    } else {
                        if ((opcode) == ((4 as i32))) {
                            link = cam_get_link_priv((*(ctx)).link_hdl);
                            {
                                let mut i: i32 = (0 as i32);
                                let mut __kf_first_5: bool = true;
                                '__kf_loop_5: loop {
                                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                                    if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_5; }
                                    dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                                    if ((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32))) {
                                        break '__kf_loop_5;
                                    }
                                }
                            }
                            s_ctrl = ((cam_get_device_priv((*(dev)).dev_hdl)) as *mut cam_sensor_ctrl_t);
                            soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
                            div_u64_rem({ let __lp = ((((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((4 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                            ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).opcode = (((4 as i32)) as i16);
                            { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                            apply = ((info) as *mut cam_req_mgr_apply_request);
                            ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).req_id = request_id;
                            ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).app_req).link_hdl = (*(apply)).link_hdl;
                            if !(soc_info).is_null() {
                                ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).app_req).module_id = (*(soc_info)).index;
                            }
                            ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).app_req).subdev_id = ((subdev_id) as i16);
                        }
                    }
                }
            }
        }
    } else {
        if ((opcode) == ((9 as i32))) {
            div_u64_rem({ let __lp = ((((((&raw mut (*(cam_power_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
            { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
            power_ctrl = ((ctrl) as *mut cam_sensor_power_ctrl_t);
            power_setting = (((((*(power_ctrl)).power_setting).wrapping_offset((request_id) as isize))) as *mut cam_sensor_power_setting);
            soc_info = ((info) as *mut cam_hw_soc_info);
            ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).req_id = ((((1 as i32)).wrapping_neg()) as u64);
            ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).module_id = (*(soc_info)).index;
            ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).subdev_id = ((get_subdev_id(soc_info)) as i16);
            match (((*(power_setting)).seq_type) as i128) {
                0 => '__kf_sw_6: {
                    if ((*(power_setting)).config_val) != 0 {
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).clk_rate = (((*(power_setting)).config_val) as u32);
                    }
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).power_seq_msg = (((*(power_setting)).seq_type) as i16);
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).gpio_val = (0 as u16);
                    min_volt = (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                    max_volt = (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                    (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = min_volt;
                    (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = max_volt;
                    break '__kf_sw_6;
                },
                8 | 9 | 10 | 11 => '__kf_sw_6: {
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).clk_rate = (0 as u32);
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).power_seq_msg = (((*(power_setting)).seq_type) as i16);
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).gpio_val = (((*(power_setting)).config_val) as u16);
                    (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                    (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
                    break '__kf_sw_6;
                },
                1 | 12 | 2 | 3 | 4 | 5 | 6 | 7 | 13 | 14 => '__kf_sw_6: {
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).clk_rate = (0 as u32);
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).power_seq_msg = (((*(power_setting)).seq_type) as i16);
                    if (*(power_setting)).valid_config {
                        min_volt = (((*(power_setting)).config_val) as u32);
                        max_volt = (((*(power_setting)).config_val) as u32);
                    } else {
                        min_volt = (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                        max_volt = (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                    }
                    ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).gpio_val = (((1 as i32)) as u16);
                    (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = min_volt;
                    (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((0 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = max_volt;
                    break '__kf_sw_6;
                },
                _ => '__kf_sw_6: {
                    break '__kf_sw_6;
                },
            }
        } else {
            if ((opcode) == ((10 as i32))) {
                div_u64_rem({ let __lp = ((((((&raw mut (*(cam_power_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                power_ctrl = ((ctrl) as *mut cam_sensor_power_ctrl_t);
                power_setting = (((((*(power_ctrl)).power_down_setting).wrapping_offset((request_id) as isize))) as *mut cam_sensor_power_setting);
                soc_info = ((info) as *mut cam_hw_soc_info);
                ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).req_id = ((((1 as i32)).wrapping_neg()) as u64);
                ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).module_id = (*(soc_info)).index;
                ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).subdev_id = ((get_subdev_id(soc_info)) as i16);
                match (((*(power_setting)).seq_type) as i128) {
                    0 => '__kf_sw_7: {
                        if ((*(power_setting)).config_val) != 0 {
                            ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).clk_rate = (((*(power_setting)).config_val) as u32);
                        }
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).power_seq_msg = (((*(power_setting)).seq_type) as i16);
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).gpio_val = (0 as u16);
                        min_volt = (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                        max_volt = (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                        (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = min_volt;
                        (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = max_volt;
                        break '__kf_sw_7;
                    },
                    8 | 9 | 10 | 11 => '__kf_sw_7: {
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).clk_rate = (0 as u32);
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).power_seq_msg = (((*(power_setting)).seq_type) as i16);
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).gpio_val = (((*(power_setting)).config_val) as u16);
                        (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                        (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
                        break '__kf_sw_7;
                    },
                    1 | 12 | 2 | 3 | 4 | 5 | 6 | 7 | 13 | 14 => '__kf_sw_7: {
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).clk_rate = (0 as u32);
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).power_seq_msg = (((*(power_setting)).seq_type) as i16);
                        if (*(power_setting)).valid_config {
                            min_volt = (((*(power_setting)).config_val) as u32);
                            max_volt = (((*(power_setting)).config_val) as u32);
                        } else {
                            min_volt = (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                            max_volt = (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((idx) as isize));
                        }
                        ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).gpio_val = (0 as u16);
                        (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = min_volt;
                        (*((((&raw mut ((*((((((((&raw mut (*(cam_power_record_buffer)).power_seq)) as *mut [power_sequence_info; 50])).wrapping_offset(((1 as i32)) as isize))) as *mut power_sequence_info)).wrapping_offset((index) as isize))).voltage)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = max_volt;
                        break '__kf_sw_7;
                    },
                    _ => '__kf_sw_7: {
                        break '__kf_sw_7;
                    },
                }
            } else {
                if ((opcode) == ((6 as i32))) {
                    if (((5 as i32)) == (subdev_id)) {
                        div_u64_rem({ let __lp = ((((((&raw mut (*(cam_io_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((10 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                        { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                        ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).req_id = request_id;
                        soc_info = ((ctrl) as *mut cam_hw_soc_info);
                        i2c_set = ((info) as *mut i2c_settings_list);
                        ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).module_id = (*(soc_info)).index;
                        ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).subdev_id = ((subdev_id) as i16);
                        ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).opcode = (((*(i2c_set)).op_code) as u16);
                        ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).apply_record_size = idx;
                        ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).regAddrType = ((((*(i2c_set)).i2c_settings).addr_type) as i16);
                        ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).regDataType = ((((*(i2c_set)).i2c_settings).data_type) as i16);
                        {
                            IO_index = (0 as u32);
                            let mut __kf_first_8: bool = true;
                            '__kf_loop_8: loop {
                                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = IO_index; let __nv = (__old).wrapping_add(1); IO_index = __nv; __nv }; }
                                if !(((((IO_index) < (((idx) as u32)))) && (((IO_index) < ((((600 as i32)) as u32)))))) { break '__kf_loop_8; }
                                ((*((((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).ad)) as *mut addr_data)).wrapping_offset((IO_index) as isize))).address = ((*(((*(i2c_set)).i2c_settings).reg_setting).wrapping_offset((IO_index) as isize))).reg_addr;
                                ((*((((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).ad)) as *mut addr_data)).wrapping_offset((IO_index) as isize))).data = ((*(((*(i2c_set)).i2c_settings).reg_setting).wrapping_offset((IO_index) as isize))).reg_data;
                            }
                        }
                    } else {
                        if (((20 as i32)) == (subdev_id)) {
                            div_u64_rem({ let __lp = ((((((&raw mut (*(cam_io_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((10 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                            { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                            ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).req_id = request_id;
                            soc_info = ((ctrl) as *mut cam_hw_soc_info);
                            i2c_set = ((info) as *mut i2c_settings_list);
                            ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).module_id = (*(soc_info)).index;
                            ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).subdev_id = ((subdev_id) as i16);
                            ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).opcode = (((*(i2c_set)).op_code) as u16);
                            ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).apply_record_size = idx;
                            {
                                IO_index = (0 as u32);
                                let mut __kf_first_9: bool = true;
                                '__kf_loop_9: loop {
                                    if __kf_first_9 { __kf_first_9 = false; } else { { let __old = IO_index; let __nv = (__old).wrapping_add(1); IO_index = __nv; __nv }; }
                                    if !(((((IO_index) < (((idx) as u32)))) && (((IO_index) < ((((50 as i32)) as u32)))))) { break '__kf_loop_9; }
                                    ((*((((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).ad)) as *mut addr_data)).wrapping_offset((IO_index) as isize))).address = ((*(((*(i2c_set)).i2c_settings).reg_setting).wrapping_offset((IO_index) as isize))).reg_addr;
                                    ((*((((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).ad)) as *mut addr_data)).wrapping_offset((IO_index) as isize))).data = ((*(((*(i2c_set)).i2c_settings).reg_setting).wrapping_offset((IO_index) as isize))).reg_data;
                                }
                            }
                        }
                    }
                } else {
                    if ((opcode) == ((7 as i32))) {
                        if (((5 as i32)) == (subdev_id)) {
                            div_u64_rem((*((((&raw mut (*(cam_io_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (((10 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                            { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).end_ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).end_ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).end_ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((index) as isize))).end_ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                        } else {
                            if (((20 as i32)) == (subdev_id)) {
                                div_u64_rem((*((((&raw mut (*(cam_io_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (((10 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                                { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).end_ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).end_ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).end_ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).ois_setting)) as *mut apply_other_setting_data)).wrapping_offset((index) as isize))).end_ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                            }
                        }
                    } else {
                        if ((opcode) == ((3 as i32))) {
                            div_u64_rem({ let __lp = ((((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                            ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).opcode = (((3 as i32)) as i16);
                            { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                            soc_info = ((ctrl) as *mut cam_hw_soc_info);
                            add_request = ((info) as *mut cam_req_mgr_add_request);
                            ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).req_id = (*(add_request)).req_id;
                            ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).module_id = (*(soc_info)).index;
                            ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).subdev_id = ((subdev_id) as i16);
                            ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).dev_hdl = (*(add_request)).dev_hdl;
                            ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((3 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).add_req).link_hdl = (*(add_request)).link_hdl;
                        } else {
                            if ((opcode) == ((4 as i32))) {
                                div_u64_rem({ let __lp = ((((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((4 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }, (((50 as i32)) as u32), (((&raw mut (index))) as *mut u32));
                                ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).opcode = (((4 as i32)) as i16);
                                { let mut tmp: u64 = (((ts).tv_sec) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_s = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_m = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __lp = ((&raw mut ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).ts_h)) as *mut u64; let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); *__lp = __v; __v } };
                                soc_info = ((ctrl) as *mut cam_hw_soc_info);
                                apply = ((info) as *mut cam_req_mgr_apply_request);
                                ((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).req_id = request_id;
                                ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).app_req).link_hdl = (*(apply)).link_hdl;
                                ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).app_req).module_id = (*(soc_info)).index;
                                ((((*((((((((&raw mut (*(cam_key_buffer)).event_id)) as *mut [event_record; 50])).wrapping_offset(((4 as i32)) as isize))) as *mut event_record)).wrapping_offset((index) as isize))).u).app_req).subdev_id = ((subdev_id) as i16);
                            }
                        }
                    }
                }
            }
        }
    }
    ktime_get_real_ts64((((&raw mut (debug_ts))) as *mut timespec64));
    { microsec = (0 as i64);
if (((debug_ts).tv_nsec) >= ((ts).tv_nsec)) {
    microsec = { let __a: i64 = (((debug_ts).tv_nsec).wrapping_sub((ts).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((debug_ts).tv_sec).wrapping_sub((ts).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((debug_ts).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((debug_ts).tv_sec).wrapping_sub((ts).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_debug_record_key_message\0".as_ptr()) as *const u8), (675 as i32), ((b"%s end %s, occupy time is: %ld ms\0".as_ptr()) as *const u8), get_subdev_name(subdev_id), get_opcode_name(opcode), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
    return rc;
}

// source line 679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_init_message_buffer() {
    if ((((((cam_key_buffer) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_debug_record_key_message_buffer)))) || (((cam_io_record_buffer) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record)))))) || (((cam_power_record_buffer) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_power_info_record))))) {
        if ((cam_key_buffer) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_debug_record_key_message_buffer))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_init_message_buffer\0".as_ptr()) as *const u8), (684 as i32), ((b"cam_key_buffer has been created\0".as_ptr()) as *const u8));
 };
}
 };
        }
        if ((cam_io_record_buffer) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_init_message_buffer\0".as_ptr()) as *const u8), (687 as i32), ((b"cam_io_record_buffer has been created\0".as_ptr()) as *const u8));
 };
}
 };
        }
        return;
    }
    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_init_message_buffer\0".as_ptr()) as *const u8), (692 as i32), ((b"io_record_size:%d\0".as_ptr()) as *const u8), (63536u64));
 };
    cam_key_buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((24040u64));
    {
    }
} else {
    _res = vmalloc_noprof((24040u64));
}
_res } }) as *mut cam_debug_record_key_message_buffer);
    cam_io_record_buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((63536u64));
    {
    }
} else {
    _res = vmalloc_noprof((63536u64));
}
_res } }) as *mut cam_io_data_record);
    cam_power_record_buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((6416u64));
    {
    }
} else {
    _res = vmalloc_noprof((6416u64));
}
_res } }) as *mut cam_power_info_record);
    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_init_message_buffer\0".as_ptr()) as *const u8), (698 as i32), ((b"cam_debug_record_key_message_buffer:%d\0".as_ptr()) as *const u8), (24040u64));
 };
    if (((((!(!(cam_key_buffer).is_null()))) || ((!(!(cam_io_record_buffer).is_null()))))) || ((!(!(cam_power_record_buffer).is_null())))) {
        if (!(!(cam_key_buffer).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_init_message_buffer\0".as_ptr()) as *const u8), (703 as i32), ((b"vmalloc cam_key_buffer failure\0".as_ptr()) as *const u8));
 };
        }
        if (!(!(cam_io_record_buffer).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_init_message_buffer\0".as_ptr()) as *const u8), (707 as i32), ((b"vmalloc cam_io_record_buffer failure\0".as_ptr()) as *const u8));
 };
        }
        if (!(!(cam_power_record_buffer).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_init_message_buffer\0".as_ptr()) as *const u8), (711 as i32), ((b"vmalloc cam_power_record_buffer failure\0".as_ptr()) as *const u8));
 };
        }
        vfree(((cam_key_buffer) as *const core::ffi::c_void));
        vfree(((cam_io_record_buffer) as *const core::ffi::c_void));
        vfree(((cam_power_record_buffer) as *const core::ffi::c_void));
        return;
    }
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if ((i) < ((2 as i32))) {
                (*((((&raw mut (*(cam_io_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset((i) as isize)) = ((((1 as i32)).wrapping_neg()) as u64);
                (*((((&raw mut (*(cam_power_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset((i) as isize)) = ((((1 as i32)).wrapping_neg()) as u64);
            }
            (*((((&raw mut (*(cam_key_buffer)).event_record_head)) as *mut u64)).wrapping_offset((i) as isize)) = ((((1 as i32)).wrapping_neg()) as u64);
        }
    }
}

// source line 727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_deinit_message_buffer() {
    vfree(((cam_key_buffer) as *const core::ffi::c_void));
    vfree(((cam_io_record_buffer) as *const core::ffi::c_void));
    vfree(((cam_power_record_buffer) as *const core::ffi::c_void));
    cam_key_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_debug_record_key_message_buffer);
    cam_io_record_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record);
    cam_power_record_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_power_info_record);
}

// source line 737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_key_msg_buffer() -> *mut cam_debug_record_key_message_buffer {
    return cam_key_buffer;
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_power_msg_buffer() -> *mut cam_power_info_record {
    return cam_power_record_buffer;
}

// source line 747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_io_msg_buffer() -> *mut cam_io_data_record {
    return cam_io_record_buffer;
}

// source line 752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dump_sensor_setting() {
    let mut record_count: i64 = (0 as i64);
    if ((cam_io_record_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record))) {
        return;
    }
    record_count = (((*((((&raw mut (*(cam_io_record_buffer)).event_record_head)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as i64);
    if ((record_count) == (((((1 as i32)).wrapping_neg()) as i64))) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"dump_sensor_setting\0".as_ptr()) as *const u8), (760 as i32), ((b"EVENT %d didn't record\0".as_ptr()) as *const u8), (6 as i32));
 };
}
 };
        return;
    } else {
        if ((record_count) >= ((((50 as i32)) as i64))) {
            record_count = (((49 as i32)) as i64);
        }
    }
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as i64)) < (record_count))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"dump_sensor_setting\0".as_ptr()) as *const u8), (777 as i32), ((b"Sensor_Setting_Apply_start:TS:%llu:%llu:%llu:%llu,module_id:%u,subdev_id:%hd,opcode:%hu,apply_record_size:%d,req_id:%llu\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).ts_h, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).ts_m, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).ts_s, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).ts_ms, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).module_id, ((((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).subdev_id) as i32), ((((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).opcode) as i32), ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).apply_record_size, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).req_id);
 };
            {
                let mut k: i32 = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __nv }; }
                    if !(((((k) < (((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).apply_record_size))) && (((k) < ((600 as i32)))))) { break '__kf_loop_2; }
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"dump_sensor_setting\0".as_ptr()) as *const u8), (788 as i32), ((b"addr:%u , data:%u\0".as_ptr()) as *const u8), ((*((((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).ad)) as *mut addr_data)).wrapping_offset((k) as isize))).address, ((*((((&raw mut ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).ad)) as *mut addr_data)).wrapping_offset((k) as isize))).data);
 };
                }
            }
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"dump_sensor_setting\0".as_ptr()) as *const u8), (796 as i32), ((b"Sensor_Setting_Apply_End:TS:%llu:%llu:%llu:%llu,req_id:%llu,subdev_id:%hd\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).end_ts_h, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).end_ts_m, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).end_ts_s, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).end_ts_ms, ((*((((&raw mut (*(cam_io_record_buffer)).sensor_setting_data)) as *mut apply_sensor_setting_data)).wrapping_offset((i) as isize))).req_id);
 };
        }
    }
}

