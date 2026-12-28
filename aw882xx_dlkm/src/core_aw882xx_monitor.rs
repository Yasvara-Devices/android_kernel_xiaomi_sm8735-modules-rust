// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx_monitor
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_monitor.c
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
    pub static mut dev_attr_monitor: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"monitor\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(monitor_show);
__init.store = Some(monitor_store);
__init } };
    pub static mut dev_attr_monitor_update: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"monitor_update\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(monitor_update_store);
__init } };
    pub static mut aw_monitor_attr: [*mut attribute; 3] = unsafe { { let mut __init: [*mut attribute; 3] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_monitor).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_monitor_update).attr)) as *mut attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut aw_monitor_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (aw_monitor_attr))) as *mut *mut attribute);
__init } };
}
use __globals::dev_attr_monitor;
use __globals::dev_attr_monitor_update;
use __globals::aw_monitor_attr;
use __globals::aw_monitor_attr_group;

// source line 39
unsafe extern "C" fn aw_get_hmute(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut reg_val: u32 = (0 as u32);
    let mut desc: *mut aw_switch_desc = (((&raw mut (*(aw_dev)).mute_desc)) as *mut aw_switch_desc);
    (0 as i32);
    ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    if (((reg_val) & ((!((*(desc)).mask))))) != 0 {
        ret = (1 as i32);
    } else {
        ret = (0 as i32);
    }
    return ret;
}

// source line 59
unsafe extern "C" fn aw_monitor_get_data_form_system(mut aw_dev: *mut aw_device, mut data: *mut i32, mut data_type: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut name: [u8; 8] = [98u8, 97u8, 116u8, 116u8, 101u8, 114u8, 121u8, 0u8];
    let mut prop: power_supply_propval = { let mut __init: power_supply_propval = core::mem::zeroed();
__init.intval = (0 as i32);
__init };
    let mut psy: *mut power_supply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_supply);
    psy = power_supply_get_by_name((((((&raw mut (name))) as *mut u8)) as *const u8));
    if !(psy).is_null() {
        ret = power_supply_get_property(psy, ((data_type) as u32), (((&raw mut (prop))) as *mut power_supply_propval));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_get_data_form_system\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(data)) = (prop).intval;
        (0 as i32);
    } else {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: no struct power supply name : %s\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_get_data_form_system\0".as_ptr()) as *const u8), (((&raw mut (name))) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 84
unsafe extern "C" fn aw_monitor_get_voltage(mut aw_dev: *mut aw_device, mut vol: *mut u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut local_vol: u16 = (0 as u16);
    let mut desc: *mut aw_voltage_desc = (((&raw mut (*(aw_dev)).voltage_desc)) as *mut aw_voltage_desc);
    if (((*(desc)).reg) == ((((255 as i32)) as u32))) {
        ret = aw_monitor_get_data_form_system(aw_dev, ((vol) as *mut i32), (13 as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get voltage from system failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_get_voltage\0".as_ptr()) as *const u8)) };
            return ret;
        }
        (*(vol)) = { let __a: u32 = (*(vol)); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).reg) as u8), vol);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: read voltage failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_get_voltage\0".as_ptr()) as *const u8)) };
            return ret;
        }
        local_vol = (({ let __a: u32 = (((*(vol))).wrapping_mul((*(desc)).vbat_range)); let __b: u32 = (*(desc)).int_bit; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        (*(vol)) = ((local_vol) as u32);
    }
    (0 as i32);
    return (0 as i32);
}

// source line 114
unsafe extern "C" fn aw_monitor_get_temperature(mut aw_dev: *mut aw_device, mut temp: *mut i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_val: u32 = (0 as u32);
    let mut local_temp: u16 = 0 as u16;
    let mut desc: *mut aw_temperature_desc = (((&raw mut (*(aw_dev)).temp_desc)) as *mut aw_temperature_desc);
    if (((*(desc)).reg) == ((((255 as i32)) as u32))) {
        ret = aw_monitor_get_data_form_system(aw_dev, temp, (53 as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get temperature from system failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_get_temperature\0".as_ptr()) as *const u8)) };
            return ret;
        }
        (*(temp)) = { let __a: i32 = (*(temp)); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get temperature failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_get_temperature\0".as_ptr()) as *const u8)) };
            return ret;
        }
        (0 as i32);
        local_temp = ((reg_val) as u16);
        if (((((local_temp) as u32)) & ((!((*(desc)).sign_mask))))) != 0 {
            local_temp = ((((((local_temp) as u32)) | ((*(desc)).neg_mask))) as u16);
        }
        (*(temp)) = ((((local_temp) as i16)) as i32);
    }
    (0 as i32);
    return (0 as i32);
}

// source line 148
unsafe extern "C" fn aw_monitor_get_temp_and_vol(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut monitor: *mut aw_monitor_desc = (((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc);
    let mut voltage: u32 = (0 as u32);
    let mut current_temp: i32 = (0 as i32);
    ret = aw_monitor_get_voltage(aw_dev, (((&raw mut (voltage))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = aw_monitor_get_temperature(aw_dev, (((&raw mut (current_temp))) as *mut i32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    { let __lp = ((&raw mut ((*(monitor)).vol_trace).sum_val)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((voltage) as i32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(monitor)).temp_trace).sum_val)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(current_temp); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(monitor)).samp_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 189
unsafe extern "C" fn aw_monitor_first_get_data_form_table(mut aw_dev: *mut aw_device, mut table_info: aw_table_info, mut data_trace: *mut aw_monitor_trace) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((table_info).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: table_info.aw_table is null\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_first_get_data_form_table\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((table_info).table_num) as i32)))) { break '__kf_loop_1; }
            if (((*(data_trace)).sum_val) >= (((((*((table_info).aw_table).wrapping_offset((i) as isize))).min_val) as i32))) {
                memcpy((((((&raw mut (*(data_trace)).aw_table)) as *mut aw_table)) as *mut core::ffi::c_void), (((((((table_info).aw_table).wrapping_offset((i) as isize))) as *mut aw_table)) as *const core::ffi::c_void), (12u64));
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 210
unsafe extern "C" fn aw_monitor_trace_data_from_table(mut aw_dev: *mut aw_device, mut table_info: aw_table_info, mut data_trace: *mut aw_monitor_trace) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((table_info).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: table_info.aw_table is null\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_trace_data_from_table\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((table_info).table_num) as i32)))) { break '__kf_loop_1; }
            if (((((*(data_trace)).sum_val) >= (((((*((table_info).aw_table).wrapping_offset((i) as isize))).min_val) as i32)))) && ((((*(data_trace)).sum_val) <= (((((*((table_info).aw_table).wrapping_offset((i) as isize))).max_val) as i32))))) {
                memcpy((((((&raw mut (*(data_trace)).aw_table)) as *mut aw_table)) as *mut core::ffi::c_void), (((((((table_info).aw_table).wrapping_offset((i) as isize))) as *mut aw_table)) as *const core::ffi::c_void), (12u64));
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 233
unsafe extern "C" fn aw_monitor_get_data_from_table(mut aw_dev: *mut aw_device, mut table_info: aw_table_info, mut data_trace: *mut aw_monitor_trace, mut aplha: u32) -> i32 {
    let mut monitor: *mut aw_monitor_desc = (((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc);
    if (((((*(monitor)).first_entry) as i32)) == ((0 as i32))) {
        return aw_monitor_first_get_data_form_table(aw_dev, table_info, data_trace);
    } else {
        (*(data_trace)).sum_val = { let __a: i32 = (*(data_trace)).sum_val; let __b: i32 = (((*(monitor)).samp_count) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        (*(data_trace)).sum_val = { let __a: i32 = ((((((aplha) as i32)).wrapping_mul((*(data_trace)).sum_val))).wrapping_add((((((1000 as i32)).wrapping_sub(((aplha) as i32)))).wrapping_mul((*(data_trace)).pre_val)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        return aw_monitor_trace_data_from_table(aw_dev, table_info, data_trace);
    }
    return (0 as i32);
}

// source line 256
unsafe extern "C" fn aw_monitor_get_data(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut monitor: *mut aw_monitor_desc = (((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc);
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut (*(monitor)).monitor_cfg)) as *mut aw_monitor_cfg);
    let mut vol_trace: *mut aw_monitor_trace = (((&raw mut (*(monitor)).vol_trace)) as *mut aw_monitor_trace);
    let mut temp_trace: *mut aw_monitor_trace = (((&raw mut (*(monitor)).temp_trace)) as *mut aw_monitor_trace);
    if ((*(monitor_cfg)).vol_switch) != 0 {
        ret = aw_monitor_get_data_from_table(aw_dev, (*(monitor_cfg)).vol_info, vol_trace, (*(monitor_cfg)).vol_aplha);
        if ((ret) < ((0 as i32))) {
            return ret;
        }
    } else {
        ((*(vol_trace)).aw_table).ipeak = (((255 as i32)) as u16);
        ((*(vol_trace)).aw_table).gain = (((255 as i32)) as u16);
        ((*(vol_trace)).aw_table).vmax = (4294967295 as u32);
    }
    if ((*(monitor_cfg)).temp_switch) != 0 {
        ret = aw_monitor_get_data_from_table(aw_dev, (*(monitor_cfg)).temp_info, temp_trace, (*(monitor_cfg)).temp_aplha);
        if ((ret) < ((0 as i32))) {
            return ret;
        }
    } else {
        ((*(temp_trace)).aw_table).ipeak = (((255 as i32)) as u16);
        ((*(temp_trace)).aw_table).gain = (((255 as i32)) as u16);
        ((*(temp_trace)).aw_table).vmax = (4294967295 as u32);
    }
    (0 as i32);
    (0 as i32);
    return (0 as i32);
}

// source line 303
unsafe extern "C" fn aw_monitor_get_cfg(mut aw_dev: *mut aw_device, mut set_table: *mut aw_table) {
    let mut monitor: *mut aw_monitor_desc = (((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc);
    let mut temp_data: *mut aw_table = (((&raw mut ((*(monitor)).temp_trace).aw_table)) as *mut aw_table);
    let mut vol_data: *mut aw_table = (((&raw mut ((*(monitor)).vol_trace).aw_table)) as *mut aw_table);
    if (((((((*(temp_data)).ipeak) as i32)) == ((255 as i32)))) && ((((((*(vol_data)).ipeak) as i32)) == ((255 as i32))))) {
        memcpy(((set_table) as *mut core::ffi::c_void), ((temp_data) as *const core::ffi::c_void), (12u64));
    } else {
        if (((((*(temp_data)).ipeak) as i32)) == ((255 as i32))) {
            memcpy(((set_table) as *mut core::ffi::c_void), ((vol_data) as *const core::ffi::c_void), (12u64));
        } else {
            if (((((*(vol_data)).ipeak) as i32)) == ((255 as i32))) {
                memcpy(((set_table) as *mut core::ffi::c_void), ((temp_data) as *const core::ffi::c_void), (12u64));
            } else {
                if ((((*(monitor)).monitor_cfg).logic_switch) == ((0 as u32))) {
                    (*(set_table)).ipeak = (((if (((((*(temp_data)).ipeak) as i32)) < ((((*(vol_data)).ipeak) as i32))) { (((*(temp_data)).ipeak) as i32) } else { (((*(vol_data)).ipeak) as i32) })) as u16);
                    (*(set_table)).gain = (((if (((((*(temp_data)).gain) as i32)) < ((((*(vol_data)).gain) as i32))) { (((*(vol_data)).gain) as i32) } else { (((*(temp_data)).gain) as i32) })) as u16);
                    (*(set_table)).vmax = (if (((*(temp_data)).vmax) < ((*(vol_data)).vmax)) { (*(vol_data)).vmax } else { (*(temp_data)).vmax });
                } else {
                    (*(set_table)).ipeak = (((if (((((*(temp_data)).ipeak) as i32)) < ((((*(vol_data)).ipeak) as i32))) { (((*(vol_data)).ipeak) as i32) } else { (((*(temp_data)).ipeak) as i32) })) as u16);
                    (*(set_table)).gain = (((if (((((*(temp_data)).gain) as i32)) < ((((*(vol_data)).gain) as i32))) { (((*(temp_data)).gain) as i32) } else { (((*(vol_data)).gain) as i32) })) as u16);
                    (*(set_table)).vmax = (if (((*(temp_data)).vmax) < ((*(vol_data)).vmax)) { (*(temp_data)).vmax } else { (*(vol_data)).vmax });
                }
            }
        }
    }
}

// source line 341
unsafe extern "C" fn aw_monitor_set_ipeak(mut aw_dev: *mut aw_device, mut ipeak: u16) {
    let mut ret: i32 = 0 as i32;
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    let mut reg_val: u32 = (0 as u32);
    let mut read_reg_val: u32 = 0 as u32;
    let mut desc: *mut aw_ipeak_desc = (((&raw mut (*(aw_dev)).ipeak_desc)) as *mut aw_ipeak_desc);
    if ((((((ipeak) as i32)) == ((255 as i32)))) || ((!(((*(monitor_cfg)).ipeak_switch) != 0)))) {
        return;
    }
    ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read ipeak failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_set_ipeak\0".as_ptr()) as *const u8)) };
        return;
    }
    read_reg_val = reg_val;
    { let __old = read_reg_val; let __nv = (__old & ((!((*(desc)).mask)))); read_reg_val = __nv; __nv };
    if ((read_reg_val) == (((ipeak) as u32))) {
        (0 as i32);
        return;
    }
    { let __old = reg_val; let __nv = (__old & ((*(desc)).mask)); reg_val = __nv; __nv };
    read_reg_val = ((ipeak) as u32);
    { let __old = reg_val; let __nv = (__old | (read_reg_val)); reg_val = __nv; __nv };
    ret = ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).reg) as u8), reg_val);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write ipeak failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_set_ipeak\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
}

// source line 381
unsafe extern "C" fn aw_monitor_set_gain(mut aw_dev: *mut aw_device, mut gain: u16) {
    let mut compared_vol: i32 = (0 as i32);
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    let mut vol_desc: *mut aw_volume_desc = (((&raw mut (*(aw_dev)).volume_desc)) as *mut aw_volume_desc);
    if ((((((gain) as i32)) == ((255 as i32)))) || ((!(((*(monitor_cfg)).gain_switch) != 0)))) {
        return;
    }
    (*(vol_desc)).monitor_volume = ((((((*(aw_dev)).ops).aw_reg_val_to_db).unwrap_unchecked())(((gain) as u32))) as i32);
    compared_vol = (if (((*(vol_desc)).ctl_volume) > ((*(vol_desc)).monitor_volume)) { (*(vol_desc)).ctl_volume } else { (*(vol_desc)).monitor_volume });
    aw882xx_dev_set_volume(aw_dev, ((compared_vol) as u32));
}

// source line 398
unsafe extern "C" fn aw_monitor_set_vmax(mut aw_dev: *mut aw_device, mut vmax: u32) {
    let mut ret: i32 = 0 as i32;
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    if ((((vmax) == ((4294967295 as u32)))) || ((!(((*(monitor_cfg)).vmax_switch) != 0)))) {
        return;
    }
    if ((((vmax) == (((*(aw_dev)).monitor_desc).pre_vmax))) && (((((((*(aw_dev)).monitor_desc).first_entry) as i32)) != ((0 as i32))))) {
        (0 as i32);
        return;
    }
    ((*(aw_dev)).monitor_desc).pre_vmax = vmax;
    if ((((((*(aw_dev)).monitor_desc).monitor_mode) as i32)) == ((0 as i32))) {
        ret = aw882xx_dsp_write_vmax(aw_dev, (((((&raw mut (vmax))) as *mut u32)) as *mut u8), (((4u64)) as u32));
        if (ret) != 0 {
            return;
        }
        (0 as i32);
    }
}

// source line 424
unsafe extern "C" fn aw_monitor_work(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut monitor: *mut aw_monitor_desc = (((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc);
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut (*(monitor)).monitor_cfg)) as *mut aw_monitor_cfg);
    let mut set_table: aw_table = core::mem::zeroed::<aw_table>();
    if (aw882xx_cali_svc_get_cali_status()) != 0 {
        (0 as i32);
        return (0 as i32);
    }
    ret = aw_monitor_get_temp_and_vol(aw_dev);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    if (((((((*(monitor)).samp_count) as u32)) < ((*(monitor_cfg)).monitor_count))) && ((((((*(monitor)).first_entry) as i32)) == ((1 as i32))))) {
        return (0 as i32);
    }
    ret = aw_monitor_get_data(aw_dev);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    aw_monitor_get_cfg(aw_dev, (((&raw mut (set_table))) as *mut aw_table));
    (0 as i32);
    aw_monitor_set_ipeak(aw_dev, (set_table).ipeak);
    aw_monitor_set_gain(aw_dev, (set_table).gain);
    aw_monitor_set_vmax(aw_dev, (set_table).vmax);
    (*(monitor)).samp_count = (0 as u8);
    ((*(monitor)).temp_trace).pre_val = ((*(monitor)).temp_trace).sum_val;
    ((*(monitor)).temp_trace).sum_val = (0 as i32);
    ((*(monitor)).vol_trace).pre_val = ((*(monitor)).vol_trace).sum_val;
    ((*(monitor)).vol_trace).sum_val = (0 as i32);
    if (((((*(monitor)).first_entry) as i32)) == ((0 as i32))) {
        (*(monitor)).first_entry = (((1 as i32)) as u8);
    }
    return (0 as i32);
}

// source line 473
unsafe extern "C" fn aw_monitor_work_func(mut work: *mut work_struct) {
    let mut aw_dev: *mut aw_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    let mut monitor: *mut aw_monitor_desc = (((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc);
    (0 as i32);
    if (((((((((*(monitor_cfg)).monitor_status) as i32)) == ((1 as i32)))) && (((*(aw_dev)).monitor_start) != 0))) && (((*(monitor_cfg)).monitor_switch) != 0)) {
        if (!((aw_get_hmute(aw_dev)) != 0)) {
            aw_monitor_work(aw_dev);
            if (((((*(monitor)).monitor_mode) as i32)) == ((0 as i32))) {
                queue_delayed_work((*(aw_dev)).work_queue, (((&raw mut (*(monitor)).delay_work)) as *mut delayed_work), msecs_to_jiffies((*(monitor_cfg)).monitor_time));
            }
        }
    }
}

// source line 500
unsafe extern "C" fn aw_monitor_check_bop_status(mut aw_dev: *mut aw_device) {
    let mut bop_desc: *mut aw_switch_desc = (((&raw mut (*(aw_dev)).bop_desc)) as *mut aw_switch_desc);
    let mut reg_val: u32 = (0 as u32);
    (0 as i32);
    if ((((*(aw_dev)).bop_desc).reg) == ((((255 as i32)) as u32))) {
        return;
    }
    ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(bop_desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
    reg_val = ((((((reg_val) as u16)) as u32)) & ((!((*(bop_desc)).mask))));
    if ((reg_val) == ((*(bop_desc)).enable)) {
        (*(aw_dev)).bop_en = (1 as i32);
    } else {
        (*(aw_dev)).bop_en = (0 as i32);
    }
    (0 as i32);
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_monitor_start(mut monitor_desc: *mut aw_monitor_desc) {
    let mut aw_dev: *mut aw_device = { {
}
(((((((monitor_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    (0 as i32);
    (*(monitor_desc)).first_entry = (0 as u8);
    (*(monitor_desc)).samp_count = (0 as u8);
    ((*(monitor_desc)).vol_trace).sum_val = (0 as i32);
    ((*(monitor_desc)).temp_trace).sum_val = (0 as i32);
    aw_monitor_check_bop_status(aw_dev);
    if (((*(aw_dev)).bop_en) == ((1 as i32))) {
        (0 as i32);
        return;
    }
    (*(monitor_desc)).mon_start_flag = ((1 as i32)) != 0;
    if (((((*(monitor_desc)).monitor_mode) as i32)) == ((0 as i32))) {
        queue_delayed_work((*(aw_dev)).work_queue, (((&raw mut (*(monitor_desc)).delay_work)) as *mut delayed_work), (0 as u64));
    }
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_monitor_stop(mut monitor_desc: *mut aw_monitor_desc) -> i32 {
    let mut aw_dev: *mut aw_device = { {
}
(((((((monitor_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    (0 as i32);
    ((*(aw_dev)).volume_desc).monitor_volume = (0 as i32);
    (*(monitor_desc)).mon_start_flag = ((0 as i32)) != 0;
    if (((((*(monitor_desc)).monitor_mode) as i32)) == ((0 as i32))) {
        cancel_delayed_work_sync((((&raw mut (*(monitor_desc)).delay_work)) as *mut delayed_work));
    }
    return (0 as i32);
}

// source line 562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_monitor_hal_work(mut monitor_desc: *mut aw_monitor_desc, mut vmax: *mut u32) {
    let mut aw_dev: *mut aw_device = { {
}
(((((((monitor_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    if (*(monitor_desc)).mon_start_flag {
        aw_monitor_work_func((((&raw mut ((*(monitor_desc)).delay_work).work)) as *mut work_struct));
        (*(vmax)) = ((*(aw_dev)).monitor_desc).pre_vmax;
    } else {
        (*(vmax)) = (4294967295 as u32);
    }
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_monitor_hal_get_time(mut monitor_desc: *mut aw_monitor_desc, mut time: *mut u32) {
    let mut aw_dev: *mut aw_device = { {
}
(((((((monitor_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    (*(time)) = (*(monitor_cfg)).monitor_time;
}

// source line 589
unsafe extern "C" fn aw_monitor_param_check_sum(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut check_sum: i32 = (0 as i32);
    let mut monitor_hdr: *mut aw_monitor_hdr = ((data) as *mut aw_monitor_hdr);
    if ((((data_len) as u64)) < ((84u64))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: data size smaller than hdr , please check monitor bin\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_param_check_sum\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (4 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (data_len))) { break '__kf_loop_1; }
            { let __old = check_sum; let __nv = __old.wrapping_add((((*(data).wrapping_offset((i) as isize))) as i32)); check_sum = __nv; __nv };
        }
    }
    if (((*(monitor_hdr)).check_sum) != (((check_sum) as u32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: check_sum[%d] is not equal to actual check_sum[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_param_check_sum\0".as_ptr()) as *const u8), (*(monitor_hdr)).check_sum, check_sum) };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 615
unsafe extern "C" fn aw_monitor_check_fw(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr = ((data) as *mut aw_monitor_hdr);
    let mut temp_size: i32 = 0 as i32;
    let mut vol_size: i32 = 0 as i32;
    if ((((data_len) as u64)) < ((84u64))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: params size[%d] < struct aw_monitor_hdr size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw\0".as_ptr()) as *const u8), data_len, (((84u64)) as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(monitor_hdr)).temp_offset) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: temp_offset[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw\0".as_ptr()) as *const u8), (*(monitor_hdr)).temp_offset, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(monitor_hdr)).vol_offset) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: vol_offset[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw\0".as_ptr()) as *const u8), (*(monitor_hdr)).vol_offset, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    temp_size = (((((*(monitor_hdr)).temp_num).wrapping_mul((*(monitor_hdr)).single_temp_size))) as i32);
    if ((((temp_size) as u32)) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: temp_size:[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw\0".as_ptr()) as *const u8), temp_size, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    vol_size = (((((*(monitor_hdr)).vol_num).wrapping_mul((*(monitor_hdr)).single_vol_size))) as i32);
    if ((((vol_size) as u32)) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: vol_size:[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw\0".as_ptr()) as *const u8), vol_size, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 660
unsafe extern "C" fn aw_monitor_check_fw_v_0_1_1(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_1 = ((data) as *mut aw_monitor_hdr_v_0_1_1);
    let mut temp_size: i32 = 0 as i32;
    let mut vol_size: i32 = 0 as i32;
    if ((((data_len) as u64)) < ((84u64))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: params size[%d] < struct aw_monitor_hdr size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_1\0".as_ptr()) as *const u8), data_len, (((84u64)) as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(monitor_hdr)).temp_offset) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: temp_offset[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_1\0".as_ptr()) as *const u8), (*(monitor_hdr)).temp_offset, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(monitor_hdr)).vol_offset) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: vol_offset[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_1\0".as_ptr()) as *const u8), (*(monitor_hdr)).vol_offset, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    temp_size = (((((*(monitor_hdr)).temp_num).wrapping_mul((*(monitor_hdr)).single_temp_size))) as i32);
    if ((((temp_size) as u32)) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: temp_size:[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_1\0".as_ptr()) as *const u8), temp_size, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    vol_size = (((((*(monitor_hdr)).vol_num).wrapping_mul((*(monitor_hdr)).single_vol_size))) as i32);
    if ((((vol_size) as u32)) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: vol_size:[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_1\0".as_ptr()) as *const u8), vol_size, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 707
unsafe extern "C" fn aw_monitor_check_fw_v_0_1_2(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_2 = ((data) as *mut aw_monitor_hdr_v_0_1_2);
    let mut temp_size: i32 = 0 as i32;
    let mut vol_size: i32 = 0 as i32;
    if ((((data_len) as u64)) < ((84u64))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: params size[%d] < struct aw_monitor_hdr size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_2\0".as_ptr()) as *const u8), data_len, (((84u64)) as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(monitor_hdr)).temp_offset) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: temp_offset[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_2\0".as_ptr()) as *const u8), (*(monitor_hdr)).temp_offset, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(monitor_hdr)).vol_offset) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: vol_offset[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_2\0".as_ptr()) as *const u8), (*(monitor_hdr)).vol_offset, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    temp_size = (((((*(monitor_hdr)).temp_num).wrapping_mul((*(monitor_hdr)).single_temp_size))) as i32);
    if ((((temp_size) as u32)) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: temp_size:[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_2\0".as_ptr()) as *const u8), temp_size, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    vol_size = (((((*(monitor_hdr)).vol_num).wrapping_mul((*(monitor_hdr)).single_vol_size))) as i32);
    if ((((vol_size) as u32)) > (data_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: vol_size:[%d] overflow file size[%d]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_check_fw_v_0_1_2\0".as_ptr()) as *const u8), vol_size, data_len) };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 754
unsafe extern "C" fn aw_monitor_parse_hdr(mut aw_dev: *mut aw_device, mut data: *mut u8) {
    let mut monitor_hdr: *mut aw_monitor_hdr = ((data) as *mut aw_monitor_hdr);
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    (*(monitor_cfg)).monitor_switch = (*(monitor_hdr)).monitor_switch;
    (*(monitor_cfg)).monitor_time = (*(monitor_hdr)).monitor_time;
    (*(monitor_cfg)).monitor_count = (*(monitor_hdr)).monitor_count;
    (*(monitor_cfg)).ipeak_switch = (*(monitor_hdr)).ipeak_switch;
    (*(monitor_cfg)).gain_switch = (*(monitor_hdr)).gain_switch;
    (*(monitor_cfg)).vmax_switch = (*(monitor_hdr)).vmax_switch;
    (*(monitor_cfg)).temp_switch = (*(monitor_hdr)).temp_switch;
    (*(monitor_cfg)).temp_aplha = (*(monitor_hdr)).temp_aplha;
    (*(monitor_cfg)).vol_switch = (*(monitor_hdr)).vol_switch;
    (*(monitor_cfg)).vol_aplha = (*(monitor_hdr)).vol_aplha;
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
}

// source line 790
unsafe extern "C" fn aw_monitor_parse_hdr_v_0_1_1(mut aw_dev: *mut aw_device, mut data: *mut u8) {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_1 = ((data) as *mut aw_monitor_hdr_v_0_1_1);
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    (*(monitor_cfg)).monitor_switch = (((*(monitor_hdr)).enable_flag) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).monitor_time = (*(monitor_hdr)).monitor_time;
    (*(monitor_cfg)).monitor_count = (*(monitor_hdr)).monitor_count;
    (*(monitor_cfg)).ipeak_switch = (((((*(monitor_hdr)).enable_flag) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).logic_switch = (((((*(monitor_hdr)).enable_flag) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).gain_switch = (((((*(monitor_hdr)).enable_flag) >> (((3 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).vmax_switch = (((((*(monitor_hdr)).enable_flag) >> (((4 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).temp_switch = (((((*(monitor_hdr)).enable_flag) >> (((5 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).temp_aplha = (*(monitor_hdr)).temp_aplha;
    (*(monitor_cfg)).vol_switch = (((((*(monitor_hdr)).enable_flag) >> (((6 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).vol_aplha = (*(monitor_hdr)).vol_aplha;
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
}

// source line 843
unsafe extern "C" fn aw_monitor_parse_hdr_v_0_1_2(mut aw_dev: *mut aw_device, mut data: *mut u8) {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_2 = ((data) as *mut aw_monitor_hdr_v_0_1_2);
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    (*(monitor_cfg)).monitor_switch = (((*(monitor_hdr)).enable_flag) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).monitor_time = (*(monitor_hdr)).monitor_time;
    (*(monitor_cfg)).monitor_count = (*(monitor_hdr)).monitor_count;
    (*(monitor_cfg)).ipeak_switch = (((((*(monitor_hdr)).enable_flag) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).logic_switch = (((((*(monitor_hdr)).enable_flag) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).gain_switch = (((((*(monitor_hdr)).enable_flag) >> (((3 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).vmax_switch = (((((*(monitor_hdr)).enable_flag) >> (((4 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).temp_switch = (((((*(monitor_hdr)).enable_flag) >> (((5 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).temp_aplha = (*(monitor_hdr)).temp_aplha;
    (*(monitor_cfg)).vol_switch = (((((*(monitor_hdr)).enable_flag) >> (((6 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).vol_aplha = (*(monitor_hdr)).vol_aplha;
    (*(monitor_cfg)).temp_source = (((((*(monitor_hdr)).enable_flag) >> (((7 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).vol_source = (((((*(monitor_hdr)).enable_flag) >> (((8 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (*(monitor_cfg)).vol_mode = (((((*(monitor_hdr)).enable_flag) >> (((9 as i32)) as u32))) & ((((1 as i32)) as u32)));
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
}

// source line 911
unsafe extern "C" fn aw_monitor_write_data_to_table(mut aw_dev: *mut aw_device, mut table_info: *mut aw_table_info, mut offset_ptr: *const u8) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((12u64)) as i32)); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((*(table_info)).table_num) as u64)).wrapping_mul((12u64)))))) { break '__kf_loop_1; }
            ((*((*(table_info)).aw_table).wrapping_offset(({ let __a: u64 = ((i) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).min_val = (((((((((((*(offset_ptr).wrapping_offset(((((1 as i32)).wrapping_add(i))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(offset_ptr).wrapping_offset((i) as isize))) as i32)))) as u16)) as i16);
            ((*((*(table_info)).aw_table).wrapping_offset(({ let __a: u64 = ((i) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).max_val = (((((((((((*(offset_ptr).wrapping_offset(((((3 as i32)).wrapping_add(i))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(offset_ptr).wrapping_offset(((((2 as i32)).wrapping_add(i))) as isize))) as i32)))) as u16)) as i16);
            ((*((*(table_info)).aw_table).wrapping_offset(({ let __a: u64 = ((i) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).ipeak = (((((((((*(offset_ptr).wrapping_offset(((((5 as i32)).wrapping_add(i))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(offset_ptr).wrapping_offset(((((4 as i32)).wrapping_add(i))) as isize))) as i32)))) as u16);
            ((*((*(table_info)).aw_table).wrapping_offset(({ let __a: u64 = ((i) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).gain = (((((((((*(offset_ptr).wrapping_offset(((((7 as i32)).wrapping_add(i))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(offset_ptr).wrapping_offset(((((6 as i32)).wrapping_add(i))) as isize))) as i32)))) as u16);
            ((*((*(table_info)).aw_table).wrapping_offset(({ let __a: u64 = ((i) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).vmax = (((((((((((((*(offset_ptr).wrapping_offset(((((11 as i32)).wrapping_add(i))) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(offset_ptr).wrapping_offset(((((10 as i32)).wrapping_add(i))) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(offset_ptr).wrapping_offset(((((9 as i32)).wrapping_add(i))) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(offset_ptr).wrapping_offset(((((8 as i32)).wrapping_add(i))) as isize))) as i32)))) as u32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(table_info)).table_num) as i32)))) { break '__kf_loop_2; }
            (0 as i32);
        }
    }
}

// source line 943
unsafe extern "C" fn aw_monitor_parse_temp_data(mut aw_dev: *mut aw_device, mut data: *mut u8) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr = ((data) as *mut aw_monitor_hdr);
    let mut temp_info: *mut aw_table_info = (((&raw mut (((*(aw_dev)).monitor_desc).monitor_cfg).temp_info)) as *mut aw_table_info);
    (0 as i32);
    if (((*(temp_info)).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, (((*(temp_info)).aw_table) as *const core::ffi::c_void));
        (*(temp_info)).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    (*(temp_info)).aw_table = ((devm_kzalloc((*(aw_dev)).dev, (((((*(monitor_hdr)).temp_num) as u64)).wrapping_mul((12u64))), (3264 as u32))) as *mut aw_table);
    if (((*(temp_info)).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(temp_info)).table_num = (((*(monitor_hdr)).temp_num) as u8);
    aw_monitor_write_data_to_table(aw_dev, temp_info, ((((((data).wrapping_offset(((*(monitor_hdr)).temp_offset) as isize))) as *mut u8)) as *const u8));
    (0 as i32);
    return (0 as i32);
}

// source line 969
unsafe extern "C" fn aw_monitor_parse_temp_data_v_0_1_1(mut aw_dev: *mut aw_device, mut data: *mut u8) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_1 = ((data) as *mut aw_monitor_hdr_v_0_1_1);
    let mut temp_info: *mut aw_table_info = (((&raw mut (((*(aw_dev)).monitor_desc).monitor_cfg).temp_info)) as *mut aw_table_info);
    (0 as i32);
    if (((*(temp_info)).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, (((*(temp_info)).aw_table) as *const core::ffi::c_void));
        (*(temp_info)).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    (*(temp_info)).aw_table = ((devm_kzalloc((*(aw_dev)).dev, (((((*(monitor_hdr)).temp_num) as u64)).wrapping_mul((12u64))), (3264 as u32))) as *mut aw_table);
    if (((*(temp_info)).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(temp_info)).table_num = (((*(monitor_hdr)).temp_num) as u8);
    aw_monitor_write_data_to_table(aw_dev, temp_info, ((((((data).wrapping_offset(((*(monitor_hdr)).temp_offset) as isize))) as *mut u8)) as *const u8));
    (0 as i32);
    return (0 as i32);
}

// source line 997
unsafe extern "C" fn aw_monitor_parse_temp_data_v_0_1_2(mut aw_dev: *mut aw_device, mut data: *mut u8) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_2 = ((data) as *mut aw_monitor_hdr_v_0_1_2);
    let mut temp_info: *mut aw_table_info = (((&raw mut (((*(aw_dev)).monitor_desc).monitor_cfg).temp_info)) as *mut aw_table_info);
    (0 as i32);
    if (((*(temp_info)).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, (((*(temp_info)).aw_table) as *const core::ffi::c_void));
        (*(temp_info)).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    (*(temp_info)).aw_table = ((devm_kzalloc((*(aw_dev)).dev, (((((*(monitor_hdr)).temp_num) as u64)).wrapping_mul((12u64))), (3264 as u32))) as *mut aw_table);
    if (((*(temp_info)).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(temp_info)).table_num = (((*(monitor_hdr)).temp_num) as u8);
    aw_monitor_write_data_to_table(aw_dev, temp_info, ((((((data).wrapping_offset(((*(monitor_hdr)).temp_offset) as isize))) as *mut u8)) as *const u8));
    (0 as i32);
    return (0 as i32);
}

// source line 1025
unsafe extern "C" fn aw_monitor_parse_vol_data(mut aw_dev: *mut aw_device, mut data: *mut u8) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr = ((data) as *mut aw_monitor_hdr);
    let mut vol_info: *mut aw_table_info = (((&raw mut (((*(aw_dev)).monitor_desc).monitor_cfg).vol_info)) as *mut aw_table_info);
    (0 as i32);
    if (((*(vol_info)).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, (((*(vol_info)).aw_table) as *const core::ffi::c_void));
        (*(vol_info)).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    (*(vol_info)).aw_table = ((devm_kzalloc((*(aw_dev)).dev, (((((*(monitor_hdr)).vol_num) as u64)).wrapping_mul((12u64))), (3264 as u32))) as *mut aw_table);
    if (((*(vol_info)).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(vol_info)).table_num = (((*(monitor_hdr)).vol_num) as u8);
    aw_monitor_write_data_to_table(aw_dev, vol_info, ((((((data).wrapping_offset(((*(monitor_hdr)).vol_offset) as isize))) as *mut u8)) as *const u8));
    (0 as i32);
    return (0 as i32);
}

// source line 1050
unsafe extern "C" fn aw_monitor_parse_vol_data_v_0_1_1(mut aw_dev: *mut aw_device, mut data: *mut u8) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_1 = ((data) as *mut aw_monitor_hdr_v_0_1_1);
    let mut vol_info: *mut aw_table_info = (((&raw mut (((*(aw_dev)).monitor_desc).monitor_cfg).vol_info)) as *mut aw_table_info);
    (0 as i32);
    if (((*(vol_info)).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, (((*(vol_info)).aw_table) as *const core::ffi::c_void));
        (*(vol_info)).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    (*(vol_info)).aw_table = ((devm_kzalloc((*(aw_dev)).dev, (((((*(monitor_hdr)).vol_num) as u64)).wrapping_mul((12u64))), (3264 as u32))) as *mut aw_table);
    if (((*(vol_info)).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(vol_info)).table_num = (((*(monitor_hdr)).vol_num) as u8);
    aw_monitor_write_data_to_table(aw_dev, vol_info, ((((((data).wrapping_offset(((*(monitor_hdr)).vol_offset) as isize))) as *mut u8)) as *const u8));
    (0 as i32);
    return (0 as i32);
}

// source line 1077
unsafe extern "C" fn aw_monitor_parse_vol_data_v_0_1_2(mut aw_dev: *mut aw_device, mut data: *mut u8) -> i32 {
    let mut monitor_hdr: *mut aw_monitor_hdr_v_0_1_2 = ((data) as *mut aw_monitor_hdr_v_0_1_2);
    let mut vol_info: *mut aw_table_info = (((&raw mut (((*(aw_dev)).monitor_desc).monitor_cfg).vol_info)) as *mut aw_table_info);
    (0 as i32);
    if (((*(vol_info)).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, (((*(vol_info)).aw_table) as *const core::ffi::c_void));
        (*(vol_info)).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    (*(vol_info)).aw_table = ((devm_kzalloc((*(aw_dev)).dev, (((((*(monitor_hdr)).vol_num) as u64)).wrapping_mul((12u64))), (3264 as u32))) as *mut aw_table);
    if (((*(vol_info)).aw_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(vol_info)).table_num = (((*(monitor_hdr)).vol_num) as u8);
    aw_monitor_write_data_to_table(aw_dev, vol_info, ((((((data).wrapping_offset(((*(monitor_hdr)).vol_offset) as isize))) as *mut u8)) as *const u8));
    (0 as i32);
    return (0 as i32);
}

// source line 1104
unsafe extern "C" fn aw_monitor_parse_data(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    ret = aw_monitor_check_fw(aw_dev, data, data_len);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: check monitor failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_parse_data\0".as_ptr()) as *const u8)) };
        return ret;
    }
    aw_monitor_parse_hdr(aw_dev, data);
    ret = aw_monitor_parse_temp_data(aw_dev, data);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = aw_monitor_parse_vol_data(aw_dev, data);
    if ((ret) < ((0 as i32))) {
        if ((((*(monitor_cfg)).temp_info).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
            devm_kfree((*(aw_dev)).dev, ((((*(monitor_cfg)).temp_info).aw_table) as *const core::ffi::c_void));
            ((*(monitor_cfg)).temp_info).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
            ((*(monitor_cfg)).temp_info).table_num = (0 as u8);
        }
        return ret;
    }
    (*(monitor_cfg)).monitor_status = (((1 as i32)) as u8);
    return (0 as i32);
}

// source line 1137
unsafe extern "C" fn aw_monitor_parse_data_v_0_1_1(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    ret = aw_monitor_check_fw_v_0_1_1(aw_dev, data, data_len);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: check monitor failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_parse_data_v_0_1_1\0".as_ptr()) as *const u8)) };
        return ret;
    }
    aw_monitor_parse_hdr_v_0_1_1(aw_dev, data);
    ret = aw_monitor_parse_temp_data_v_0_1_1(aw_dev, data);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = aw_monitor_parse_vol_data_v_0_1_1(aw_dev, data);
    if ((ret) < ((0 as i32))) {
        if ((((*(monitor_cfg)).temp_info).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
            devm_kfree((*(aw_dev)).dev, ((((*(monitor_cfg)).temp_info).aw_table) as *const core::ffi::c_void));
            ((*(monitor_cfg)).temp_info).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
            ((*(monitor_cfg)).temp_info).table_num = (0 as u8);
        }
        return ret;
    }
    (*(monitor_cfg)).monitor_status = (((1 as i32)) as u8);
    return (0 as i32);
}

// source line 1170
unsafe extern "C" fn aw_monitor_parse_data_v_0_1_2(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    ret = aw_monitor_check_fw_v_0_1_2(aw_dev, data, data_len);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: check monitor failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_parse_data_v_0_1_2\0".as_ptr()) as *const u8)) };
        return ret;
    }
    aw_monitor_parse_hdr_v_0_1_2(aw_dev, data);
    ret = aw_monitor_parse_temp_data_v_0_1_2(aw_dev, data);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = aw_monitor_parse_vol_data_v_0_1_2(aw_dev, data);
    if ((ret) < ((0 as i32))) {
        if ((((*(monitor_cfg)).temp_info).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
            devm_kfree((*(aw_dev)).dev, ((((*(monitor_cfg)).temp_info).aw_table) as *const core::ffi::c_void));
            ((*(monitor_cfg)).temp_info).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
            ((*(monitor_cfg)).temp_info).table_num = (0 as u8);
        }
        return ret;
    }
    (*(monitor_cfg)).monitor_status = (((1 as i32)) as u8);
    return (0 as i32);
}

// source line 1203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_monitor_parse_fw(mut monitor_desc: *mut aw_monitor_desc, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut monitor_hdr: *mut aw_monitor_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_monitor_hdr);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    if ((((monitor_desc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_monitor_desc)))) || (((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) {
        { {
}
_printk(((b"\x013monitor_desc or data is NULL\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    monitor_hdr = ((data) as *mut aw_monitor_hdr);
    aw_dev = { {
}
(((((((monitor_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_monitor_param_check_sum(aw_dev, data, data_len);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    match (((*(monitor_hdr)).monitor_ver) as i128) {
        65536 => '__kf_sw_1: {
            return aw_monitor_parse_data(aw_dev, data, data_len);
        },
        65792 => '__kf_sw_1: {
            return aw_monitor_parse_data_v_0_1_1(aw_dev, data, data_len);
        },
        66048 => '__kf_sw_1: {
            return aw_monitor_parse_data_v_0_1_2(aw_dev, data, data_len);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: cfg version:0x%x unsupported\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_monitor_parse_fw\0".as_ptr()) as *const u8), (*(monitor_hdr)).monitor_ver) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 1236
unsafe extern "C" fn aw_monitor_free_firmware(mut aw_dev: *mut aw_device) {
    let mut monitor_cfg: *mut aw_monitor_cfg = (((&raw mut ((*(aw_dev)).monitor_desc).monitor_cfg)) as *mut aw_monitor_cfg);
    (*(monitor_cfg)).monitor_status = (0 as u8);
    if ((((*(monitor_cfg)).temp_info).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, ((((*(monitor_cfg)).temp_info).aw_table) as *const core::ffi::c_void));
        ((*(monitor_cfg)).temp_info).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    if ((((*(monitor_cfg)).vol_info).aw_table) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table))) {
        devm_kfree((*(aw_dev)).dev, ((((*(monitor_cfg)).vol_info).aw_table) as *const core::ffi::c_void));
        ((*(monitor_cfg)).vol_info).aw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_table);
    }
    memset(((monitor_cfg) as *mut core::ffi::c_void), (0 as i32), (96u64));
}

// source line 1255
unsafe extern "C" fn aw_monitor_real_time_update_monitor(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cont: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut aw_monitor_cnt: *mut aw_container = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container);
    ret = request_firmware((((&raw mut (cont))) as *mut *const firmware), (((((&raw mut (*(aw_dev)).monitor_name)) as *mut u8)) as *const u8), (*(aw_dev)).dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: failed to read %s\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_real_time_update_monitor\0".as_ptr()) as *const u8), (((&raw mut (*(aw_dev)).monitor_name)) as *mut u8)) };
        release_firmware(cont);
        return ret;
    }
    aw_monitor_cnt = ((devm_kzalloc((*(aw_dev)).dev, (((*(cont)).size).wrapping_add((4u64))), (3264 as u32))) as *mut aw_container);
    if ((aw_monitor_cnt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container))) {
        release_firmware(cont);
        return ((12 as i32)).wrapping_neg();
    }
    (*(aw_monitor_cnt)).len = (((*(cont)).size) as u32);
    memcpy((((((&raw mut (*(aw_monitor_cnt)).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(cont)).data) as *const core::ffi::c_void), (*(cont)).size);
    release_firmware(cont);
    ret = aw882xx_monitor_parse_fw((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc), (((&raw mut (*(aw_monitor_cnt)).data)) as *mut u8), (*(aw_monitor_cnt)).len);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: parse monitor firmware failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_monitor_real_time_update_monitor\0".as_ptr()) as *const u8)) };
    }
    devm_kfree((*(aw_dev)).dev, ((aw_monitor_cnt) as *const core::ffi::c_void));
    aw_monitor_cnt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container);
    return ret;
}

// source line 1368
unsafe extern "C" fn monitor_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut enable: u32 = (0 as u32);
    if ((count) == ((0 as u64))) {
        return (0 as i64);
    }
    ret = kstrtouint(buf, (0 as u32), (((&raw mut (enable))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ((ret) as i64);
    }
    (0 as i32);
    if (((((*(aw_dev)).monitor_desc).monitor_cfg).monitor_switch) == (enable)) {
        return ((count) as i64);
    }
    (((*(aw_dev)).monitor_desc).monitor_cfg).monitor_switch = enable;
    if (enable) != 0 {
        aw882xx_monitor_start((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
    }
    return ((count) as i64);
}

// source line 1395
unsafe extern "C" fn monitor_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut len: i64 = (0 as i64);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"monitor enable: %d\n\0".as_ptr()) as *const u8), (((*(aw_dev)).monitor_desc).monitor_cfg).monitor_switch)) as i64)); len = __nv; __nv };
    return len;
}

// source line 1407
unsafe extern "C" fn monitor_update_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut update: u32 = (0 as u32);
    if ((count) == ((0 as u64))) {
        return (0 as i64);
    }
    ret = kstrtouint(buf, (0 as u32), (((&raw mut (update))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ((ret) as i64);
    }
    (0 as i32);
    if (update) != 0 {
        aw882xx_monitor_stop((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
        aw_monitor_free_firmware(aw_dev);
        ret = aw_monitor_real_time_update_monitor(aw_dev);
        if ((ret) < ((0 as i32))) {
            return ((ret) as i64);
        }
        aw882xx_monitor_start((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
    }
    return ((count) as i64);
}

// source line 1452
unsafe extern "C" fn aw_monitor_parse_mode(mut aw_dev: *mut aw_device) {
    let mut ret: i32 = (0 as i32);
    let mut mon_mode_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut monitor: *mut aw_monitor_desc = (((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc);
    ret = of_property_read_string((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"monitor-mode\0".as_ptr()) as *const u8), (((&raw mut (mon_mode_str))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
        return;
    }
    if (!((strcmp(mon_mode_str, ((b"kernel_monitor\0".as_ptr()) as *const u8))) != 0)) {
        (*(monitor)).monitor_mode = (0 as u8);
    } else {
        if (!((strcmp(mon_mode_str, ((b"hal_monitor\0".as_ptr()) as *const u8))) != 0)) {
            (*(monitor)).monitor_mode = (((1 as i32)) as u8);
        } else {
            (*(monitor)).monitor_mode = (0 as u8);
        }
    }
    (0 as i32);
}

// source line 1476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_monitor_init(mut monitor_desc: *mut aw_monitor_desc) {
    let mut ret: i32 = 0 as i32;
    let mut aw_dev: *mut aw_device = { {
}
(((((((monitor_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    (0 as i32);
    aw_monitor_parse_mode(aw_dev);
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(monitor_desc)).delay_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(monitor_desc)).delay_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(monitor_desc)).delay_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(monitor_desc)).delay_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(aw_monitor_work_func);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(monitor_desc)).delay_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    ret = sysfs_create_group((((&raw mut (*((*(aw_dev)).dev)).kobj)) as *mut kobject), (((((&raw mut (aw_monitor_attr_group))) as *mut attribute_group)) as *const attribute_group));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: error creating sysfs attr files\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_monitor_init\0".as_ptr()) as *const u8)) };
    }
}

// source line 1496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_monitor_deinit(mut monitor_desc: *mut aw_monitor_desc) {
    let mut aw_dev: *mut aw_device = { {
}
(((((((monitor_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    aw882xx_monitor_stop(monitor_desc);
    sysfs_remove_group((((&raw mut (*((*(aw_dev)).dev)).kobj)) as *mut kobject), (((((&raw mut (aw_monitor_attr_group))) as *mut attribute_group)) as *const attribute_group));
}

