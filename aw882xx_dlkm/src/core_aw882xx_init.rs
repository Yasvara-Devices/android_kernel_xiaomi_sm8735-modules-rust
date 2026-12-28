// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx_init
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_init.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 45
unsafe extern "C" fn aw_6_0P5_reg_val_to_db(mut value: u32) -> u32 {
    return ((((((value) >> (((4 as i32)) as u32))).wrapping_mul((((12 as i32)) as u32)))).wrapping_add(((value) & ((((15 as i32)) as u32)))));
}

// source line 51
unsafe extern "C" fn aw_6_0P5_db_val_to_reg(mut value: u32) -> u32 {
    return (((({ let __a: u32 = value; let __b: u32 = (((12 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) << (((4 as i32)) as u32))).wrapping_add({ let __a: u32 = value; let __b: u32 = (((12 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
}

// source line 58
unsafe extern "C" fn aw_6_0P125_reg_val_to_db(mut value: u32) -> u32 {
    return ((((((value) >> (((6 as i32)) as u32))).wrapping_mul((((48 as i32)) as u32)))).wrapping_add(((value) & ((((63 as i32)) as u32)))));
}

// source line 64
unsafe extern "C" fn aw_6_0P125_db_val_to_reg(mut value: u32) -> u32 {
    return (((({ let __a: u32 = value; let __b: u32 = (((48 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) << (((6 as i32)) as u32))).wrapping_add({ let __a: u32 = value; let __b: u32 = (((48 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
}

// source line 71
unsafe extern "C" fn aw_direct_reg_val_to_db(mut value: u32) -> u32 {
    return value;
}

// source line 76
unsafe extern "C" fn aw_direct_db_val_to_reg(mut value: u32) -> u32 {
    return value;
}

// source line 81
unsafe extern "C" fn aw_get_irq_type(mut aw_dev: *mut aw_device, mut value: u32) -> u32 {
    let mut ret: u32 = (0 as u32);
    if (((value) & ((((!((!((16384 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((1 as i32)) as u32))); ret = __nv; __nv };
    }
    if (((value) & ((((!((!((2048 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((2 as i32)) as u32))); ret = __nv; __nv };
    }
    if (((value) & ((((!((!((8 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((4 as i32)) as u32))); ret = __nv; __nv };
    }
    if (((value) & ((((!((!((2 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((8 as i32)) as u32))); ret = __nv; __nv };
    }
    return ret;
}

// source line 113
unsafe extern "C" fn aw_get_irq_nobst_type(mut aw_dev: *mut aw_device, mut value: u32) -> u32 {
    let mut ret: u32 = (0 as u32);
    if (((value) & ((((!((!((16384 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((1 as i32)) as u32))); ret = __nv; __nv };
    }
    if (((value) & ((((!((!((2048 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((2 as i32)) as u32))); ret = __nv; __nv };
    }
    if (((value) & ((((!((!((8 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((4 as i32)) as u32))); ret = __nv; __nv };
    }
    if (((value) & ((((!((!((2 as i32)))))) as u32)))) != 0 {
        (0 as i32);
        { let __old = ret; let __nv = (__old | ((((8 as i32)) as u32))); ret = __nv; __nv };
    }
    return ret;
}

// source line 150
unsafe extern "C" fn aw_pid_1852_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (125 as i32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_1852_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_1852_monitor.bin\0".as_ptr()) as *const u8)));
    (*(aw_pa)).vol_step = (((12 as i32)) as u32);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_6_0P5_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_6_0P5_db_val_to_reg);
    ((*(aw_pa)).mute_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).mute_desc).mask = (((!((16 as i32)))) as u32);
    ((*(aw_pa)).mute_desc).enable = (((16 as i32)) as u32);
    ((*(aw_pa)).mute_desc).disable = (0 as u32);
    ((*(aw_pa)).mute_desc).name = ((b"btn 1852 hmue\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).uls_hmute_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).txen_desc).reg = (((7 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((1 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((1 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).vcalb_desc).vcalb_reg = (((86 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcal_factor = (8192 as i32);
    ((*(aw_pa)).vcalb_desc).cabl_base_value = (1000 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_value_factor = (1 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_reg = (((122 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg = (((120 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_value_factor = (1 as i32);
    ((*(aw_pa)).cco_mux_desc).reg = (((102 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((16384 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).reg = (((18 as i32)) as u32);
    ((*(aw_pa)).temp_desc).reg = (((19 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).mask = (((!((15 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).reg = (((12 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mask = (((!((65280 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).shift = (((8 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mute_volume = (180 as i32);
    ((*(aw_pa)).volume_desc).ctl_volume = (0 as i32);
    ((*(aw_pa)).bop_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).dither_desc).reg = (((113 as i32)) as u32);
    ((*(aw_pa)).dither_desc).mask = (((!((128 as i32)))) as u32);
    ((*(aw_pa)).dither_desc).enable = (((128 as i32)) as u32);
    ((*(aw_pa)).dither_desc).disable = (0 as u32);
    ((*(aw_pa)).dither_desc).name = ((b"btn 1852 dither\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).noise_gate_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).ef_desc).count = (((1 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).reg = (((120 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
}

// source line 234
unsafe extern "C" fn aw_pid_2013_efver_check(mut aw_dev: *mut aw_device) {
    let mut reg_val: u32 = (0 as u32);
    let mut efverh: u32 = (0 as u32);
    let mut efverl: u32 = (0 as u32);
    ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((122 as i32)) as u8), (((&raw mut (reg_val))) as *mut u32));
    efverh = ((((((reg_val) & ((((!((!((57344 as i32)))))) as u32)))) >> (((13 as i32)) as u32))) ^ ((((7 as i32)) as u32)));
    efverl = ((((((reg_val) & ((((!((!((7168 as i32)))))) as u32)))) >> (((10 as i32)) as u32))) ^ ((((7 as i32)) as u32)));
    (0 as i32);
    if (((efverh) != 0) && ((efverl) != 0)) {
        (0 as i32);
    } else {
        if (((efverh) != 0) && ((!((efverl) != 0)))) {
            ((*(aw_dev)).profctrl_desc).reg = (((255 as i32)) as u32);
            ((*(aw_dev)).bstctrl_desc).reg = (((255 as i32)) as u32);
            (0 as i32);
        } else {
            ((*(aw_dev)).profctrl_desc).reg = (((255 as i32)) as u32);
            ((*(aw_dev)).bstctrl_desc).reg = (((255 as i32)) as u32);
            (0 as i32);
        }
    }
}

// source line 264
unsafe extern "C" fn aw_pid_2013_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (125 as i32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_2013_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_2013_monitor.bin\0".as_ptr()) as *const u8)));
    (*(aw_pa)).vol_step = (((48 as i32)) as u32);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_6_0P125_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_6_0P125_db_val_to_reg);
    ((*(aw_pa)).uls_hmute_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).txen_desc).reg = (((6 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).vcalb_desc).vcalb_reg = (((80 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcal_factor = (8192 as i32);
    ((*(aw_pa)).vcalb_desc).cabl_base_value = (1000 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_value_factor = (1 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_reg = (((120 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg = (((121 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_value_factor = (1 as i32);
    ((*(aw_pa)).profctrl_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).profctrl_desc).mask = (((!((128 as i32)))) as u32);
    ((*(aw_pa)).profctrl_desc).spk_mode = (0 as u32);
    ((*(aw_pa)).bstctrl_desc).reg = (((97 as i32)) as u32);
    ((*(aw_pa)).bstctrl_desc).mask = (((!((48 as i32)))) as u32);
    ((*(aw_pa)).bstctrl_desc).frc_bst = (((16 as i32)) as u32);
    ((*(aw_pa)).bstctrl_desc).tsp_type = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).reg = (((85 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((4 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((4 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mute_volume = (720 as i32);
    ((*(aw_pa)).volume_desc).ctl_volume = (0 as i32);
    ((*(aw_pa)).bop_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).dither_desc).reg = (((18 as i32)) as u32);
    ((*(aw_pa)).dither_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).dither_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).dither_desc).disable = (0 as u32);
    ((*(aw_pa)).dither_desc).name = ((b"btn 2013 dither\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).noise_gate_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).ef_desc).count = (((1 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).reg = (((120 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
    aw_pid_2013_efver_check(aw_pa);
}

// source line 340
unsafe extern "C" fn aw_pid_2032_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (126 as i32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_2032_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_2032_monitor.bin\0".as_ptr()) as *const u8)));
    (*(aw_pa)).vol_step = (((48 as i32)) as u32);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_6_0P125_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_6_0P125_db_val_to_reg);
    ((*(aw_pa)).mute_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).mute_desc).mask = (((!((16 as i32)))) as u32);
    ((*(aw_pa)).mute_desc).enable = (((16 as i32)) as u32);
    ((*(aw_pa)).mute_desc).disable = (0 as u32);
    ((*(aw_pa)).mute_desc).name = ((b"btn 2032 hmute\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).uls_hmute_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).txen_desc).reg = (((7 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((1 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((1 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).vcalb_desc).vcalb_reg = (((86 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcal_factor = (8192 as i32);
    ((*(aw_pa)).vcalb_desc).cabl_base_value = (1000 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_value_factor = (1 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_reg = (((122 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg = (((120 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_value_factor = (1 as i32);
    ((*(aw_pa)).cco_mux_desc).reg = (((102 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((16384 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).reg = (((18 as i32)) as u32);
    ((*(aw_pa)).temp_desc).reg = (((19 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).mask = (((!((15 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mask = (((!((65472 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).shift = (((6 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mute_volume = (720 as i32);
    ((*(aw_pa)).volume_desc).ctl_volume = (0 as i32);
    ((*(aw_pa)).bop_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).dither_desc).reg = (((32 as i32)) as u32);
    ((*(aw_pa)).dither_desc).mask = (((!((8192 as i32)))) as u32);
    ((*(aw_pa)).dither_desc).enable = (((8192 as i32)) as u32);
    ((*(aw_pa)).dither_desc).disable = (0 as u32);
    ((*(aw_pa)).dither_desc).name = ((b"btn 2032 dither\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).noise_gate_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).ef_desc).count = (((1 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).reg = (((120 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
}

// source line 420
unsafe extern "C" fn aw_pid_2055_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (125 as i32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_2055_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_2055_monitor.bin\0".as_ptr()) as *const u8)));
    (*(aw_pa)).vol_step = (((48 as i32)) as u32);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_6_0P125_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_6_0P125_db_val_to_reg);
    ((*(aw_pa)).uls_hmute_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).txen_desc).reg = (((6 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).volume_desc).mute_volume = (720 as i32);
    ((*(aw_pa)).cco_mux_desc).reg = (((82 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((4 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((4 as i32)) as u32);
    ((*(aw_pa)).bop_desc).reg = (((60 as i32)) as u32);
    ((*(aw_pa)).bop_desc).mask = (((!((16 as i32)))) as u32);
    ((*(aw_pa)).bop_desc).enable = (((16 as i32)) as u32);
    ((*(aw_pa)).bop_desc).disable = (0 as u32);
    ((*(aw_pa)).bop_desc).name = ((b"btn 2055 bop\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).dither_desc).reg = (((23 as i32)) as u32);
    ((*(aw_pa)).dither_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).dither_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).dither_desc).disable = (0 as u32);
    ((*(aw_pa)).dither_desc).name = ((b"btn 2055 dither\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).noise_gate_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).ef_desc).count = (((2 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).reg = (((120 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((1 as i32)) as isize))).reg = (((121 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((1 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((1 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
}

// source line 469
unsafe extern "C" fn aw_pid_2055a_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).chip_id = (((132442 as i32)) as u32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_2055a_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_2055a_monitor.bin\0".as_ptr()) as *const u8)));
    ((*(aw_pa)).work_mode).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).temp_desc).reg = (((255 as i32)) as u32);
}

// source line 482
unsafe extern "C" fn aw_pid_2055_dev_check(mut aw_pa: *mut aw_device) -> i32 {
    let mut reg_data: u32 = (0 as u32);
    aw_pid_2055_dev_init(aw_pa);
    ((((*(aw_pa)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_pa)).i2c, (0 as u8), (((21930 as i32)) as u32));
    usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
    ((((*(aw_pa)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_pa)).i2c, (((35 as i32)) as u8), (((&raw mut (reg_data))) as *mut u32));
    aw_pid_2055_dev_init(aw_pa);
    if ((reg_data) == ((((26376 as i32)) as u32))) {
        aw_pid_2055a_dev_init(aw_pa);
    }
    usleep_range((((2000 as i32)) as u64), (((2010 as i32)) as u64));
    ((((*(aw_pa)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_pa)).i2c, (((115 as i32)) as u8), (((7488 as i32)) as u32));
    usleep_range((((3000 as i32)) as u64), (((3010 as i32)) as u64));
    return (0 as i32);
}

// source line 512
unsafe extern "C" fn aw_pid_2071_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (126 as i32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_2071_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_2071_monitor.bin\0".as_ptr()) as *const u8)));
    (*(aw_pa)).vol_step = (((48 as i32)) as u32);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_6_0P125_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_6_0P125_db_val_to_reg);
    ((*(aw_pa)).mute_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).mute_desc).mask = (((!((16 as i32)))) as u32);
    ((*(aw_pa)).mute_desc).enable = (((16 as i32)) as u32);
    ((*(aw_pa)).mute_desc).disable = (0 as u32);
    ((*(aw_pa)).mute_desc).name = ((b"btn 2071 hmute\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).uls_hmute_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).txen_desc).reg = (((7 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((1 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((1 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).vcalb_desc).vcalb_reg = (((86 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcal_factor = (8192 as i32);
    ((*(aw_pa)).vcalb_desc).cabl_base_value = (1000 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_value_factor = (1 as i32);
    ((*(aw_pa)).vcalb_desc).icalk_reg = (((120 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_reg_mask = (((!((31744 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_shift = (((10 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg = (((122 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg_mask = (((!((31744 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_shift = (((10 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg = (((120 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_value_factor = (1 as i32);
    ((*(aw_pa)).cco_mux_desc).reg = (((102 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((16384 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).reg = (((18 as i32)) as u32);
    ((*(aw_pa)).temp_desc).reg = (((19 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).mask = (((!((15 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mask = (((!((65472 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).shift = (((6 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mute_volume = (720 as i32);
    ((*(aw_pa)).volume_desc).ctl_volume = (0 as i32);
    (*(aw_pa)).efuse_check = (1 as i32);
    ((*(aw_pa)).bop_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).dither_desc).reg = (((32 as i32)) as u32);
    ((*(aw_pa)).dither_desc).mask = (((!((8192 as i32)))) as u32);
    ((*(aw_pa)).dither_desc).enable = (((8192 as i32)) as u32);
    ((*(aw_pa)).dither_desc).disable = (0 as u32);
    ((*(aw_pa)).dither_desc).name = ((b"btn 2071 dither\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).noise_gate_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).ef_desc).count = (((1 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).reg = (((120 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
}

// source line 597
unsafe extern "C" fn aw_pid_2113_frcset_check(mut aw_dev: *mut aw_device) -> i32 {
    let mut reg_val: u32 = (0 as u32);
    let mut temh: u16 = (0 as u16);
    let mut teml: u16 = (0 as u16);
    let mut tem: u16 = (0 as u16);
    ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((121 as i32)) as u8), (((&raw mut (reg_val))) as *mut u32));
    temh = ((((((((reg_val) as u16)) as i32)) & ((!((33791 as i32)))))) as u16);
    ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((125 as i32)) as u8), (((&raw mut (reg_val))) as *mut u32));
    teml = ((((((((reg_val) as u16)) as i32)) & ((!((33791 as i32)))))) as u16);
    if (((*(aw_dev)).efuse_check) == ((1 as i32))) {
        tem = ((((((temh) as i32)) | (((teml) as i32)))) as u16);
    } else {
        tem = ((((((temh) as i32)) & (((teml) as i32)))) as u16);
    }
    if ((((tem) as i32)) == ((0 as i32))) {
        (*(aw_dev)).frcset_en = (1 as i32);
    } else {
        (*(aw_dev)).frcset_en = (0 as i32);
    }
    (0 as i32);
    return (0 as i32);
}

// source line 625
unsafe extern "C" fn aw_pid_2113_reg_force_set(mut aw_dev: *mut aw_device) {
    (0 as i32);
    if (((*(aw_dev)).frcset_en) == ((1 as i32))) {
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((98 as i32)) as u8), (((!((4096 as i32)))) as u32), (((4096 as i32)) as u32));
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((100 as i32)) as u8), (((!((7 as i32)))) as u32), (((4 as i32)) as u32));
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((101 as i32)) as u8), (((!((3 as i32)))) as u32), (((2 as i32)) as u32));
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((102 as i32)) as u8), (((!((49152 as i32)))) as u32), (((32768 as i32)) as u32));
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((103 as i32)) as u8), (((!((8 as i32)))) as u32), (0 as u32));
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((104 as i32)) as u8), (((!((896 as i32)))) as u32), (((256 as i32)) as u32));
        (0 as i32);
    } else {
        (0 as i32);
    }
}

// source line 666
unsafe extern "C" fn aw_pid_2113_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (128 as i32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_2113_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_2113_monitor.bin\0".as_ptr()) as *const u8)));
    (*(aw_pa)).vol_step = (((48 as i32)) as u32);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_6_0P125_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_6_0P125_db_val_to_reg);
    ((*(aw_pa)).ops).aw_reg_force_set = Some(aw_pid_2113_reg_force_set);
    ((*(aw_pa)).ops).aw_frcset_check = Some(aw_pid_2113_frcset_check);
    ((*(aw_pa)).uls_hmute_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).uls_hmute_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).uls_hmute_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).uls_hmute_desc).disable = (0 as u32);
    ((*(aw_pa)).uls_hmute_desc).name = ((b"btn 2113 uls hmute\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).vcalb_desc).vcalb_reg = (((80 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcal_factor = (8192 as i32);
    ((*(aw_pa)).vcalb_desc).cabl_base_value = (1000 as i32);
    ((*(aw_pa)).txen_desc).reg = (((8 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((64 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((64 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).vcalb_desc).icalk_reg = (((120 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_shift = (0 as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg = (((124 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_shift = (0 as u32);
    ((*(aw_pa)).vcalb_desc).icalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_value_factor = (1 as i32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg = (((121 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_shift = (0 as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_reg = (((125 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_reg_mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_shift = (0 as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_neg_mask = (((!((64512 as i32)))) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_value_factor = (1 as i32);
    ((*(aw_pa)).cco_mux_desc).reg = (((84 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((64 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((64 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mute_volume = (720 as i32);
    ((*(aw_pa)).bop_desc).reg = (((60 as i32)) as u32);
    ((*(aw_pa)).bop_desc).mask = (((!((32 as i32)))) as u32);
    ((*(aw_pa)).bop_desc).enable = (((32 as i32)) as u32);
    ((*(aw_pa)).bop_desc).disable = (0 as u32);
    ((*(aw_pa)).bop_desc).name = ((b"btn 2113 bop\0".as_ptr()) as *mut u8);
    ((((*(aw_pa)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_pa)).i2c, (((115 as i32)) as u8), (((7488 as i32)) as u32));
    usleep_range((((3000 as i32)) as u64), (((3010 as i32)) as u64));
    ((*(aw_pa)).efcheck_desc).reg = (((20 as i32)) as u32);
    ((*(aw_pa)).efcheck_desc).mask = (((65527 as i32)) as u32);
    ((*(aw_pa)).efcheck_desc).and_val = (0 as u32);
    ((*(aw_pa)).efcheck_desc).or_val = (((8 as i32)) as u32);
    ((*(aw_pa)).dither_desc).reg = (((20 as i32)) as u32);
    ((*(aw_pa)).dither_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).dither_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).dither_desc).disable = (0 as u32);
    ((*(aw_pa)).dither_desc).name = ((b"btn 2113 dither\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).noise_gate_desc).reg = (((255 as i32)) as u32);
}

// source line 750
unsafe extern "C" fn aw_pid_2116_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (114 as i32);
    ((*(aw_pa)).ops).aw_get_irq_type = Some(aw_get_irq_nobst_type);
    ((*(aw_pa)).int_desc).mask_default = (((25087 as i32)) as u32);
    ((*(aw_pa)).int_desc).int_mask = (((25087 as i32)) as u32);
    ((*(aw_pa)).work_mode).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).sysst_desc).mask = (((!((16699 as i32)))) as u32);
    ((*(aw_pa)).sysst_desc).st_check = (((17 as i32)) as u32);
    ((*(aw_pa)).sysst_desc).st_sws_check = (((273 as i32)) as u32);
    ((*(aw_pa)).amppd_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).amppd_desc).mask = (((!((2 as i32)))) as u32);
    ((*(aw_pa)).amppd_desc).enable = (0 as u32);
    ((*(aw_pa)).amppd_desc).disable = (((2 as i32)) as u32);
    ((*(aw_pa)).amppd_desc).name = ((b"btn 2116 amppd\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).uls_hmute_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).uls_hmute_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).uls_hmute_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).uls_hmute_desc).disable = (0 as u32);
    ((*(aw_pa)).uls_hmute_desc).name = ((b"btn 2116 uls hmute\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).txen_desc).reg = (((8 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((64 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((64 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).reg = (((84 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((8192 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((8192 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).temp_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).bop_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).bop_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).bop_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).bop_desc).disable = (0 as u32);
    ((*(aw_pa)).bop_desc).name = ((b"btn 2116 bop\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).noise_gate_desc).reg = (((22 as i32)) as u32);
    ((*(aw_pa)).noise_gate_desc).mask = (((!((8192 as i32)))) as u32);
    ((*(aw_pa)).noise_gate_desc).enable = (((8192 as i32)) as u32);
    ((*(aw_pa)).noise_gate_desc).disable = (0 as u32);
    ((*(aw_pa)).noise_gate_desc).name = ((b"btn 2116 noise gate\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).ef_desc).count = (0 as u32);
}

// source line 813
unsafe extern "C" fn aw_pid_2308_get_voltage_offset(mut aw_dev: *mut aw_device, mut offset: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: i8 = ((((1 as i32)).wrapping_neg()) as i8);
    let mut temp: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_value: u32 = (0 as u32);
    ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((122 as i32)) as u8), (((&raw mut (reg_value))) as *mut u32));
    (0 as i32);
    val = ((((reg_value) & ((((255 as i32)) as u32)))) as i8);
    temp = ((val) as i32);
    (*(offset)) = ((temp) << (((1 as i32)) as u32));
    (0 as i32);
    return ret;
}

// source line 833
unsafe extern "C" fn aw_pid_2308_dev_init(mut aw_pa: *mut aw_device) {
    (*(aw_pa)).reg_num = (128 as i32);
    memcpy((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"aw882xx_pid_2308_monitor.bin\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"aw882xx_pid_2308_monitor.bin\0".as_ptr()) as *const u8)));
    ((*(aw_pa)).ops).aw_get_voltage_offset = Some(aw_pid_2308_get_voltage_offset);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_direct_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_direct_db_val_to_reg);
    ((*(aw_pa)).auth_desc).reg_in = (((56 as i32)) as u8);
    ((*(aw_pa)).auth_desc).reg_out = (((46 as i32)) as u8);
    ((*(aw_pa)).psm_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).psm_desc).mask = (((!((16384 as i32)))) as u32);
    ((*(aw_pa)).psm_desc).enable = (((16384 as i32)) as u32);
    ((*(aw_pa)).psm_desc).disable = (0 as u32);
    ((*(aw_pa)).psm_desc).name = ((b"btn 2308 psm\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).mpd_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).mpd_desc).mask = (((!((32768 as i32)))) as u32);
    ((*(aw_pa)).mpd_desc).enable = (((32768 as i32)) as u32);
    ((*(aw_pa)).mpd_desc).disable = (0 as u32);
    ((*(aw_pa)).mpd_desc).name = ((b"btn 2308 mpd\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).dsmzth_desc).reg = (((94 as i32)) as u32);
    ((*(aw_pa)).dsmzth_desc).mask = (((!((240 as i32)))) as u32);
    ((*(aw_pa)).dsmzth_desc).enable = (((80 as i32)) as u32);
    ((*(aw_pa)).dsmzth_desc).disable = (0 as u32);
    ((*(aw_pa)).dsmzth_desc).name = ((b"btn 2308 dsmzth\0".as_ptr()) as *mut u8);
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_dev_init_cmm(mut aw_pa: *mut aw_device) {
    memset((((((&raw mut (*(aw_pa)).monitor_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((50 as i32)) as u64));
    (*(aw_pa)).vol_step = (((64 as i32)) as u32);
    ((*(aw_pa)).prof_info).prof_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc);
    ((*(aw_pa)).ops).aw_reg_val_to_db = Some(aw_direct_reg_val_to_db);
    ((*(aw_pa)).ops).aw_db_val_to_reg = Some(aw_direct_db_val_to_reg);
    ((*(aw_pa)).ops).aw_get_irq_type = Some(aw_get_irq_type);
    ((*(aw_pa)).int_desc).mask_reg = (((3 as i32)) as u32);
    ((*(aw_pa)).int_desc).mask_default = (((65535 as i32)) as u32);
    ((*(aw_pa)).int_desc).int_mask = (((65535 as i32)) as u32);
    ((*(aw_pa)).int_desc).st_reg = (((2 as i32)) as u32);
    ((*(aw_pa)).work_mode).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).work_mode).mask = (((!((128 as i32)))) as u32);
    ((*(aw_pa)).work_mode).spk_val = (0 as u32);
    ((*(aw_pa)).work_mode).rcv_val = (((128 as i32)) as u32);
    ((*(aw_pa)).pwd_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).pwd_desc).mask = (((!((1 as i32)))) as u32);
    ((*(aw_pa)).pwd_desc).enable = (((1 as i32)) as u32);
    ((*(aw_pa)).pwd_desc).disable = (0 as u32);
    ((*(aw_pa)).pwd_desc).name = ((b"btn pwd\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).amppd_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).amppd_desc).mask = (((!((2 as i32)))) as u32);
    ((*(aw_pa)).amppd_desc).enable = (((2 as i32)) as u32);
    ((*(aw_pa)).amppd_desc).disable = (0 as u32);
    ((*(aw_pa)).amppd_desc).name = ((b"btn amppd\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).mute_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).mute_desc).mask = (((!((256 as i32)))) as u32);
    ((*(aw_pa)).mute_desc).enable = (((256 as i32)) as u32);
    ((*(aw_pa)).mute_desc).disable = (0 as u32);
    ((*(aw_pa)).mute_desc).name = ((b"btn hmute\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).uls_hmute_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).uls_hmute_desc).mask = (((!((32768 as i32)))) as u32);
    ((*(aw_pa)).uls_hmute_desc).enable = (((32768 as i32)) as u32);
    ((*(aw_pa)).uls_hmute_desc).disable = (0 as u32);
    ((*(aw_pa)).uls_hmute_desc).name = ((b"btn uls humte\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).txen_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).txen_desc).mask = (((!((8192 as i32)))) as u32);
    ((*(aw_pa)).txen_desc).enable = (((8192 as i32)) as u32);
    ((*(aw_pa)).txen_desc).disable = (0 as u32);
    ((*(aw_pa)).sysst_desc).reg = (((1 as i32)) as u32);
    ((*(aw_pa)).sysst_desc).mask = (((!((19259 as i32)))) as u32);
    ((*(aw_pa)).sysst_desc).st_check = (((529 as i32)) as u32);
    ((*(aw_pa)).sysst_desc).st_sws_check = (((785 as i32)) as u32);
    ((*(aw_pa)).sysst_desc).pll_check = (((17 as i32)) as u32);
    (((*(aw_pa)).spin_desc).rx_desc).reg = (((6 as i32)) as u32);
    (((*(aw_pa)).spin_desc).rx_desc).mask = (((!((3072 as i32)))) as u32);
    (((*(aw_pa)).spin_desc).rx_desc).left_val = (((1024 as i32)) as u32);
    (((*(aw_pa)).spin_desc).rx_desc).right_val = (((2048 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).reg = (((31 as i32)) as u32);
    ((*(aw_pa)).cco_mux_desc).mask = (((!((8192 as i32)))) as u32);
    ((*(aw_pa)).cco_mux_desc).divided_val = (0 as u32);
    ((*(aw_pa)).cco_mux_desc).bypass_val = (((8192 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).reg = (((33 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).int_bit = (((1023 as i32)) as u32);
    ((*(aw_pa)).voltage_desc).vbat_range = (((6025 as i32)) as u32);
    ((*(aw_pa)).temp_desc).reg = (((34 as i32)) as u32);
    ((*(aw_pa)).temp_desc).neg_mask = (((64512 as i32)) as u32);
    ((*(aw_pa)).temp_desc).sign_mask = (((!((512 as i32)))) as u32);
    ((*(aw_pa)).ipeak_desc).reg = (((97 as i32)) as u32);
    ((*(aw_pa)).ipeak_desc).mask = (((!((61440 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).reg = (((5 as i32)) as u32);
    ((*(aw_pa)).volume_desc).mask = (((!((1023 as i32)))) as u32);
    ((*(aw_pa)).volume_desc).shift = (0 as u32);
    ((*(aw_pa)).volume_desc).mute_volume = (1023 as i32);
    ((*(aw_pa)).volume_desc).ctl_volume = (0 as i32);
    (*(aw_pa)).vol_step = (((64 as i32)) as u32);
    ((*(aw_pa)).bop_desc).reg = (((4 as i32)) as u32);
    ((*(aw_pa)).bop_desc).mask = (((!((4096 as i32)))) as u32);
    ((*(aw_pa)).bop_desc).enable = (((4096 as i32)) as u32);
    ((*(aw_pa)).bop_desc).disable = (0 as u32);
    ((*(aw_pa)).bop_desc).name = ((b"btn bop\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).soft_rst).reg = (0 as i32);
    ((*(aw_pa)).soft_rst).reg_value = (21930 as i32);
    ((*(aw_pa)).noise_gate_desc).reg = (((94 as i32)) as u32);
    ((*(aw_pa)).noise_gate_desc).mask = (((!((1 as i32)))) as u32);
    ((*(aw_pa)).noise_gate_desc).enable = (((1 as i32)) as u32);
    ((*(aw_pa)).noise_gate_desc).disable = (0 as u32);
    ((*(aw_pa)).noise_gate_desc).name = ((b"btn noise gate\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).psm_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).psm_desc).name = ((b"btn none psm\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).mpd_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).mpd_desc).name = ((b"btn none mpd\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).dsmzth_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).dsmzth_desc).name = ((b"btn none dsmzth\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).efcheck_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).dither_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).dither_desc).name = ((b"btn none dither\0".as_ptr()) as *mut u8);
    ((*(aw_pa)).vcalb_desc).vcalb_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalk_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalk_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).icalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).vcalb_desc).vcalkl_reg = (((255 as i32)) as u32);
    ((*(aw_pa)).profctrl_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).bstctrl_desc).reg = (((255 as i32)) as u32);
    ((*(aw_pa)).ef_desc).count = (((2 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).reg = (((120 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((0 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((1 as i32)) as isize))).reg = (((124 as i32)) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((1 as i32)) as isize))).mask = (((!((32768 as i32)))) as u32);
    ((*((((&raw mut ((*(aw_pa)).ef_desc).sequence)) as *mut aw_ef_unit)).wrapping_offset(((1 as i32)) as isize))).check_val = (((32768 as i32)) as u32);
}

// source line 997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_init(mut aw_pa: *mut aw_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    aw_dev_init_cmm(aw_pa);
    match (((*(aw_pa)).chip_id) as i128) {
        6226 => '__kf_sw_1: {
            {
                aw_pid_1852_dev_init(aw_pa);
            }
            break '__kf_sw_1;
        },
        8211 => '__kf_sw_1: {
            {
                aw_pid_2013_dev_init(aw_pa);
            }
            break '__kf_sw_1;
        },
        8242 => '__kf_sw_1: {
            {
                aw_pid_2032_dev_init(aw_pa);
            }
            break '__kf_sw_1;
        },
        8277 => '__kf_sw_1: {
            {
                aw_pid_2055_dev_check(aw_pa);
            }
            break '__kf_sw_1;
        },
        8305 => '__kf_sw_1: {
            {
                aw_pid_2071_dev_init(aw_pa);
            }
            break '__kf_sw_1;
        },
        8467 => '__kf_sw_1: {
            {
                aw_pid_2113_dev_init(aw_pa);
            }
            break '__kf_sw_1;
        },
        8470 => '__kf_sw_1: {
            {
                aw_pid_2116_dev_init(aw_pa);
            }
            break '__kf_sw_1;
        },
        8968 => '__kf_sw_1: {
            {
                aw_pid_2308_dev_init(aw_pa);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported chip id 0x%04x\n\0".as_ptr()) as *const u8), dev_name((((*(aw_pa)).dev) as *const device)), ((b"aw882xx_init\0".as_ptr()) as *const u8), (*(aw_pa)).chip_id) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    ret = aw882xx_dev_check_ef_lock(aw_pa);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: ef has not been locked\n\0".as_ptr()) as *const u8), dev_name((((*(aw_pa)).dev) as *const device)), ((b"aw882xx_init\0".as_ptr()) as *const u8)) };
        return ret;
    }
    return aw882xx_dev_probe(aw_pa);
}

