// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_mode
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_mode.c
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
    pub static mut touch_mode: [[[i32; 6]; 38]; 2] = [[[0 as i32; 6]; 38]; 2];
    pub static mut game_mode_bdata: [xiaomi_game_mode_board_data_t; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static mut switch_mode_work: [work_struct; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static mut cmd_update_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    pub static mut cmd_update_work: [work_struct; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static mut grid_update_work: [work_struct; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static mut grid_updata_value: [i32; 256] = [0 as i32; 256];
    pub static mut grid_update_length: i32 = (0 as i32);
    #[unsafe(no_mangle)]
    pub static mut resume_skip: bool = ((0 as i32)) != 0;
    pub static mut ioctl_operation_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
}
use __globals::touch_mode;
use __globals::game_mode_bdata;
use __globals::switch_mode_work;
use __globals::cmd_update_wq;
use __globals::cmd_update_work;
use __globals::grid_update_work;
use __globals::grid_updata_value;
use __globals::grid_update_length;
pub use __globals::resume_skip;
use __globals::ioctl_operation_mutex;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_resume_skip: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad resume_skip ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_driver_update_touch_mode: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad driver_update_touch_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_driver_get_touch_mode: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad driver_get_touch_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_xiaomi_get_gesture_type: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad xiaomi_get_gesture_type ; .previous");

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn driver_update_touch_mode(mut touch_id: i8, mut _touch_mode: *mut i32, mut update_mode_mask: i64) {
    let mut i: i32 = (0 as i32);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    if (!(!(xiaomi_touch_data).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: xiaomi_touch_data is NULL\0".as_ptr()) as *const u8), ((b"driver_update_touch_mode\0".as_ptr()) as *const u8), (70 as i32)) };
            }
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((38 as i32)))) { break '__kf_loop_1; }
            if (((update_mode_mask) & ((((1 as i64)) << ((i) as u32))))) != 0 {
                (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*(_touch_mode).wrapping_offset((i) as isize));
                if ((i) > ((8 as i32))) {
                    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*(_touch_mode).wrapping_offset((i) as isize));
                }
            }
        }
    }
    if (((update_mode_mask) & ((((126 as i32)) as i64)))) != 0 {
        if !(cmd_update_wq).is_null() {
            queue_work(cmd_update_wq, (((((((&raw mut (cmd_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
        }
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d cmd data update\0".as_ptr()) as *const u8), ((b"driver_update_touch_mode\0".as_ptr()) as *const u8), (87 as i32), ((touch_id) as i32)) };
            }
        }
    }
    if (((update_mode_mask) & ((((!((126 as i32)))) as i64)))) != 0 {
        queue_work((*(xiaomi_touch_data)).event_wq, (((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d ic switch mode\0".as_ptr()) as *const u8), ((b"driver_update_touch_mode\0".as_ptr()) as *const u8), (92 as i32), ((touch_id) as i32)) };
            }
        }
    }
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn driver_get_touch_mode(mut touch_id: i8, mut mode: i32) -> i32 {
    if ((((((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32)))))) || (((mode) < ((0 as i32)))))) || (((mode) >= ((38 as i32))))) {
        return ((1 as i32)).wrapping_neg();
    }
    return (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_get_gesture_type(mut touch_id: i8) -> u8 {
    let mut tmp_value: u8 = (0 as u8);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    if ((xiaomi_touch_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data))) {
        return ((((5 as i32)).wrapping_neg()) as u8);
    }
    if (((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((17 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) == ((2 as i32))) {
        return tmp_value;
    }
    if ((((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((11 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0) && ((!(((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((17 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0)))) {
        { let __old = tmp_value; let __nv = (__old | ((((2 as i32)) as u8))); tmp_value = __nv; __nv };
    }
    if ((((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((14 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0) && ((!(((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((17 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0)))) {
        { let __old = tmp_value; let __nv = (__old | ((((4 as i32)) as u8))); tmp_value = __nv; __nv };
    }
    if ((((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((10 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0) || (((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((37 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0)) {
        { let __old = tmp_value; let __nv = (__old | ((((1 as i32)) as u8))); tmp_value = __nv; __nv };
        if ((((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((16 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0) && ((!(((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((17 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0)))) {
            { let __old = tmp_value; let __nv = (__old | ((((2 as i32)) as u8))); tmp_value = __nv; __nv };
        }
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: gesture type:%2x\n\0".as_ptr()) as *const u8), ((b"xiaomi_get_gesture_type\0".as_ptr()) as *const u8), (142 as i32), ((tmp_value) as i32)) };
        }
    }
    return tmp_value;
}

// source line 273
unsafe extern "C" fn get_work_touch_id(mut work_array: *mut work_struct, mut work: *mut work_struct) -> i8 {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((((work_array).wrapping_offset((i) as isize))) as *mut work_struct)) == (work)) {
                return ((i) as i8);
            }
        }
    }
    return ((((1 as i32)).wrapping_neg()) as i8);
}

// source line 284
unsafe extern "C" fn xiaomi_touch_grid_update_work(mut work: *mut work_struct) {
    let mut touch_id: i8 = get_work_touch_id((((&raw mut (grid_update_work))) as *mut work_struct), work);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    let mut i: i32 = (0 as i32);
    let mut corner_filter_value: i32 = (0 as i32);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_grid_update_work\0".as_ptr()) as *const u8), (294 as i32), ((touch_id) as i32)) };
        }
    }
    if (((((!(!(xiaomi_touch_driver_param).is_null()))) || ((!(!(xiaomi_touch_data).is_null()))))) || ((!((((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_long_value).is_some())))) {
        return;
    }
    if (*(xiaomi_touch_data)).is_suspend {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d is in suspend, don't update grip\0".as_ptr()) as *const u8), ((b"xiaomi_touch_grid_update_work\0".as_ptr()) as *const u8), (301 as i32), ((touch_id) as i32)) };
            }
        }
        return;
    }
    if ((((grid_update_length) != ((96 as i32)))) || (false)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: grid value length %d is invalid\0".as_ptr()) as *const u8), ((b"xiaomi_touch_grid_update_work\0".as_ptr()) as *const u8), (308 as i32), grid_update_length) };
            }
        }
        return;
    }
    if ((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d is in game mode, set data from dts\0".as_ptr()) as *const u8), ((b"xiaomi_touch_grid_update_work\0".as_ptr()) as *const u8), (314 as i32), ((touch_id) as i32)) };
            }
        }
        corner_filter_value = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerfilter_area_step)) as *mut u32)).wrapping_offset(((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as isize))) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                if ((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
                    (*((((&raw mut (grid_updata_value))) as *mut i32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).deadzone_filter_hor)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                    (*((((&raw mut (grid_updata_value))) as *mut i32)).wrapping_offset(((((32 as i32)).wrapping_add(i))) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edgezone_filter_hor)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                    if (((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) == ((1 as i32))) {
                        (*((((&raw mut (grid_updata_value))) as *mut i32)).wrapping_offset(((((64 as i32)).wrapping_add(i))) as isize)) = (((if ((((((i) == ((4 as i32)))) || (((i) == ((5 as i32)))))) || (((i) == ((20 as i32))))) { ((corner_filter_value) as u32) } else { (if ((i) == ((19 as i32))) { ((((((((((*(xiaomi_touch_driver_param)).hardware_param).y_resolution) as i32)).wrapping_sub(corner_filter_value))).wrapping_sub((1 as i32)))) as u32) } else { (*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerzone_filter_hor1)) as *mut u32)).wrapping_offset((i) as isize)) }) })) as i32);
                    } else {
                        if (((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) == ((3 as i32))) {
                            (*((((&raw mut (grid_updata_value))) as *mut i32)).wrapping_offset(((((64 as i32)).wrapping_add(i))) as isize)) = (((if ((((i) == ((10 as i32)))) || (((i) == ((26 as i32))))) { ((((((((((*(xiaomi_touch_driver_param)).hardware_param).x_resolution) as i32)).wrapping_sub(corner_filter_value))).wrapping_sub((1 as i32)))) as u32) } else { (if ((i) == ((13 as i32))) { ((corner_filter_value) as u32) } else { (if ((i) == ((27 as i32))) { ((((((((((*(xiaomi_touch_driver_param)).hardware_param).y_resolution) as i32)).wrapping_sub(corner_filter_value))).wrapping_sub((1 as i32)))) as u32) } else { (*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerzone_filter_hor2)) as *mut u32)).wrapping_offset((i) as isize)) }) }) })) as i32);
                        }
                    }
                } else {
                    (*((((&raw mut (grid_updata_value))) as *mut i32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).deadzone_filter_ver)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                    (*((((&raw mut (grid_updata_value))) as *mut i32)).wrapping_offset(((((32 as i32)).wrapping_add(i))) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edgezone_filter_ver)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                    (*((((&raw mut (grid_updata_value))) as *mut i32)).wrapping_offset(((((64 as i32)).wrapping_add(i))) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerzone_filter_ver)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                }
            }
        }
    }
    ((((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_long_value).unwrap_unchecked())((((&raw mut (grid_updata_value))) as *mut i32), grid_update_length);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d set grid complete\0".as_ptr()) as *const u8), ((b"xiaomi_touch_grid_update_work\0".as_ptr()) as *const u8), (390 as i32), ((touch_id) as i32)) };
        }
    }
}

// source line 410
unsafe extern "C" fn xiaomi_touch_cmd_update_work(mut work: *mut work_struct) {
    let mut i: i32 = (0 as i32);
    let mut touch_id: i8 = get_work_touch_id((((&raw mut (cmd_update_work))) as *mut work_struct), work);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    let mut mode_update_flag: u64 = (0 as u64);
    let mut mode_value: [i32; 38] = core::mem::zeroed::<[i32; 38]>();
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_cmd_update_work\0".as_ptr()) as *const u8), (418 as i32), ((touch_id) as i32)) };
        }
    }
    if (!(!(xiaomi_touch_driver_param).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((38 as i32)))) { break '__kf_loop_1; }
            if ((i) <= ((8 as i32))) {
                if (((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) > ((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)))) {
                    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize));
                } else {
                    if (((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) < ((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)))) {
                        (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
                    }
                }
            }
            if (((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != ((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)))) {
                (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
                { let __old = mode_update_flag; let __nv = (__old | ((((1 as u64)) << ((i) as u32)))); mode_update_flag = __nv; __nv };
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mode: %d, set value: %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_cmd_update_work\0".as_ptr()) as *const u8), (440 as i32), i, (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) };
                    }
                }
            }
            (*((((&raw mut (mode_value))) as *mut i32)).wrapping_offset((i) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
        }
    }
    if (((mode_update_flag) != 0) && ((((*(xiaomi_touch_driver_param)).hardware_operation).cmd_update_func).is_some())) {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).cmd_update_func).unwrap_unchecked())(((mode_update_flag) as i64), (((&raw mut (mode_value))) as *mut i32));
    }
    if (((mode_update_flag) & ((((385 as i32)) as u64)))) != 0 {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mode_update_flag: 0x%02llX\0".as_ptr()) as *const u8), ((b"xiaomi_touch_cmd_update_work\0".as_ptr()) as *const u8), (454 as i32), mode_update_flag) };
            }
        }
        schedule_work((((((((&raw mut (grid_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
    }
}

// source line 459
unsafe extern "C" fn xiaomi_touch_switch_mode_work(mut work: *mut work_struct) {
    let mut touch_id: i8 = get_work_touch_id((((&raw mut (switch_mode_work))) as *mut work_struct), work);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_switch_mode_work\0".as_ptr()) as *const u8), (469 as i32), ((touch_id) as i32)) };
        }
    }
    if (!(!(xiaomi_touch_driver_param).is_null())) {
        return;
    }
    if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_switch_mode).is_some() {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_switch_mode).unwrap_unchecked())(xiaomi_get_gesture_type(touch_id));
    }
}

// source line 495
unsafe extern "C" fn parse_u32_array_param_dt(mut np: *mut device_node, mut name: *mut u8, mut value: *mut u32, mut size: u32) -> i32 {
    let mut temp_val: [u32; 32] = core::mem::zeroed::<[u32; 32]>();
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut retval: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut log_buf: [u8; 1024] = core::mem::zeroed::<[u8; 1024]>();
    let mut n: i32 = (0 as i32);
    if (((((((!(!(np).is_null()))) || ((!(!(name).is_null()))))) || ((!(!(value).is_null()))))) || ((!((size) != 0)))) {
        return ((1 as i32)).wrapping_neg();
    }
    prop = of_find_property(((np) as *const device_node), ((name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (((!(!(prop).is_null()))) || ((!(((*(prop)).length) != 0)))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Can't find %s property\0".as_ptr()) as *const u8), ((b"parse_u32_array_param_dt\0".as_ptr()) as *const u8), (510 as i32), name) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    retval = of_property_read_u32_array(((np) as *const device_node), ((name) as *const u8), (((&raw mut (temp_val))) as *mut u32), ((size) as u64));
    if ((retval) < ((0 as i32))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Failed to read value, %s property\0".as_ptr()) as *const u8), ((b"parse_u32_array_param_dt\0".as_ptr()) as *const u8), (516 as i32), name) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (log_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((1024 as i32)) as u64));
    { let __old = n; let __nv = __old.wrapping_add(snprintf(((((&raw mut (log_buf))) as *mut u8)).wrapping_offset((n) as isize), (((((1023 as i32)).wrapping_sub(n))) as u64), ((b"%s: \0".as_ptr()) as *const u8), name)); n = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            (*(value).wrapping_offset((i) as isize)) = (*((((&raw mut (temp_val))) as *mut u32)).wrapping_offset((i) as isize));
            { let __old = n; let __nv = __old.wrapping_add(snprintf(((((&raw mut (log_buf))) as *mut u8)).wrapping_offset((n) as isize), (((((1023 as i32)).wrapping_sub(n))) as u64), ((b"%2d, \0".as_ptr()) as *const u8), (*(value).wrapping_offset((i) as isize)))); n = __nv; __nv };
        }
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: %s\0".as_ptr()) as *const u8), ((b"parse_u32_array_param_dt\0".as_ptr()) as *const u8), (526 as i32), (((&raw mut (log_buf))) as *mut u8)) };
        }
    }
    return (0 as i32);
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_init_touch_mode(mut touch_id: i8, mut dev: *mut device) -> i32 {
    let mut np: *mut device_node = (*(dev)).of_node;
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id = %d enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_init_touch_mode\0".as_ptr()) as *const u8), (535 as i32), ((touch_id) as i32)) };
        }
    }
    if ((((((np) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) || (((((touch_id) as i32)) < ((0 as i32)))))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error param: np = %p, touch id = %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_init_touch_mode\0".as_ptr()) as *const u8), (537 as i32), np, ((touch_id) as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    parse_u32_array_param_dt(np, ((b"mi_tp,game-mode-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).game_mode)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,active-mode-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).active_mode)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,up-threshold-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).up_threshold)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,tolerance-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tolerance)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,aim-sensitivity-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).aim_sensitivity)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,tap-stability-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tap_stability)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,edge-filter-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edge_filter)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,panel-orien-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).panel_orien)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,report-rate-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).report_rate)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,expert-mode-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).expert_mode)) as *mut u32), (((5 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,cornerzone-filter-hor1-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerzone_filter_hor1)) as *mut u32), (((32 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,cornerzone-filter-hor2-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerzone_filter_hor2)) as *mut u32), (((32 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,cornerzone-filter-ver-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerzone_filter_ver)) as *mut u32), (((32 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,deadzone-filter-hor-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).deadzone_filter_hor)) as *mut u32), (((32 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,deadzone-filter-ver-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).deadzone_filter_ver)) as *mut u32), (((32 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,edgezone-filter-hor-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edgezone_filter_hor)) as *mut u32), (((32 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,edgezone-filter-ver-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edgezone_filter_ver)) as *mut u32), (((32 as i32)) as u32));
    parse_u32_array_param_dt(np, ((b"mi_tp,cornerfilter-area-step-array\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).cornerfilter_area_step)) as *mut u32), (((4 as i32)) as u32));
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).game_mode)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).game_mode)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).game_mode)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).game_mode)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).game_mode)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).active_mode)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).active_mode)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).active_mode)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).active_mode)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).active_mode)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).up_threshold)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).up_threshold)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).up_threshold)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).up_threshold)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).up_threshold)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tolerance)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tolerance)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tolerance)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tolerance)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tolerance)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).aim_sensitivity)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).aim_sensitivity)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).aim_sensitivity)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).aim_sensitivity)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).aim_sensitivity)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tap_stability)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tap_stability)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tap_stability)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tap_stability)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).tap_stability)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edge_filter)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edge_filter)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edge_filter)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edge_filter)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).edge_filter)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).panel_orien)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).panel_orien)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).panel_orien)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).panel_orien)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).panel_orien)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((9 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).report_rate)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((9 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).report_rate)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((9 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).report_rate)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((9 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).report_rate)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((9 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*((((&raw mut (game_mode_bdata))) as *mut xiaomi_game_mode_board_data_t)).wrapping_offset((touch_id) as isize))).report_rate)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct), (0 as i32));
            (*((((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).entry)) as *mut list_head));
            (*((((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).func = Some(xiaomi_touch_switch_mode_work);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((((((&raw mut (cmd_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct), (0 as i32));
            (*((((((((&raw mut (cmd_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((((((&raw mut (cmd_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).entry)) as *mut list_head));
            (*((((((((&raw mut (cmd_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).func = Some(xiaomi_touch_cmd_update_work);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((((((&raw mut (grid_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct), (0 as i32));
            (*((((((((&raw mut (grid_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((((((&raw mut (grid_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).entry)) as *mut list_head));
            (*((((((((&raw mut (grid_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct))).func = Some(xiaomi_touch_grid_update_work);
        }
    }
    if (!(!(cmd_update_wq).is_null())) {
        cmd_update_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"xiaomi-touch-cmd-update-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"xiaomi-touch-cmd-update-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
}
_res } };
        if (!(!(cmd_update_wq).is_null())) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: ERROR: Cannot create work thread for cmd_update_wq\0".as_ptr()) as *const u8), ((b"xiaomi_touch_init_touch_mode\0".as_ptr()) as *const u8), (719 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 727
unsafe extern "C" fn xiaomi_touch_set_mode_long_value(mut common_data: *mut common_data) {
    let mut mode: i32 = (((*(common_data)).mode) as i32);
    let mut len: i32 = (((*(common_data)).data_len) as i32);
    if ((len) <= ((0 as i32))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error param: length %d, mode %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_long_value\0".as_ptr()) as *const u8), (733 as i32), len, mode) };
            }
        }
        return;
    }
    if ((mode) == ((15 as i32))) {
        if ((*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: in gamemode,will set by cmd game update update\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_long_value\0".as_ptr()) as *const u8), (741 as i32)) };
                }
            }
            return;
        }
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mode: %d, len: %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_long_value\0".as_ptr()) as *const u8), (745 as i32), mode, len) };
            }
        }
        memcpy((((((&raw mut (grid_updata_value))) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (*(common_data)).data_buf)) as *mut i32)) as *const core::ffi::c_void), (1024 as u64));
        grid_update_length = len;
        schedule_work((((((((&raw mut (grid_update_work))) as *mut work_struct)).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut work_struct));
    }
}

// source line 753
unsafe extern "C" fn xiaomi_touch_get_mode_value(mut common_data: *mut common_data) {
    let mut mode: i32 = (((*(common_data)).mode) as i32);
    let mut value: *mut i32 = (((&raw mut (*(common_data)).data_buf)) as *mut i32);
    let mut val_type: i32 = (((*(common_data)).cmd) as i32);
    if ((((mode) < ((38 as i32)))) && (((mode) >= ((0 as i32))))) {
        (*(value).wrapping_offset(((0 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset((val_type) as isize));
    } else {
        if ((mode) >= ((1000 as i32))) {
            (*(value).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
        } else {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error mode[%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_get_mode_value\0".as_ptr()) as *const u8), (765 as i32), mode) };
                }
            }
        }
    }
}

// source line 769
unsafe extern "C" fn xiaomi_touch_get_mode_all(mut common_data: *mut common_data) {
    let mut mode: i32 = (((*(common_data)).mode) as i32);
    let mut val: *mut i32 = (((&raw mut (*(common_data)).data_buf)) as *mut i32);
    if ((((mode) < ((38 as i32)))) && (((mode) >= ((0 as i32))))) {
        (*(val).wrapping_offset(((0 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
        (*(val).wrapping_offset(((1 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
        (*(val).wrapping_offset(((2 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
        (*(val).wrapping_offset(((3 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize));
    } else {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error mode[%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_get_mode_all\0".as_ptr()) as *const u8), (780 as i32), mode) };
            }
        }
    }
}

// source line 784
unsafe extern "C" fn xiaomi_touch_reset_mode(mut common_data: *mut common_data) {
    let mut i: i32 = (0 as i32);
    let mut mode: i32 = (((*(common_data)).mode) as i32);
    if ((mode) < ((0 as i32))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: do not support this mode %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_reset_mode\0".as_ptr()) as *const u8), (790 as i32), mode) };
            }
        }
        return;
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id:%d, mode:%d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_reset_mode\0".as_ptr()) as *const u8), (794 as i32), (((*(common_data)).touch_id) as i32), mode) };
        }
    }
    if ((((mode) < ((38 as i32)))) && (((mode) > ((0 as i32))))) {
        (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    } else {
        if ((mode) == ((0 as i32))) {
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: set cur value: %d, get def value: %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_reset_mode\0".as_ptr()) as *const u8), (802 as i32), (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) };
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
                    if ((i) == ((8 as i32))) {
                        (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
                    } else {
                        (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
                    }
                }
            }
        }
    }
    if !(cmd_update_wq).is_null() {
        queue_work(cmd_update_wq, (((((((&raw mut (cmd_update_work))) as *mut work_struct)).wrapping_offset(((*(common_data)).touch_id) as isize))) as *mut work_struct));
    }
}

// source line 823
unsafe extern "C" fn xiaomi_touch_set_mode_value(mut common_data: *mut common_data) {
    let mut mode: i32 = (((*(common_data)).mode) as i32);
    let mut val: i32 = (*((((&raw mut (*(common_data)).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    let mut value: i32 = (0 as i32);
    let mut touch_id: i8 = (*(common_data)).touch_id;
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    if ((((((((mode) < ((0 as i32)))) || (((val) < ((0 as i32)))))) || ((!(!(xiaomi_touch_driver_param).is_null()))))) || ((!(!(xiaomi_touch_data).is_null())))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error param. mode %d, value %d, xiaomi_touch_driver_param %p, xiaomi_touch_data %p\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (839 as i32), mode, val, xiaomi_touch_driver_param, xiaomi_touch_data) };
            }
        }
        return;
    }
    if ((((mode) != ((1091 as i32)))) && (((mode) != ((1107 as i32))))) {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: touch_id:%d, mode:%d,val:%d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (843 as i32), ((touch_id) as i32), mode, val) };
        }
    }
    if ((mode) >= ((38 as i32))) {
        if ((mode) == ((205 as i32))) {
            if (((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).unwrap_unchecked())(mode, (((&raw mut (val))) as *mut i32));
            }
            return;
        }
        if (((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).is_some() {
            ((((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).unwrap_unchecked())(mode, (((&raw mut (*(common_data)).data_buf)) as *mut i32));
        }
        return;
    }
    (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = val;
    match ((mode) as i128) {
        19 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Power_Status value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (871 as i32), val) };
                }
            }
            if (val) != 0 {
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: resume skip:%d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (874 as i32), ((resume_skip) as i32)) };
                    }
                }
                if resume_skip {
                    {
                        if ((current_log_level) >= ((((3 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: last status is screen off, skip resume work\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (877 as i32)) };
                        }
                    }
                    return;
                }
                schedule_resume_suspend_work(touch_id, ((1 as i32)) != 0);
            } else {
                resume_skip = ((0 as i32)) != 0;
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: resume skip:%d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (885 as i32), ((resume_skip) as i32)) };
                    }
                }
                schedule_resume_suspend_work(touch_id, ((0 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Doubletap_Mode value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (892 as i32), val) };
                }
            }
            queue_work((*(xiaomi_touch_data)).event_wq, (((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Aod_Enable value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (903 as i32), val) };
                }
            }
            queue_work((*(xiaomi_touch_data)).event_wq, (((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Fod_Enable value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (909 as i32), val) };
                }
            }
            queue_work((*(xiaomi_touch_data)).event_wq, (((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Fod_Longpress_Gesture value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (915 as i32), val) };
                }
            }
            queue_work((*(xiaomi_touch_data)).event_wq, (((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_FodIcon_Enable value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (921 as i32), val) };
                }
            }
            queue_work((*(xiaomi_touch_data)).event_wq, (((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Fod_Setting value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (927 as i32), val) };
                }
            }
            if (((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).unwrap_unchecked())(mode, (((&raw mut (*(common_data)).data_buf)) as *mut i32));
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Nonui_Mode value [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (941 as i32), val) };
                }
            }
            queue_work((*(xiaomi_touch_data)).event_wq, (((((((&raw mut (switch_mode_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch debug log level [%d]\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (962 as i32), val) };
                }
            }
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            current_log_level = ((val) as u32);
            if (((*(xiaomi_touch_driver_param)).hardware_operation).touch_log_level_control_v2).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).touch_log_level_control_v2).unwrap_unchecked())(val);
            }
            break '__kf_sw_1;
        },
        3058 => '__kf_sw_1: {
            if (((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).unwrap_unchecked())(mode, (((&raw mut (*(common_data)).data_buf)) as *mut i32));
            }
            break '__kf_sw_1;
        },
        0 | 2 | 3 | 4 | 5 | 7 | 8 => '__kf_sw_1: {
            if !(cmd_update_wq).is_null() {
                queue_work(cmd_update_wq, (((((((&raw mut (cmd_update_work))) as *mut work_struct)).wrapping_offset((touch_id) as isize))) as *mut work_struct));
            }
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch sensor enable: %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (1027 as i32), val) };
                }
            }
            value = (if ((val) > ((0 as i32))) { (100 as i32) } else { (101 as i32) });
            add_common_data_to_buf(touch_id, (0 as u32), (((27 as i32)) as u32), (1 as i32), (((&raw mut (value))) as *mut i32));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*((((((((((((&raw mut (touch_mode))) as *mut [[i32; 6]; 38])).wrapping_offset((touch_id) as isize))) as *mut [i32; 6])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = val;
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch_Is_In_Input_Method: %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (1038 as i32), val) };
                }
            }
            if (((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).set_mode_value).unwrap_unchecked())(mode, (((&raw mut (val))) as *mut i32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d don't not support mode %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_set_mode_value\0".as_ptr()) as *const u8), (1045 as i32), ((touch_id) as i32), mode) };
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 1050
unsafe extern "C" fn xiaomi_touch_set_mode_value_non_lock(mut common_data: *mut common_data) {
}

// source line 1075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_mode(mut client_private_data: *mut private_data, mut user_size: u32, mut arg: u64) -> i32 {
    if ((((user_size) as u64)) != ((1032u64))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error common data size %d %lu, return!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1080 as i32), user_size, (1032u64)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        let mut common_data: common_data = core::mem::zeroed::<common_data>();
        let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
        let mut copy_size: i32 = ((copy_from_user((((((&raw mut (common_data))) as *mut common_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((user_size) as u64))) as i32);
        if (copy_size) != 0 {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: copy cmd from user failed, return! value %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1089 as i32), copy_size) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((((*(client_private_data)).touch_id) as i32)) != ((((common_data).touch_id) as i32))) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: client id is not equal common data id, please check it!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1095 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((common_data).touch_id);
        if (!(!(xiaomi_touch_driver_param).is_null())) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: please select touch id first, then send common data!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1103 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((((((common_data).cmd) as i32)) == ((0 as i32)))) && ((((((common_data).mode) as i32)) != ((1091 as i32))))) {
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: cmd: %d, mode: %d, data_buf[0]: %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1113 as i32), (((common_data).cmd) as i32), (((common_data).mode) as i32), (*((((&raw mut (common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) };
                }
            }
        }
        if (((((((common_data).cmd) as i32)) == ((7 as i32)))) && ((((((common_data).mode) as i32)) == ((32 as i32))))) {
            xiaomi_touch_set_mode_value_non_lock((((&raw mut (common_data))) as *mut common_data));
            return (0 as i32);
        }
        mutex_lock((((&raw mut (ioctl_operation_mutex))) as *mut mutex));
        match (((((common_data).cmd) as i32)) as i128) {
            8 => '__kf_sw_1: {
                if (((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_setModeValue).is_some() {
                    ((((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_setModeValue).unwrap_unchecked())((((&raw mut (common_data))) as *mut common_data));
                }
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                if (((((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_getModeValue).is_some()) && ((!((((((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_getModeValue).unwrap_unchecked())((((&raw mut (common_data))) as *mut common_data))) != 0)))) {
                    update_get_ic_current_value((((&raw mut (common_data))) as *mut common_data));
                    copy_size = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (common_data))) as *mut common_data)) as *const core::ffi::c_void), ((user_size) as u64))) as i32);
                    if (copy_size) != 0 {
                        {
                            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: %d copy to user failed! value %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1143 as i32), (((common_data).cmd) as i32), copy_size) };
                            }
                        }
                        mutex_unlock((((&raw mut (ioctl_operation_mutex))) as *mut mutex));
                        return ((1 as i32)).wrapping_neg();
                    }
                } else {
                    {
                        if ((current_log_level) >= ((((1 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: get thp ic cur value has error\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1148 as i32)) };
                        }
                    }
                    mutex_unlock((((&raw mut (ioctl_operation_mutex))) as *mut mutex));
                    return ((1 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                if (((((common_data).mode) as i32)) == ((26 as i32))) {
                    update_palm_sensor_value((*((((&raw mut (common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
                } else {
                    if (((((common_data).mode) as i32)) == ((200 as i32))) {
                        xiaomi_touch_set_finger_qos((common_data).touch_id, (!((!(((*((((&raw mut (common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) != 0)))));
                    }
                }
                mutex_unlock((((&raw mut (ioctl_operation_mutex))) as *mut mutex));
                return (0 as i32);
            },
            10 => '__kf_sw_1: {
                add_common_data_to_buf((common_data).touch_id, (0 as u32), (((common_data).mode) as u32), (((common_data).data_len) as i32), (((&raw mut (common_data).data_buf)) as *mut i32));
                mutex_unlock((((&raw mut (ioctl_operation_mutex))) as *mut mutex));
                return (0 as i32);
            },
            0 => '__kf_sw_1: {
                if (((((((((common_data).mode) as i32)) == ((10001 as i32)))) && ((((*((((&raw mut (common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) > ((100 as i32)))))) && ((((*((((&raw mut (common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) < ((127 as i32))))) {
                    sendnlmsg((((*((((&raw mut (common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u8));
                    break '__kf_sw_1;
                }
                xiaomi_touch_set_mode_value((((&raw mut (common_data))) as *mut common_data));
                break '__kf_sw_1;
            },
            1 | 2 | 3 | 4 => '__kf_sw_1: {
                xiaomi_touch_get_mode_value((((&raw mut (common_data))) as *mut common_data));
                copy_size = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (common_data))) as *mut common_data)) as *const core::ffi::c_void), ((user_size) as u64))) as i32);
                if (copy_size) != 0 {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: %d copy to user failed! value %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1189 as i32), (((common_data).cmd) as i32), copy_size) };
                    }
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                xiaomi_touch_reset_mode((((&raw mut (common_data))) as *mut common_data));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                xiaomi_touch_get_mode_all((((&raw mut (common_data))) as *mut common_data));
                copy_size = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (common_data))) as *mut common_data)) as *const core::ffi::c_void), ((user_size) as u64))) as i32);
                if (copy_size) != 0 {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: %d copy to user failed! value %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1200 as i32), (((common_data).cmd) as i32), copy_size) };
                    }
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                xiaomi_touch_set_mode_long_value((((&raw mut (common_data))) as *mut common_data));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: don't support common cmd\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mode\0".as_ptr()) as *const u8), (1206 as i32)) };
                    }
                }
                mutex_unlock((((&raw mut (ioctl_operation_mutex))) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            },
        }
        if (((((((((common_data).mode) as i32)) > ((19 as i32)))) && ((((((common_data).mode) as i32)) < ((200 as i32)))))) || ((((((common_data).mode) as i32)) == ((1004 as i32))))) {
            add_common_data_to_buf((common_data).touch_id, (((common_data).cmd) as u32), (((common_data).mode) as u32), (((common_data).data_len) as i32), (((&raw mut (common_data).data_buf)) as *mut i32));
        }
    }
    mutex_unlock((((&raw mut (ioctl_operation_mutex))) as *mut mutex));
    return (0 as i32);
}

