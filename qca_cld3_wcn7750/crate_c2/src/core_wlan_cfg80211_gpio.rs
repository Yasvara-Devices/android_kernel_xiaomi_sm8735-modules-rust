// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_gpio
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/gpio/src/wlan_cfg80211_gpio.c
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
    pub static wlan_cfg80211_gpio_config_policy: [nla_policy; 10] = unsafe { { let mut __init: [nla_policy; 10] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[1].len = (((4u64)) as u16);
__init[2].r#type = (((3 as i32)) as u8);
__init[2].len = (((4u64)) as u16);
__init[3].r#type = (((3 as i32)) as u8);
__init[3].len = (((4u64)) as u16);
__init[4].r#type = (((3 as i32)) as u8);
__init[4].len = (((4u64)) as u16);
__init[5].r#type = (((3 as i32)) as u8);
__init[5].len = (((4u64)) as u16);
__init[6].r#type = (((3 as i32)) as u8);
__init[6].len = (((4u64)) as u16);
__init[7].r#type = (((3 as i32)) as u8);
__init[7].len = (((4u64)) as u16);
__init[8].r#type = (((3 as i32)) as u8);
__init[8].len = (((4u64)) as u16);
__init[9].r#type = (((3 as i32)) as u8);
__init[9].len = (((4u64)) as u16);
__init } };
}
pub use __globals::wlan_cfg80211_gpio_config_policy;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg80211_start_gpio_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg80211_start_gpio_config ; .previous");

// source line 71
unsafe extern "C" fn convert_vendor_gpio_direction(mut dir: u32) -> u32 {
    match ((dir) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 92
unsafe extern "C" fn convert_vendor_gpio_pull_type(mut pull_type: u32) -> u32 {
    match ((pull_type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 116
unsafe extern "C" fn convert_vendor_gpio_interrupt_mode(mut intr_mode: u32) -> u32 {
    match ((intr_mode) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 146
unsafe extern "C" fn convert_vendor_gpio_output_value(mut value: u32) -> u32 {
    match ((value) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 168
unsafe extern "C" fn convert_vendor_gpio_drive(mut drive: u32) -> u32 {
    match ((drive) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 202
unsafe extern "C" fn convert_vendor_gpio_init_enable(mut internal_config: u32) -> u32 {
    if (internal_config) != 0 {
        return (0 as u32);
    } else {
        return (((1 as i32)) as u32);
    }
    0 as u32
}

// source line 218
unsafe extern "C" fn wlan_set_gpio_config(mut psoc: *mut wlan_objmgr_psoc, mut attr: *mut *mut nlattr) -> i32 {
    let mut cfg_param: gpio_config_params = core::mem::zeroed::<gpio_config_params>();
    let mut gpio_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut pin_dir: u32 = 0 as u32;
    let mut pull_type: u32 = 0 as u32;
    let mut intr_mode: u32 = 0 as u32;
    let mut drive: u32 = 0 as u32;
    let mut internal_config: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    gpio_attr = (*(attr).wrapping_offset(((2 as i32)) as isize));
    if (!(!(gpio_attr).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio number failed\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (cfg_param).pin_num = nla_get_u32(((gpio_attr) as *const nlattr));
    gpio_attr = (*(attr).wrapping_offset(((6 as i32)) as isize));
    if (!(!(gpio_attr).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio dir failed\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    pin_dir = nla_get_u32(((gpio_attr) as *const nlattr));
    if ((pin_dir) >= ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio direction invalid\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (cfg_param).pin_dir = convert_vendor_gpio_direction(pin_dir);
    gpio_attr = (*(attr).wrapping_offset(((4 as i32)) as isize));
    if (!(!(gpio_attr).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio pull failed\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    pull_type = nla_get_u32(((gpio_attr) as *const nlattr));
    if ((pull_type) >= ((((3 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio pull type invalid\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (cfg_param).pin_pull_type = convert_vendor_gpio_pull_type(pull_type);
    gpio_attr = (*(attr).wrapping_offset(((5 as i32)) as isize));
    if (!(!(gpio_attr).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio interrupt mode failed\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    intr_mode = nla_get_u32(((gpio_attr) as *const nlattr));
    if ((intr_mode) >= ((((6 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio interrupt mode invalid\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (cfg_param).pin_intr_mode = convert_vendor_gpio_interrupt_mode(intr_mode);
    (cfg_param).mux_config_val = (0 as u32);
    (cfg_param).drive = (0 as u32);
    (cfg_param).init_enable = (0 as u32);
    gpio_attr = (*(attr).wrapping_offset(((7 as i32)) as isize));
    if !(gpio_attr).is_null() {
        (cfg_param).mux_config_val = nla_get_u32(((gpio_attr) as *const nlattr));
    }
    gpio_attr = (*(attr).wrapping_offset(((8 as i32)) as isize));
    if !(gpio_attr).is_null() {
        drive = nla_get_u32(((gpio_attr) as *const nlattr));
        if ((drive) >= ((((8 as i32)) as u32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio drive invalid\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        (cfg_param).drive = convert_vendor_gpio_drive(drive);
    }
    gpio_attr = (*(attr).wrapping_offset(((9 as i32)) as isize));
    if !(gpio_attr).is_null() {
        internal_config = nla_get_u32(((gpio_attr) as *const nlattr));
        (cfg_param).init_enable = convert_vendor_gpio_init_enable(internal_config);
    }
    status = ucfg_set_gpio_config(psoc, (((&raw mut (cfg_param))) as *mut gpio_config_params));
    return ((status) as i32);
}

// source line 312
unsafe extern "C" fn wlan_set_gpio_output(mut psoc: *mut wlan_objmgr_psoc, mut attr: *mut *mut nlattr) -> i32 {
    let mut out_param: gpio_output_params = core::mem::zeroed::<gpio_output_params>();
    let mut gpio_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut pin_set: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    gpio_attr = (*(attr).wrapping_offset(((2 as i32)) as isize));
    if (!(!(gpio_attr).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio number failed\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_output\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (out_param).pin_num = nla_get_u32(((gpio_attr) as *const nlattr));
    gpio_attr = (*(attr).wrapping_offset(((3 as i32)) as isize));
    if (!(!(gpio_attr).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio value failed\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_output\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    pin_set = nla_get_u32(((gpio_attr) as *const nlattr));
    if ((pin_set) >= ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr gpio level invalid\0".as_ptr()) as *const u8), ((b"wlan_set_gpio_output\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (out_param).pin_set = convert_vendor_gpio_output_value(pin_set);
    status = ucfg_set_gpio_output(psoc, (((&raw mut (out_param))) as *mut gpio_output_params));
    return ((status) as i32);
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_start_gpio_config(mut wiphy: *mut wiphy, mut psoc: *mut wlan_objmgr_psoc, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut command: u32 = 0 as u32;
    let mut attr: [*mut nlattr; 10] = core::mem::zeroed::<[*mut nlattr; 10]>();
    let mut ret: i32 = 0 as i32;
    if (wlan_cfg80211_nla_parse((((&raw mut (attr))) as *mut *mut nlattr), (9 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_cfg80211_gpio_config_policy))) as *const nla_policy))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if !((*((((&raw mut (attr))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
        command = nla_get_u32((((*((((&raw mut (attr))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
        if ((command) == ((0 as u32))) {
            ret = wlan_set_gpio_config(psoc, (((&raw mut (attr))) as *mut *mut nlattr));
        } else {
            if ((command) == ((((1 as i32)) as u32))) {
                ret = wlan_set_gpio_output(psoc, (((&raw mut (attr))) as *mut *mut nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_start_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
        }
    } else {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_start_gpio_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    return ret;
}

