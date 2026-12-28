// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_sys
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_sys.c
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
    pub static mut current_log_level: u32 = (((2 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut abnormal_event_buf: __anon_rec_8c6e447b85bd = unsafe { core::mem::zeroed() };
    pub static mut fod_press_status_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut abnormal_event_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut palm_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut gesture_state_notify_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut double_tap_sensor_armed: bool = false;
    pub static mut single_tap_sensor_armed: bool = false;
    pub static mut single_tap_wake_armed: bool = false;
    pub static mut thp_ic_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut thp_ic_read_data_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut thp_ic_write_data_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut xiaomi_touch_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    pub static mut xiaomi_touch_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut xiaomi_touch_attrs: attribute_group = unsafe { core::mem::zeroed() };
    pub static mut fod_press_status_value: i32 = (0 as i32);
    pub static mut doze_analysis_result: i32 = 0 as i32;
    pub static mut is_enable_touchraw: i32 = (1 as i32);
    pub static mut palm_value: i32 = 0 as i32;
    pub static mut ic_buffer_addr: u64 = 0 as u64;
    pub static mut touch_finger_status: i32 = (0 as i32);
    pub static mut thp_ic_cmd_data_common_data: common_data = unsafe { core::mem::zeroed() };
    pub static mut vendor_input: i32 = (1 as i32);
    pub static mut dev_attr_fod_press_status: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fod_press_status\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_fod_press_status);
__init.store = Some(store_fod_press_status);
__init } };
    pub static mut dev_attr_fod_longpress_gesture_enabled: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fod_longpress_gesture_enabled\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_fod_longpress_gesture_enabled);
__init.store = Some(store_fod_longpress_gesture_enabled);
__init } };
    pub static mut dev_attr_gesture_double_tap_enabled: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gesture_double_tap_enabled\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_gesture_double_tap_enabled);
__init.store = Some(store_gesture_double_tap_enabled);
__init } };
    pub static mut dev_attr_gesture_double_tap_state: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gesture_double_tap_state\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_gesture_double_tap_state);
__init.store = Some(store_gesture_double_tap_state);
__init } };
    pub static mut dev_attr_gesture_single_tap_enabled: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gesture_single_tap_enabled\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_gesture_single_tap_enabled);
__init.store = Some(store_gesture_single_tap_enabled);
__init } };
    pub static mut dev_attr_gesture_single_tap_state: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gesture_single_tap_state\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_gesture_single_tap_state);
__init.store = Some(store_gesture_single_tap_state);
__init } };
    pub static mut dev_attr_single_tap_to_wake: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"single_tap_to_wake\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_single_tap_to_wake);
__init.store = Some(store_single_tap_to_wake);
__init } };
    pub static mut dev_attr_touch_nonui_mode: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_nonui_mode\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_nonui_mode);
__init.store = Some(store_touch_nonui_mode);
__init } };
    pub static mut dev_attr_panel_vendor: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"panel_vendor\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_panel_vendor);
__init.store = Some(store_panel_vendor);
__init } };
    pub static mut dev_attr_panel_color: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"panel_color\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_panel_color);
__init.store = Some(store_panel_color);
__init } };
    pub static mut dev_attr_panel_display: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"panel_display\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_panel_display);
__init.store = Some(store_panel_display);
__init } };
    pub static mut dev_attr_touch_vendor: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_vendor\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_vendor);
__init.store = Some(store_touch_vendor);
__init } };
    pub static mut dev_attr_touch_doze_analysis: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_doze_analysis\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_doze_analysis);
__init.store = Some(store_touch_doze_analysis);
__init } };
    pub static mut dev_attr_touch_ic_buffer: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_ic_buffer\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_ic_buffer);
__init.store = Some(store_touch_ic_buffer);
__init } };
    pub static mut dev_attr_resolution_factor: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"resolution_factor\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_resolution_factor);
__init.store = Some(store_resolution_factor);
__init } };
    pub static mut dev_attr_abnormal_event: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"abnormal_event\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_abnormal_event);
__init.store = Some(store_abnormal_event);
__init } };
    pub static mut dev_attr_enable_touch_raw: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"enable_touch_raw\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_enable_touch_raw);
__init.store = Some(store_enable_touch_raw);
__init } };
    pub static mut dev_attr_palm_sensor: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"palm_sensor\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_palm_sensor);
__init.store = Some(store_palm_sensor);
__init } };
    pub static mut dev_attr_touch_thp_ic_cmd: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_thp_ic_cmd\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_thp_ic_cmd);
__init.store = Some(store_touch_thp_ic_cmd);
__init } };
    pub static mut dev_attr_touch_thp_ic_cmd_data: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_thp_ic_cmd_data\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_thp_ic_cmd_data);
__init.store = Some(store_touch_thp_ic_cmd_data);
__init } };
    pub static mut dev_attr_touch_finger_status: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_finger_status\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_finger_status);
__init.store = Some(store_touch_finger_status);
__init } };
    pub static mut dev_attr_touch_evdev_bypass: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_evdev_bypass\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_evdev_bypass);
__init.store = Some(store_touch_evdev_bypass);
__init } };
    pub static mut dev_attr_gamespace_touch_profile: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gamespace_touch_profile\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_gamespace_touch_profile);
__init.store = Some(store_gamespace_touch_profile);
__init } };
    pub static mut dev_attr_gamespace_touch_capabilities: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gamespace_touch_capabilities\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_gamespace_touch_capabilities);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_gamespace_touch_stats: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gamespace_touch_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_gamespace_touch_stats);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_fod_test: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fod_test\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_fod_test);
__init.store = Some(store_fod_test);
__init } };
    pub static mut dev_attr_touch_log_level: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"touch_log_level\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(show_touch_log_level);
__init.store = Some(store_touch_log_level);
__init } };
    pub static mut touch_attr_group: [*mut attribute; 28] = unsafe { { let mut __init: [*mut attribute; 28] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_fod_press_status).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_fod_longpress_gesture_enabled).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_fod_test).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_gesture_double_tap_enabled).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_gesture_double_tap_state).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_gesture_single_tap_enabled).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_gesture_single_tap_state).attr)) as *mut attribute);
__init[7] = (((&raw mut (dev_attr_single_tap_to_wake).attr)) as *mut attribute);
__init[8] = (((&raw mut (dev_attr_touch_nonui_mode).attr)) as *mut attribute);
__init[9] = (((&raw mut (dev_attr_panel_vendor).attr)) as *mut attribute);
__init[10] = (((&raw mut (dev_attr_panel_color).attr)) as *mut attribute);
__init[11] = (((&raw mut (dev_attr_panel_display).attr)) as *mut attribute);
__init[12] = (((&raw mut (dev_attr_touch_vendor).attr)) as *mut attribute);
__init[13] = (((&raw mut (dev_attr_touch_doze_analysis).attr)) as *mut attribute);
__init[14] = (((&raw mut (dev_attr_touch_ic_buffer).attr)) as *mut attribute);
__init[15] = (((&raw mut (dev_attr_resolution_factor).attr)) as *mut attribute);
__init[16] = (((&raw mut (dev_attr_abnormal_event).attr)) as *mut attribute);
__init[17] = (((&raw mut (dev_attr_enable_touch_raw).attr)) as *mut attribute);
__init[18] = (((&raw mut (dev_attr_palm_sensor).attr)) as *mut attribute);
__init[19] = (((&raw mut (dev_attr_touch_thp_ic_cmd_data).attr)) as *mut attribute);
__init[20] = (((&raw mut (dev_attr_touch_thp_ic_cmd).attr)) as *mut attribute);
__init[21] = (((&raw mut (dev_attr_touch_finger_status).attr)) as *mut attribute);
__init[22] = (((&raw mut (dev_attr_touch_evdev_bypass).attr)) as *mut attribute);
__init[23] = (((&raw mut (dev_attr_gamespace_touch_profile).attr)) as *mut attribute);
__init[24] = (((&raw mut (dev_attr_gamespace_touch_capabilities).attr)) as *mut attribute);
__init[25] = (((&raw mut (dev_attr_gamespace_touch_stats).attr)) as *mut attribute);
__init[26] = (((&raw mut (dev_attr_touch_log_level).attr)) as *mut attribute);
__init[27] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
}
pub use __globals::current_log_level;
pub use __globals::abnormal_event_buf;
use __globals::fod_press_status_mutex;
use __globals::abnormal_event_mutex;
use __globals::palm_mutex;
use __globals::gesture_state_notify_mutex;
use __globals::double_tap_sensor_armed;
use __globals::single_tap_sensor_armed;
use __globals::single_tap_wake_armed;
use __globals::thp_ic_mutex;
use __globals::thp_ic_read_data_mutex;
use __globals::thp_ic_write_data_mutex;
use __globals::xiaomi_touch_dev;
use __globals::xiaomi_touch_class;
use __globals::xiaomi_touch_attrs;
use __globals::fod_press_status_value;
use __globals::doze_analysis_result;
use __globals::is_enable_touchraw;
use __globals::palm_value;
use __globals::ic_buffer_addr;
use __globals::touch_finger_status;
use __globals::thp_ic_cmd_data_common_data;
use __globals::vendor_input;
use __globals::dev_attr_fod_press_status;
use __globals::dev_attr_fod_longpress_gesture_enabled;
use __globals::dev_attr_gesture_double_tap_enabled;
use __globals::dev_attr_gesture_double_tap_state;
use __globals::dev_attr_gesture_single_tap_enabled;
use __globals::dev_attr_gesture_single_tap_state;
use __globals::dev_attr_single_tap_to_wake;
use __globals::dev_attr_touch_nonui_mode;
use __globals::dev_attr_panel_vendor;
use __globals::dev_attr_panel_color;
use __globals::dev_attr_panel_display;
use __globals::dev_attr_touch_vendor;
use __globals::dev_attr_touch_doze_analysis;
use __globals::dev_attr_touch_ic_buffer;
use __globals::dev_attr_resolution_factor;
use __globals::dev_attr_abnormal_event;
use __globals::dev_attr_enable_touch_raw;
use __globals::dev_attr_palm_sensor;
use __globals::dev_attr_touch_thp_ic_cmd;
use __globals::dev_attr_touch_thp_ic_cmd_data;
use __globals::dev_attr_touch_finger_status;
use __globals::dev_attr_touch_evdev_bypass;
use __globals::dev_attr_gamespace_touch_profile;
use __globals::dev_attr_gamespace_touch_capabilities;
use __globals::dev_attr_gamespace_touch_stats;
use __globals::dev_attr_fod_test;
use __globals::dev_attr_touch_log_level;
use __globals::touch_attr_group;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_current_log_level: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad current_log_level ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_update_fod_press_status: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad update_fod_press_status ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_notify_gesture_double_tap: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad notify_gesture_double_tap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_notify_gesture_single_tap: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad notify_gesture_single_tap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_xiaomi_double_tap_wants_sensor: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad xiaomi_double_tap_wants_sensor ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_xiaomi_single_tap_wants_sensor: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad xiaomi_single_tap_wants_sensor ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_update_palm_sensor_value: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad update_palm_sensor_value ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_xiaomi_touch_class: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_xiaomi_touch_class ; .previous");

// source line 96
unsafe extern "C" fn analy_poll_data(mut poll_data_buf: *mut u8, mut buf: *mut u8) -> i32 {
    let mut count: i32 = (0 as i32);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data((0 as i8));
    if (((!(!(poll_data_buf).is_null()))) || ((!(!(buf).is_null())))) {
        return ((1 as i32)).wrapping_neg();
    }
    memset(((buf) as *mut core::ffi::c_void), (0 as i32), (4096 as u64));
    memcpy((((((*(xiaomi_touch_data)).poll_data) as *mut u8)) as *mut core::ffi::c_void), ((poll_data_buf) as *const core::ffi::c_void), (39u64));
    { let __old = count; let __nv = __old.wrapping_add(snprintf(buf, (4096 as u64), ((b"protocol_version:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_protocol_version((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"frame_len:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_frame_len((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"ic_fw_v:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_ic_fw_v((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"ic_name:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_ic_name((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"ic_project_name:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_ic_project_name((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"ic_supplier_name:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_ic_supplier_name((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"pitch_size_y:    %d\n\0".as_ptr()) as *const u8), (((*((*(xiaomi_touch_data)).poll_data)).pitch_size_y) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"pitch_size_x:    %d\n\0".as_ptr()) as *const u8), (((*((*(xiaomi_touch_data)).poll_data)).pitch_size_x) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"numCol:    %d\n\0".as_ptr()) as *const u8), (((*((*(xiaomi_touch_data)).poll_data)).numCol) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"numRow:    %d\n\0".as_ptr()) as *const u8), (((*((*(xiaomi_touch_data)).poll_data)).numRow) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"packaging_factory:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_packaging_factory((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"wafe_factory:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_wafe_factory((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"x_resolution:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_x_resolution((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"y_resolution:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_y_resolution((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"lockdown_info:    %llu\n\0".as_ptr()) as *const u8), htc_ic_polldata::__fld_get_lockdown_info((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata)))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"frame_data_type:    %d\n\0".as_ptr()) as *const u8), (((*((*(xiaomi_touch_data)).poll_data)).frame_data_type) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"mutual_len:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_mutual_len((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"slef1_len:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_slef1_len((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"slef2_len:    %hu\n\0".as_ptr()) as *const u8), ((htc_ic_polldata::__fld_get_slef2_len((((*(xiaomi_touch_data)).poll_data) as *const htc_ic_polldata))) as i32))); count = __nv; __nv };
    return count;
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_fod_press_status(mut value: i32) -> i32 {
    mutex_lock((((&raw mut (fod_press_status_mutex))) as *mut mutex));
    if ((value) != (fod_press_status_value)) {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: value:%d\0".as_ptr()) as *const u8), ((b"update_fod_press_status\0".as_ptr()) as *const u8), (173 as i32), value) };
            }
        }
        fod_press_status_value = value;
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"fod_press_status\0".as_ptr()) as *const u8));
    }
    mutex_unlock((((&raw mut (fod_press_status_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn notify_gesture_double_tap() -> i32 {
    mutex_lock((((&raw mut (gesture_state_notify_mutex))) as *mut mutex));
    if !(xiaomi_touch_dev).is_null() {
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"gesture_double_tap_state\0".as_ptr()) as *const u8));
    }
    mutex_unlock((((&raw mut (gesture_state_notify_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn notify_gesture_single_tap() -> i32 {
    mutex_lock((((&raw mut (gesture_state_notify_mutex))) as *mut mutex));
    if !(xiaomi_touch_dev).is_null() {
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"gesture_single_tap_state\0".as_ptr()) as *const u8));
    }
    mutex_unlock((((&raw mut (gesture_state_notify_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_double_tap_wants_sensor() -> bool {
    return double_tap_sensor_armed;
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_single_tap_wants_sensor() -> bool {
    return (((((single_tap_sensor_armed) as i32)) != 0) && ((!(single_tap_wake_armed))));
}

// source line 232
unsafe extern "C" fn apply_single_tap_arming() {
    let mut mode_arr: [i32; 38] = { let mut __init: [i32; 38] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut want: i32 = (((((((single_tap_sensor_armed) as i32)) != 0) || ((((single_tap_wake_armed) as i32)) != 0))) as i32);
    if ((driver_get_touch_mode((0 as i8), (11 as i32))) == (want)) {
        return;
    }
    (*((((&raw mut (mode_arr))) as *mut i32)).wrapping_offset(((11 as i32)) as isize)) = want;
    driver_update_touch_mode((0 as i8), (((&raw mut (mode_arr))) as *mut i32), (2048 as i64));
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_palm_sensor_value(mut value: i32) -> i32 {
    mutex_lock((((&raw mut (palm_mutex))) as *mut mutex));
    if ((value) != (palm_value)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: value:%d\0".as_ptr()) as *const u8), ((b"update_palm_sensor_value\0".as_ptr()) as *const u8), (248 as i32), value) };
            }
        }
        palm_value = value;
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"palm_sensor\0".as_ptr()) as *const u8));
    }
    mutex_unlock((((&raw mut (palm_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_xiaomi_touch_class() -> *mut class {
    return xiaomi_touch_class;
}

// source line 117
unsafe extern "C" fn show_fod_press_status(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), fod_press_status_value)) as i64);
}

// source line 118
unsafe extern "C" fn store_fod_press_status(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 11
unsafe extern "C" fn show_fod_longpress_gesture_enabled(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), driver_get_touch_mode((0 as i8), (37 as i32)))) as i64);
}

// source line 12
unsafe extern "C" fn store_fod_longpress_gesture_enabled(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: u32 = 0 as u32;
    let mut mode_arr: [i32; 38] = { let mut __init: [i32; 38] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if ((((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut u32))) < ((0 as i32)))) || (((input) > ((((1 as i32)) as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((driver_get_touch_mode((0 as i8), (37 as i32))) as u32)) != (input)) {
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"fod_longpress_gesture_enabled\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (mode_arr))) as *mut i32)).wrapping_offset(((37 as i32)) as isize)) = ((input) as i32);
    driver_update_touch_mode((0 as i8), (((&raw mut (mode_arr))) as *mut i32), (137438953472 as i64));
    return ((count) as i64);
}

// source line 24
unsafe extern "C" fn show_gesture_double_tap_enabled(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), driver_get_touch_mode((0 as i8), (14 as i32)))) as i64);
}

// source line 25
unsafe extern "C" fn store_gesture_double_tap_enabled(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: u32 = 0 as u32;
    let mut mode_arr: [i32; 38] = { let mut __init: [i32; 38] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if ((((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut u32))) < ((0 as i32)))) || (((input) > ((((1 as i32)) as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    double_tap_sensor_armed = (!((!((input) != 0))));
    if ((((driver_get_touch_mode((0 as i8), (14 as i32))) as u32)) != (input)) {
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"gesture_double_tap_enabled\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (mode_arr))) as *mut i32)).wrapping_offset(((14 as i32)) as isize)) = ((input) as i32);
    driver_update_touch_mode((0 as i8), (((&raw mut (mode_arr))) as *mut i32), (16384 as i64));
    return ((count) as i64);
}

// source line 37
unsafe extern "C" fn show_gesture_double_tap_state(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (1 as i32))) as i64);
}

// source line 38
unsafe extern "C" fn store_gesture_double_tap_state(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 50
unsafe extern "C" fn show_gesture_single_tap_enabled(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((single_tap_sensor_armed) as i32))) as i64);
}

// source line 51
unsafe extern "C" fn store_gesture_single_tap_enabled(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: u32 = 0 as u32;
    if ((((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut u32))) < ((0 as i32)))) || (((input) > ((((1 as i32)) as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((single_tap_sensor_armed) as i32)) != ((((!((!((input) != 0))))) as i32))) {
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"gesture_single_tap_enabled\0".as_ptr()) as *const u8));
    }
    single_tap_sensor_armed = (!((!((input) != 0))));
    apply_single_tap_arming();
    return ((count) as i64);
}

// source line 63
unsafe extern "C" fn show_gesture_single_tap_state(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (1 as i32))) as i64);
}

// source line 64
unsafe extern "C" fn store_gesture_single_tap_state(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 76
unsafe extern "C" fn show_single_tap_to_wake(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((single_tap_wake_armed) as i32))) as i64);
}

// source line 77
unsafe extern "C" fn store_single_tap_to_wake(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: u32 = 0 as u32;
    if ((((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut u32))) < ((0 as i32)))) || (((input) > ((((1 as i32)) as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    single_tap_wake_armed = (!((!((input) != 0))));
    apply_single_tap_arming();
    return ((count) as i64);
}

// source line 9
unsafe extern "C" fn show_touch_nonui_mode(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), driver_get_touch_mode((0 as i8), (17 as i32)))) as i64);
}

// source line 10
unsafe extern "C" fn store_touch_nonui_mode(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: u32 = 0 as u32;
    let mut mode_arr: [i32; 38] = { let mut __init: [i32; 38] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if ((((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut u32))) < ((0 as i32)))) || (((input) > ((((2 as i32)) as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((driver_get_touch_mode((0 as i8), (17 as i32))) as u32)) == (input)) {
        return ((count) as i64);
    }
    (*((((&raw mut (mode_arr))) as *mut i32)).wrapping_offset(((17 as i32)) as isize)) = ((input) as i32);
    driver_update_touch_mode((0 as i8), (((&raw mut (mode_arr))) as *mut i32), (131072 as i64));
    return ((count) as i64);
}

// source line 22
unsafe extern "C" fn show_panel_vendor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    return (((if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).panel_vendor_read).is_some())) { snprintf(buf, (4096 as u64), ((b"%c\0".as_ptr()) as *const u8), ((((((*(xiaomi_touch_driver_param)).hardware_operation).panel_vendor_read).unwrap_unchecked())()) as i32)) } else { (0 as i32) })) as i64);
}

// source line 23
unsafe extern "C" fn store_panel_vendor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 35
unsafe extern "C" fn show_panel_color(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    return (((if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).panel_color_read).is_some())) { snprintf(buf, (4096 as u64), ((b"%c\0".as_ptr()) as *const u8), ((((((*(xiaomi_touch_driver_param)).hardware_operation).panel_color_read).unwrap_unchecked())()) as i32)) } else { (0 as i32) })) as i64);
}

// source line 36
unsafe extern "C" fn store_panel_color(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 48
unsafe extern "C" fn show_panel_display(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    return (((if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).panel_display_read).is_some())) { snprintf(buf, (4096 as u64), ((b"%c\0".as_ptr()) as *const u8), ((((((*(xiaomi_touch_driver_param)).hardware_operation).panel_display_read).unwrap_unchecked())()) as i32)) } else { (0 as i32) })) as i64);
}

// source line 49
unsafe extern "C" fn store_panel_display(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 61
unsafe extern "C" fn show_touch_vendor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    return (((if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).touch_vendor_read).is_some())) { snprintf(buf, (4096 as u64), ((b"%c\0".as_ptr()) as *const u8), ((((((*(xiaomi_touch_driver_param)).hardware_operation).touch_vendor_read).unwrap_unchecked())()) as i32)) } else { (0 as i32) })) as i64);
}

// source line 62
unsafe extern "C" fn store_touch_vendor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 75
unsafe extern "C" fn show_touch_doze_analysis(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), doze_analysis_result)) as i64);
}

// source line 76
unsafe extern "C" fn store_touch_doze_analysis(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    let mut input: i32 = 0 as i32;
    let mut touch_id: i8 = (0 as i8);
    if ((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut i32))) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        touch_id = (0 as i8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = touch_id; let __nv = (__old).wrapping_add(1); touch_id = __nv; __old }; }
            if !(((((touch_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
            if ((xiaomi_touch_driver_param) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param))) {
                continue '__kf_loop_1;
            }
            if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).touch_doze_analysis).is_some())) {
                doze_analysis_result = ((((*(xiaomi_touch_driver_param)).hardware_operation).touch_doze_analysis).unwrap_unchecked())(input);
            }
        }
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: value:%d\0".as_ptr()) as *const u8), ((b"store_touch_doze_analysis\0".as_ptr()) as *const u8), (505 as i32), input) };
        }
    }
    return ((count) as i64);
}

// source line 8
unsafe extern "C" fn show_touch_ic_buffer(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut n: i32 = (0 as i32);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: get ic buffer from addr: 0x%08llX\0".as_ptr()) as *const u8), ((b"show_touch_ic_buffer\0".as_ptr()) as *const u8), (516 as i32), ic_buffer_addr) };
        }
    }
    if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).get_touch_ic_buffer).is_some())) {
        tmp_buf = ((kzalloc_retry((4096 as u64), (3 as i32))) as *mut u8);
        ((((*(xiaomi_touch_driver_param)).hardware_operation).get_touch_ic_buffer).unwrap_unchecked())(ic_buffer_addr, tmp_buf);
        n = snprintf(buf, (4096 as u64), ((b"%s\0".as_ptr()) as *const u8), tmp_buf);
        kzalloc_free(((tmp_buf) as *mut core::ffi::c_void));
    }
    return ((n) as i64);
}

// source line 9
unsafe extern "C" fn store_touch_ic_buffer(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    if ((sscanf(buf, ((b"0x%llX\0".as_ptr()) as *const u8), (((&raw mut (ic_buffer_addr))) as *mut u64))) < ((0 as i32))) {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: write addr error format. current addr is 0x%08llX\0".as_ptr()) as *const u8), ((b"store_touch_ic_buffer\0".as_ptr()) as *const u8), (532 as i32), ic_buffer_addr) };
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: write addr: 0x%08llX\0".as_ptr()) as *const u8), ((b"store_touch_ic_buffer\0".as_ptr()) as *const u8), (535 as i32), ic_buffer_addr) };
        }
    }
    return ((count) as i64);
}

// source line 21
unsafe extern "C" fn show_resolution_factor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    let mut factor: i32 = (1 as i32);
    if !(xiaomi_touch_driver_param).is_null() {
        factor = ((((*(xiaomi_touch_driver_param)).hardware_param).super_resolution_factor) as i32);
    }
    return ((snprintf(buf, (4096 as u64), ((b"%d\0".as_ptr()) as *const u8), factor)) as i64);
}

// source line 22
unsafe extern "C" fn store_resolution_factor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((count) as i64);
}

// source line 35
unsafe extern "C" fn show_abnormal_event(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut struct_abnormal_event_size: i32 = (((6u64)) as i32);
    mutex_lock((((&raw mut (abnormal_event_mutex))) as *mut mutex));
    if (((((abnormal_event_buf).bottom) == ((abnormal_event_buf).top))) && ((!((abnormal_event_buf).full_flag)))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: buf is empty\0".as_ptr()) as *const u8), ((b"show_abnormal_event\0".as_ptr()) as *const u8), (560 as i32)) };
            }
        }
        mutex_unlock((((&raw mut (abnormal_event_mutex))) as *mut mutex));
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    memcpy(((buf) as *mut core::ffi::c_void), (((((((((&raw mut (abnormal_event_buf).abnormal_event)) as *mut abnormal_event)).wrapping_offset(((abnormal_event_buf).bottom) as isize))) as *mut abnormal_event)) as *const core::ffi::c_void), ((struct_abnormal_event_size) as u64));
    { let __lp = ((&raw mut (abnormal_event_buf).bottom)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((abnormal_event_buf).bottom) >= ((10 as i32))) {
        (abnormal_event_buf).full_flag = ((0 as i32)) != 0;
        (abnormal_event_buf).bottom = (0 as i32);
    }
    if (((((abnormal_event_buf).top) > ((abnormal_event_buf).bottom))) || (((((abnormal_event_buf).full_flag) as i32)) != 0)) {
        sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"abnormal_event\0".as_ptr()) as *const u8));
    }
    mutex_unlock((((&raw mut (abnormal_event_mutex))) as *mut mutex));
    return ((struct_abnormal_event_size) as i64);
}

// source line 36
unsafe extern "C" fn store_abnormal_event(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut temp_event: *mut abnormal_event = ((buf) as *mut abnormal_event);
    let mut struct_abnormal_event_size: i32 = (((6u64)) as i32);
    if ((count) != (((struct_abnormal_event_size) as u64))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: fail! size = %zu, %d\0".as_ptr()) as *const u8), ((b"store_abnormal_event\0".as_ptr()) as *const u8), (586 as i32), count, struct_abnormal_event_size) };
            }
        }
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (abnormal_event_mutex))) as *mut mutex));
    memcpy((((((((((&raw mut (abnormal_event_buf).abnormal_event)) as *mut abnormal_event)).wrapping_offset(((abnormal_event_buf).top) as isize))) as *mut abnormal_event)) as *mut core::ffi::c_void), ((temp_event) as *const core::ffi::c_void), ((struct_abnormal_event_size) as u64));
    { let __lp = ((&raw mut (abnormal_event_buf).top)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((abnormal_event_buf).top) >= ((10 as i32))) {
        (abnormal_event_buf).full_flag = ((1 as i32)) != 0;
        (abnormal_event_buf).top = (0 as i32);
    }
    mutex_unlock((((&raw mut (abnormal_event_mutex))) as *mut mutex));
    sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"abnormal_event\0".as_ptr()) as *const u8));
    return ((count) as i64);
}

// source line 49
unsafe extern "C" fn show_enable_touch_raw(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), is_enable_touchraw)) as i64);
}

// source line 50
unsafe extern "C" fn store_enable_touch_raw(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    let mut input: i32 = 0 as i32;
    if ((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut i32))) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        if ((current_log_level) >= ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: enable touch raw %d\0".as_ptr()) as *const u8), ((b"store_enable_touch_raw\0".as_ptr()) as *const u8), (614 as i32), input) };
        }
    }
    if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).enable_touch_raw).is_some())) {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).enable_touch_raw).unwrap_unchecked())(input);
    }
    is_enable_touchraw = input;
    return ((count) as i64);
}

// source line 63
unsafe extern "C" fn show_palm_sensor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), palm_value)) as i64);
}

// source line 64
unsafe extern "C" fn store_palm_sensor(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut input: i32 = 0 as i32;
    if ((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut i32))) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(((i) as i8));
            if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).palm_sensor_write).is_some())) {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).palm_sensor_write).unwrap_unchecked())((((!((!((input) != 0))))) as i32));
            }
        }
    }
    add_common_data_to_buf((0 as i8), (0 as u32), (((26 as i32)) as u32), (1 as i32), (((&raw mut (input))) as *mut i32));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: value:%d\0".as_ptr()) as *const u8), ((b"store_palm_sensor\0".as_ptr()) as *const u8), (645 as i32), input) };
        }
    }
    return ((count) as i64);
}

// source line 85
unsafe extern "C" fn show_touch_thp_ic_cmd(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return (0 as i64);
}

// source line 86
unsafe extern "C" fn store_touch_thp_ic_cmd(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: [i32; 256] = core::mem::zeroed::<[i32; 256]>();
    let mut i: i32 = (0 as i32);
    let mut para_cnt: i32 = (0 as i32);
    let mut retval: i32 = 0 as i32;
    let mut databuf: *mut u8 = (((((((((&raw mut (thp_ic_cmd_data_common_data).data_buf)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32)) as *mut u8);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut strbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    mutex_lock((((&raw mut (thp_ic_mutex))) as *mut mutex));
    memset((((((&raw mut (input))) as *mut i32)) as *mut core::ffi::c_void), (0 as i32), (1024 as u64));
    strbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    memcpy(((strbuf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    (*(strbuf).wrapping_offset((count) as isize)) = (0 as u8);
    p = strbuf;
    token = strbuf;
    '__kf_loop_1: while ((token) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        token = strsep((((&raw mut (p))) as *mut *mut u8), ((b", \0".as_ptr()) as *const u8));
        if ((token) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            retval = kstrtoint(((token) as *const u8), (0 as u32), (((((((&raw mut (input))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32));
            if (((retval) != 0) || (((i) == ((255 as i32))))) {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: input[%d] value format error, retval = %d; or value count %d overflow, please check\0".as_ptr()) as *const u8), ((b"store_touch_thp_ic_cmd\0".as_ptr()) as *const u8), (679 as i32), i, retval, i) };
                    }
                }
                break '__kf_loop_1;
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
        }
    }
    para_cnt = i;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (para_cnt))) { break '__kf_loop_2; }
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: input[%d] = 0x%x\0".as_ptr()) as *const u8), ((b"store_touch_thp_ic_cmd\0".as_ptr()) as *const u8), (687 as i32), i, (*((((&raw mut (input))) as *mut i32)).wrapping_offset((i) as isize))) };
                }
            }
        }
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: user_cmd:%d, mode:%d, addr:%d, data_len:%d\0".as_ptr()) as *const u8), ((b"store_touch_thp_ic_cmd\0".as_ptr()) as *const u8), (691 as i32), (*((((&raw mut (input))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (input))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (input))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (input))) as *mut i32)).wrapping_offset((((para_cnt).wrapping_sub((1 as i32)))) as isize))) };
        }
    }
    if (((((*((((&raw mut (input))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) != ((8 as i32)))) && ((((*((((&raw mut (input))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) != ((9 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: unsupport cmd!!\0".as_ptr()) as *const u8), ((b"store_touch_thp_ic_cmd\0".as_ptr()) as *const u8), (695 as i32)) };
            }
        }
        mutex_unlock((((&raw mut (thp_ic_mutex))) as *mut mutex));
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    if ((((para_cnt) < ((4 as i32)))) || (((para_cnt) > ((256 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: input format is error!!\0".as_ptr()) as *const u8), ((b"store_touch_thp_ic_cmd\0".as_ptr()) as *const u8), (701 as i32)) };
            }
        }
        mutex_unlock((((&raw mut (thp_ic_mutex))) as *mut mutex));
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    memset((((((&raw mut (thp_ic_cmd_data_common_data))) as *mut common_data)) as *mut core::ffi::c_void), (0 as i32), (1032u64));
    (thp_ic_cmd_data_common_data).cmd = (((*((((&raw mut (input))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u8);
    (thp_ic_cmd_data_common_data).mode = (((*((((&raw mut (input))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u16);
    (*((((&raw mut (thp_ic_cmd_data_common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (input))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    if (((((thp_ic_cmd_data_common_data).mode) as i32)) == ((3045 as i32))) {
        {
            i = (3 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (((para_cnt).wrapping_sub((1 as i32)))))) { break '__kf_loop_3; }
                (*(databuf)) = (((*((((&raw mut (input))) as *mut i32)).wrapping_offset((i) as isize))) as u8);
                { let __old = databuf; let __nv = (__old).wrapping_offset(1); databuf = __nv; __old };
            }
        }
        if (((((thp_ic_cmd_data_common_data).cmd) as i32)) == ((8 as i32))) {
            (thp_ic_cmd_data_common_data).data_len = (((if ((((para_cnt).wrapping_sub((3 as i32)))) <= ((*((((&raw mut (input))) as *mut i32)).wrapping_offset((((para_cnt).wrapping_sub((1 as i32)))) as isize)))) { ((para_cnt).wrapping_sub((3 as i32))) } else { (*((((&raw mut (input))) as *mut i32)).wrapping_offset((((para_cnt).wrapping_sub((1 as i32)))) as isize)) })) as u16);
        } else {
            if (((((thp_ic_cmd_data_common_data).cmd) as i32)) == ((9 as i32))) {
                (thp_ic_cmd_data_common_data).data_len = (((*((((&raw mut (input))) as *mut i32)).wrapping_offset((((para_cnt).wrapping_sub((1 as i32)))) as isize))) as u16);
            }
        }
    } else {
        {
            i = (2 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (((para_cnt).wrapping_sub((1 as i32)))))) { break '__kf_loop_4; }
                (*((((&raw mut (thp_ic_cmd_data_common_data).data_buf)) as *mut i32)).wrapping_offset((((i).wrapping_sub((2 as i32)))) as isize)) = (*((((&raw mut (input))) as *mut i32)).wrapping_offset((i) as isize));
            }
        }
        (thp_ic_cmd_data_common_data).data_len = (((*((((&raw mut (input))) as *mut i32)).wrapping_offset((((para_cnt).wrapping_sub((1 as i32)))) as isize))) as u16);
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: user_cmd:%d, mode:%d, addr:%d, data_len:%d\0".as_ptr()) as *const u8), ((b"store_touch_thp_ic_cmd\0".as_ptr()) as *const u8), (744 as i32), (((thp_ic_cmd_data_common_data).cmd) as i32), (((thp_ic_cmd_data_common_data).mode) as i32), (*((((&raw mut (thp_ic_cmd_data_common_data).data_buf)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (((thp_ic_cmd_data_common_data).data_len) as i32)) };
        }
    }
    if (((((thp_ic_cmd_data_common_data).cmd) as i32)) == ((8 as i32))) {
        if (((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_setModeValue).is_some() {
            ((((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_setModeValue).unwrap_unchecked())((((&raw mut (thp_ic_cmd_data_common_data))) as *mut common_data));
        }
    } else {
        if (((((thp_ic_cmd_data_common_data).cmd) as i32)) == ((9 as i32))) {
            if (((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_setModeValue).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).htc_ic_getModeValue).unwrap_unchecked())((((&raw mut (thp_ic_cmd_data_common_data))) as *mut common_data));
            }
        }
    }
    kfree(((strbuf) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (thp_ic_mutex))) as *mut mutex));
    return ((count) as i64);
}

// source line 768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_get_ic_current_value(mut common_data: *mut common_data) {
    memcpy((((((&raw mut (thp_ic_cmd_data_common_data))) as *mut common_data)) as *mut core::ffi::c_void), ((common_data) as *const core::ffi::c_void), (1032u64));
}

// source line 103
unsafe extern "C" fn show_touch_thp_ic_cmd_data(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut i: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut mode: i32 = (((thp_ic_cmd_data_common_data).mode) as i32);
    let mut data_buf: *mut u8 = (((((((((&raw mut (thp_ic_cmd_data_common_data).data_buf)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32)) as *mut u8);
    let mut data_len: u16 = (thp_ic_cmd_data_common_data).data_len;
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mode:%d, cmd:%d\n\0".as_ptr()) as *const u8), ((b"show_touch_thp_ic_cmd_data\0".as_ptr()) as *const u8), (785 as i32), mode, (((thp_ic_cmd_data_common_data).cmd) as i32)) };
        }
    }
    mutex_lock((((&raw mut (thp_ic_read_data_mutex))) as *mut mutex));
    if (((((thp_ic_cmd_data_common_data).cmd) as i32)) != ((9 as i32))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error, need to read data for ic!\0".as_ptr()) as *const u8), ((b"show_touch_thp_ic_cmd_data\0".as_ptr()) as *const u8), (789 as i32)) };
            }
        }
        mutex_unlock((((&raw mut (thp_ic_read_data_mutex))) as *mut mutex));
        return ((count) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((data_len) as i32)))) { break '__kf_loop_1; }
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: buf[%d]:%x\0".as_ptr()) as *const u8), ((b"show_touch_thp_ic_cmd_data\0".as_ptr()) as *const u8), (795 as i32), i, (((*(data_buf).wrapping_offset((i) as isize))) as i32)) };
                }
            }
        }
    }
    if ((mode) > ((3000 as i32))) {
        if ((mode) != ((3050 as i32))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((i) < (((data_len) as i32)))) { break '__kf_loop_2; }
                    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"%x\0".as_ptr()) as *const u8), (((*(data_buf).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
                }
            }
            { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
        } else {
            count = analy_poll_data(data_buf, buf);
        }
    } else {
        memcpy(((buf) as *mut core::ffi::c_void), ((data_buf) as *const core::ffi::c_void), ((data_len) as u64));
        count = ((data_len) as i32);
    }
    mutex_unlock((((&raw mut (thp_ic_read_data_mutex))) as *mut mutex));
    return ((count) as i64);
}

// source line 104
unsafe extern "C" fn store_touch_thp_ic_cmd_data(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    if ((count) > ((1032u64))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: %s memory out of range:%d\n\0".as_ptr()) as *const u8), ((b"store_touch_thp_ic_cmd_data\0".as_ptr()) as *const u8), (820 as i32), ((b"store_touch_thp_ic_cmd_data\0".as_ptr()) as *const u8), ((count) as i32)) };
            }
        }
        return ((count) as i64);
    }
    mutex_lock((((&raw mut (thp_ic_write_data_mutex))) as *mut mutex));
    memcpy((((((((&raw mut (thp_ic_cmd_data_common_data))) as *mut common_data)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    mutex_unlock((((&raw mut (thp_ic_write_data_mutex))) as *mut mutex));
    return ((count) as i64);
}

// source line 8
unsafe extern "C" fn show_touch_finger_status(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), touch_finger_status)) as i64);
}

// source line 9
unsafe extern "C" fn store_touch_finger_status(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: i32 = 0 as i32;
    if ((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut i32))) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((touch_finger_status) == (input)) {
        return ((count) as i64);
    }
    touch_finger_status = input;
    xiaomi_touch_set_finger_qos((0 as i8), (!((!((input) != 0)))));
    sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"touch_finger_status\0".as_ptr()) as *const u8));
    return ((count) as i64);
}

// source line 21
unsafe extern "C" fn show_touch_evdev_bypass(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (if (((xiaomi_touch_get_evdev_bypass((0 as i8))) as i32)) != 0 { (1 as i32) } else { (0 as i32) }))) as i64);
}

// source line 22
unsafe extern "C" fn store_touch_evdev_bypass(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: i32 = 0 as i32;
    if (kstrtoint(buf, (0 as u32), (((&raw mut (input))) as *mut i32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((input) != ((0 as i32)))) && (((input) != ((1 as i32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    xiaomi_touch_set_evdev_bypass((0 as i8), (!((!((input) != 0)))));
    return ((count) as i64);
}

// source line 34
unsafe extern "C" fn show_gamespace_touch_profile(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut edge_filter: i32 = 0 as i32;
    let mut grip_suppression: i32 = 0 as i32;
    let mut orientation: i32 = 0 as i32;
    xiaomi_touch_filter_get_profile((((&raw mut (edge_filter))) as *mut i32), (((&raw mut (grip_suppression))) as *mut i32), (((&raw mut (orientation))) as *mut i32));
    return ((scnprintf(buf, (4096 as u64), ((b"edge_filter=%d grip_suppression=%d orientation=%d\n\0".as_ptr()) as *const u8), edge_filter, grip_suppression, orientation)) as i64);
}

// source line 35
unsafe extern "C" fn store_gamespace_touch_profile(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut edge_filter: i32 = 0 as i32;
    let mut grip_suppression: i32 = 0 as i32;
    let mut orientation: i32 = 0 as i32;
    if ((sscanf(buf, ((b"%d %d %d\0".as_ptr()) as *const u8), (((&raw mut (edge_filter))) as *mut i32), (((&raw mut (grip_suppression))) as *mut i32), (((&raw mut (orientation))) as *mut i32))) != ((3 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (xiaomi_touch_filter_set_profile(edge_filter, grip_suppression, orientation)) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sysfs_notify((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"gamespace_touch_profile\0".as_ptr()) as *const u8));
    return ((count) as i64);
}

// source line 903
unsafe extern "C" fn show_gamespace_touch_capabilities(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"version=1 edge_filter=0-3 grip_suppression=0-3 orientation=0-3 scope=initial_contact\n\0".as_ptr()) as *const u8))) as i64);
}

// source line 913
unsafe extern "C" fn show_gamespace_touch_stats(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut edge_rejected: u64 = (0 as u64);
    let mut grip_rejected: u64 = (0 as u64);
    xiaomi_touch_filter_get_stats((0 as i8), (((&raw mut (edge_rejected))) as *mut u64), (((&raw mut (grip_rejected))) as *mut u64));
    return ((scnprintf(buf, (4096 as u64), ((b"edge_rejected=%llu grip_rejected=%llu\n\0".as_ptr()) as *const u8), edge_rejected, grip_rejected)) as i64);
}

// source line 64
unsafe extern "C" fn show_fod_test(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return (0 as i64);
}

// source line 65
unsafe extern "C" fn store_fod_test(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut value: i32 = 0 as i32;
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    if ((sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut i32))) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((!(xiaomi_touch_driver_param).is_null()) && ((((*(xiaomi_touch_driver_param)).hardware_operation).xiaomi_touch_fod_test).is_some())) {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).xiaomi_touch_fod_test).unwrap_unchecked())(value);
    }
    return ((count) as i64);
}

// source line 77
unsafe extern "C" fn show_touch_log_level(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"echo [value0] [value1] > touch_log_level\n[value0]: control xiaomi_touch log level, 0:Always,1:Error,2:Warning,3:Info,4:Debug,5:Verbose\n[value1]: control vendor driver log level, 0:Always,1:Error,2:Warning,3:Info,4:Debug,5:Verbose\ncurrent xiaomi_touch log_level = %d, vendor log_level = %d\n\0".as_ptr()) as *const u8), current_log_level, vendor_input)) as i64);
}

// source line 78
unsafe extern "C" fn store_touch_log_level(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input: i32 = 0 as i32;
    let mut touch_id: i8 = (0 as i8);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    if ((sscanf(buf, ((b"%d %d\0".as_ptr()) as *const u8), (((&raw mut (input))) as *mut i32), (((&raw mut (vendor_input))) as *mut i32))) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    current_log_level = ((input) as u32);
    {
        touch_id = (0 as i8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = touch_id; let __nv = (__old).wrapping_add(1); touch_id = __nv; __old }; }
            if !(((((touch_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
            if ((xiaomi_touch_driver_param) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param))) {
                continue '__kf_loop_1;
            }
            if (((*(xiaomi_touch_driver_param)).hardware_operation).touch_log_level_control).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).touch_log_level_control).unwrap_unchecked())(((if ((vendor_input) >= ((4 as i32))) { (1 as i32) } else { (0 as i32) })) != 0);
            } else {
                if (((*(xiaomi_touch_driver_param)).hardware_operation).touch_log_level_control_v2).is_some() {
                    ((((*(xiaomi_touch_driver_param)).hardware_operation).touch_log_level_control_v2).unwrap_unchecked())(vendor_input);
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_sys_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    {
        if ((current_log_level) >= ((0 as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_A][%s:%d]: enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_sys_init\0".as_ptr()) as *const u8), (1056 as i32)) };
        }
    }
    xiaomi_touch_class = class_create(((b"touch\0".as_ptr()) as *const u8));
    if (!(!(xiaomi_touch_class).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: create device class err\0".as_ptr()) as *const u8), ((b"xiaomi_touch_sys_init\0".as_ptr()) as *const u8), (1060 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    xiaomi_touch_dev = device_create(((xiaomi_touch_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (((84 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"touch_dev\0".as_ptr()) as *const u8));
    if (!(!(xiaomi_touch_dev).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: create device dev err\0".as_ptr()) as *const u8), ((b"xiaomi_touch_sys_init\0".as_ptr()) as *const u8), (1067 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (xiaomi_touch_attrs).attrs = (((&raw mut (touch_attr_group))) as *mut *mut attribute);
    ret = sysfs_create_group((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (((((&raw mut (xiaomi_touch_attrs))) as *mut attribute_group)) as *const attribute_group));
    if (ret) != 0 {
        if ((current_log_level) >= ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: ERROR: Cannot create sysfs structure!:%d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_sys_init\0".as_ptr()) as *const u8), (1074 as i32), ret) };
        }
    }
    return ret;
}

// source line 1079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_sys_remove() -> i32 {
    if !(xiaomi_touch_dev).is_null() {
        sysfs_remove_group((((&raw mut (*(xiaomi_touch_dev)).kobj)) as *mut kobject), (((((&raw mut (xiaomi_touch_attrs))) as *mut attribute_group)) as *const attribute_group));
        device_destroy(((xiaomi_touch_class) as *const class), (((84 as i32)) as u32));
        xiaomi_touch_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    if !(xiaomi_touch_class).is_null() {
        class_destroy(((xiaomi_touch_class) as *const class));
        xiaomi_touch_class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    }
    return (0 as i32);
}

