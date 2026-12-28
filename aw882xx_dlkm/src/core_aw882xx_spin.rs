// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx_spin
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_spin.c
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
    pub static mut g_spin_mode: u32 = 0 as u32;
    pub static mut g_spin_value: u32 = 0 as u32;
    pub static mut g_spin_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
}
use __globals::g_spin_mode;
use __globals::g_spin_value;
use __globals::g_spin_lock;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_dev_set_channal_mode(mut aw_dev: *mut aw_device, mut spin_desc: aw_spin_desc, mut spin_val: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rx_desc: *mut aw_reg_ch = (((&raw mut (spin_desc).rx_desc)) as *mut aw_reg_ch);
    ret = ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(rx_desc)).reg) as u8), (*(rx_desc)).mask, ((((*((((&raw mut (spin_desc).spin_table)) as *mut aw_spin_ch)).wrapping_offset((spin_val) as isize))).rx_val) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: set rx failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_set_channal_mode\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return (0 as i32);
}

// source line 54
unsafe extern "C" fn aw_reg_write_spin(mut aw_dev: *mut aw_device, mut spin_val: u32, mut mixer_en: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_reg_write_spin\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if ((((g_spin_mode) == ((((3 as i32)) as u32)))) && ((((mixer_en) as i32)) != 0)) {
        {
            pos = (*(dev_list)).next;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
                if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
                local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
                ret = aw882xx_dsp_set_mixer_en(local_dev, (((1 as i32)) as u32));
                if (ret) != 0 {
                    return ret;
                }
            }
        }
    }
    usleep_range((((100000 as i32)) as u64), (((100010 as i32)) as u64));
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            ret = aw_dev_set_channal_mode(local_dev, (*(local_dev)).spin_desc, spin_val);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: set channal mode failed\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_reg_write_spin\0".as_ptr()) as *const u8)) };
                return ret;
            }
            if ((((g_spin_mode) == ((((3 as i32)) as u32)))) && ((((mixer_en) as i32)) != 0)) {
                ret = aw882xx_dsp_set_mixer_en(aw_dev, (0 as u32));
                if (ret) != 0 {
                    return ret;
                }
            }
        }
    }
    return (0 as i32);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_spin_set_record_val(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    mutex_lock((((&raw mut (g_spin_lock))) as *mut mutex));
    if ((g_spin_mode) == ((((1 as i32)) as u32))) {
        ret = aw882xx_dsp_write_spin(((g_spin_value) as i32));
        if (ret) != 0 {
            mutex_unlock((((&raw mut (g_spin_lock))) as *mut mutex));
            return ret;
        }
    } else {
        if ((((g_spin_mode) == ((((2 as i32)) as u32)))) || (((g_spin_mode) == ((((3 as i32)) as u32))))) {
            ret = aw_dev_set_channal_mode(aw_dev, (*(aw_dev)).spin_desc, g_spin_value);
            if (ret) != 0 {
                mutex_unlock((((&raw mut (g_spin_lock))) as *mut mutex));
                return ret;
            }
        } else {
            (0 as i32);
        }
    }
    mutex_unlock((((&raw mut (g_spin_lock))) as *mut mutex));
    (0 as i32);
    return (0 as i32);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_spin_value_get(mut aw_dev: *mut aw_device, mut spin_val: *mut u32, mut pstream: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((((g_spin_mode) == ((((2 as i32)) as u32)))) || (((g_spin_mode) == ((((3 as i32)) as u32)))))) || ((!(pstream)))) {
        (*(spin_val)) = g_spin_value;
    } else {
        if ((g_spin_mode) == ((((1 as i32)) as u32))) {
            ret = aw882xx_dsp_read_spin(((spin_val) as *mut i32));
        }
    }
    return ret;
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_spin_value_set(mut aw_dev: *mut aw_device, mut spin_val: u32, mut pstream: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (g_spin_lock))) as *mut mutex));
    if pstream {
        if ((((g_spin_mode) == ((((2 as i32)) as u32)))) || (((g_spin_mode) == ((((3 as i32)) as u32))))) {
            ret = aw_reg_write_spin(aw_dev, spin_val, ((1 as i32)) != 0);
        } else {
            if ((g_spin_mode) == ((((1 as i32)) as u32))) {
                ret = aw882xx_dsp_write_spin(((spin_val) as i32));
            } else {
                (0 as i32);
            }
        }
    } else {
        if ((((g_spin_mode) == ((((2 as i32)) as u32)))) || (((g_spin_mode) == ((((3 as i32)) as u32))))) {
            ret = aw_reg_write_spin(aw_dev, spin_val, ((0 as i32)) != 0);
        } else {
            (0 as i32);
        }
    }
    g_spin_value = spin_val;
    mutex_unlock((((&raw mut (g_spin_lock))) as *mut mutex));
    return ret;
}

// source line 172
unsafe extern "C" fn aw_parse_spin_table_dt(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut str_data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut spin_table_str: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut spin_desc: *mut aw_spin_desc = (((&raw mut (*(aw_dev)).spin_desc)) as *mut aw_spin_desc);
    let mut i: i32 = 0 as i32;
    ret = of_property_read_string((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"spin-data\0".as_ptr()) as *const u8), (((&raw mut (str_data))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get spin_data failed, close spin function\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_parse_spin_table_dt\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = sscanf(str_data, ((b"%c %c %c %c\0".as_ptr()) as *const u8), (((((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8), (((((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8));
    if ((ret) != ((4 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported str:%s, close spin function\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_parse_spin_table_dt\0".as_ptr()) as *const u8), str_data) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((108 as i32)))) || ((((((*((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((76 as i32))))) {
                ((*((((&raw mut (*(spin_desc)).spin_table)) as *mut aw_spin_ch)).wrapping_offset((i) as isize))).rx_val = ((((*(spin_desc)).rx_desc).left_val) as u16);
            } else {
                if (((((((*((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((114 as i32)))) || ((((((*((((&raw mut (spin_table_str))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((82 as i32))))) {
                    ((*((((&raw mut (*(spin_desc)).spin_table)) as *mut aw_spin_ch)).wrapping_offset((i) as isize))).rx_val = ((((*(spin_desc)).rx_desc).right_val) as u16);
                } else {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported str:%s, close spin function\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_parse_spin_table_dt\0".as_ptr()) as *const u8), str_data) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 216
unsafe extern "C" fn aw_parse_spin_dts(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut spin_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    ret = of_property_read_string((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"spin-mode\0".as_ptr()) as *const u8), (((&raw mut (spin_str))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        g_spin_mode = (0 as u32);
        (0 as i32);
        return (0 as i32);
    }
    if (!((strcmp(spin_str, ((b"dsp_spin\0".as_ptr()) as *const u8))) != 0)) {
        g_spin_mode = (((1 as i32)) as u32);
    } else {
        if (!((strcmp(spin_str, ((b"reg_spin\0".as_ptr()) as *const u8))) != 0)) {
            g_spin_mode = (((2 as i32)) as u32);
        } else {
            if (!((strcmp(spin_str, ((b"reg_mixer_spin\0".as_ptr()) as *const u8))) != 0)) {
                g_spin_mode = (((3 as i32)) as u32);
            } else {
                g_spin_mode = (0 as u32);
            }
        }
    }
    if ((((g_spin_mode) == ((((2 as i32)) as u32)))) || (((g_spin_mode) == ((((3 as i32)) as u32))))) {
        ret = aw_parse_spin_table_dt(aw_dev);
        if ((ret) < ((0 as i32))) {
            return ret;
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_spin_init(mut spin_desc: *mut aw_spin_desc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut aw_dev: *mut aw_device = { {
}
(((((((spin_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((864 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_parse_spin_dts(aw_dev);
    if ((g_spin_mode) == ((0 as u32))) {
        (*(spin_desc)).aw_spin_kcontrol_st = (0 as i32);
    } else {
        (*(spin_desc)).aw_spin_kcontrol_st = (1 as i32);
    }
    (0 as i32);
    return ret;
}

