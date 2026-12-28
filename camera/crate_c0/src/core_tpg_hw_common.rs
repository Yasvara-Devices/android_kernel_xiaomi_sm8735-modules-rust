// ===========================================================================
// LAYER 1: Module Core Logic — tpg_hw_common
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_tpg/tpg_hw/tpg_hw_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 8
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_write_settings(mut hw: *mut tpg_hw, mut config: *mut tpg_settings_config_t, mut settings: *mut tpg_reg_settings) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut setting_index: i32 = 0 as i32;
    let mut size: u64 = 0 as u64;
    let mut tpg_reg_offset: u32 = 0 as u32;
    if (((((!(!(hw).is_null()))) || ((!(!(config).is_null()))))) || ((!(!(settings).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_write_settings\0".as_ptr()) as *const u8), (17 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    size = resource_size((((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset(((0 as i32)) as isize))) as *const resource));
    {
        setting_index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = setting_index; let __nv = (__old).wrapping_add(1); setting_index = __nv; __old }; }
            if !(((((setting_index) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(config)).active_count)) as *const u32)))) { break '__kf_loop_1; }
            tpg_reg_offset = core::ptr::read_unaligned(((&raw mut (*(settings)).reg_offset)) as *const u32);
            if ((((tpg_reg_offset) as u64)) >= (size)) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_write_settings\0".as_ptr()) as *const u8), (27 as i32), ((b"settings reg_offset error\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            cam_io_w_mb(core::ptr::read_unaligned(((&raw mut (*(settings)).reg_value)) as *const u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((tpg_reg_offset) as isize) as *mut core::ffi::c_void));
            { let __old = settings; let __nv = (__old).wrapping_offset(1); settings = __nv; __old };
        }
    }
    return (0 as i32);
}

