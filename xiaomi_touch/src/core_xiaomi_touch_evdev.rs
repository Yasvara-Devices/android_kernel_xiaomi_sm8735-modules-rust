// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_evdev
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_evdev.c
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
    pub static mut input_event_time_line_index: i32 = (0 as i32);
    pub static mut input_event_time_line_base: *mut input_event_time_line = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_event_time_line);
    pub static mut xiaomi_touch: *mut xiaomi_touch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch);
    pub static mut last_touch_events_pde: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut last_touch_events: last_touch_event = unsafe { core::mem::zeroed() };
    pub static mut slot: i32 = 0 as i32;
    pub static mut event_state: [i32; 10] = unsafe { { let mut __init: [i32; 10] = core::mem::zeroed();
__init[0] = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static last_touch_events_seq_ops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(event_start);
__init.stop = Some(event_stop);
__init.next = Some(event_next);
__init.show = Some(event_show);
__init } };
    pub static xiaomitouch_ids: [input_device_id; 4] = unsafe { { let mut __init: [input_device_id; 4] = core::mem::zeroed();
__init[0].flags = (((144 as i32)) as u64);
__init[0].evbit[0] = (8 as u64);
__init[0].absbit[0] = (27021597764222976 as u64);
__init[1].flags = (((160 as i32)) as u64);
__init[1].keybit[5] = (1024 as u64);
__init[1].absbit[0] = (3 as u64);
__init[2].flags = (((16 as i32)) as u64);
__init[2].evbit[0] = (2 as u64);
__init } };
    pub static mut xiaomitouch_input_handler: input_handler = unsafe { { let mut __init: input_handler = core::mem::zeroed();
__init.event = Some(xiaomitouch_input_event);
__init.connect = Some(xiaomitouch_input_connect);
__init.disconnect = Some(xiaomitouch_input_disconnect);
__init.name = ((b"xiaomi-touch\0".as_ptr()) as *const u8);
__init.id_table = (((&raw const (xiaomitouch_ids))) as *const input_device_id);
__init } };
}
use __globals::input_event_time_line_index;
use __globals::input_event_time_line_base;
use __globals::xiaomi_touch;
use __globals::last_touch_events_pde;
use __globals::last_touch_events;
use __globals::slot;
use __globals::event_state;
pub use __globals::last_touch_events_seq_ops;
use __globals::xiaomitouch_ids;
use __globals::xiaomitouch_input_handler;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_add_input_event_timeline_before_event_time: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad add_input_event_timeline_before_event_time ; .previous");

// source line 71
unsafe extern "C" fn last_touch_events_collect(mut handle: *mut input_handle, mut r#type: u32, mut code: u32, mut value: i32) {
    let mut state: i32 = 0 as i32;
    if ((code) == ((((47 as i32)) as u32))) {
        slot = value;
    }
    if ((code) == ((((57 as i32)) as u32))) {
        state = (if ((value) == (((1 as i32)).wrapping_neg())) { (0 as i32) } else { (1 as i32) });
        if ((((slot) >= ((10 as i32)))) || ((((*((((&raw mut (event_state))) as *mut i32)).wrapping_offset((slot) as isize))) == (state)))) {
            return;
        }
        (*((((&raw mut (event_state))) as *mut i32)).wrapping_offset((slot) as isize)) = state;
        if (((*((*(handle)).dev)).name) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            sized_strscpy((((&raw mut ((*((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset(((last_touch_events).head) as isize))).name)) as *mut u8), (*((*(handle)).dev)).name, (((32 as i32)) as u64));
        } else {
            sized_strscpy((((&raw mut ((*((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset(((last_touch_events).head) as isize))).name)) as *mut u8), ((b"unknown input device\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
        }
        (*((((&raw mut ((*((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset(((last_touch_events).head) as isize))).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
        ((*((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset(((last_touch_events).head) as isize))).state = (((if (!((!((state) != 0)))) { (1 as i32) } else { (2 as i32) })) as u32);
        ((*((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset(((last_touch_events).head) as isize))).slot = ((slot) as u32);
        ktime_get_real_ts64((((&raw mut ((*((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset(((last_touch_events).head) as isize))).touch_time)) as *mut timespec64));
        { let __lp = ((&raw mut (last_touch_events).head)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (last_touch_events).head)) as *mut i32; let __old = *__lp; let __nv = (__old & ((511 as i32))); *__lp = __nv; __nv };
    }
}

// source line 110
unsafe extern "C" fn print_version_info_in_last_touch_events(mut m: *mut seq_file) {
    let mut touch_id: i8 = (0 as i8);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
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
            seq_printf(m, ((b"touch id %d:\n\0".as_ptr()) as *const u8), ((touch_id) as i32));
            if ((((strlen((((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).fw_version)) as *mut u8)) as *const u8))) == ((0 as u64)))) && ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_get_fw_version).is_some())) {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_get_fw_version).unwrap_unchecked())((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).fw_version)) as *mut u8));
            }
            seq_printf(m, ((b"    fw version: %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).fw_version)) as *mut u8));
            seq_printf(m, ((b"    driver version: %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).driver_version)) as *mut u8));
            seq_printf(m, ((b"    hal version: %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(xiaomi_touch_driver_param)).hal_version)) as *mut u8));
            seq_printf(m, ((b"    xiaomi-touch version: %s\n\0".as_ptr()) as *const u8), ((b"2024.08.30-01\0".as_ptr()) as *mut u8));
            seq_printf(m, ((b"    lockdown info: 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X\n\n\0".as_ptr()) as *const u8), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32), (((*((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32));
        }
    }
}

// source line 161
unsafe extern "C" fn event_start(mut m: *mut seq_file, mut p: *mut i64) -> *mut core::ffi::c_void {
    let mut pos: i32 = (0 as i32);
    if (((*(p))) >= ((((512 as i32)) as i64))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (((*(p))) == ((0 as i64))) {
        print_version_info_in_last_touch_events(m);
    }
    pos = (((((((((last_touch_events).head) as i64)).wrapping_add((*(p))))) & ((((511 as i32)) as i64)))) as i32);
    return (((((((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset((pos) as isize))) as *mut touch_event)) as *mut core::ffi::c_void);
}

// source line 176
unsafe extern "C" fn event_next(mut m: *mut seq_file, mut v: *mut core::ffi::c_void, mut p: *mut i64) -> *mut core::ffi::c_void {
    let mut pos: i32 = (0 as i32);
    if (({ let __lp = (p) as *mut i64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) >= ((((512 as i32)) as i64))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    pos = (((((((((last_touch_events).head) as i64)).wrapping_add((*(p))))) & ((((511 as i32)) as i64)))) as i32);
    return (((((((((&raw mut (last_touch_events).touch_event_buf)) as *mut touch_event)).wrapping_offset((pos) as isize))) as *mut touch_event)) as *mut core::ffi::c_void);
}

// source line 185
unsafe extern "C" fn event_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut event_info: *mut touch_event = ((v) as *mut touch_event);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    if (((*(event_info)).state) == ((0 as u32))) {
        return (0 as i32);
    }
    rtc_time64_to_tm(((*(event_info)).touch_time).tv_sec, (((&raw mut (tm))) as *mut rtc_time));
    seq_printf(m, ((b"%d-%02d-%02d %02d:%02d:%02d.%09lu UTC Finger %s (%2d) %s\n\0".as_ptr()) as *const u8), (((tm).tm_year).wrapping_add((1900 as i32))), (((tm).tm_mon).wrapping_add((1 as i32))), (tm).tm_mday, (tm).tm_hour, (tm).tm_min, (tm).tm_sec, ((*(event_info)).touch_time).tv_nsec, (((&raw mut (*(event_info)).name)) as *mut u8), (*(event_info)).slot, (if (((*(event_info)).state) == ((((1 as i32)) as u32))) { ((b"P\0".as_ptr()) as *mut u8) } else { ((b"R\0".as_ptr()) as *mut u8) }));
    return (0 as i32);
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn event_stop(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) {
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_input_event_timeline_before_event_time(mut r#type: i32, mut frame_count: u64, mut start_time: i64, mut end_time: i64) {
    static mut old_frame_count: u64 = ((((1 as i32)).wrapping_neg()) as u64);
    let mut input_event_time_line: *mut input_event_time_line = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_event_time_line);
    let mut index: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (!(!(input_event_time_line_base).is_null())) {
        return;
    }
    input_event_time_line = ((((input_event_time_line_base).wrapping_offset((input_event_time_line_index) as isize))) as *mut input_event_time_line);
    if ((r#type) == ((0 as i32))) {
        if (((((*(input_event_time_line)).noEventTimeCount) as i32)) >= ((20 as i32))) {
            {
                i = (1 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((20 as i32)))) { break '__kf_loop_1; }
                    (*(((input_event_time_line::__fld_ptr_startInterruptTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize)) = (*(((input_event_time_line::__fld_ptr_startInterruptTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((i) as isize));
                    (*(((input_event_time_line::__fld_ptr_endInterruptTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize)) = (*(((input_event_time_line::__fld_ptr_endInterruptTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((i) as isize));
                    (*(((input_event_time_line::__fld_ptr_startThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize)) = (*(((input_event_time_line::__fld_ptr_startThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((i) as isize));
                    (*(((input_event_time_line::__fld_ptr_endThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize)) = (*(((input_event_time_line::__fld_ptr_endThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((i) as isize));
                }
            }
            index = (19 as i32);
        } else {
            index = (((*(input_event_time_line)).noEventTimeCount) as i32);
        }
        old_frame_count = frame_count;
        (*(((input_event_time_line::__fld_ptr_startInterruptTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((index) as isize)) = start_time;
        (*(((input_event_time_line::__fld_ptr_endInterruptTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((index) as isize)) = end_time;
        (*(((input_event_time_line::__fld_ptr_startThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((index) as isize)) = (0 as i64);
        (*(((input_event_time_line::__fld_ptr_endThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((index) as isize)) = (0 as i64);
        { let __lp = ((&raw mut (*(input_event_time_line)).noEventTimeCount)) as *mut i8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((*(input_event_time_line)).noEventTimeCount) as i32)) >= ((20 as i32))) {
            (*(input_event_time_line)).noEventTimeCount = (((20 as i32)) as i8);
        }
    } else {
        index = (((*(input_event_time_line)).noEventTimeCount) as i32);
        if ((frame_count) > (old_frame_count)) {
            return;
        }
        { let __old = index; let __nv = (__old).wrapping_sub(1); index = __nv; __old };
        { let __old = index; let __nv = __old.wrapping_sub(((((old_frame_count).wrapping_sub(frame_count))) as i32)); index = __nv; __nv };
        if ((((index) >= ((20 as i32)))) || (((index) < ((0 as i32))))) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: type %d has error index %d\0".as_ptr()) as *const u8), ((b"add_input_event_timeline_before_event_time\0".as_ptr()) as *const u8), (264 as i32), r#type, index) };
                }
            }
            return;
        }
        (*(((input_event_time_line::__fld_ptr_startThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((index) as isize)) = start_time;
        (*(((input_event_time_line::__fld_ptr_endThpTime(((input_event_time_line) as *mut input_event_time_line))) as *mut i64)).wrapping_offset((index) as isize)) = end_time;
    }
}

// source line 273
unsafe extern "C" fn add_input_event_event_time(mut handle: *mut input_handle) {
    static mut old_event_time: i64 = (0 as i64);
    let mut event_time: i64 = (*((((&raw mut (*((*(handle)).dev)).timestamp)) as *mut i64)).wrapping_offset(((1 as i32)) as isize));
    let mut input_event_time_line: *mut input_event_time_line = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_event_time_line);
    if (!(!(input_event_time_line_base).is_null())) {
        return;
    }
    if ((old_event_time) == (event_time)) {
        return;
    }
    if core::hint::unlikely(((event_time) == ((0 as i64)))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: xiaomi handler get time is 0, please reboot and retry!\0".as_ptr()) as *const u8), ((b"add_input_event_event_time\0".as_ptr()) as *const u8), (287 as i32)) };
            }
        }
        return;
    }
    old_event_time = event_time;
    event_time = (({ let __a: i64 = event_time; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000 as i32)) as i64)));
    input_event_time_line = ((((input_event_time_line_base).wrapping_offset((input_event_time_line_index) as isize))) as *mut input_event_time_line);
    if (((((*(input_event_time_line)).noEventTimeCount) as i32)) >= ((20 as i32))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: no point irq count is more than buf, maybe lose data!\0".as_ptr()) as *const u8), ((b"add_input_event_event_time\0".as_ptr()) as *const u8), (298 as i32)) };
            }
        }
    }
    input_event_time_line::__fld_set_eventTime(((input_event_time_line) as *mut input_event_time_line), event_time);
    input_event_time_line::__fld_set_eventId(((input_event_time_line) as *mut input_event_time_line), ((1 as i32)).wrapping_neg());
    (*(input_event_time_line)).appCount = (0 as i8);
    (*(input_event_time_line)).appNeedCount = (((1 as i32)) as i8);
    input_event_time_line::__fld_set_gpuCompletedTime(((input_event_time_line) as *mut input_event_time_line), (0 as i64));
    input_event_time_line::__fld_set_presentTime(((input_event_time_line) as *mut input_event_time_line), (0 as i64));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: add event time %lld in index %d\0".as_ptr()) as *const u8), ((b"add_input_event_event_time\0".as_ptr()) as *const u8), (307 as i32), event_time, input_event_time_line_index) };
        }
    }
    { let __old = input_event_time_line_index; let __nv = (__old).wrapping_add(1); input_event_time_line_index = __nv; __old };
    if ((input_event_time_line_index) >= ((120 as i32))) {
        input_event_time_line_index = (0 as i32);
    }
    ((*(input_event_time_line_base).wrapping_offset((input_event_time_line_index) as isize))).noEventTimeCount = (0 as i8);
}

// source line 317
unsafe extern "C" fn xiaomitouch_input_event(mut handle: *mut input_handle, mut r#type: u32, mut code: u32, mut value: i32) {
    if ((((r#type) == ((((1 as i32)) as u32)))) && (((((((code) == ((((116 as i32)) as u32)))) || (((code) == ((((114 as i32)) as u32)))))) || (((code) == ((((115 as i32)) as u32))))))) {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: keycode:%d,value:%d\0".as_ptr()) as *const u8), ((b"xiaomitouch_input_event\0".as_ptr()) as *const u8), (323 as i32), code, value) };
        }
    }
    if ((r#type) == ((((3 as i32)) as u32))) {
        last_touch_events_collect(handle, r#type, code, value);
        add_input_event_event_time(handle);
    }
}

// source line 330
unsafe extern "C" fn xiaomitouch_input_connect(mut handler: *mut input_handler, mut dev: *mut input_dev, mut id: *const input_device_id) -> i32 {
    let mut handle: *mut input_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handle);
    let mut error: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err2: {
        '__lbl_err1: {
            handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut input_handle);
            if (!(!(handle).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(handle)).dev = dev;
            (*(handle)).handler = handler;
            (*(handle)).name = ((b"xiaomitouch\0".as_ptr()) as *const u8);
            error = input_register_handle(handle);
            if (error) != 0 {
                break '__lbl_err2;
            }
            error = input_open_device(handle);
            if (error) != 0 {
                break '__lbl_err1;
            }
            return (0 as i32);
        } // label: err1
        input_unregister_handle(handle);
    } // label: err2
    kfree(((handle) as *const core::ffi::c_void));
    handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handle);
    return error;
    0 as i32
}

// source line 362
unsafe extern "C" fn xiaomitouch_input_disconnect(mut handle: *mut input_handle) {
    input_close_device(handle);
    input_unregister_handle(handle);
    kfree(((handle) as *const core::ffi::c_void));
    handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handle);
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_input_event_timeline() -> bool {
    if !(input_event_time_line_base).is_null() {
        return ((1 as i32)) != 0;
    }
    (*(xiaomi_touch)).input_event_time_line_phy_base = (0 as u64);
    (*(xiaomi_touch)).input_event_time_line_mmap_base = kzalloc_retry((184320 as u64), (3 as i32));
    if (!(!((*(xiaomi_touch)).input_event_time_line_mmap_base).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc input event time line memory failed!\0".as_ptr()) as *const u8), ((b"init_input_event_timeline\0".as_ptr()) as *const u8), (414 as i32)) };
            }
        }
        return ((0 as i32)) != 0;
    } else {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: init input event time line base %p\0".as_ptr()) as *const u8), ((b"init_input_event_timeline\0".as_ptr()) as *const u8), (418 as i32), (*(xiaomi_touch)).input_event_time_line_mmap_base) };
            }
        }
        input_event_time_line_base = (((*(xiaomi_touch)).input_event_time_line_mmap_base) as *mut input_event_time_line);
        (*(xiaomi_touch)).input_event_time_line_phy_base = virt_to_phys((((*(xiaomi_touch)).input_event_time_line_mmap_base) as *const core::ffi::c_void));
    }
    return ((1 as i32)) != 0;
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn release_input_event_timeline() {
    if (!(!(input_event_time_line_base).is_null())) {
        return;
    }
    kzalloc_free((*(xiaomi_touch)).input_event_time_line_mmap_base);
    (*(xiaomi_touch)).input_event_time_line_phy_base = (0 as u64);
    (*(xiaomi_touch)).input_event_time_line_mmap_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    input_event_time_line_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_event_time_line);
    input_event_time_line_index = (0 as i32);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: input event time line base release\0".as_ptr()) as *const u8), ((b"release_input_event_timeline\0".as_ptr()) as *const u8), (439 as i32)) };
        }
    }
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_evdev_init(mut _xiaomi_touch: *mut xiaomi_touch) -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        if ((current_log_level) >= ((0 as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_A][%s:%d]: enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_evdev_init\0".as_ptr()) as *const u8), (446 as i32)) };
        }
    }
    xiaomi_touch = _xiaomi_touch;
    ret = input_register_handler((((&raw mut (xiaomitouch_input_handler))) as *mut input_handler));
    if (!(!(last_touch_events_pde).is_null())) {
        last_touch_events_pde = proc_create_seq_private(((b"last_touch_events\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (last_touch_events_seq_ops))) as *const seq_operations), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (!(!(last_touch_events_pde).is_null())) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: last_touch_events_proc create has error, exit!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_evdev_init\0".as_ptr()) as *const u8), (456 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        memset((((((&raw mut (last_touch_events))) as *mut last_touch_event)) as *mut core::ffi::c_void), (0 as i32), (28680u64));
    }
    return ret;
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_evdev_remove() {
    {
        if ((current_log_level) >= ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_evdev_remove\0".as_ptr()) as *const u8), (466 as i32)) };
        }
    }
    release_input_event_timeline();
    input_unregister_handler((((&raw mut (xiaomitouch_input_handler))) as *mut input_handler));
    if !(last_touch_events_pde).is_null() {
        proc_remove(last_touch_events_pde);
        last_touch_events_pde = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    }
}

